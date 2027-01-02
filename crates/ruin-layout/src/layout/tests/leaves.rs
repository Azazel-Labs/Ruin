use super::edged::{Edged, edged_leaf_layout};
use super::*;

#[test]
fn math_functions_resolve_against_their_basis() {
    let p = page(
        r#"<div id="c"><div id="a"></div><div id="b"></div><div id="b2"></div><div id="d"></div>
        <div id="e"></div><div id="f"></div><div id="h"></div><div id="i"></div><div id="j"></div>
        <div id="g"><div id="g1"></div><div id="g2"></div></div></div>"#,
        "body { margin: 0 } #c { width: 400px; height: 200px } #c div { height: 1px }
         #a { width: calc(50% - 20px) } #b { width: max(100px, 30%) } #b2 { width: min(100px, 30%) }
         #d { width: clamp(50px, 60% - 150px, 300px) } #e { padding-left: calc(10% + 1em) }
         #f { margin-left: calc(25% + 5px); width: 10px } #h { width: calc(100% / 3) }
         #c #i { height: calc(50% + 2px) } #j { width: 10px; min-width: max(20%, 30px) }
         #g { display: grid; grid-template-columns: calc(25% + 10px) 1fr; column-gap: calc(1% + 1px) }",
        fixed(400.0, 300.0),
    );
    let w = |id| p.by_id(id).rect.w;
    assert_eq!(w("a"), 180.0);
    assert_eq!(w("b"), 120.0);
    assert_eq!(w("b2"), 100.0);
    assert_eq!(w("d"), 90.0);
    assert_eq!(p.by_id("e").padding[3], 56.0);
    assert_eq!(p.by_id("f").rect.x, 105.0);
    assert!((w("h") - 400.0 / 3.0).abs() < 0.01, "{}", w("h"));
    assert_eq!(p.by_id("i").rect.h, 102.0);
    assert_eq!(w("j"), 80.0);
    assert_eq!(w("g1"), 110.0);
    assert_eq!(p.by_id("g2").rect.x, 115.0);
}

/// A kept tree laid out at a new viewport, or with an element's style changed, matches a fresh layout.
#[test]
fn viewport_lengths_and_math_follow_changes() {
    let html = r#"<div id="a"></div><div id="b"></div><div id="c"><div id="d"></div></div>"#;
    let css = "body { margin: 0 } div { height: 4px } #a { width: calc(50% - 2vw); height: 10vh }
         #b { width: max(10vw, 100px); margin-left: min(5%, 2vh) } #c { width: 25vw; padding: calc(1vmin + 2%) }
         #d { width: clamp(10px, 50% + 1vw, 90%) }";
    let vp = fixed(400.0, 300.0);
    let (tree, atoms, styles) = styled(html, css, vp);
    assert!(!styles.viewport_dependent);
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    live.layout(&tree, &atoms, &styles, &mut engine, vp, None);
    for vp in [fixed(800.0, 600.0), fixed(300.0, 900.0), fixed(400.0, 300.0)] {
        let got = live.layout(&tree, &atoms, &styles, &mut engine, vp, Some(&[]));
        let fresh = layout(&tree, &atoms, &styles, &mut TextEngine::new(), vp);
        assert_same_layout(&got, &fresh, &format!("{vp:?}"));
    }
    let a = {
        let id = atoms.get("a").unwrap();
        tree.descendants(tree.root())
            .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(id)))
            .unwrap()
    };
    for width in [
        "max(30%, 10px)",
        "calc(20% + 3px)",
        "min(30%, 1vw)",
        "40px",
        "calc(10% + 1em)",
    ] {
        let (_, _, styles) = styled(html, &format!("{css} #a {{ width: {width} }}"), vp);
        let got = live.layout(&tree, &atoms, &styles, &mut engine, vp, Some(&[a]));
        let fresh = layout(&tree, &atoms, &styles, &mut TextEngine::new(), vp);
        assert_same_layout(&got, &fresh, width);
    }
}

