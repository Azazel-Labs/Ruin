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
fn symbols_match_captured_chrome_counter_and_marker_text() {
    let mut d = Document::from_html("symbols.html", include_str!("data/symbols-browser.html"));
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let mut count = 0;
    for line in include_str!("data/symbols-browser.tsv").lines() {
        let (key, expected) = line.split_once('\t').unwrap();
        let (id, pseudo) = key.split_once(':').unwrap();
        // Quotes preserve significant suffix spaces and empty representations in the fixture.
        let expected = expected.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
        assert_eq!(text(&d, id, if pseudo == "marker" { 2 } else { 0 }), expected, "{key}");
        count += 1;
    }
    assert_eq!(count, 200);
}

fn page(style: &str) -> String {
    format!(
        r#"<style>
body{{margin:0;padding:40px;counter-reset:n 3}}li{{font-size:18px;line-height:24px}}
ol ol{{counter-reset:n 3 list-item}}li{{counter-increment:n}}
li::before{{content:counters(n,"/",symbols(alphabetic "a" "b"))"|"}}
</style><body><ol reversed id="list" style="{style}"><li id="a">First<ol><li id="nested">Nested</li></ol></li><li id="b">Second</li></ol></body>"#
    )
}

#[test]
fn symbols_inherit_and_restyle_as_fresh_serial_and_worker_documents_do() {
    use crate::jobs::{Pool, Scoped};
    for pool in [Pool::serial(), Pool::new(Scoped(4))] {
        let mut d = Document::from_html("symbols.html", &page(""));
        d.set_jobs(pool.clone());
        let list = d.element_by_id("list").unwrap();
        for (style, first, second) in [
            ("list-style:symbols(cyclic 'X' 'Y') inside", "Y ", "X "),
            ("list-style:symbols(numeric '0' '1') outside", "10 ", "1 "),
            ("list-style:symbols(fixed 'Z') inside", "2 ", "Z "),
            ("list-style:symbols('z') outside", "zz ", "z "),
            ("list-style:symbols(cyclic '') inside", " ", " "),
            ("list-style:symbols(alphabetic 'AA' 'BB') inside", "BB ", "AA "),
            ("list-style:decimal outside", "2. ", "1. "),
        ] {
            step(&mut d, |d| {
                d.set_attr(list, "style", Some(style));
            });
            assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
            assert_eq!(text(&d, "a", 2), first);
            assert_eq!(text(&d, "b", 2), second);
            assert_eq!(text(&d, "a", 0), "ab|");
            assert_eq!(text(&d, "nested", 0), "ab/ab|");
            let mut fresh = Document::from_html("symbols.html", &page(style));
            fresh.set_jobs(pool.clone());
            assert_eq!(d.current().unwrap().display_list, fresh.frame(viewport()).display_list);
        }
    }
}

#[test]
fn symbols_variable_changes_and_generated_list_markers_share_styles() {
    let mut d = Document::from_html(
        "symbols.html",
        r#"<style>
main{--marks:cyclic 'A' 'B';counter-reset:n 3}
main::before{display:list-item;content:'row';list-style:symbols(var(--marks)) inside;counter-set:list-item 3}
main::after{content:counter(n,symbols(var(--marks)))}
</style><main id="root"></main>"#,
    );
    let root = d.element_by_id("root").unwrap();
    for (css, expected) in [
        ("", "A"),
        ("--marks:numeric '0' '1'", "11"),
        ("--marks:fixed 'Q'", "3"),
        ("--marks:symbolic ''", ""),
    ] {
        step(&mut d, |d| {
            d.set_attr(root, "style", Some(css));
        });
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
        let before = d.tree().generated(root)[0].unwrap();
        let marker = d.tree().generated(before)[2].unwrap();
        let actual: String = d
            .tree()
            .descendants(marker)
            .filter_map(|n| d.tree().get(n)?.text())
            .collect();
        assert_eq!(actual, format!("{expected} "));
        assert_eq!(text(&d, "root", 1), expected);
    }
}
