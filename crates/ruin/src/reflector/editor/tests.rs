
use super::*;

#[test]
fn editor_commands_fill_in_the_site() {
    let site = CodeSite {
        file: "crates\\app\\src\\..\\..\\..\\examples\\main.rs".into(),
        line: 42,
        column: 0,
        function: None,
    };
    let (program, args) = editor_command(DEFAULT_EDITOR, &site).unwrap();
    assert_eq!(program, "code");
    assert_eq!(args, ["-g", "examples/main.rs:42:1"]);
    let (program, args) = editor_command("  subl  {file}:{line}  ", &site).unwrap();
    assert_eq!(
        (program.as_str(), args),
        ("subl", vec!["examples/main.rs:42".to_owned()])
    );
    assert!(editor_command("   ", &site).is_none());
}
