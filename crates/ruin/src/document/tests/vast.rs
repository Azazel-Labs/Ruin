//! Boxes and shadows as large as a number gets.

use super::*;

#[test]
fn shadows_as_large_as_a_number_gets_are_drawn() {
    let size = Viewport {
        width: 60.0,
        height: 40.0,
        auto_height: false,
    };
    for shadow in [
        "0 0 9px 3e38px red",
        "0 0 9px -3e38px red",
        "3e38px 3e38px 9px 3e38px red",
        "-3e38px -3e38px 9px 1e38px red",
        "3e38px 0 0 3e38px red",
        "0 0 3e38px 3e38px red",
        "inset 0 0 9px 3e38px red",
        "inset 3e38px 3e38px 9px -3e38px red",
    ] {
        for style in [
            "",
            "width: 3e38px",
            "border-radius: 9px",
            "height: 1e38px; margin-left: -1e38px",
        ] {
            let html = format!("<p style='box-shadow: {shadow}; {style}'>x</p>");
            let mut doc = Document::from_html("p.html", &html);
            let frame = doc.frame(size);
            doc.render(&frame, 1.0);
            crate::render::RenderCore::new(2048).prepare(&frame.display_list, doc.engine_mut());
        }
    }
}
