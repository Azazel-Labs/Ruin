use super::*;
use crate::document::{FocusFrom, Input, User, Viewport};

const P1: User = User::FIRST;

const PAGE: &str = r#"<body style="margin: 0; background: #234">
    <p id="level" style="margin: 0; width: 40px; height: 10px; background: red"></p>
    <p id="name" style="margin: 20px; color: white">Cutoff</p>
</body>"#;

/// A window's pixels, kept in step the way [`Surface::draw`] does it.
struct Window {
    picture: Picture,
    pixels: Vec<u32>,
    size: (u32, u32),
    /// How many of them the last frame wrote.
    wrote: u32,
}

impl Window {
    fn new(size: (u32, u32)) -> Window {
        Window {
            picture: Picture::new(Pool::new(crate::jobs::Scoped(3))),
            pixels: vec![0; (size.0 * size.1) as usize],
            size,
            wrote: 0,
        }
    }

    fn frame(&mut self, doc: &mut Document, scale: f32) -> bool {
        let damage = update(doc, self.size, scale);
        let drew = self.picture.draw(doc, damage, scale, self.size);
        self.wrote = 0;
        if drew {
            for part in self.picture.renderer.redrawn() {
                self.picture.copy(part, &mut self.pixels);
                self.wrote += part.2 * part.3;
            }
        }
        drew
    }
}

fn update(doc: &mut Document, size: (u32, u32), scale: f32) -> Damage {
    doc.update(Viewport {
        width: size.0 as f32 / scale,
        height: size.1 as f32 / scale,
        auto_height: false,
    })
}

/// What a window that opened just now shows of `doc`.
fn fresh(doc: &mut Document, size: (u32, u32), scale: f32) -> Vec<u32> {
    let mut window = Window::new(size);
    let damage = update(doc, size, scale);
    doc.give_back_damage(damage);
    window.picture.draw(doc, Damage::Full, scale, size);
    window.picture.copy((0, 0, size.0, size.1), &mut window.pixels);
    window.pixels
}

#[test]
fn a_change_writes_its_own_part_and_the_window_is_as_if_drawn_whole() {
    let mut doc = Document::from_html("page", PAGE);
    let mut window = Window::new((300, 150));
    assert!(window.frame(&mut doc, 1.5));
    assert_eq!(window.wrote, 300 * 150);
    assert_eq!(window.pixels[0], 0x00ff_0000, "red, with nothing in the byte over it");

    let level = doc.element_by_id("level").unwrap();
    let style = "margin: 0; width: 40px; height: 10px; background: lime";
    doc.set_attr(level, "style", Some(style));
    assert!(window.frame(&mut doc, 1.5));
    assert_eq!(window.pixels[0], 0x0000_ff00);
    assert!(window.wrote < 300 * 150 / 4, "{} pixels for a small box", window.wrote);
    assert_eq!(window.pixels, fresh(&mut doc, (300, 150), 1.5));
}

#[test]
fn a_field_that_opens_and_is_typed_in_draws_itself_alone() {
    let mut doc = Document::from_html(
        "page",
        r#"<body style="margin: 0"><style>
            div { height: 200px; background: linear-gradient(#234, #89a) }
            input:focus { background: #ffd; border-color: #26c }
        </style><div></div><input id="value" value="1.40 kHz" style="width: 60px"></body>"#,
    );
    let size = (400, 240);
    let mut window = Window::new(size);
    window.frame(&mut doc, 1.0);
    let field = doc.element_by_id("value").unwrap();
    let changes: [&dyn Fn(&mut Document); 4] = [
        &|doc| {
            doc.focus(P1, Some(field), FocusFrom::Keyboard);
        },
        &|doc| {
            doc.input(P1, Input::Text("8"));
        },
        &|doc| {
            doc.input(P1, Input::Text("00"));
        },
        &|doc| {
            doc.focus(P1, None, FocusFrom::Keyboard);
        },
    ];
    for (i, change) in changes.iter().enumerate() {
        change(&mut doc);
        assert!(window.frame(&mut doc, 1.0), "change {i}");
        assert!(window.wrote < 400 * 240 / 10, "change {i} drew {} pixels", window.wrote);
        assert_eq!(window.pixels, fresh(&mut doc, size, 1.0), "change {i}");
    }
}

#[test]
fn a_page_that_is_still_draws_nothing() {
    let mut doc = Document::from_html("page", PAGE);
    let mut window = Window::new((200, 100));
    assert!(window.frame(&mut doc, 1.0));
    assert!(!window.frame(&mut doc, 1.0));
}

#[test]
fn another_scale_draws_the_page_anew() {
    let mut doc = Document::from_html("page", PAGE);
    let mut window = Window::new((200, 100));
    window.frame(&mut doc, 1.0);
    assert!(window.frame(&mut doc, 2.0));
    assert_eq!(window.pixels, fresh(&mut doc, (200, 100), 2.0));
}

#[test]
fn an_animation_draws_its_last_frame_too() {
    let mut doc = Document::from_html(
        "page",
        r#"<body style="margin: 0"><style>
            @keyframes go { from { transform: translateX(0) } to { transform: translateX(50px) } }
            p { width: 20px; height: 20px; margin: 0; background: blue; animation: go 1s linear forwards }
        </style><p></p></body>"#,
    );
    let mut window = Window::new((100, 40));
    for time in [0.0, 0.5, 1.2] {
        doc.set_time(time);
        assert!(window.frame(&mut doc, 1.0), "at {time}");
    }
    assert_eq!(window.pixels, fresh(&mut doc, (100, 40), 1.0));
    doc.set_time(1.3);
    assert!(!window.frame(&mut doc, 1.0));
}
