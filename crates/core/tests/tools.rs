//! Proves the marks that make a command or an operation a callable tool.

use osq_core::{Command, CommandTool, Operation};

/// Proves the THEN lines of "Tool marks".
///
/// Covers: rust-core/tool-marks
#[test]
fn tool_marks() {
    let command = Command::new("greet", "Greets someone", "<name>");
    assert_eq!(command.tool, None);

    let command = command.as_tool(
        CommandTool::new("Greets one person")
            .with_input("name", "who to greet")
            .with_optional_input("greeting", "the greeting to use"),
    );
    let tool = command.tool.expect("the command is marked");
    assert_eq!(tool.description, "Greets one person");
    assert_eq!(tool.inputs.len(), 2);
    assert_eq!(tool.inputs[0].name, "name");
    assert_eq!(tool.inputs[0].description, "who to greet");
    assert!(tool.inputs[0].required);
    assert_eq!(tool.inputs[1].name, "greeting");
    assert_eq!(tool.inputs[1].description, "the greeting to use");
    assert!(!tool.inputs[1].required);

    let operation = Operation::new("greet", "Greets by name").with_input("name", "who to greet");
    assert!(!operation.tool);

    let operation = operation.as_tool();
    assert!(operation.tool);
    let inputs = operation.tool_inputs();
    assert_eq!(inputs.len(), 1);
    assert_eq!(inputs[0].name, "name");
    assert_eq!(inputs[0].description, "who to greet");
    assert!(inputs[0].required);
}
