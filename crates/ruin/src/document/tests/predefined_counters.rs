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
fn predefined_counters_match_browser_strings() {
    let mut d = Document::from_html("predefined.html", include_str!("data/predefined-counters-browser.html"));
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let mut failures = Vec::new();
    let mut count = 0;
    let differences: std::collections::BTreeMap<_, _> = include_str!("data/predefined-counters-differences.tsv")
        .lines()
        .map(|line| {
            let mut parts = line.split('\t');
            let key = parts.next().unwrap();
            let value = parts.next().unwrap();
            assert!(!parts.next().unwrap().is_empty());
            (key, value)
        })
        .collect();
    let mut different = 0;
    for line in include_str!("data/predefined-counters-browser.tsv").lines() {
        let (key, want) = line.split_once('\t').unwrap();
        let (id, pseudo) = key.split_once(':').unwrap();
        let want = if let Some(&standard) = differences.get(key) {
            assert_ne!(standard, want, "stale browser difference: {key}");
            different += 1;
            standard
        } else {
            want
        };
        let want = want.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
        let actual = text(&d, id, if pseudo == "marker" { 2 } else { 0 });
        if actual != want {
            failures.push(format!("{key}: {actual:?} != {want:?}"));
        }
        count += 1;
    }
    assert_eq!(count, 5066);
    assert_eq!(different, 322);
    assert_eq!(different, differences.len());
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn predefined_overrides_and_disclosure_direction_match_fresh_worker_frames() {
    let page = r#"<style>body{margin:0}li{list-style:lower-latin inside;counter-set:list-item 15}
li::before{content:counter(list-item,hebrew)'|'}
</style><body><li id="item">Text</li></body>"#;
    for pool in [Pool::serial(), Pool::new(crate::jobs::Scoped(4))] {
        let mut live = Document::from_html("predefined.html", page);
        live.set_jobs(pool.clone());
        for (css, direction, expected) in [
            ("", "ltr", "o. "),
            (
                "@counter-style lower-alpha{system:cyclic;symbols:X;suffix:'!'}",
                "ltr",
                "X!",
            ),
            (
                "@counter-style lower-alpha{system:cyclic;symbols:Y;suffix:'?'}",
                "rtl",
                "Y?",
            ),
            ("li{list-style-type:disclosure-closed}", "rtl", "◂ "),
            ("li{list-style-type:disclosure-closed}", "ltr", "▸ "),
            (
                "@counter-style arrow{system:extends disclosure-closed;suffix:')'}li{list-style-type:arrow}",
                "rtl",
                "◂)",
            ),
            ("li{list-style-type:ethiopic-numeric}", "rtl", "፲፭/ "),
            ("li{list-style-type:simp-chinese-formal}", "ltr", "壹拾伍、"),
            ("li{list-style-type:korean-hangul-formal}", "ltr", "일십오, "),
            ("", "ltr", "o. "),
        ] {
            step(&mut live, |d| {
                d.set_stylesheet("override.css", css);
                d.set_attr(d.element_by_id("item").unwrap(), "dir", Some(direction));
            });
            assert!(live.diagnostics().is_empty(), "{:?}", live.diagnostics());
            assert_eq!(text(&live, "item", 2), expected);
            assert_eq!(text(&live, "item", 0), "טו|");
            let mut fresh = Document::from_html("predefined.html", page);
            fresh.set_jobs(pool.clone());
            fresh.set_stylesheet("override.css", css);
            fresh.set_attr(fresh.element_by_id("item").unwrap(), "dir", Some(direction));
            assert_eq!(
                live.current().unwrap().display_list,
                fresh.frame(viewport()).display_list
            );
        }
    }
}

#[test]
fn predefined_alias_and_fallback_dependencies_remain_live_when_overridden() {
    let mut d = Document::from_html("overrides.html", include_str!("data/predefined-override-browser.html"));
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty());
    let browser = include_str!("data/predefined-override-browser.tsv");
    for (id, expected) in [
        ("lower-latin", "X!"),
        ("upper-armenian", "A?"),
        ("khmer", "C:"),
        ("cjk-ideographic", "T;"),
        ("cjk-heavenly-stem", "D、"),
    ] {
        assert_eq!(text(&d, id, 2), expected);
        let chrome = browser
            .lines()
            .find_map(|line| {
                let (key, value) = line.split_once('\t')?;
                (key == format!("{id}:marker")).then(|| value.strip_prefix('"').unwrap().strip_suffix('"').unwrap())
            })
            .unwrap();
        // Standard UA definitions participate in the same cascade graph. Chrome's built-in
        // aliases/fallbacks stay pinned to its original definitions in this captured test.
        assert_ne!(chrome, expected);
    }
}
