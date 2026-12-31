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

#[test]
fn filters_as_large_as_a_number_gets_are_drawn() {
    let size = Viewport {
        width: 60.0,
        height: 40.0,
        auto_height: false,
    };
    let filters = [
        "filter: drop-shadow(3e38px 3e38px 9px red)",
        "filter: drop-shadow(-3e38px 0 3e38px red)",
        "filter: drop-shadow(1px 1px 1e20px red) drop-shadow(-3e38px 0 0 red)",
        "filter: blur(3e38px)",
        "filter: blur(1e20px) blur(3e38px) drop-shadow(0 0 1px red)",
        "filter: brightness(3e38) contrast(3e38) brightness(3e38) saturate(3e38) sepia(1)",
        "filter: hue-rotate(3e38deg) contrast(3e38) invert(1) grayscale(1)",
        "backdrop-filter: blur(3e38px) contrast(3e38) brightness(3e38)",
        "text-shadow: 3e38px 3e38px 3e38px red, 0 0 3e38px red, -3e38px 0 9px red",
        "animation: a 2s linear infinite",
        "scale: 3e38; filter: drop-shadow(9px 9px 9px red)",
        "mask: linear-gradient(#000, #0000) 3e38px 3e38px / 3e38px 3e38px",
    ];
    for filter in filters {
        for style in [
            "",
            "width: 3e38px",
            "border-radius: 9px; background: blue",
            "height: 1e38px; margin-left: -1e38px",
        ] {
            let html = format!(
                "<style>@keyframes a {{ from {{ filter: drop-shadow(-3e38px 0 0 red) blur(0) }}
                    to {{ filter: drop-shadow(3e38px 3e38px 3e38px blue) blur(3e38px) }} }}</style>
                 <p style='{filter}; {style}'>x</p>"
            );
            let mut doc = Document::from_html("p.html", &html);
            doc.set_time(1.0);
            let frame = doc.frame(size);
            for scale in [1.0, 2.5] {
                doc.render(&frame, scale);
                let list = frame.display_list.scaled(scale);
                crate::render::RenderCore::new(2048).prepare(&list, doc.engine_mut());
            }
        }
    }
}
