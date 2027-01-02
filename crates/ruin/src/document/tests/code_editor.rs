//! The code editor on a page: its lines, numbers, cursors and selections, each change as a fresh frame has it.

use super::*;
use crate::document::focus::{FocusFrom, User};

/// A look at it, for a person: `RUIN_CODE_PICTURE=<folder of extensions>;<file>;<theme>;<png>`.
#[test]
fn draws_a_picture_when_asked() {
    let Ok(wanted) = std::env::var("RUIN_CODE_PICTURE") else {
        return;
    };
    let [folder, file, theme, png] = wanted.split(';').collect::<Vec<_>>()[..] else {
        panic!()
    };
    let mut extensions = crate::code::Extensions::new();
    for f in std::fs::read_dir(folder).unwrap().flatten().map(|f| f.path()) {
        let Ok(package) = std::fs::read_to_string(f.join("package.json")) else {
            continue;
        };
        let _ = extensions.add(&package, |file| std::fs::read_to_string(f.join(file)).ok());
    }
    let mut d = Document::from_html(
        "p",
        r#"<html><head><style>body { margin: 0 } code-editor { height: 600px }</style></head><body><code-editor id="code"></code-editor></body></html>"#,
    );
    let n = d.element_by_id("code").unwrap();
    d.set_attr(n, "language", extensions.of_file(file).map(|l| l.id.as_str()));
    d.set_attr(n, "theme", Some(theme));
    d.set_code_extensions(extensions);
    d.set_system_fonts(true);
    d.focus(User::FIRST, Some(n), FocusFrom::Script);
    let e = d.code_editor_mut(n).unwrap();
    e.set_text(&std::fs::read_to_string(file).unwrap());
    use crate::code::{Place, Selection};
    e.set_selections([
        Selection::new(Place::new(95, 8), Place::new(98, 12)),
        Selection::at(Place::new(101, 4)),
    ]);
    d.reveal_code(n);
    let t = std::time::Instant::now();
    d.update(viewport());
    println!("{:?}", t.elapsed());
    for i in 0..3 {
        let t = std::time::Instant::now();
        d.code_editor_mut(n).unwrap().type_text("x");
        println!("{i} {:?} {:?}", d.update(viewport()), t.elapsed());
    }
    println!("{}", d.render_diagnostics(&d.diagnostics()));
    let frame = d.frame(viewport());
    let image = d.render(&frame, 2.0);
    let file = std::fs::File::create(png).unwrap();
    let mut out = png::Encoder::new(file, image.width as u32, image.height as u32);
    out.set_color(png::ColorType::Rgba);
    out.write_header().unwrap().write_image_data(&image.pixels).unwrap();
}
