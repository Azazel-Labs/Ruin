use super::*;
fn text(d: &Document, id: &str, slot: usize) -> String {
    d.tree().generated(d.element_by_id(id).unwrap())[slot]
        .map(|n| {
            d.tree()
                .descendants(n)
                .filter_map(|n| d.tree().get(n)?.text())
                .collect()
        })
        .unwrap_or_default()
}
#[test]
fn named_counters_match_captured_chrome_representations_and_marker_punctuation() {
    let mut d = Document::from_html("named.html", include_str!("data/named-counters-browser.html"));
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let mut failures = Vec::new();
    let mut count = 0;
    for line in include_str!("data/named-counters-browser.tsv").lines() {
        let (key, want) = line.split_once('\t').unwrap();
        let (id, pseudo) = key.split_once(':').unwrap();
        let browser = want.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
        // Chrome caps repetitions even for an empty symbol at extreme values. Ruin bounds
        // emitted code points, as the standard permits, and emits the empty representation.
        let want = match key {
            "s21-11:marker" => "-. ",
            "s21-11:before" => "-",
            "s21-12:marker" => ". ",
            "s21-12:before" => "",
            _ => browser,
        };
        let actual = text(&d, id, if pseudo == "marker" { 2 } else { 0 });
        if actual != want {
            failures.push(format!("{key}: {actual:?} != {want:?}"));
        }
        count += 1;
    }
    assert_eq!(count, 590);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
const PAGE: &str = r#"<style>
body{margin:0;padding:40px;font-size:18px;line-height:24px}ol{list-style:marks inside}
li::before{content:counter(list-item,marks)'|'}
main::before{display:list-item;list-style:marks inside;content:'generated';counter-set:list-item 3}
</style><body><ol><li id="item">One</li><li>Two</li></ol><main id="generated"></main></body>"#;
#[test]
fn named_counter_replacements_and_dependencies_match_independent_serial_and_worker_frames() {
    use crate::jobs::{Pool, Scoped};
    for pool in [Pool::serial(), Pool::new(Scoped(4))] {
        let mut live = Document::from_html("named.html", PAGE);
        live.set_jobs(pool.clone());
        for (css, expected) in [
            ("", "1. "),
            (
                "@counter-style marks{system:cyclic;symbols:X;prefix:'[';suffix:']'}",
                "[X]",
            ),
            (
                "@counter-style marks{system:extends base;suffix:'!'}@counter-style base{system:numeric;symbols:Z O}",
                "O!",
            ),
            (
                "@counter-style marks{system:extends base;suffix:'!'}@counter-style base{system:numeric;symbols:A B}",
                "B!",
            ),
            (
                "@counter-style marks{system:fixed 4;symbols:X;fallback:base;prefix:'(';suffix:')'}@counter-style base{system:cyclic;symbols:F}",
                "(F)",
            ),
            (
                "@counter-style marks{system:cyclic;symbols:'';prefix:'<';suffix:'>'}",
                "<>",
            ),
            ("", "1. "),
        ] {
            step(&mut live, |d| d.set_stylesheet("counters.css", css));
            assert!(live.diagnostics().is_empty(), "{:?}", live.diagnostics());
            assert_eq!(text(&live, "item", 2), expected);
            let mut fresh = Document::from_html("named.html", PAGE);
            fresh.set_jobs(pool.clone());
            fresh.set_stylesheet("counters.css", css);
            assert_eq!(
                live.current().unwrap().display_list,
                fresh.frame(viewport()).display_list
            );
        }
    }
}
#[test]
fn counter_rule_cascade_uses_origins_layers_media_and_whole_rule_replacement() {
    let mut d = Document::from_html("named.html", PAGE);
    d.set_stylesheet_with_origin(
        "user",
        "@counter-style marks{system:cyclic;symbols:U;prefix:'user';suffix:'!'}",
        Origin::User,
    );
    d.set_stylesheet("order", "@layer first, second;");
    d.set_stylesheet(
        "rules",
        r#"
@layer first{@counter-style marks{system:cyclic;symbols:A;prefix:'first';suffix:'!'}}
@layer second{@counter-style marks{system:cyclic;symbols:B}}
@media (width < 600px){@counter-style marks{system:cyclic;symbols:C;suffix:')'}}
@supports (list-style-type:whatever){@media (width < 400px){@counter-style marks{system:cyclic;symbols:D}}}
"#,
    );
    for (width, want) in [(800.0, "B. "), (500.0, "C)"), (300.0, "D. "), (800.0, "B. ")] {
        let vp = Viewport { width, ..viewport() };
        d.update(vp);
        assert_eq!(text(&d, "item", 2), want);
        assert_eq!(d.current().unwrap().display_list.clone(), d.frame(vp).display_list);
    }
    step(&mut d, |d| d.set_stylesheet("order", "@layer second, first;"));
    assert_eq!(text(&d, "item", 2), "firstA!");
    step(&mut d, |d| d.set_stylesheet("rules", ""));
    assert_eq!(text(&d, "item", 2), "userU!");
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn stylesheet_owner_conditions_refresh_named_counters_without_declaration_changes() {
    let mut d = Document::from_html(
        "named.html",
        r#"<style>li{list-style:marks inside}</style>
<style id="rules" media="(width > 600px)">@counter-style marks{system:cyclic;symbols:X}</style>
<ol><li id="item">Row</li></ol>"#,
    );
    let rules = d.element_by_id("rules").unwrap();
    for (media, want) in [("(width > 600px)", "X. "), ("print", "1. "), ("all", "X. ")] {
        step(&mut d, |d| {
            d.set_attr(rules, "media", Some(media));
        });
        assert_eq!(text(&d, "item", 2), want);
        let item = d.element_by_id("item").unwrap();
        let crate::style::lists::Type::Counter(style) = &d.current().unwrap().styles.get(item).unwrap().list_style_type
        else {
            panic!()
        };
        assert_eq!(style.name(), Some("marks"));
    }
    assert!(d.diagnostics().is_empty());
}
