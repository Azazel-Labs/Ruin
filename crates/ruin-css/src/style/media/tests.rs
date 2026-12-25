use super::*;
use crate::style::token::tokenize;

#[test]
fn screen_types_boolean_conditions_ranges_and_initial_units() {
    for (text, expected) in [
        ("", true),
        ("all", true),
        ("screen", true),
        ("only screen", true),
        ("print", false),
        ("not screen", false),
        ("not print", true),
        ("not unknown", true),
        ("only (width)", false),
        ("screen and (width >= 800px)", true),
        ("screen and (width) or (height)", false),
        ("screen and ((width) or (height))", true),
        ("screen and not (width < 800px)", true),
        ("(min-width:50em)", true),
        ("(min-width:50.01rem)", false),
        ("(width:calc(400px + 25em))", true),
        ("(height:600px)", true),
        ("(width)", true),
        ("(height)", true),
        ("(orientation)", true),
        ("(orientation:landscape)", true),
        ("(orientation:portrait)", false),
        ("(aspect-ratio:4/3)", true),
        ("(aspect-ratio:1)", false),
        ("(min-aspect-ratio:1)", true),
        ("(1 < aspect-ratio < 2)", true),
        ("(2 >= aspect-ratio >= 1)", true),
        ("(400px < width <= 800px)", true),
        ("(800px >= width > 400px)", true),
        ("(800px < width)", false),
        ("(width > -1px)", true),
        ("not (width:-1px)", true),
        ("(width = 800px)", true),
        ("(width < = 900px)", false),
        ("(width <= 800px)", true),
        ("(800px <= width < 900px)", true),
        ("(900px > width < 1000px)", false),
        ("(width) and (height)", true),
        ("not (width) or (height)", false),
        ("(width) and (height) or (orientation)", false),
        ("(width) and ((height) or (orientation))", true),
        ("not (future:unknown)", false),
        ("not future(unknown)", false),
        ("(future:unknown) or (width)", true),
        ("(future:unknown) and (width)", false),
        ("not ((future:unknown) and (width:0px))", true),
        ("not screen and (future:unknown)", false),
        ("(min-orientation:landscape)", false),
        ("not (min-width)", false),
        ("garbage &, screen", true),
        ("screen,", true),
        (",", false),
        ("screen and, print", false),
        ("layer", false),
        ("not layer", false),
        (r"s\63 reen and (m\69 n-width:50em)", true),
    ] {
        let q = QueryList::parse(&tokenize(text));
        assert_eq!(q.matches((800.0, 600.0)), expected, "{text}: {q:?}");
    }
}

#[test]
fn boundaries_and_degenerate_viewports_do_not_round_breakpoints() {
    let q = QueryList::parse(&tokenize("(width > 320px) and (width < 321px)"));
    assert!(!q.matches((320.0, 600.0)));
    assert!(q.matches((320.5, 600.0)));
    assert!(!q.matches((321.0, 600.0)));
    for (text, viewport, expected) in [
        ("(orientation:portrait)", (100.0, 100.0), true),
        ("(width)", (0.0, 100.0), false),
        ("(height)", (100.0, 0.0), false),
        ("(aspect-ratio:1/0)", (100.0, 0.0), true),
        ("(aspect-ratio:0/0)", (0.0, 0.0), false),
    ] {
        assert_eq!(QueryList::parse(&tokenize(text)).matches(viewport), expected, "{text}");
    }
}

#[test]
fn unknown_and_invalid_are_distinct_and_nesting_does_not_recurse() {
    let q = QueryList::parse(&tokenize("not (future:1), screen and, (width)"));
    assert_eq!(q.invalid, 1);
    assert!(q.unknown);
    assert!(q.matches((800.0, 600.0)));
    let deep = format!("{}width:800px{}", "(".repeat(4096), ")".repeat(4096));
    let q = QueryList::parse(&tokenize(&deep));
    assert_eq!(q.invalid, 0);
    assert!(!q.unknown);
    assert!(q.matches((800.0, 600.0)));
}

#[test]
fn rule_index_refreshes_only_when_effective_group_results_change() {
    let sheet = crate::style::parse_sheet(
        "@media (width >= 600px) {@layer outer.inner; @media (height >= 500px) {div {width:40px}}} @layer other,outer;",
        crate::dom::SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut Vec::new(),
    );
    let sheets = [sheet];
    let mut index = crate::style::RuleIndex::new(&sheets, (400.0, 400.0));
    assert!(!index.update_media(&sheets, (400.0, 400.0)));
    assert!(
        !index.update_media(&sheets, (450.0, 700.0)),
        "inactive parent keeps the nested group inactive"
    );
    assert!(index.update_media(&sheets, (600.0, 700.0)));
    assert!(!index.update_media(&sheets, (650.0, 700.0)));
    assert!(index.update_media(&sheets, (650.0, 400.0)));
}

