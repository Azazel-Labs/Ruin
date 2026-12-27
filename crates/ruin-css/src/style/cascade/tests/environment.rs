//! `color-scheme`, `light-dark()`, `env()`, `accent-color` and the color adjusting properties.
use super::*;
use crate::style::computed::{ColorSchemes, ForcedColorAdjust};
use crate::style::media::{ColorScheme, EnvRect, Environment, Preferences, SystemAccent, Variables};

fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::rgba(r, g, b, 1.0)
}

fn color(d: &Doc, id: &str) -> Color {
    d.by_id(id).color
}

/// Brings `d` up to date with `environment`, as a document does: everything restyled when the media queries'
/// answers, the variables or the preferred scheme changed, then checked against a fresh cascade.
fn set_environment(d: &mut Doc, environment: Environment) {
    let changed = environment_differs(&d.index.environment(), &environment);
    let media = d.index.update_media(&d.sheets, environment);
    if media || (changed && d.styles.reads_environment) {
        let roots: Vec<RestyleRoot> = d
            .tree
            .children(d.tree.root())
            .map(|node| RestyleRoot { node, deep: true })
            .collect();
        restyle(
            CascadeInput {
                tree: &d.tree,
                atoms: &mut d.atoms,
                sheets: &d.sheets,
                index: &d.index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            &mut d.styles,
            &roots,
            &mut d.diags,
        );
    }
    let fresh = compute(
        CascadeInput {
            tree: &d.tree,
            atoms: &mut d.atoms,
            sheets: &d.sheets,
            index: &d.index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        },
        &mut Vec::new(),
    );
    for n in d.tree.descendants(d.tree.root()) {
        assert_eq!(d.styles.get(n), fresh.get(n), "{n:?}");
    }
}

fn dark() -> Environment {
    Environment {
        preferences: Preferences {
            color_scheme: ColorScheme::Dark,
            ..Preferences::default()
        },
        ..Environment::from((800.0, 600.0))
    }
}

#[test]
fn light_dark_follows_the_used_color_scheme() {
    let html = r#"<div id="both"><p id="inherits">a</p><p id="light">b</p><p id="dark">c</p>
        <p id="normal">d</p><p id="var">e</p></div><p id="none">f</p>"#;
    let css = "* { color: light-dark(#f00, #00f) } #both { color-scheme: light dark } #light { color-scheme: light }
        #dark { color-scheme: dark } #normal { color-scheme: normal } #none { color-scheme: only light }
        #var { --c: light-dark(#0f0, #ff0); color: var(--c) }";
    let mut d = doc(html, css);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert!(d.styles.reads_environment);
    let red = rgb(1.0, 0.0, 0.0);
    let blue = rgb(0.0, 0.0, 1.0);
    for (id, light, dark_pref) in [
        ("both", red, blue),
        ("inherits", red, blue),
        ("light", red, red),
        ("dark", blue, blue),
        ("normal", red, red),
        ("none", red, red),
        ("var", rgb(0.0, 1.0, 0.0), rgb(1.0, 1.0, 0.0)),
    ] {
        assert_eq!(color(&d, id), light, "{id} light");
        set_environment(&mut d, dark());
        assert_eq!(color(&d, id), dark_pref, "{id} dark");
        set_environment(&mut d, Environment::from((800.0, 600.0)));
    }
    assert_eq!(
        d.by_id("both").color_adjust().color_scheme,
        ColorSchemes(ColorSchemes::LIGHT | ColorSchemes::DARK)
    );
    assert_eq!(
        d.by_id("none").color_adjust().color_scheme,
        ColorSchemes(ColorSchemes::LIGHT | ColorSchemes::ONLY)
    );
}

#[test]
fn malformed_color_schemes_and_light_dark_are_reported() {
    for value in [
        "color-scheme: only",
        "color-scheme: light only dark",
        "color-scheme: normal light",
        "color-scheme: light 3px",
        "color: light-dark(#f00)",
        "color: light-dark(#f00, 3px)",
        "color: light-dark(#f00, #0f0, #00f)",
        "width: light-dark(calc(sibling-index() * 1px), #f00)",
        "accent-color: 3px",
        "width: AccentColor",
        "color: AccentColor 3px",
        "print-color-adjust: auto",
        "forced-color-adjust: exact",
        "background-color: -ruin-accent-color",
    ] {
        let d = doc("<p>x</p>", &format!("p {{ {value} }}"));
        assert!(!d.diags.is_empty(), "{value}");
    }
    let d = doc(
        "<p>x</p>",
        "p { color-scheme: light dark only; color-scheme: only dark custom;
            background-image: light-dark(none, linear-gradient(#f00, #00f)) }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
}

#[test]
fn the_systems_accent_color_is_the_hosts_and_follows_the_scheme() {
    let html = r#"<div id="both"><p id="fill">a</p><p id="text">b</p><p id="var">c</p><p id="mix">d</p>
        <p id="light">e</p></div>"#;
    let css = "#both { color-scheme: light dark } #fill { color: AccentColor } #text { color: accentcolortext }
        #var { --c: ACCENTCOLOR; color: var(--c) } #mix { color: color-mix(in srgb, AccentColor 100%, red) }
        #light { color-scheme: light; color: AccentColor }";
    let mut d = doc(html, css);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert!(d.styles.reads_environment);
    let (navy, sky) = (Color::from_hex(0x003366), Color::from_hex(0x99ccff));
    let accent = SystemAccent { light: navy, dark: sky };
    for (environment, filled, written) in [
        (Environment::from((800.0, 600.0)), navy, Color::WHITE),
        (dark(), sky, Color::BLACK),
    ] {
        set_environment(&mut d, Environment { accent, ..environment });
        for id in ["fill", "var", "mix"] {
            assert_eq!(color(&d, id).to_hex(), filled.to_hex(), "{id}");
        }
        assert_eq!(color(&d, "text"), written);
        assert_eq!(color(&d, "light").to_hex(), navy.to_hex());
    }
    // Another one picked, with nothing else changed.
    let accent = SystemAccent::both(Color::from_hex(0x7a3b00));
    set_environment(&mut d, Environment { accent, ..dark() });
    for id in ["fill", "var", "mix", "light"] {
        assert_eq!(color(&d, id).to_hex(), "#7a3b00", "{id}");
    }
}

#[test]
fn env_substitutes_host_variables_and_fallbacks() {
    let html = r#"<div id="a"><p id="b">x</p><p id="c">y</p><p id="d">z</p></div>"#;
    let css = "#a { padding-top: env(safe-area-inset-top) } #b { width: env(titlebar-area-width, 50px) }
        #c { --k: env(keyboard-inset-height, 1px); height: var(--k) } #d { width: env(nope, env(safe-area-inset-left)) }";
    let mut d = doc(html, css);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let px = |d: &Doc, id: &str, f: fn(&ComputedStyle) -> Size| f(d.by_id(id));
    assert_eq!(d.by_id("a").padding[0], Length::Px(0.0));
    assert_eq!(px(&d, "b", |s| s.width), Size::Length(Length::Px(50.0)));
    assert_eq!(px(&d, "c", |s| s.height), Size::Length(Length::Px(0.0)));
    let mut variables = Variables::default();
    variables.safe_area_inset.top = 12.0;
    variables.safe_area_inset.left = 4.0;
    variables.titlebar_area = Some(EnvRect {
        x: 0.0,
        y: 0.0,
        width: 300.0,
        height: 30.0,
    });
    variables.keyboard.height = 200.0;
    set_environment(
        &mut d,
        Environment {
            variables,
            ..Environment::from((800.0, 600.0))
        },
    );
    assert_eq!(d.by_id("a").padding[0], Length::Px(12.0));
    assert_eq!(px(&d, "b", |s| s.width), Size::Length(Length::Px(300.0)));
    assert_eq!(px(&d, "c", |s| s.height), Size::Length(Length::Px(200.0)));
    assert_eq!(px(&d, "d", |s| s.width), Size::Length(Length::Px(4.0)));
    set_environment(&mut d, Environment::from((800.0, 600.0)));
    assert_eq!(px(&d, "b", |s| s.width), Size::Length(Length::Px(50.0)));
}

#[test]
fn env_and_light_dark_combine_with_sibling_counting() {
    let html = "<div id='u'><p id='a'>x</p><p id='b'>y</p><p id='c'>z</p></div>";
    let css = "p { color-scheme: light dark; width: calc(sibling-index() * env(safe-area-inset-top, 1px));
        height: light-dark(calc(sibling-count() * 2px), calc(sibling-index() * 5px)) }";
    let mut d = doc(html, css);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert!(d.styles.reads_environment && d.styles.tree_counting);
    let size = |d: &Doc, id: &str| (d.by_id(id).width, d.by_id(id).height);
    let px = |v: f32| Size::Length(Length::Px(v));
    // The insets are 0 until the host gives some.
    for id in ["a", "b", "c"] {
        assert_eq!(size(&d, id), (px(0.0), px(6.0)), "{id}");
    }
    assert_same_as_unshared(&mut d);
    let mut variables = Variables::default();
    variables.safe_area_inset.top = 10.0;
    set_environment(&mut d, Environment { variables, ..dark() });
    for (id, i) in [("a", 1.0), ("b", 2.0), ("c", 3.0)] {
        assert_eq!(size(&d, id), (px(10.0 * i), px(5.0 * i)), "{id}");
    }
}

#[test]
fn undefined_env_variables_without_fallbacks_are_reported_and_unset() {
    let d = doc(
        r#"<p id="p">x</p>"#,
        "p { width: 5px; width: env(titlebar-area-width) }",
    );
    assert!(
        d.diags.iter().any(|x| x.code == "undefined-environment-variable"),
        "{:?}",
        d.diags
    );
    assert_eq!(d.by_id("p").width, Size::Auto);
    for value in ["width: env()", "width: env(3px)", "width: env(safe-area-inset-top 1)"] {
        let d = doc("<p>x</p>", &format!("p {{ {value} }}"));
        assert!(!d.diags.is_empty(), "{value}");
    }
}

#[test]
fn contrast_color_and_alpha_compute_from_their_origins() {
    let html = r#"<p id="a">a</p><p id="b">b</p><p id="c">c</p><p id="d">d</p><p id="e">e</p>"#;
    let css = "#a { color: contrast-color(#000) } #b { color: contrast-color(#ff0) }
        #c { color: alpha(from #f00 / 0.5) } #d { color: alpha(from rgb(0 0 255 / 0.8) / calc(alpha / 2)) }
        #e { color: contrast-color(light-dark(#fff, #000)) }";
    let mut d = doc(html, css);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(color(&d, "a"), Color::WHITE);
    assert_eq!(color(&d, "b"), Color::BLACK);
    assert_eq!(color(&d, "c"), Color::rgba(1.0, 0.0, 0.0, 0.5));
    let c = color(&d, "d");
    assert!((c.a - 0.4).abs() < 1e-4 && c.b == 1.0, "{c:?}");
    assert_eq!(color(&d, "e"), Color::BLACK);
    let mut dark_both = doc(r#"<p id="e" style="color-scheme: light dark">e</p>"#, css);
    set_environment(&mut dark_both, dark());
    assert_eq!(color(&dark_both, "e"), Color::WHITE);
    d.diags.clear();
    for value in [
        "color: alpha(#f00 / 0.5)",
        "color: alpha(from #f00 0.5)",
        "color: alpha(from #f00 / r)",
        "color: contrast-color()",
        "color: contrast-color(#f00 #00f)",
    ] {
        let d = doc("<p>x</p>", &format!("p {{ {value} }}"));
        assert!(!d.diags.is_empty(), "{value}");
    }
    // A mid gray contrasts more with black; white wins only a tie or better.
    assert_eq!(crate::style::values::contrast_color(rgb(0.5, 0.5, 0.5)), Color::BLACK);
    assert_eq!(crate::style::values::contrast_color(rgb(0.2, 0.2, 0.2)), Color::WHITE);
}

/// `doc`, with the elements `checked` names checked, as a document checks them.
fn checked(html: &str, css: &str, checked: &[&str]) -> Doc {
    let mut d = doc(html, css);
    for id in checked {
        let node = d.node(id);
        d.tree
            .get_mut(node)
            .unwrap()
            .state
            .set(crate::dom::ElementState::CHECKED, true);
    }
    d.styles = compute(
        CascadeInput {
            tree: &d.tree,
            atoms: &mut d.atoms,
            sheets: &d.sheets,
            index: &d.index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        },
        &mut d.diags,
    );
    d
}

#[test]
fn accent_color_tints_checked_controls_and_inherits() {
    let html = r#"<div style="accent-color: #0a0"><input type="checkbox" id="c">
        <input type="radio" id="r"><input type="checkbox" id="u"></div>
        <input type="checkbox" id="plain"><input type="range" id="s">"#;
    let css = "#plain { print-color-adjust: exact; forced-color-adjust: none }";
    let d = checked(html, css, &["c", "r", "plain"]);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let green = Color::from_hex(0x00aa00);
    let accent = crate::style::computed::DEFAULT_ACCENT;
    let background = |id: &str| d.by_id(id).background_color.resolve(Color::BLACK);
    assert_eq!(background("c"), green);
    assert_eq!(d.by_id("c").border_color[1].resolve(Color::BLACK), green);
    assert_eq!(background("r"), green);
    assert_ne!(background("u"), green);
    assert_eq!(background("plain"), accent);
    let adjust = d.by_id("plain").color_adjust();
    assert!(adjust.print_exact);
    assert_eq!(adjust.forced_color_adjust, ForcedColorAdjust::None);
    assert_eq!(d.by_id("c").color_adjust().accent_color, Some(ColorValue::Color(green)));
    assert_eq!(d.by_id("u").accent(), ColorValue::Color(green));
    assert!(!d.styles.reads_environment);
    // The check mark stands out on the accent: black on a light one, white on a dark one.
    let mark = |d: &Doc, id: &str| {
        let node = d.node(id);
        d.tree.children(node).find_map(|n| d.styles.get(n)).cloned()
    };
    let light = checked(
        r#"<input type="checkbox" id="c" style="accent-color: #ff0">"#,
        "",
        &["c"],
    );
    if let Some(m) = mark(&light, "c") {
        assert_eq!(m.border_color[2].resolve(Color::BLACK), Color::BLACK);
        let m = mark(&d, "plain").unwrap();
        assert_eq!(m.border_color[2].resolve(Color::BLACK), Color::WHITE);
    }
}