/// What a leaf answers from its unwrapped paragraph is what the engine answers, at every width.
#[test]
fn leaves_answer_as_the_engine_does() {
    let html = r#"<span id="a">12.50</span><p>two words</p><p style="white-space: nowrap">no wrap here</p>
        <p style="text-align: right">right aligned text</p><p>one-word-hyphenated</p><p>שלום עולם</p>"#;
    let (tree, atoms, styles) = styled(html, "", fixed(400.0, 300.0));
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    live.layout(&tree, &atoms, &styles, &mut engine, fixed(400.0, 300.0), None);
    let built = live.built.as_mut().unwrap();
    assert!(built.leaves.len() >= 6);
    for leaf in &mut built.leaves {
        let (text, runs) = (leaf.content.text.clone(), leaf.content.runs.clone());
        let start = crate::text::TextAlign::Left;
        let (max, _) = engine.measure(&text, &runs, &leaf.params(None, start));
        for limit in [
            None,
            Some(0.0),
            Some(max * 0.5),
            Some(max - 0.5),
            Some(max),
            Some(max + 10.0),
        ] {
            leaf.cache = Measures::NONE;
            let (w, h) = engine.measure(&text, &runs, &leaf.params(limit, start));
            let want = (limit.map_or(w, |l| w.min(l)), h);
            assert_eq!(leaf.measured(&mut engine, limit), want, "{text:?} at {limit:?}");
            if let Some(l) = limit {
                let rect = Rect::new(0.0, 0.0, l, h);
                let (p, align) = leaf.paragraph(&mut engine, rect);
                let (q, align_q) = engine.layout_unaligned(&text, &runs, &leaf.params(Some(l + 1e-3), leaf.align));
                assert_eq!((&*p, align), (&*q, align_q), "{text:?} laid out at {l}");
            }
        }
        leaf.min_content = None;
        let min = engine.min_content_width(&text, &runs, leaf.metrics, Some(leaf.base_rtl));
        assert_eq!(leaf.min_content(&mut engine), min, "{text:?} min-content");
    }
}

/// A text leaf's layout, and a plain box's, worked out directly, is `ruin::flow`'s for its style, whatever it's
/// asked.
#[test]
fn plain_leaves_lay_out_as_ruin_flow_has_them() {
    use crate::flow::{AvailableSpace as A, Size};
    let spaces = [
        A::Definite(0.0),
        A::Definite(57.5),
        A::Definite(-3.0),
        A::MinContent,
        A::MaxContent,
    ];
    let knowns = [None, Some(0.0), Some(40.0), Some(-2.0)];
    let text = |known: Size<Option<f32>>, avail: Size<A>| {
        let fit = |a: A| match a {
            A::Definite(w) => w.min(80.0),
            A::MinContent => 30.0,
            A::MaxContent => 80.0,
        };
        Size {
            width: known.width.unwrap_or_else(|| fit(avail.width)),
            height: known
                .height
                .unwrap_or(if fit(avail.width) < 40.0 { 38.0 } else { 19.0 }),
        }
    };
    // An empty box measures nothing.
    let empty = |known: Size<Option<f32>>, _: Size<A>| Size {
        width: known.width.unwrap_or(0.0),
        height: known.height.unwrap_or(0.0),
    };
    let block = crate::flow::Style {
        display: crate::flow::Display::Block,
        ..crate::flow::Style::DEFAULT
    };
    let plain = [
        (crate::flow::Style::DEFAULT, false),
        (block.clone(), true),
        (
            crate::flow::Style {
                display: crate::flow::Display::Grid,
                ..crate::flow::Style::DEFAULT
            },
            false,
        ),
        (
            crate::flow::Style {
                position: crate::flow::Position::Absolute,
                ..block.clone()
            },
            false,
        ),
        (
            crate::flow::Style {
                contain: crate::flow::Contain::PAINT,
                ..block.clone()
            },
            false,
        ),
    ];
    for (style, collapsible) in &plain {
        assert_eq!(plain_style(style), Some(*collapsible), "{style:?}");
    }
    // What isn't plain is laid out by `ruin::flow`.
    let lp = crate::flow::LengthPercentage::length(2.0);
    let not_plain = [
        crate::flow::Style {
            padding: crate::flow::Rect {
                left: lp,
                right: lp,
                top: lp,
                bottom: lp,
            },
            ..block.clone()
        },
        crate::flow::Style {
            min_size: Size {
                width: crate::flow::LengthPercentageAuto::auto(),
                height: crate::flow::LengthPercentageAuto::length(10.0),
            },
            ..block.clone()
        },
        crate::flow::Style {
            overflow: crate::flow::Point {
                x: crate::flow::Overflow::Visible,
                y: crate::flow::Overflow::Hidden,
            },
            ..block.clone()
        },
    ];
    for style in &not_plain {
        assert_eq!(plain_style(style), None, "{style:?}");
    }
    for (style, collapsible) in &plain {
        for measure in [&text as &dyn Fn(Size<Option<f32>>, Size<A>) -> Size<f32>, &empty] {
            each_leaf_input(&spaces, &knowns, |input| {
                let want = crate::flow::compute_leaf_layout(input, style, |_, _| 0.0, measure);
                let got = plain_leaf_layout(input, *collapsible, measure);
                assert_eq!(got, want, "{style:?} {input:?}");
            });
        }
    }
}

