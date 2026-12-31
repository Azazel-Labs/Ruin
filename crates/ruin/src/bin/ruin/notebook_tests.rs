//! The math notebook: what its formulas come to, read from the LaTeX as the cells read it, and the page driven as a
//! user would drive it.

use ruin::{Button, FocusFrom, Input, Key, Modifiers, NodeId, Pointer, User};

use crate::samples::notebook_demo::math::{Formula, Kind, understand, written};
use crate::samples::notebook_demo::typeset;
use crate::samples3d_tests::{Page, VIEW};

fn formula(latex: &str) -> Formula {
    let (_, nodes) = typeset(latex).unwrap_or_else(|e| panic!("{latex}: {e}"));
    understand(&nodes).unwrap_or_else(|e| panic!("{latex}: {e}"))
}

/// Why `latex` is only set.
fn refusal(latex: &str) -> String {
    let (_, nodes) = typeset(latex).unwrap_or_else(|e| panic!("{latex}: {e}"));
    understand(&nodes).expect_err(latex)
}

fn params(f: &Formula) -> Vec<&str> {
    f.params.iter().map(|(n, _)| n.as_str()).collect()
}

fn near(latex: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-6 * want.abs().max(1.0),
        "{latex}: {got}, not {want}"
    );
}

/// The value of a formula with nothing left to choose.
fn value(latex: &str) -> f64 {
    let f = formula(latex);
    assert!(f.params.is_empty(), "{latex}: {:?}", f.params);
    match f.kind {
        Kind::Value(e) => e.value(&mut vec![0.0; f.places]),
        kind => panic!("{latex}: {kind:?}"),
    }
}

/// The height of a curve at `x`, with 2 for every other letter.
fn at(latex: &str, at: f64) -> f64 {
    let f = formula(latex);
    let mut values = vec![2.0; f.places];
    match f.kind {
        Kind::Curve { x, y, .. } => {
            values[x] = at;
            y.value(&mut values)
        }
        kind => panic!("{latex}: {kind:?}"),
    }
}

#[test]
fn arithmetic_is_read_as_it_is_written() {
    use std::f64::consts::{E, PI};
    for (latex, want) in [
        (r"1 + 2 \cdot 3", 7.0),
        (r"2 - 3 - 4", -5.0),
        (r"-2^2", -4.0),
        (r"(-2)^2", 4.0),
        (r"\left(1 + 2\right)^2 3", 27.0),
        (r"2^{3^2}", 512.0),
        (r"12 / 3 \times 2", 8.0),
        (r"\frac{1 + \sqrt{5}}{2}", 1.618_033_988_749_895),
        (r"\sqrt[3]{-8}", -2.0),
        (r"5!", 120.0),
        (r"\left(\frac{1}{2}\right)!", PI.sqrt() / 2.0),
        (r"|2 - 5| + |-1|", 4.0),
        (r"\left|{2 - 5}\right|^2", 9.0),
        (r"\lfloor 2.7 \rfloor + \lceil 2.2 \rceil", 5.0),
        (r"1,000 + 1", 1001.0),
        (r"2\pi e", 2.0 * PI * E),
        (r"\max(1, 3, 2) - \min\{4, 5\}", -1.0),
    ] {
        near(latex, value(latex), want);
    }
}

#[test]
fn a_function_takes_what_follows_it() {
    use std::f64::consts::PI;
    for (latex, want) in [
        (r"\sin \frac{\pi}{2}", 1.0),
        (r"\cos 2\pi + 1", 2.0),
        // The product stops at the next function, and at a bracket.
        (r"\sin \frac{\pi}{2} \cos \pi", -1.0),
        (r"\sin \frac{\pi}{6} (1 + 3)", 2.0),
        (r"\sin^2 \frac{\pi}{6}", 0.25),
        (r"\sin(\frac{\pi}{6})^2", 0.25),
        (r"\sin\left(\frac{\pi}{6}\right)^2", 0.25),
        (r"\sin^{-1} 1", PI / 2.0),
        (r"\log_2 8", 3.0),
        (r"\log 100 + \ln e", 3.0),
        (r"\exp(0)", 1.0),
    ] {
        near(latex, value(latex), want);
    }
}

