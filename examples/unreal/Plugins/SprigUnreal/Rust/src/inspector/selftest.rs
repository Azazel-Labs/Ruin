//! Uses an isolated slot so running the test cannot replace a live inspector's resources.
use super::*;
use sprig::{Button, KeyEvent, Modifiers, Pointer};

const TEST_SLOT: i32 = 190;
const SIZE: (u32, u32) = (1200, 900);
const SCALE: f32 = 1.5;

pub fn run(base: &impl ViewBase) -> Result<String, String> {
    let result = check(base);
    base.release_slot(TEST_SLOT);
    result
}

fn require(ok: bool, message: &str) -> Result<(), String> {
    if ok { Ok(()) } else { Err(message.into()) }
}

fn key(
    i: &mut Inspector,
    base: &impl ViewBase,
    page: &mut Document,
    name: &str,
    down: bool,
    repeat: bool,
    chord: bool,
) -> bool {
    let (name, code) = crate::keys::key_names(name, "", chord);
    let event = if down {
        KeyEvent::down(&name, code)
    } else {
        KeyEvent::up(&name, code)
    };
    i.input(
        base,
        page,
        Input::Key(
            event
                .with_mods(Modifiers::new(chord, chord, false, false))
                .repeated(repeat),
        ),
    )
}

fn click(i: &mut Inspector, base: &impl ViewBase, page: &mut Document, x: f32, y: f32) -> Result<(), String> {
    let pointer = Pointer::mouse(x, y);
    for event in [
        Input::PointerDown {
            pointer,
            button: Button::Primary,
        },
        Input::PointerUp {
            pointer,
            button: Button::Primary,
        },
    ] {
        require(i.input(base, page, event), "inspector leaked a pointer gesture")?;
    }
    Ok(())
}

fn parity(i: &mut Inspector, base: &impl ViewBase, scale: f32) -> Result<(), String> {
    let o = i.overlay.as_mut().ok_or("overlay is not visible")?;
    require(o.doc.diagnostics().is_empty(), "overlay has diagnostics")?;
    let frame = o.doc.current().ok_or("overlay has no frame")?.clone();
    let cpu = o.doc.render(&frame, scale);
    let gpu = base.read_pixels(TEST_SLOT);
    let (worst, off) = crate::selftest::difference(&cpu.pixels, &gpu);
    require(
        gpu.len() == cpu.pixels.len() && gpu.as_chunks::<4>().0.iter().any(|p| p[3] > 0),
        "overlay target is missing, blank or the wrong size",
    )?;
    require(
        off as f64 <= crate::selftest::MAX_OFF * f64::from(cpu.width * cpu.height),
        &format!("overlay parity: {off} pixels differ, worst {worst}"),
    )
}

fn check(base: &impl ViewBase) -> Result<String, String> {
    let mut page = Document::from_html(
        "inspected",
        "<body style='margin:0'><button id='target' style='width:100px;height:32px'>Target</button></body>",
    );
    page.update(Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    });
    page.set_event_log(true);
    let target = page.element_by_id("target").ok_or("missing target")?;
    let mut i = Inspector::new(TEST_SLOT);
    require(
        key(&mut i, base, &mut page, "W", true, false, true),
        "shortcut not taken",
    )?;
    require(key(&mut i, base, &mut page, "W", true, true, true), "repeat not taken")?;
    require(
        key(&mut i, base, &mut page, "W", false, false, false),
        "release not taken",
    )?;
    i.frame(base, &page, SIZE, SCALE, false);
    parity(&mut i, base, SCALE)?;
    let pick = {
        let doc = &i.overlay.as_ref().ok_or("shortcut did not open")?.doc;
        let node = doc
            .tree()
            .descendants(doc.body().ok_or("overlay body")?)
            .find(|&n| {
                doc.tree()
                    .element(n)
                    .is_some_and(|e| doc.atoms().name(e.tag) == "button")
                    && doc
                        .tree()
                        .descendants(n)
                        .any(|c| doc.tree().node(c).text() == Some("Pick"))
            })
            .ok_or("missing Pick button")?;
        doc.element_rect(node).ok_or("Pick button is not laid out")?
    };
    click(&mut i, base, &mut page, pick.x + 4.0, pick.y + 4.0)?;
    i.frame(base, &page, SIZE, SCALE, false);
    click(&mut i, base, &mut page, 10.0, 10.0)?;
    i.frame(base, &page, SIZE, SCALE, false);
    require(
        i.overlay.as_ref().and_then(|o| o.panel.selected()) == Some(target),
        "picking selected the wrong node",
    )?;
    require(page.events().is_empty(), "picking activated the inspected page")?;
    parity(&mut i, base, SCALE)?;
    page.set_text(target, "Changed");
    page.update(Viewport {
        width: 1000.0,
        height: 700.0,
        auto_height: false,
    });
    i.frame(base, &page, (1000, 700), 1.0, true);
    parity(&mut i, base, 1.0)?;
    // Closing mid-press must retire the slot and swallow the remainder of the gesture.
    require(
        i.input(
            base,
            &mut page,
            Input::PointerDown {
                pointer: Pointer::mouse(950.0, 80.0),
                button: Button::Primary,
            },
        ),
        "panel press not taken",
    )?;
    key(&mut i, base, &mut page, "Escape", true, false, false);
    key(&mut i, base, &mut page, "Escape", false, false, false);
    require(
        !i.visible() && base.read_pixels(TEST_SLOT).is_empty(),
        "closing retained its target",
    )?;
    require(
        i.input(
            base,
            &mut page,
            Input::PointerUp {
                pointer: Pointer::mouse(10.0, 10.0),
                button: Button::Primary,
            },
        ),
        "closing leaked a release",
    )?;
    key(&mut i, base, &mut page, "W", true, false, true);
    key(&mut i, base, &mut page, "W", false, false, false);
    i.frame(base, &page, SIZE, SCALE, false);
    require(
        i.overlay.as_ref().and_then(|o| o.panel.selected()).is_none(),
        "reopen kept stale selection",
    )?;
    parity(&mut i, base, SCALE)?;
    Ok("inspector: shortcut, pick, resize, retirement, reopen and 4 GPU comparisons passed;".into())
}
