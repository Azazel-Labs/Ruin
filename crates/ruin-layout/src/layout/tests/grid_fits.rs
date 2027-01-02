use super::*;

const CARDS: &str = r#"<div class="grid"><div class="card"><p class="label">Region</p><p class="value" id="v">1,234 units</p><button>Open</button></div>
    <div class="card"><p class="label">Second label</p><p class="value">9</p><button>Reload</button></div>
    <div class="card"><div class="nest"><p>Within a box</p></div><button>Go</button></div>
    <div class="card"><p>four</p></div><p class="card">A leaf</p></div>"#;
const BASE: &str = ".grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 4px; padding: 3px }
    .card { padding: 4px; border: 1px solid } p { margin: 2px 0 6px } .grid > p { margin: 0 }
    .nest { padding: 2px }
    button { padding: 2px 8px; border: 1px solid }";

fn tall(width: f32) -> Viewport {
    Viewport {
        width,
        height: 600.0,
        auto_height: true,
    }
}

/// A grid whose items surely fit their columns, told without measuring them, is laid out as `ruin::flow` lays it out at
/// every width around those where one stops fitting, afresh and resized: also with text that's wider broken than
/// whole.
#[test]
fn grids_whose_items_fit_lay_out_as_ruin_flow_does() {
    let variants = [
        "",
        "p { white-space: nowrap }",
        "p { word-spacing: -30px }",
        "p { letter-spacing: -2px }",
        ".label { margin: 0 -12px } .value { margin: 0 6px }",
        ".card p { min-width: 70px } button { width: 60px }",
        ".card { padding: 3% }",
        ".nest { display: flex; gap: 20px }",
        "p { overflow-wrap: anywhere }",
        ".grid { grid-template-columns: repeat(3, 1.5fr); gap: 0 }",
        ".grid { writing-mode: vertical-rl }",
        ".value { float: left }",
    ];
    let hyphens = CARDS
        .replace("Region", "Re\u{ad}gion\u{ad}al")
        .replace("four", "fo\u{ad}ur");
    for html in [CARDS, &hyphens] {
        for extra in variants {
            let css = format!("{BASE} {extra}");
            let (tree, atoms, styles) = styled(html, &css, tall(400.0));
            let mut engine = TextEngine::new();
            let mut live = Layouter::default();
            let mut uniform = 0;
            for step in 0..140 {
                // Down and up again, past every item's narrowest and widest.
                let w = 600.0 - 4.35 * if step < 100 { step as f32 } else { 199.6 - step as f32 };
                let what = format!("{extra:?} at {w}");
                let mut quick = Layouter::default();
                let fresh = quick.layout(&tree, &atoms, &styles, &mut engine, tall(w), None);
                uniform += quick.built.as_ref().unwrap().boxes.uniform_grids;
                let mut reference = Layouter {
                    plain_grid: true,
                    ..Default::default()
                };
                let plain = reference.layout(&tree, &atoms, &styles, &mut engine, tall(w), None);
                assert_same_layout(&fresh, &plain, &what);
                let kept = (step > 0).then_some(&[][..]);
                let resized = live.layout(&tree, &atoms, &styles, &mut engine, tall(w), kept);
                assert_same_layout(&resized, &fresh, &format!("{what}, resized"));
            }
            // A page set in columns is laid out by `ruin::flow` alone.
            assert_eq!(
                uniform > 0,
                !extra.contains("vertical"),
                "{extra:?}: grids laid out quickly"
            );
        }
    }
}

/// Text that comes to need more than its column widens it, whatever was laid out since the text was last measured: the
/// page resized, wider and narrower, or other text changed.
#[test]
fn a_word_too_wide_for_its_column_widens_it_after_resizes() {
    // The label wraps where the page is narrow, so that its card is laid out again rather than stretched.
    let html = CARDS.replace("Region", "Region of the world");
    let (mut tree, atoms, styles) = styled(&html, BASE, tall(400.0));
    let id = atoms.get("v").unwrap();
    let el = tree
        .descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(id)))
        .unwrap();
    let t = tree.children(el).next().unwrap();
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    let steps = [
        (400.0, "1"),
        (400.0, "22"),
        (400.0, "2 2"),
        (400.0, "2  2"),
        (400.0, "22"),
        (700.0, "22"),
        (330.0, "22"),
        (330.0, "anextraordinarilylongwordforitscolumn"),
        (330.0, "3"),
        (280.0, "3"),
        (280.0, "anextraordinarilylongwordforitscolumn"),
        (280.0, "3"),
        (280.0, "4"),
        (900.0, "4"),
        (900.0, "44"),
        (420.0, "44"),
        (420.0, "anextraordinarilylongwordforitscolumn"),
        (900.0, "anextraordinarilylongwordforitscolumn"),
        (420.0, "5"),
        (420.0, "6"),
        (420.0, "anextraordinarilylongwordforitscolumn"),
        // Stretched, then laid out again at a width it doesn't stretch to.
        (900.0, "7"),
        (900.0, "8"),
        (1000.0, "8"),
        (280.0, "8"),
        (280.0, "anextraordinarilylongwordforitscolumn"),
    ];
    live.layout(&tree, &atoms, &styles, &mut engine, tall(400.0), None);
    let mut was = "";
    for (step, (w, text)) in steps.into_iter().enumerate() {
        let changed = if text == was { &[][..] } else { &[t][..] };
        let NodeKind::Text(s) = &mut tree.get_mut(t).unwrap().kind else {
            panic!("text")
        };
        s.set(text);
        was = text;
        let got = live.layout(&tree, &atoms, &styles, &mut engine, tall(w), Some(changed));
        let fresh = layout(&tree, &atoms, &styles, &mut TextEngine::new(), tall(w));
        assert_same_layout(&got, &fresh, &format!("step {step}: {text:?} at {w}"));
    }
    let built = live.built.as_ref().unwrap();
    assert!(built.kept > 0, "some text moved nothing");
    assert!(built.boxes.stretched > 0, "some cards were stretched");
}