/// A box with edges and sizes in pixels, laid out the short way, is as `ruin::flow` has it, whatever it's asked.
#[test]
fn leaves_with_pixel_edges_lay_out_as_ruin_flow_has_them() {
    use crate::flow::{
        AvailableSpace as A, BoxSizing, Dimension, Display, LengthPercentage as L, LengthPercentageAuto as Limit, Rect,
        Size, Style,
    };
    let spaces = [A::Definite(0.0), A::Definite(57.5), A::MinContent, A::MaxContent];
    let knowns = [None, Some(0.0), Some(3.0), Some(40.0)];
    let text = |known: Size<Option<f32>>, avail: Size<A>| {
        let fit = |a: A| match a {
            A::Definite(w) => w.min(80.0),
            A::MinContent => 30.0,
            A::MaxContent => 80.0,
        };
        Size {
            width: known.width.unwrap_or_else(|| fit(avail.width)),
            height: known
                .height
                .unwrap_or(if fit(avail.width) < 40.0 { 38.0 } else { 19.0 }),
        }
    };
    let empty = |known: Size<Option<f32>>, _: Size<A>| known.map(|v| v.unwrap_or(0.0));
    let edges = |[left, right, top, bottom]: [f32; 4]| Rect {
        left: L::length(left),
        right: L::length(right),
        top: L::length(top),
        bottom: L::length(bottom),
    };
    let sizes = [
        [Dimension::auto(); 2],
        [Dimension::fit_content(), Dimension::length(24.0)],
        [Dimension::length(33.3), Dimension::auto()],
        [Dimension::max_content(), Dimension::length(0.0)],
    ];
    let limits = [
        [Limit::auto(); 2],
        [Limit::length(12.0), Limit::length(21.7)],
        [Limit::auto(), Limit::length(45.0)],
    ];
    let of = |[width, height]: [Limit; 2]| Size { width, height };
    let mut short = 0;
    for display in [Display::Block, Display::Flex] {
        for box_sizing in [BoxSizing::BorderBox, BoxSizing::ContentBox] {
            for (padding, border) in [
                ([0.0, 0.0, 2.0, 2.0], [0.0; 4]),
                ([8.1, 8.2, 2.3, 2.7], [1.0, 1.1, 1.2, 1.3]),
                ([3.0, 0.0, 0.0, 0.0], [0.0; 4]),
            ] {
                for [width, height] in sizes {
                    for (min, max) in limits.iter().flat_map(|&a| limits.iter().map(move |&b| (a, b))) {
                        let style = Style {
                            display,
                            box_sizing,
                            padding: edges(padding),
                            border: edges(border),
                            size: Size { width, height },
                            min_size: of(min),
                            max_size: of(max),
                            ..Style::DEFAULT
                        };
                        let edged = Edged::of(&style).expect("in pixels");
                        for measure in [&text as &dyn Fn(Size<Option<f32>>, Size<A>) -> Size<f32>, &empty] {
                            each_leaf_input(&spaces, &knowns, |input| {
                                let want = crate::flow::compute_leaf_layout(input, &style, |_, _| 0.0, measure);
                                let got = edged_leaf_layout(&input, &style, &edged, measure);
                                assert_eq!(got, want, "{style:?} {input:?}");
                                short += 1;
                            });
                        }
                    }
                }
            }
        }
    }
    assert!(short > 100_000, "{short}");
    // What its container sizes, or what hides or scrolls what's in it, is `ruin::flow`'s to lay out.
    for style in [
        Style {
            padding: Rect {
                left: L::percent(0.1),
                ..edges([1.0; 4])
            },
            ..Style::DEFAULT
        },
        Style {
            size: Size {
                width: Dimension::percent(0.5),
                height: Dimension::auto(),
            },
            ..Style::DEFAULT
        },
        Style {
            aspect_ratio: Some(2.0),
            ..Style::DEFAULT
        },
        Style {
            overflow: crate::flow::Point {
                x: crate::flow::Overflow::Hidden,
                y: crate::flow::Overflow::Visible,
            },
            ..Style::DEFAULT
        },
    ] {
        assert!(Edged::of(&style).is_none(), "{style:?}");
    }
}

