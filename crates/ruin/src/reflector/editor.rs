//! Opening a code site in the developer's editor.

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use crate::document::CodeSite;

use crate::reflector::tidy_path;

/// The editor command when `RUIN_EDITOR` isn't set: VS Code, at the line and column.
pub const DEFAULT_EDITOR: &str = "code -g {file}:{line}:{column}";

/// The program and arguments of editor command `template` for `site`: its words, with `{file}`, `{line}` and
/// `{column}` in each filled in (the column is 1 when the site doesn't say). `None` when it has no words.
pub fn editor_command(template: &str, site: &CodeSite) -> Option<(String, Vec<String>)> {
    let file = tidy_path(&site.file);
    let (line, column) = (site.line.to_string(), site.column.max(1).to_string());
    let fill = |word: &str| {
        word.replace("{file}", &file)
            .replace("{line}", &line)
            .replace("{column}", &column)
    };
    let mut words = template.split_whitespace().map(fill);
    let program = words.next()?;
    Some((program, words.collect()))
}

/// Opens `site` in the developer's editor, as the inspector does when its "Built at" line is clicked: runs the
/// command in environment variable `RUIN_EDITOR` ([`DEFAULT_EDITOR`] when it's unset), filled in by
/// [`editor_command`], without waiting for it. A relative file is found from the current directory. On Windows,
/// a program without an extension that isn't found is tried again as a `.cmd` script, as editors' launchers are.
pub fn open_in_editor(site: &CodeSite) -> io::Result<()> {
    let template = std::env::var("RUIN_EDITOR").unwrap_or_else(|_| DEFAULT_EDITOR.to_owned());
    let (program, args) = editor_command(&template, site)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "RUIN_EDITOR names no program"))?;
    let spawn = |program: &str| {
        Command::new(program)
            .args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
    };
    let child = match spawn(&program) {
        Err(e) if cfg!(windows) && e.kind() == io::ErrorKind::NotFound && Path::new(&program).extension().is_none() => {
            spawn(&format!("{program}.cmd"))?
        }
        other => other?,
    };
    // Reaped when it's done, so it doesn't linger as a zombie on Unix.
    std::thread::spawn(move || {
        let mut child = child;
        _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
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
}
