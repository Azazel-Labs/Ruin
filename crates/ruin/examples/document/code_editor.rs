//! A file in a code editor, with the languages and themes of a folder of VS Code's extensions: its own are in
//! `resources/app/extensions` where it's installed.
//!
//! `cargo run -p ruin --features window,code-editor --example code_editor -- FILE EXTENSIONS [THEME]`

use std::path::Path;
use std::sync::Arc;

use ruin::Document;
use ruin::code::Extensions;
use ruin::document::{FocusFrom, User};
use ruin::window::{Options, run_app};

const PAGE: &str = r#"<html><head><style>
    body { margin: 0 }
    code-editor { height: 100vh }
</style></head><body><code-editor id="code"></code-editor></body></html>"#;

/// Every extension in `folder`, each of which is a folder with a `package.json` in it.
fn read_extensions(folder: &Path) -> Result<Extensions, String> {
    let mut all = Extensions::new();
    let folders = std::fs::read_dir(folder).map_err(|e| format!("can't read {}: {e}", folder.display()))?;
    for extension in folders.flatten().map(|f| f.path()) {
        let Ok(package) = std::fs::read_to_string(extension.join("package.json")) else {
            continue;
        };
        let read = |file: &str| std::fs::read_to_string(extension.join(file)).ok();
        if let Err(problems) = all.add(&package, read) {
            eprintln!("{}: {}", extension.display(), problems.join("\n"));
        }
    }
    Ok(all)
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let (Some(file), Some(folder)) = (args.next(), args.next()) else {
        return Err("give it a file and a folder of VS Code's extensions".to_owned());
    };
    let text = std::fs::read_to_string(&file).map_err(|e| format!("can't read {file}: {e}"))?;
    let extensions = Arc::new(read_extensions(Path::new(&folder))?);
    let mut doc = Document::from_html("code editor", PAGE);
    doc.set_code_extensions(extensions.clone());
    let node = doc.element_by_id("code").ok_or("the page has an editor")?;
    let name = Path::new(&file).file_name().unwrap_or_default().to_string_lossy();
    let language = extensions.of_file(&name).map(|l| l.id.as_str());
    doc.set_attr(node, "language", language);
    doc.set_attr(node, "theme", Some(args.next().as_deref().unwrap_or("Dark+")));
    if let Some(editor) = doc.code_editor_mut(node) {
        editor.set_text(&text);
    }
    doc.focus(User::FIRST, Some(node), FocusFrom::Script);
    let options = Options {
        size: (1000.0, 700.0),
        system_fonts: true,
        ..Options::default()
    };
    run_app(&name, doc, options, Box::new(|_, _| Box::new(|_, _| {})))
}
