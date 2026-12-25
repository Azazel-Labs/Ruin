//! Uses an isolated slot so running the test cannot replace a live inspector's resources.
use super::*;
use ruin::{Button, KeyEvent, Modifiers, NodeId, Pointer};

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

/// The middle of the panel's button that says exactly `label`.
fn button(doc: &Document, label: &str) -> Option<(f32, f32)> {
    let tree = doc.tree();
    let says = |n: &NodeId| {
        let text = tree.descendants(*n).filter_map(|t| tree.get(t)?.text());
        doc.selector(*n).starts_with("button") && text.collect::<String>().trim() == label
    };
    let at = tree
        .descendants(tree.root())
        .filter(says)
        .find_map(|n| doc.element_rect(n))?;
    Some((at.x + at.w / 2.0, at.y + at.h / 2.0))
}

fn click_panel(i: &mut Inspector, base: &impl ViewBase, page: &mut Document, label: &str) -> Result<(), String> {
    let doc = i.over.document().ok_or("overlay is not visible")?;
    let (x, y) = button(doc, label).ok_or_else(|| format!("the panel has no {label} button"))?;
    click(i, base, page, x, y)
}

/// Records what the page's frames cost, captures one, and closes the panel with its button.
fn record_capture_close(i: &mut Inspector, base: &impl ViewBase, page: &mut Document) -> Result<(), String> {
    let target = page.element_by_id("target").ok_or("missing target")?;
    let frame = |i: &mut Inspector, page: &mut Document| {
        let damage = page.update(Viewport {
            width: SIZE.0 as f32 / SCALE,
            height: SIZE.1 as f32 / SCALE,
            auto_height: false,
        });
        i.frame(base, page, None, SIZE, SCALE, damage != ruin::Damage::None);
    };
    click(i, base, page, 10.0, 10.0)?;
    frame(i, page);
    click_panel(i, base, page, "Cost")?;
    frame(i, page);
    click_panel(i, base, page, "Record")?;
    for n in 0..4 {
        page.set_text(target, &format!("Frame {n}"));
        frame(i, page);
    }
    let kept = i.over.panel().map_or(0, |p| p.recorder().frames().len());
    require(kept >= 3, &format!("only {kept} frames were recorded"))?;
    click_panel(i, base, page, "Stop")?;
    frame(i, page);
    click_panel(i, base, page, "Draw")?;
    frame(i, page);
    click_panel(i, base, page, "Capture frame")?;
    frame(i, page);
    frame(i, page);
    let captured = i.over.panel().is_some_and(|p| p.capture().is_some());
    require(captured, "no frame was captured")?;
    parity(i, base, SCALE)?;
    click_panel(i, base, page, "Close")?;
    frame(i, page);
    require(
        !i.visible() && base.read_pixels(i.slot).is_empty(),
        "the Close button retained the panel",
    )
}

fn parity(i: &mut Inspector, base: &impl ViewBase, scale: f32) -> Result<(), String> {
    let doc = i.over.document_mut().ok_or("overlay is not visible")?;
    require(doc.diagnostics().is_empty(), "overlay has diagnostics")?;
    let frame = doc.current().ok_or("overlay has no frame")?.clone();
    let cpu = doc.render(&frame, scale);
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
    i.frame(base, &mut page, None, SIZE, SCALE, false);
    parity(&mut i, base, SCALE)?;
    // It opens picking: a click on the page picks.
    click(&mut i, base, &mut page, 10.0, 10.0)?;
    i.frame(base, &mut page, None, SIZE, SCALE, false);
    require(
        i.over.panel().and_then(|p| p.selected()) == Some(target),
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
    i.frame(base, &mut page, None, (1000, 700), 1.0, true);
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
    i.frame(base, &mut page, None, SIZE, SCALE, false);
    require(
        i.over.panel().and_then(|p| p.selected()).is_none(),
        "reopen kept stale selection",
    )?;
    parity(&mut i, base, SCALE)?;
    record_capture_close(&mut i, base, &mut page)?;
    Ok(
        "inspector: shortcut, pick, resize, retirement, reopen, recording, capture and 5 GPU comparisons passed;"
            .into(),
    )
}
