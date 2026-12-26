use super::*;
fn id(d: &Document, name: &str) -> NodeId {
    d.element_by_id(name).unwrap()
}
fn mark(d: &Document, name: &str, which: usize) -> String {
    let owner = id(d, name);
    d.tree().generated(owner)[which]
        .map(|n| {
            d.tree()
                .descendants(n)
                .filter_map(|n| d.tree().get(n).and_then(|n| n.text()))
                .collect::<String>()
        })
        .unwrap_or_default()
}
#[test]
fn quotation_depth_follows_document_order_hidden_boxes_and_containment() {
    let mut d = Document::from_html(
        "quotes.html",
        r#"<style>
body { quotes:'[' ']' '{' '}' }
.open::before {content:open-quote} .close::after {content:close-quote}
.quiet::before {content:no-open-quote} .quiet-close::after {content:no-close-quote}
.none {quotes:none} .contained {contain:style} .hide {display:none}
</style><body><span id="under" class="close"></span><q id="a">A<q id="b">B<q id="c">C</q></q></q>
<span class="quiet"></span><q id="d">D</q><span class="quiet-close"></span>
<div class="hide"><span class="open"></span></div><q id="e">E</q>
<div class="contained"><span class="open"></span></div><q id="f">F</q>
<div class="open"><div class="contained"><q id="g">G</q><span class="close"></span></div><q id="h">H</q></div>
<q id="i" class="none">I<q id="j" style="quotes: '(' ')'">J</q></q></body>"#,
    );
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    for (name, open, close) in [
        ("under", "", ""),
        ("a", "[", "]"),
        ("b", "{", "}"),
        ("c", "{", "}"),
        ("d", "{", "}"),
        ("e", "[", "]"),
        ("f", "[", "]"),
        ("g", "{", "}"),
        ("h", "{", "}"),
        ("i", "", ""),
        ("j", "(", ")"),
    ] {
        assert_eq!(mark(&d, name, 0), open, "before {name}");
        assert_eq!(mark(&d, name, 1), close, "after {name}");
    }
}
#[test]
fn language_and_attribute_changes_and_structural_edits_match_fresh_frames() {
    let mut d = Document::from_html(
        "quotes.html",
        r#"<style>
q::before{content:attr(data-prefix) open-quote} .dark{color:red}
</style><main id="p" lang="en"><q id="a" data-prefix='A'>Outer<q id="b">inner</q></q><q id="c">last</q></main><section id="other" lang="ja"></section>"#,
    );
    let p = id(&d, "p");
    let other = id(&d, "other");
    let a = id(&d, "a");
    let b = id(&d, "b");
    let c = id(&d, "c");
    for n in 0..11 {
        step(&mut d, |d| match n {
            1 => {
                d.set_attr(p, "lang", Some("de"));
            }
            2 => {
                d.set_attr(a, "data-prefix", Some("Changed"));
            }
            3 => {
                d.set_attr(a, "style", Some("quotes:'<' '>' '(' ')'"));
            }
            4 => {
                d.move_node(b, other, None).unwrap();
            }
            5 => {
                d.set_attr(b, "lang", Some("en-GB"));
            }
            6 => {
                d.set_attr(b, "lang", Some(""));
            }
            7 => {
                d.set_attr(a, "style", Some("display:none"));
            }
            8 => {
                d.set_attr(a, "style", None);
            }
            9 => {
                d.move_node(c, a, Some(d.tree().node(a).first_child().unwrap()))
                    .unwrap();
            }
            10 => {
                d.remove(c).unwrap();
            }
            _ => {}
        });
        match n {
            0 => assert_eq!(mark(&d, "b", 0), "‘"),
            1 => assert_eq!(mark(&d, "b", 0), "‚"),
            2 => assert_eq!(mark(&d, "a", 0), "Changed„"),
            3 => assert_eq!(mark(&d, "b", 0), "("),
            4 => assert_eq!(mark(&d, "b", 0), "「"),
            5 => assert_eq!(mark(&d, "b", 0), "“"),
            6 => assert_eq!(mark(&d, "b", 0), "“"),
            _ => {}
        }
    }
}
#[test]
fn unrelated_changes_reuse_the_sparse_quotation_program() {
    let mut html =
        String::from(r#"<style>.red{color:red}</style><div id="p"><q id="q">Quote</q></div><main id="list">"#);
    for _ in 0..2000 {
        html.push_str("<span>unrelated</span>");
    }
    html.push_str("</main>");
    let mut d = Document::from_html("quotes.html", &html);
    d.update(viewport());
    assert!(d.generated_context.visited < 10);
    let evaluations = d.generated_context.evaluations;
    let list = id(&d, "list");
    let q = id(&d, "q");
    d.set_class(list, "red", true);
    d.update(viewport());
    assert_eq!(d.generated_context.evaluations, evaluations);
    d.set_class(q, "red", true);
    d.update(viewport());
    assert_eq!(d.generated_context.evaluations, evaluations);
    assert_eq!(d.update(viewport()), Damage::None);
    let live = d.current().unwrap().display_list.clone();
    assert_eq!(live, d.frame(viewport()).display_list);
}
#[test]
fn inherited_quote_pairs_and_css_wide_resets() {
    let mut d = Document::from_html(
        "quotes.html",
        r#"<style>
@layer base,reset; @layer base{#a{quotes:'(' ')'}} @layer reset{#a{quotes:revert-layer}}
body{quotes:'[' ']'} #b{quotes:unset} #c{quotes:initial} #d{quotes:inherit} #e{quotes:revert}
</style><body><div><q id="a">A</q><q id="b">B</q><q id="c">C</q><q id="d">D</q><q id="e">E</q></div></body>"#,
    );
    step(&mut d, |_| {});
    for (name, open) in [("a", "("), ("b", "["), ("c", "“"), ("d", "["), ("e", "[")] {
        assert_eq!(mark(&d, name, 0), open, "{name}");
    }
}

#[test]
fn pseudo_scopes_visibility_and_content_changes_match_fresh_frames() {
    let mut d = Document::from_html(
        "quotes.html",
        r#"<style>
main { quotes: '[' ']' '{' '}' }
#lead::before { content:open-quote; contain:style }
#lead.hidden::before { visibility:hidden; contain:none }
#lead.off::before { display:none }
#lead.quiet::before { content:no-open-quote }
@media (min-width:900px) {main {quotes:'(' ')'}}
</style><main><span id="lead"></span><q id="a">A</q></main>"#,
    );
    step(&mut d, |_| {});
    // Containment scopes descendants, not the pseudo-element's own content tokens.
    // This also matches the captured Chrome generated text.
    assert_eq!(mark(&d, "a", 0), "{");
    let lead = id(&d, "lead");
    step(&mut d, |d| {
        d.set_class(lead, "hidden", true);
    });
    assert_eq!(mark(&d, "a", 0), "{");
    step(&mut d, |d| {
        d.set_class(lead, "off", true);
    });
    assert_eq!(mark(&d, "a", 0), "[");
    step(&mut d, |d| {
        d.set_class(lead, "off", false);
        d.set_class(lead, "quiet", true);
    });
    assert_eq!(mark(&d, "lead", 0), "");
    assert_eq!(mark(&d, "a", 0), "{");
    // An off-size fresh frame must not replace the live quotation cache.
    let mut aside = viewport();
    aside.width = 1000.;
    d.frame(aside);
    step(&mut d, |d| {
        d.set_attr(lead, "title", Some("unchanged quotes"));
    });
    assert_eq!(mark(&d, "a", 0), "{");
    let a = id(&d, "a");
    step(&mut d, |d| {
        d.remove(a).unwrap();
        d.remove(lead).unwrap();
    });
    d.update(viewport());
    assert!(d.generated_context.owners().is_empty());
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}
#[test]
fn quotation_program_matches_serial_and_worker_cascades() {
    let html = format!(
        r#"<style>main{{quotes:auto}} q:hover{{color:red}}</style><main id="root" lang="en">{}</main>"#,
        (0..800)
            .map(|i| format!(r#"<div><q>Row {i}<q>nested</q></q></div>"#))
            .collect::<String>()
    );
    let mut serial = Document::from_html("quotes.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("quotes.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for language in ["en", "de", "ja", ""] {
        for d in [&mut serial, &mut workers] {
            d.set_attr(id(d, "root"), "lang", Some(language));
            d.update(viewport());
            assert_eq!(
                d.current().unwrap().display_list.clone(),
                d.frame(viewport()).display_list
            );
        }
        assert_eq!(
            serial.current().unwrap().display_list,
            workers.current().unwrap().display_list
        );
    }
}
