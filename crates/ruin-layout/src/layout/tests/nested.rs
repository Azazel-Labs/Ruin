//! Boxes in the lines of boxes in lines, many levels deep: how often they're laid out, counted rather than timed.
use super::*;

/// What each level's boxes are: a box with an item in it, or two, of text and an inline box.
const OUTER: &[&str] = &[
    "display: flex",
    "display: flex; height: 90%",
    "display: flex; align-items: baseline",
    "display: flex; align-items: last baseline",
    "display: flex; flex-direction: column",
    "display: inline-flex",
    "display: grid",
    "display: grid; height: 90%",
    "display: grid; align-items: baseline",
    "display: grid; align-items: last baseline",
    "display: table",
    "display: table; height: 90%",
    "display: inline-table; height: 80px",
    "display: inline-block; height: 80%",
    "float: left",
    "position: absolute",
    "columns: 2",
    "width: 90%",
];
const INNER: &[&str] = &[
    "display: inline-block; height: 100%",
    "display: inline-block; width: 80%",
    "display: inline-block; height: 50%; overflow: hidden",
    "display: inline-block; columns: 2",
    "display: inline-flex",
    "display: inline-flex; height: 100%",
    "display: inline-flex; min-height: 50%; overflow: hidden",
    "display: inline-grid",
    "display: inline-grid; height: 100%",
    "display: inline-table",
    "display: inline-table; height: 100%",
    "display: inline-table; width: 80%",
    "display: inline-table; aspect-ratio: 2; width: 80%",
    "display: inline-block; aspect-ratio: 2; height: 80%",
    "display: inline-flex; aspect-ratio: 2; width: 80%",
    "display: inline-grid; width: max-content",
    "display: inline-block; writing-mode: vertical-rl",
    "display: inline-block; writing-mode: vertical-rl; height: 80%",
    "float: left; height: 100%",
    "display: flex; height: 80%; overflow: auto",
];

fn nested(outer: &str, inner: &str, depth: usize, two: bool) -> String {
    let open = format!("<div style='{outer}'><div>one <b style='{inner}'>").repeat(depth);
    let beside = if two { "<div>two</div>" } else { "" };
    let close = format!("</b> on</div>{beside}</div>").repeat(depth);
    format!("{open}<span id='x'>x</span>{close}")
}

/// Has the text in `#x` be `to`, and returns its node.
pub(super) fn change(tree: &mut Tree, atoms: &Atoms, to: &str) -> NodeId {
    let x = atoms.get("x").unwrap();
    let x = tree
        .descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(x)))
        .unwrap();
    let text = tree.children(x).next().unwrap();
    let NodeKind::Text(s) = &mut tree.get_mut(text).unwrap().kind else {
        panic!("text")
    };
    s.set(to);
    text
}

/// How many boxes were laid out or measured to open the page, and to change the text that's furthest in.
pub(super) fn runs(html: &str) -> [usize; 2] {
    let vp = fixed(400.0, 500.0);
    let (mut tree, atoms, styles) = styled(html, "", vp);
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    live.layout(&tree, &atoms, &styles, &mut engine, vp, None);
    let opened = live.built.as_ref().unwrap().boxes.runs;
    let text = change(&mut tree, &atoms, "a longer text");
    live.layout(&tree, &atoms, &styles, &mut engine, vp, Some(&[text]));
    [opened, live.built.as_ref().unwrap().boxes.runs - opened]
}

/// Twice as many levels take a few times the work, not the square of it: a box that's only measured leaves those in it
/// that were measured alike before as they are, however far in.
#[test]
fn boxes_in_each_others_lines_take_work_by_how_many_they_are() {
    // Debug builds need more stack for this many levels than a test's thread has.
    let all = || {
        let mut bad = String::new();
        for outer in OUTER {
            for inner in INNER {
                // Another item beside it lines up with it, or is stretched as tall.
                for two in [false, true] {
                    if two && !["flex", "grid"].iter().any(|d| outer.contains(d)) {
                        continue;
                    }
                    let [few, many] = [7, 14].map(|depth| runs(&nested(outer, inner, depth, two)));
                    for (what, few, many) in [("opened", few[0], many[0]), ("changed", few[1], many[1])] {
                        // With proportions, 7 levels take 873 and 14 take 5802: past that, each more takes as many.
                        if many > few * 7 + 500 {
                            bad += &format!("\n{outer} / {inner}, two {two}, {what}: {few} at 7 levels, {many} at 14");
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad}");
    };
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn_scoped(s, all)
            .unwrap()
            .join()
            .unwrap();
    });
}

/// So it is with subgrids in subgrids, of every kind and of two kinds in turn: the grid around one tells it two things each
/// time it's measured, and it keeps what it measured with either.
#[test]
fn subgrids_in_each_other_take_work_by_how_many_they_are() {
    const KINDS: &[&str] = &[
        "display: grid; grid-template-columns: subgrid",
        "display: grid; grid-template-rows: subgrid",
        "display: grid; grid-template: subgrid / subgrid",
        "display: grid; grid-template-rows: subgrid; writing-mode: vertical-rl",
        "display: grid; grid-template-columns: auto auto",
        "display: grid-lanes; grid-template-columns: subgrid",
        "display: grid-lanes; grid-template-rows: subgrid",
        "display: grid-lanes; grid-template-columns: auto auto",
        "display: grid-lanes; grid-template-rows: auto auto",
    ];
    let all = || {
        let mut bad = String::new();
        for (i, a) in KINDS.iter().enumerate() {
            for b in &KINDS[i..] {
                let [few, many] = [6, 12].map(|depth| {
                    let open = |kind| format!("<div style='grid-area: span 2 / span 2; padding: 1px; {kind}'>");
                    let open = (open(a) + &open(b)).repeat(depth / 2);
                    let close = "<b>one two</b></div>".repeat(depth);
                    runs(&format!(
                        "<div style='display: grid'>{open}<span id='x'>x</span>{close}</div>"
                    ))
                });
                for (what, few, many) in [("opened", few[0], many[0]), ("changed", few[1], many[1])] {
                    // Lanes in lanes take the most: 577 at 6 levels, 3361 at 12.
                    if many > few * 7 {
                        bad += &format!("\n{a} / {b}, {what}: {few} at 6 levels, {many} at 12");
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{bad}");
    };
    std::thread::scope(|s| {
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn_scoped(s, all)
            .unwrap()
            .join()
            .unwrap();
    });
}
