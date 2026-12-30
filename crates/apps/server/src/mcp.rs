//! The MCP transport: serves the dispatch tools to one AI client over stdio
//! with rmcp (ADR 034 section 6).

use std::future::Future;
use std::io;

use rmcp::ServiceExt;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, ErrorData,
    Implementation, JsonObject, ListToolsResult, PaginatedRequestParams, ProtocolVersion,
    ServerCapabilities, ServerConfig, Tool as McpTool, ToolAnnotations,
};
use rmcp::service::{RequestContext, RoleServer, ServerInitializeError};
use rmcp::transport;
use serde_json::{Map, Value, json};
use tokio::sync::Mutex;

use crate::dispatch::{Caller, Dispatch, Project, Request, Tool as DispatchTool};

/// The name the server reports to clients.
const SERVER_NAME: &str = "osq";

/// The instructions the server reports to clients.
const INSTRUCTIONS: &str = "Run the plan tool for the change you were asked to plan, read the plan-prompt.md it names and follow it, write only inside that change folder, and run lint until it passes. Leave approval to a human.";

/// The MCP server: answers one client over stdin and stdout.
///
/// Implements: rust-server/mcp-server
pub struct McpServer {
    /// The door the tools go through.
    dispatch: Dispatch,
    /// The name of the one project the server serves.
    project: String,
    /// Serializes tool calls in the order they arrived.
    serial: Mutex<()>,
}

impl McpServer {
    /// Builds a server over the dispatch and the one project it serves.
    ///
    /// Implements: rust-server/mcp-server
    #[must_use]
    pub fn new(dispatch: Dispatch, project: Project) -> Self {
        Self {
            dispatch,
            project: project.name,
            serial: Mutex::new(()),
        }
    }

    /// Serves one client over stdin and stdout until stdin ends.
    ///
    /// # Errors
    ///
    /// Returns the IO error when the runtime cannot be built or the transport
    /// or service fails, other than a client that leaves before its first
    /// message.
    ///
    /// Implements: rust-server/mcp-server
    pub fn serve_stdio(self) -> io::Result<()> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        runtime.block_on(async move {
            let running = match self.serve(transport::stdio()).await {
                Ok(running) => running,
                Err(ServerInitializeError::ConnectionClosed(_)) => return Ok(()),
                Err(error) => return Err(io::Error::other(error)),
            };
            running.waiting().await.map_err(io::Error::other)?;
            Ok(())
        })
    }

    /// Builds one rmcp tool from a dispatch tool's schema.
    fn mcp_tool(tool: DispatchTool) -> McpTool {
        let mut properties = Map::new();
        let mut required = Vec::new();
        for input in &tool.inputs {
            properties.insert(
                input.name.clone(),
                json!({
                    "type": "string",
                    "description": input.description,
                }),
            );
            if input.required {
                required.push(Value::String(input.name.clone()));
            }
        }
        let mut schema = JsonObject::new();
        schema.insert("type".to_owned(), Value::String("object".to_owned()));
        schema.insert("properties".to_owned(), Value::Object(properties));
        schema.insert("required".to_owned(), Value::Array(required));
        schema.insert("additionalProperties".to_owned(), Value::Bool(false));
        McpTool::new(tool.name, tool.description, schema)
            .with_annotations(ToolAnnotations::new().read_only(tool.read_only))
    }
}

impl rmcp::ServerHandler for McpServer {
    /// Names the server and its tools, and gives the planner instructions.
    ///
    /// Implements: rust-server/mcp-server
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(SERVER_NAME, env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
            .with_protocol_version(ProtocolVersion::V_2025_11_25)
    }

    /// Lists the dispatch tools with their schemas and read-only hints.
    ///
    /// Implements: rust-server/mcp-server
    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send + '_ {
        std::future::ready(Ok(ListToolsResult::with_all_items(
            self.dispatch
                .tools()
                .into_iter()
                .map(Self::mcp_tool)
                .collect(),
        )))
    }

    /// Calls one tool as a planner, one at a time in arrival order.
    ///
    /// Implements: rust-server/mcp-server
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let name = request.name.to_string();
        let input = Value::Object(request.arguments.unwrap_or_default());
        let _guard = self.serial.lock().await;
        if !self.dispatch.tools().iter().any(|tool| tool.name == name) {
            return Err(ErrorData::invalid_params(
                format!("Unknown tool: {name}"),
                None,
            ));
        }
        let dispatch = self.dispatch.clone();
        let project = self.project.clone();
        let operation = name.clone();
        let answer = tokio::task::spawn_blocking(move || {
            dispatch.call_tool(&Request {
                caller: Caller::Planner,
                project,
                operation,
                input,
            })
        })
        .await;
        let (text, failed) = match answer {
            Ok(Ok(answer)) => (answer.text, answer.failed),
            Ok(Err(error)) => (format!("{error}\n"), true),
            Err(_) => ("the call stopped\n".to_owned(), true),
        };
        let content = vec![ContentBlock::text(text)];
        let result = if failed {
            CallToolResult::error(content)
        } else {
            CallToolResult::success(content)
        };
        Ok(result.into())
    }
}