#[test]
fn sums_integrals_and_derivatives_are_worked_out() {
    use std::f64::consts::PI;
    for (latex, want) in [
        (r"\sum_{n=1}^{10} n^2", 385.0),
        (r"\sum_{n=1}^{3} n + 1", 7.0),
        (r"\prod_{k=1}^{5} k", 120.0),
        // A sum in a sum, each with its own index.
        (r"\sum_{i=1}^{3} \sum_{j=1}^{i} j", 10.0),
        (r"\int_0^1 x^2 \, dx", 1.0 / 3.0),
        (r"\int_0^1 dx", 1.0),
        (r"2 \int_0^{\pi} \sin t \, dt + 1", 5.0),
        (r"\int_{-\infty}^{\infty} e^{-x^2} \, dx", PI.sqrt()),
        (r"\int_1^\infty \frac{1}{x^2} \, \mathrm{d}x", 1.0),
        (r"\int_0^1 \int_0^1 x y \, dx \, dy", 0.25),
    ] {
        near(latex, value(latex), want);
    }
    assert!((at(r"\frac{d}{dx} x^3", 2.0) - 12.0).abs() < 1e-4);
    // No value is better than a wrong one.
    assert!(value(r"\int_0^1 \frac{1}{x} \, dx").is_nan());
}

#[test]
fn letters_left_over_get_sliders() {
    let f = formula(r"f(x) = a \sin(b x + c) \, e^{-x^2/d}");
    assert_eq!(params(&f), ["a", "b", "c", "d"]);
    near("a wave", at(r"y = a x + x_0", 3.0), 8.0);
    assert_eq!(params(&formula(r"y = a x + x_0")), ["a", "x_0"]);
    // A sum's index isn't one, unless the letter is also used outside it.
    assert_eq!(params(&formula(r"\sum_{n=0}^{N} x^n")), ["N"]);
    assert_eq!(params(&formula(r"n \sum_{n=0}^{3} x^n")), ["n"]);
}

#[test]
fn a_formula_says_how_it_is_drawn() {
    let surface = |latex| matches!(formula(latex).kind, Kind::Surface { .. });
    assert!(surface(r"z = x^2 - y^2"));
    assert!(surface(r"f(u, v) = u v"));
    assert!(matches!(formula(r"r = 1 + a \cos(n\theta)").kind, Kind::Polar { .. }));
    assert!(matches!(formula(r"y = 3 x").kind, Kind::Curve { .. }));
    let Kind::Curve { name, .. } = formula(r"g(t) = 4").kind else {
        panic!("not a curve")
    };
    assert_eq!(name, "t");
    assert!(matches!(formula(r"\sqrt{2} = 2^{1/2}").kind, Kind::Check(..)));
}

#[test]
fn what_it_cannot_work_out_it_says() {
    for (latex, word) in [
        ("", "Type"),
        (r"\begin{pmatrix} 1 & 2 \end{pmatrix}", "matrix"),
        (r"x^2 + y^2 = 1", "equation"),
        (r"x = x^2", "equation"),
        (r"a = b = c", "equals"),
        (r"e^{i \pi}", "complex"),
        (r"\lim_{x \to 0} x", "lim"),
        (r"b \pm c", "±"),
        (r"\sum_{n=0}^{\infty} \frac{1}{n!}", "endless"),
        (r"\int_0^1 x^2", "dx"),
        (r"\int x \, dx", "limit"),
        (r"(1 + 2", "missing"),
        (r"1 + 2)", "bracket"),
        (r"1 +", "missing"),
        (r"\frac{dy}{dx}", "derivative"),
    ] {
        let why = refusal(latex);
        assert!(why.contains(word), "{latex}: {why}");
    }
    assert!(typeset(r"\frac{1}{").is_err());
    assert!(typeset(r"\nosuchthing").is_err());
}