/// Calls `f` with leaf layout inputs of every run and sizing mode, known size and available space from
/// those given.
fn each_leaf_input(spaces: &[AvailableSpace], knowns: &[Option<f32>], mut f: impl FnMut(crate::flow::LayoutInput)) {
    use crate::flow::{RunMode, Size};
    for run_mode in [RunMode::ComputeSize, RunMode::PerformLayout] {
        for sizing_mode in [
            crate::flow::SizingMode::InherentSize,
            crate::flow::SizingMode::ContentSize,
        ] {
            for (w, h) in knowns.iter().flat_map(|&w| knowns.iter().map(move |&h| (w, h))) {
                for (aw, ah) in spaces.iter().flat_map(|&w| spaces.iter().map(move |&h| (w, h))) {
                    let input = crate::flow::LayoutInput {
                        run_mode,
                        sizing_mode,
                        known_dimensions: Size { width: w, height: h },
                        available_space: Size { width: aw, height: ah },
                        parent_size: Size {
                            width: Some(100.0),
                            height: None,
                        },
                        ..crate::flow::LayoutInput::HIDDEN
                    };
                    f(input);
                }
            }
        }
    }
}

/// A leaf's measurements keep the last four widths (and no width at all apart from 0), and never a NaN one.
#[test]
fn measures_keep_the_last_four() {
    let mut m = Measures::NONE;
    assert_eq!(m.get(None), None);
    assert_eq!(m.get(Some(0.0)), None);
    m.put(None, 1.0, 2.0);
    m.put(Some(0.0), 3.0, 4.0);
    m.put(Some(f32::NAN), 5.0, 6.0);
    assert_eq!(m.get(None), Some((1.0, 2.0)));
    assert_eq!(m.get(Some(0.0)), Some((3.0, 4.0)));
    assert_eq!(m.get(Some(-0.0)), None, "keyed by bits");
    assert_eq!(m.get(Some(f32::NAN)), None);
    for w in [10.0, 20.0, 30.0] {
        m.put(Some(w), w, w);
    }
    assert_eq!(m.get(None), None, "the oldest went");
    assert_eq!(m.get(Some(0.0)), Some((3.0, 4.0)));
    assert_eq!(m.get(Some(30.0)), Some((30.0, 30.0)));
}

