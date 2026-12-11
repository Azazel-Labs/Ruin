//! Run inside Godot so input conversion, real textures and RenderingDevice are exercised.
use crate::{input, page::Page};
use godot::classes::{Control, IControl, InputEventKey, InputEventMouseButton};
use godot::global::{Key, MouseButton};
use godot::prelude::*;
use sprig::{Document, KeyOutcome};

#[derive(GodotClass)]
#[class(base = Control)]
pub struct SprigInspectorSelftest {
    done: bool,
    base: Base<Control>,
}

#[godot_api]
impl IControl for SprigInspectorSelftest {
    fn init(base: Base<Control>) -> Self {
        Self { done: false, base }
    }
    fn process(&mut self, _: f64) {
        if self.done {
            return;
        }
        self.done = true;
        let result = std::panic::catch_unwind(|| {
            cpu_animation();
            check(false);
            check(true);
        });
        godot_print!(
            "SPRIG INSPECTOR SELFTEST {}",
            if result.is_ok() { "PASSED" } else { "FAILED" }
        );
        self.base()
            .get_tree()
            .quit_ex()
            .exit_code(i32::from(result.is_err()))
            .done();
    }
}

fn key(page: &mut Page, code: Key, down: bool, repeat: bool, chord: bool) {
    let mut event = InputEventKey::new_gd();
    event.set_keycode(code);
    event.set_physical_keycode(code);
    event.set_pressed(down);
    event.set_echo(repeat);
    event.set_ctrl_pressed(chord);
    event.set_shift_pressed(chord);
    let responses = input::forward(page, &event.upcast(), 1.0);
    assert!(!responses.is_empty());
    assert!(responses.iter().all(|r| r.taken && r.outcome == KeyOutcome::Ignored));
}

fn click(page: &mut Page, x: f32, y: f32, scale: f32) {
    for down in [true, false] {
        let mut event = InputEventMouseButton::new_gd();
        event.set_button_index(MouseButton::LEFT);
        event.set_pressed(down);
        event.set_position(Vector2::new(x * scale, y * scale));
        let responses = input::forward(page, &event.upcast(), scale);
        assert!(responses.iter().all(|r| r.taken && r.outcome == KeyOutcome::Ignored));
    }
}

fn parity(page: &mut Page, scale: f32) {
    let overlay = &mut page.inspector.overlay.as_mut().expect("visible").page;
    assert!(overlay.doc.diagnostics().is_empty(), "{:?}", overlay.doc.diagnostics());
    let expected = overlay.cpu_image(scale).unwrap();
    let actual = if let Some(gpu) = overlay.gpu() {
        let (w, h, pixels) = gpu.read_root().expect("GPU target");
        assert_eq!((w, h), (expected.width, expected.height));
        pixels
    } else {
        let image = overlay.texture().unwrap().get_image().unwrap();
        assert_eq!(
            (image.get_width() as u32, image.get_height() as u32),
            (expected.width, expected.height)
        );
        image.get_data().to_vec()
    };
    assert_eq!(actual.len(), expected.pixels.len());
    let mut off = 0;
    for (a, b) in actual
        .as_chunks::<4>()
        .0
        .iter()
        .zip(expected.pixels.as_chunks::<4>().0.iter())
    {
        let difference = (0..4)
            .map(|c| {
                let expected = if c == 3 {
                    u32::from(b[c])
                } else {
                    (u32::from(b[c]) * u32::from(b[3]) + 127) / 255
                };
                u32::from(a[c]).abs_diff(expected)
            })
            .max()
            .unwrap();
        off += usize::from(difference > 3);
    }
    assert!(actual.as_chunks::<4>().0.iter().any(|p| p[3] != 0));
    assert!(off * 1000 <= actual.len() / 4, "{off} pixels exceed parity tolerance");
}

fn check(gpu: bool) {
    let doc = Document::from_html(
        "inspector test",
        "<body style='margin:0'><button id='target' style='width:100px;height:32px'>Target</button></body>",
    );
    let mut page = Page::from_document(doc, gpu);
    assert_eq!(page.on_gpu(), gpu);
    let size = (1200, 900);
    let scale = 1.5;
    page.frame(size, scale, 0.0);
    page.doc.set_event_log(true);
    assert!(page.inspector.overlay.is_none());
    key(&mut page, Key::W, true, false, true);
    key(&mut page, Key::W, true, true, true);
    key(&mut page, Key::W, false, false, false);
    page.frame(size, scale, 0.1);
    parity(&mut page, scale);
    let target = page.doc.element_by_id("target").unwrap();
    let pick = {
        let doc = &page.inspector.overlay.as_ref().unwrap().page.doc;
        let node = doc
            .tree()
            .descendants(doc.body().unwrap())
            .find(|&n| {
                doc.tree()
                    .descendants(n)
                    .any(|c| doc.tree().node(c).text() == Some("Pick"))
                    && doc
                        .tree()
                        .element(n)
                        .is_some_and(|e| doc.atoms().name(e.tag) == "button")
            })
            .expect("Pick button");
        doc.element_rect(node).unwrap()
    };
    click(&mut page, pick.x + 4.0, pick.y + 4.0, scale);
    page.frame(size, scale, 0.2);
    click(&mut page, 10.0, 10.0, scale);
    page.frame(size, scale, 0.3);
    assert_eq!(page.inspector.overlay.as_ref().unwrap().panel.selected(), Some(target));
    assert!(page.doc.events().is_empty(), "picking cannot activate the page");
    parity(&mut page, scale);
    page.doc.set_text(target, "Changed");
    page.frame((1000, 700), 1.0, 0.4);
    parity(&mut page, 1.0);
    key(&mut page, Key::ESCAPE, true, false, false);
    key(&mut page, Key::ESCAPE, false, false, false);
    assert!(page.inspector.overlay.is_none());
    key(&mut page, Key::W, true, false, true);
    key(&mut page, Key::W, false, false, false);
    page.frame(size, scale, 0.5);
    assert_eq!(page.inspector.overlay.as_ref().unwrap().panel.selected(), None);
    parity(&mut page, scale);
    godot_print!(
        "inspector {} input, picking, resize, close/reopen and parity: PASS",
        if gpu { "GPU" } else { "CPU" }
    );
}

fn cpu_animation() {
    let doc = Document::from_html(
        "CPU clock",
        "<style>body{margin:0}#box{width:40px;height:40px;background:rgba(255,0,0,.5);transition:background-color 1s linear}#box.on{background:rgba(0,0,255,.5)}</style><body><div id='box'></div></body>",
    );
    let mut page = Page::from_document(doc, false);
    page.frame((80, 60), 1.0, 0.0);
    page.doc.set_class(page.doc.element_by_id("box").unwrap(), "on", true);
    page.frame((80, 60), 1.0, 0.0);
    let before = page.texture().unwrap().get_image().unwrap().get_data();
    page.frame((80, 60), 1.0, 0.5);
    assert_eq!(page.damage, "none", "exercise a clock-only update");
    let after = page.texture().unwrap().get_image().unwrap().get_data();
    assert_ne!(before, after, "the CPU texture must advance with its animation clock");
    let expected = page.cpu_image(1.0).unwrap();
    for (actual, want) in after
        .as_slice()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(expected.pixels.as_chunks::<4>().0.iter())
    {
        let mut premultiplied = *want;
        for c in 0..3 {
            premultiplied[c] = ((u32::from(want[c]) * u32::from(want[3]) + 127) / 255) as u8;
        }
        assert_eq!(actual, &premultiplied);
    }
    godot_print!("CPU clock-only animation and premultiplied upload: PASS");
}