#[test]
fn numbers_are_written_as_people_write_them() {
    for (v, want) in [
        (0.0, "0"),
        (-0.000_000_1, "−1·10^−7"),
        (2.5, "2.5"),
        (-1234.0, "−1234"),
        (1.0 / 3.0, "0.333333"),
        (6.022e23, "6.022·10^23"),
        (f64::NEG_INFINITY, "−∞"),
    ] {
        assert_eq!(written(v), want);
    }
}

/// KaTeX writes MathML to be read out, and the notebook draws it.
#[test]
fn what_katex_leaves_to_its_html_is_put_in() {
    let mathml = |latex: &str| typeset(latex).unwrap_or_else(|e| panic!("{latex}: {e}")).0;
    let thin = r#"<mspace width="0.1667em"/>"#;
    let sine = mathml(r"a \sin x");
    assert_eq!(sine.matches(thin).count(), 2, "{sine}");
    assert!(!mathml(r"\sin(x)").contains(thin));
    // A minus with nothing before it to take from is a sign.
    for (latex, signs) in [("-1", 1), ("a - 1", 0), ("(-1)^n", 1), ("x = -1", 1), ("e^{-x}", 1)] {
        let got = mathml(latex);
        assert_eq!(got.matches(r#"form="prefix""#).count(), signs, "{got}");
    }
    assert!(mathml(r"\mathbb{R} \mathbf{x}_\mathcal{L}").contains('ℝ'));
    assert!(mathml(r"\mathbb{R} \mathbf{x}_\mathcal{L}").contains('𝐱'));
    let cases = mathml(r"\begin{cases} 1 & x > 0 \\ 0 & \text{otherwise} \end{cases}");
    assert!(cases.contains("text-align: left"), "{cases}");
    // Ruin reads all of it.
    for latex in [
        r"\begin{aligned} a &= b + c \\ &= d \end{aligned}",
        r"\begin{array}{c|c} a & b \\ \hline c & d \end{array}",
        r"\boxed{\dfrac{a}{b}} + \binom{n}{k} + \cancel{x}",
        r"\overbrace{a + b}^{n} \underline{x} \hat{y} \vec{v} \overline{z}",
        r"\left. \frac{df}{dx} \right|_{x=0} \ne \color{red}{1} \text{ if } \big( x \big)",
        r"\xrightarrow{n \to \infty} \lim_{x \to 0} \operatorname{foo} x \quad \mathrm{d}x",
        r"\iint f' \, dA \pm \sqrt[3]{x} \pmod{n}",
        r"\frac{\sin}{2} \tag{1}",
    ] {
        let mut doc = ruin::Document::from_html("formula.html", &format!("<body>{}</body>", mathml(latex)));
        doc.update(VIEW);
        assert!(doc.diagnostics().is_empty(), "{latex}: {:?}", doc.diagnostics());
    }
}

/// The `i`th element with the class `class`.
fn nth(page: &Page, class: &str, i: usize) -> NodeId {
    let doc = &page.doc;
    let has = |&n: &NodeId| {
        doc.attr(n, "class")
            .is_some_and(|c| c.split_ascii_whitespace().any(|c| c == class))
    };
    let all = doc.tree().descendants(page.id("book")).filter(has);
    all.into_iter().nth(i).unwrap_or_else(|| panic!("no {class} {i}"))
}

fn count(page: &Page, class: &str) -> usize {
    let doc = &page.doc;
    let all = doc.tree().descendants(page.id("book"));
    all.filter(|&n| doc.attr(n, "class") == Some(class)).count()
}

fn text(page: &Page, node: NodeId) -> String {
    let tree = page.doc.tree();
    let texts = tree.descendants(node).filter_map(|n| tree.get(n)?.text());
    texts.collect()
}

/// Types `latex` in the `i`th cell in place of what's there.
fn retype(page: &mut Page, i: usize, latex: &str) {
    let field = nth(page, "source", i);
    page.step(|doc| {
        doc.focus(User::FIRST, Some(field), FocusFrom::Script);
        doc.key_down(User::FIRST, Key::SelectAll, Modifiers::NONE);
        doc.input(User::FIRST, Input::Text(latex));
    });
    assert_eq!(page.doc.value(field), Some(latex));
    page.steps(2);
}

#[test]
fn the_page_opens_with_every_cell_set() {
    let page = Page::open("notebook.html");
    let found = page.doc.diagnostics();
    assert!(found.is_empty(), "{found:?}");
    assert_eq!((count(&page, "cell"), count(&page, "source")), (7, 7));
    // No formula is so wide or tall that its cell scrolls.
    for i in 0..7 {
        let set = nth(&page, "set", i);
        let of = |n: NodeId| page.doc.element_rect(n);
        let parts: Vec<_> = page.doc.tree().descendants(set).filter_map(of).collect();
        assert_eq!(
            page.doc.scroll_range(set),
            Some((0.0, 0.0)),
            "{i}: {:?} {parts:?}",
            of(set)
        );
    }
    let d = page.doc.attr(nth(&page, "line", 0), "d").unwrap();
    assert!(d.len() > 1000, "the wave: {d}");
    assert!(page.doc.view3d(nth(&page, "solid", 0)).unwrap().shapes().len() > 1000);
    assert_eq!(text(&page, nth(&page, "note", 4)), "= 1.618034");
    assert_eq!(text(&page, nth(&page, "note", 5)), "True: both sides are 1.772454.");
    assert!(text(&page, nth(&page, "note", 6)).contains("matrix"));
}

#[test]
fn typing_sets_the_formula_again_and_keeps_the_last_while_it_is_unfinished() {
    let mut page = Page::open("notebook.html");
    retype(&mut page, 0, r"y = q x");
    let set = nth(&page, "set", 0);
    assert_eq!(text(&page, set), "y=qx");
    assert_eq!(text(&page, nth(&page, "params", 0)), "q1");
    retype(&mut page, 0, r"y = q x + \frac{1}{");
    assert_eq!(text(&page, set), "y=qx", "what was set stays");
    assert!(
        page.doc
            .attr(nth(&page, "cell", 0), "class")
            .unwrap()
            .contains("broken")
    );
    retype(&mut page, 0, r"y = q x + 1");
    assert!(
        !page
            .doc
            .attr(nth(&page, "cell", 0), "class")
            .unwrap()
            .contains("broken")
    );
    // A curve's cell becomes a surface's, and then has no plot.
    retype(&mut page, 0, r"x y");
    assert!(page.doc.view3d(nth(&page, "solid", 0)).is_some());
    retype(&mut page, 0, r"2 + 2");
    assert_eq!(text(&page, nth(&page, "note", 0)), "= 4");
    assert!(page.doc.diagnostics().is_empty(), "{:?}", page.doc.diagnostics());
}

#[test]
fn a_slider_moves_the_curve() {
    let mut page = Page::open("notebook.html");
    let line = nth(&page, "line", 0);
    let before = page.doc.attr(line, "d").unwrap().to_string();
    let r = page.doc.element_rect(nth(&page, "param", 0)).unwrap();
    page.click((r.x + r.w * 0.3, r.y + r.h / 2.0));
    page.steps(2);
    assert_ne!(page.doc.attr(line, "d").unwrap(), before);
}

#[test]
fn enter_adds_a_cell_and_its_button_removes_it() {
    let mut page = Page::open("notebook.html");
    let first = nth(&page, "source", 0);
    page.step(|doc| {
        doc.focus(User::FIRST, Some(first), FocusFrom::Script);
        doc.input(
            User::FIRST,
            Input::Nav {
                key: Key::Enter,
                down: true,
                shift: false,
            },
        );
    });
    page.steps(2);
    assert_eq!(count(&page, "cell"), 8);
    let new = nth(&page, "source", 1);
    assert_eq!(page.doc.focused(User::FIRST), Some(new));
    assert_eq!(page.doc.value(new), Some(""));
    let r = page.doc.element_rect(nth(&page, "remove", 1)).unwrap();
    page.click((r.x + r.w / 2.0, r.y + r.h / 2.0));
    page.steps(2);
    assert_eq!(count(&page, "cell"), 7);
}

#[test]
fn a_drag_moves_a_curve_and_turns_a_surface() {
    let mut page = Page::open("notebook.html");
    let line = nth(&page, "line", 0);
    let before = page.doc.attr(line, "d").unwrap().to_string();
    let drag = |page: &mut Page, node: NodeId| {
        page.step(|doc| _ = doc.scroll_into_view(node));
        page.steps(60);
        let r = page.doc.drawn_rect(node).unwrap();
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        page.input(x, y, Some(true));
        page.input(x + 60.0, y + 20.0, None);
        page.input(x + 60.0, y + 20.0, Some(false));
        page.steps(2);
    };
    let flat = nth(&page, "flat", 0);
    drag(&mut page, flat);
    assert_ne!(page.doc.attr(line, "d").unwrap(), before);
    let solid = nth(&page, "solid", 0);
    let eye = page.doc.view3d(solid).unwrap().camera.eye;
    drag(&mut page, solid);
    assert_ne!(page.doc.view3d(solid).unwrap().camera.eye, eye);
}

/// A finger drawn across a plot moves it as the mouse does, and one drawn down it scrolls the page past it.
#[test]
fn a_finger_across_a_plot_moves_it_and_one_down_it_scrolls() {
    let mut page = Page::open("notebook.html");
    let (line, flat, solid) = (nth(&page, "line", 0), nth(&page, "flat", 0), nth(&page, "solid", 0));
    let swipe = |page: &mut Page, node: NodeId, (dx, dy): (f32, f32)| {
        let r = page.doc.drawn_rect(node).unwrap();
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let mut scrolled = 0.0;
        let button = Button::Primary;
        for i in 0..=6u8 {
            let part = f32::from(i) / 6.0;
            let pointer = Pointer::touch(1, x + dx * part, y + dy * part).at_time(page.time);
            page.step(|doc| {
                let input = match i {
                    0 => Input::PointerDown { pointer, button },
                    _ => Input::PointerMove(pointer),
                };
                scrolled += doc.input(User::FIRST, input).unscrolled.1;
            });
        }
        let pointer = Pointer::touch(1, x + dx, y + dy).at_time(page.time);
        page.step(|doc| _ = doc.input(User::FIRST, Input::PointerUp { pointer, button }));
        page.steps(2);
        scrolled
    };
    let d = |page: &Page| page.doc.attr(line, "d").unwrap().to_string();
    let eye = |page: &Page| page.doc.view3d(solid).unwrap().camera.eye;
    let (before, looked) = (d(&page), eye(&page));
    assert_eq!(swipe(&mut page, flat, (90.0, 6.0)), 0.0);
    assert_eq!(swipe(&mut page, solid, (90.0, 6.0)), 0.0);
    assert_ne!(d(&page), before);
    assert_ne!(eye(&page), looked);
    // Last, as a finger put down while the page coasts on only stops it.
    let (before, looked) = (d(&page), eye(&page));
    assert!(swipe(&mut page, flat, (4.0, -90.0)) > 60.0);
    assert!(swipe(&mut page, solid, (4.0, -90.0)) > 60.0);
    assert_eq!(d(&page), before);
    assert_eq!(eye(&page), looked);
}