#[test]
fn words_break_as_overflow_wrap_and_word_break_have_them() {
    let long = "Supercalifragilisticexpialidocious";
    let lay = |css: &str| {
        page(
            &format!(r#"<div id="t">a {long} b</div>"#),
            &format!("body {{ margin: 0 }} #t {{ width: 60px; font-size: 16px; line-height: 20px; {css} }}"),
            fixed(400.0, 300.0),
        )
    };
    // As CSS has it by default: a word too wide for its line overflows it, whole.
    let p = lay("");
    let lines = &p.result.texts[0].paragraph.lines;
    assert_eq!(lines.len(), 3);
    assert!(lines[1].width > 60.0, "{}", lines[1].width);
    // Broken where it overflows, onto lines of its own.
    for css in [
        "overflow-wrap: break-word",
        "word-wrap: break-word",
        "overflow-wrap: anywhere",
        "word-break: break-word",
    ] {
        let p = lay(css);
        let lines = &p.result.texts[0].paragraph.lines;
        assert!(lines.len() > 3, "{css}: {} lines", lines.len());
        assert!(lines.iter().all(|l| l.width <= 60.0 + 0.01), "{css}");
        assert_eq!(lines[0].glyphs.len(), 2, "{css}: `a ` keeps its line");
    }
    // Broken anywhere, filling each line: the long word starts on the first.
    let p = lay("word-break: break-all");
    let lines = &p.result.texts[0].paragraph.lines;
    assert!(lines.iter().all(|l| l.width <= 60.0 + 0.01));
    assert!(lines[0].glyphs.len() > 2, "{} glyphs", lines[0].glyphs.len());
    // The box is as tall as the lines however they break.
    assert_eq!(p.by_id("t").rect.h, 20.0 * lines.len() as f32);
}

#[test]
fn words_that_break_anywhere_are_as_narrow_as_a_letter() {
    let width = |css: &str| {
        let p = page(
            r#"<div id="t">ab Supercalifragilistic</div>"#,
            &format!("body {{ margin: 0 }} #t {{ width: min-content; font-size: 16px; {css} }}"),
            fixed(400.0, 300.0),
        );
        p.by_id("t").rect.w
    };
    let word = width("");
    assert!(word > 100.0, "{word}");
    // Breaking a word only where it overflows leaves its min-content width alone, as CSS has it.
    assert_eq!(width("overflow-wrap: break-word"), word);
    for css in [
        "overflow-wrap: anywhere",
        "word-break: break-all",
        "word-break: break-word",
    ] {
        let w = width(css);
        assert!(w > 4.0 && w < 20.0, "{css}: {w}");
    }
}

/// A text restyled in how its words break, and its text changed after, lays out as a fresh layout does.
#[test]
fn restyled_word_breaking_lays_out_as_fresh() {
    let html = r#"<div class="row"><div id="t">a Supercalifragilistic b</div><div>next</div></div>"#;
    let css = "body { margin: 0 } .row { display: flex; width: 90px } #t { font-size: 16px; line-height: 20px }";
    let vp = fixed(400.0, 300.0);
    let (mut tree, atoms, normal) = styled(html, css, vp);
    let (_, _, anywhere) = styled(html, &format!("{css} #t {{ overflow-wrap: anywhere }}"), vp);
    let (_, _, all) = styled(html, &format!("{css} #t {{ word-break: break-all }}"), vp);
    let a = atoms.get("t").unwrap();
    let el = tree
        .descendants(tree.root())
        .find(|&n| tree.element(n).is_some_and(|e| e.id == Some(a)))
        .unwrap();
    let text = tree.children(el).next().unwrap();
    let mut engine = TextEngine::new();
    let mut live = Layouter::default();
    let mut last = live.layout(&tree, &atoms, &normal, &mut engine, vp, None);
    let (mut texts, mut moved) = (Vec::new(), Vec::new());
    let steps: [(&Styles, Option<&str>); 6] = [
        (&anywhere, None),
        (&anywhere, Some("a Pneumonoultramicroscopic b")),
        (&all, None),
        (&normal, None),
        (&normal, Some("a Supercalifragilistic b")),
        (&anywhere, None),
    ];
    for (f, (styles, new_text)) in steps.into_iter().enumerate() {
        let changed = match new_text {
            Some(s) => {
                let NodeKind::Text(t) = &mut tree.get_mut(text).unwrap().kind else {
                    panic!("text")
                };
                t.set(s);
                vec![text]
            }
            None => vec![el],
        };
        texts.clear();
        if let Some(new) = live.update(
            &tree,
            &atoms,
            styles,
            &mut engine,
            vp,
            &changed,
            &mut last,
            &mut moved,
            &mut texts,
        ) {
            live.recycle(std::mem::replace(&mut last, new));
        }
        moved.clear();
        let fresh = layout(&tree, &atoms, styles, &mut TextEngine::new(), vp);
        assert_same_layout(&last, &fresh, &format!("step {f}"));
    }
}

/// The margins above and below a line stay apart, however low it is, and those around a block with no line meet.
#[test]
fn a_line_of_no_height_keeps_margins_apart() {
    let p = page(
        r#"<div id="a"></div><p>text</p><div id="b"></div><p><i style="display: inline-block; vertical-align: top"></i></p><div id="c"></div><p></p>
        <div id="d"></div>"#,
        "body { margin: 0 } div { height: 5px } p { margin: 10px 0; line-height: 0; font-size: 10px }",
        fixed(400.0, 300.0),
    );
    let y = |id| p.by_id(id).rect.y;
    assert_eq!((y("a"), y("b"), y("c"), y("d")), (0.0, 25.0, 50.0, 65.0));
}
