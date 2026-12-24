//! A small device's app: taps come in, text changes, and what changed is drawn again.
use ruin::paint::cpu::Renderer;
use ruin::{Button, Document, Input, Pointer, User, Viewport};
use std::io::Write;

fn main() {
    let view = Viewport { width: 320.0, height: 240.0, auto_height: false };
    let mut doc = Document::from_html("page.html", include_str!("../../../page.html"));
    let mut renderer = Renderer::new();
    let temp = doc.element_by_id("temp").unwrap();
    let mut degrees = 21;
    let mut line = String::new();
    while std::io::stdin().read_line(&mut line).is_ok_and(|n| n > 0) {
        let mut n = line.split_whitespace().map(|n| n.parse().unwrap_or(0.0f32));
        let pointer = Pointer::touch(1, n.next().unwrap_or(0.0), n.next().unwrap_or(0.0));
        let button = Button::Primary;
        doc.input(User::FIRST, Input::PointerDown { pointer, button });
        if doc.input(User::FIRST, Input::PointerUp { pointer, button }).taken {
            degrees += 1;
            let text = doc.tree().node(temp).first_child().unwrap();
            doc.set_text(text, &degrees.to_string());
        }
        doc.update(view);
        let (frame, engine) = doc.current_with_engine().unwrap();
        let image = renderer.render(&frame.display_list, engine, None);
        std::io::stdout().write_all(&image.pixels).unwrap();
        line.clear();
    }
}
