//! The osq server: transports translate requests, and dispatch is the one door
//! to the features (ADR 034).

mod connect;
mod dashboard;
mod dispatch;
mod http;
mod mcp;
mod serve;
mod watch;

pub use connect::McpFeature;
pub use dashboard::Dashboard;
pub use dispatch::{
    Action, ActionResult, Caller, CommandLine, Dispatch, DispatchError, Project, Request, Tool,
    ToolAnswer,
};
pub use http::{Announcer, HttpServer, HttpSettings};
pub use mcp::McpServer;
pub use serve::ServeFeature;