#[test]
fn sheet_condition_changes_compare_effective_states_at_the_same_viewport() {
    let mut sheets = [crate::style::parse_sheet(
        "@media (height > 100px) {div {width:40px}}",
        crate::dom::SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut Vec::new(),
    )];
    sheets[0].condition = Some(QueryList::parse(&tokenize("print")));
    let viewport = (800.0, 600.0);
    let mut index = crate::style::RuleIndex::new(&sheets, viewport);
    sheets[0].condition = Some(QueryList::parse(&tokenize("screen")));
    index.invalidate_media();
    assert!(index.update_media(&sheets, viewport));
    sheets[0].condition = None;
    index.invalidate_media();
    assert!(
        !index.update_media(&sheets, viewport),
        "equivalent conditions preserve the index"
    );
    sheets[0].condition = Some(QueryList::parse(&tokenize("(width < 600px)")));
    index.invalidate_media();
    assert!(index.update_media(&sheets, viewport));
    assert!(!index.update_media(&sheets, (700.0, 400.0)));
}

#[test]
fn host_preferences_have_discrete_css_values_and_boolean_semantics() {
    for color_scheme in [ColorScheme::Light, ColorScheme::Dark] {
        for reduced_motion in [false, true] {
            let env = Environment {
                viewport: (800.0, 600.0),
                preferences: Preferences {
                    color_scheme,
                    reduced_motion,
                    ..Preferences::default()
                },
                ..Environment::default()
            };
            for (query, expected) in [
                ("(prefers-color-scheme)", true),
                ("(prefers-color-scheme:light)", color_scheme == ColorScheme::Light),
                ("(PREFERS-COLOR-SCHEME:DARK)", color_scheme == ColorScheme::Dark),
                ("(prefers-reduced-motion)", reduced_motion),
                ("(prefers-reduced-motion:reduce)", reduced_motion),
                ("(prefers-reduced-motion:no-preference)", !reduced_motion),
                ("not (prefers-reduced-motion)", !reduced_motion),
                ("(prefers-reduced-motion) and (width >= 800px)", reduced_motion),
                (
                    "(prefers-color-scheme:dark) or (prefers-reduced-motion)",
                    color_scheme == ColorScheme::Dark || reduced_motion,
                ),
                (r"(prefers-color-scheme: d\61 rk)", color_scheme == ColorScheme::Dark),
            ] {
                let q = QueryList::parse(&tokenize(query));
                assert_eq!(q.invalid, 0, "{query}");
                assert!(!q.unknown, "{query}");
                assert_eq!(q.matches(env), expected, "{query}: {env:?}");
            }
        }
    }
    for query in [
        "(prefers-color-scheme:no-preference)",
        "(prefers-reduced-motion:none)",
        "(min-prefers-color-scheme:dark)",
        "(max-prefers-reduced-motion:reduce)",
        "(prefers-color-scheme = dark)",
        "(prefers-reduced-motion > 0)",
    ] {
        let q = QueryList::parse(&tokenize(&format!("not {query}")));
        assert!(q.unknown, "{query}");
        assert!(!q.matches((800.0, 600.0)), "{query}");
    }
    assert!(QueryList::parse(&tokenize("(prefers-color-scheme:light)")).matches((800.0, 600.0)));
    assert!(!QueryList::parse(&tokenize("(prefers-reduced-motion)")).matches((800.0, 600.0)));
}

#[test]
fn preference_cache_rebuilds_only_for_effective_changes() {
    let sheet = crate::style::parse_sheet(
        "@media (prefers-color-scheme:dark) { @media (prefers-reduced-motion) {div {width:10px}}}",
        crate::dom::SourceId(0),
        0,
        crate::style::Origin::Author,
        &mut crate::dom::Atoms::default(),
        &mut Vec::new(),
    );
    let sheets = [sheet];
    let mut env = Environment::from((800.0, 600.0));
    let mut index = crate::style::RuleIndex::new(&sheets, env);
    env.preferences.reduced_motion = true;
    assert!(
        !index.update_media(&sheets, env),
        "inactive parent masks nested preference"
    );
    env.preferences.color_scheme = ColorScheme::Dark;
    assert!(index.update_media(&sheets, env));
    assert!(!index.update_media(&sheets, env));
    env.preferences.reduced_motion = false;
    assert!(index.update_media(&sheets, env));
}
