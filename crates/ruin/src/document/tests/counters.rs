use super::*;
fn id(d: &Document, name: &str) -> NodeId {
    d.element_by_id(name).unwrap()
}
fn mark(d: &Document, name: &str, which: usize) -> String {
    d.tree().generated(id(d, name))[which]
        .map(|n| {
            d.tree()
                .descendants(n)
                .filter_map(|n| d.tree().get(n).and_then(|n| n.text()))
                .collect()
        })
        .unwrap_or_default()
}
#[test]
fn counters_match_captured_chrome_generated_text() {
    let mut d = Document::from_html("counters.html", include_str!("data/counters-browser.html"));
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    for line in include_str!("data/counters-browser.tsv").lines() {
        let (key, want) = line.split_once('\t').unwrap();
        let (name, pseudo) = key.split_once(':').unwrap();
        // What comes after a sibling's reset goes on from it, as CSS 2's tests and the newest draft of css-lists-3 have it:
        // Chrome goes back to the parent's counter.
        let want = match key {
            "flat-four:before" => "3.12:12",
            "flat-four:after" => "/3.12",
            "duplicates-next:before" => "0.9:9",
            "duplicates-next:after" => "/0.9",
            _ => want,
        };
        assert_eq!(mark(&d, name, usize::from(pseudo == "after")), want, "{key}");
    }
    assert_eq!(mark(&d, "hidden", 0), "");
    assert_eq!(mark(&d, "empty", 0), "");
    assert_eq!(mark(&d, "absent", 0), "");
}
#[test]
fn reversed_counter_starts_include_nested_increments_and_stop_at_a_set() {
    let mut d = Document::from_html(
        "counters.html",
        r#"<style>
.group {counter-reset:reversed(n)} .down{counter-increment:n -1}
.view::before {content:counter(n)} .view::after{content:counter(n)}
</style><section class="group" id="root"><div class="down view" id="a">A</div><div class="down view" id="b">B<span class="down view" id="c">C</span></div><div class="down view" id="d">D</div></section>
<section class="group"><div class="view" id="set-a" style="counter-increment:n -2">A</div><div class="view" id="set-b" style="counter-increment:n -3;counter-set:n 10">B</div><div class="down view" id="set-c">C</div></section>
<section style="counter-reset:reversed(n) 8"><div class="down view" id="explicit">A</div><div class="view" id="positive" style="counter-increment:n">B</div></section>"#,
    );
    step(&mut d, |_| {});
    for (name, before, after) in [
        ("a", "4", "4"),
        ("b", "3", "2"),
        ("c", "2", "2"),
        ("d", "1", "1"),
        ("set-a", "13", "13"),
        ("set-b", "10", "10"),
        ("set-c", "9", "9"),
        ("explicit", "7", "7"),
        ("positive", "8", "8"),
    ] {
        assert_eq!(mark(&d, name, 0), before, "{name}");
        assert_eq!(mark(&d, name, 1), after, "{name}");
    }
    let c = id(&d, "c");
    let a = id(&d, "a");
    let root = id(&d, "root");
    step(&mut d, |d| {
        d.remove(c).unwrap();
    });
    assert_eq!(mark(&d, "a", 0), "3");
    step(&mut d, |d| {
        d.set_attr(a, "style", Some("counter-increment:n -3"));
    });
    assert_eq!(mark(&d, "a", 0), "3");
    step(&mut d, |d| {
        d.set_attr(root, "style", Some("counter-reset:reversed(n) 40"));
    });
    assert_eq!(mark(&d, "a", 0), "37");
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}
#[test]
fn counter_mutations_reparent_insert_hide_and_reset_as_fresh_frames_do() {
    let mut d = Document::from_html(
        "counters.html",
        r#"<style>
main{counter-reset:n} .inc{counter-increment:n} .view::before{content:attr(title) counters(n,'.')}
</style><main id="root"><div class="inc view" id="a">A</div><div class="inc view" id="b">B</div><section id="other" style="counter-reset:n 20"><div class="inc view" id="c">C</div></section></main>"#,
    );
    let root = id(&d, "root");
    let a = id(&d, "a");
    let b = id(&d, "b");
    let c = id(&d, "c");
    let other = id(&d, "other");
    for n in 0..12 {
        step(&mut d, |d| match n {
            1 => {
                d.set_attr(a, "style", Some("counter-increment:n 4"));
            }
            2 => {
                d.set_attr(b, "style", Some("counter-set:n 10"));
            }
            3 => {
                d.set_attr(b, "title", Some("Number "));
            }
            4 => {
                d.move_node(b, other, Some(c)).unwrap();
            }
            5 => {
                d.set_attr(other, "style", Some("contain:style"));
            }
            6 => {
                d.set_attr(a, "style", Some("display:none"));
            }
            7 => {
                d.set_attr(a, "style", Some("visibility:hidden;counter-increment:n -2"));
            }
            8 => {
                d.set_attr(root, "style", Some("counter-reset:n 100"));
            }
            9 => {
                let new = d.create_element(root, Some(other), "div", &[]).unwrap();
                d.set_attr(new, "class", Some("inc view"));
                d.set_attr(new, "id", Some("new"));
                d.create_text(new, None, "New").unwrap();
            }
            10 => {
                d.remove(other).unwrap();
            }
            11 => {
                d.set_attr(root, "style", Some("counter-reset:none"));
            }
            _ => {}
        });
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}
/// What the docs and the changelog say of headings numbered with one counter: a heading after a `div` that resets it goes on
/// from that `div`'s count, and an element around the two, or a second counter, ends it.
#[test]
fn a_heading_after_a_sibling_that_resets_its_counter_goes_on_from_there() {
    let all = |css: &str, body: &str| {
        let html = format!("<style>{css}</style><main>{body}</main>");
        let mut d = Document::from_html("sections.html", &html);
        step(&mut d, |_| {});
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
        ["a", "b", "c", "d", "e", "f"].map(|n| mark(&d, n, 0)).join(" ")
    };
    let one = "main,.sub{counter-reset:s} h2,h3{counter-increment:s} h2::before,h3::before{content:counters(s,'.')}";
    let flat = "<h2 id='a'>A</h2><div class='sub'><h3 id='b'>a</h3><h3 id='c'>b</h3></div>\
        <h2 id='d'>B</h2><div class='sub'><h3 id='e'>a</h3></div><h2 id='f'>C</h2>";
    assert_eq!(all(one, flat), "1 1.1 1.2 1.3 1.1 1.2");
    let grouped = "<section><h2 id='a'>A</h2><div class='sub'><h3 id='b'>a</h3><h3 id='c'>b</h3></div></section>\
        <section><h2 id='d'>B</h2><div class='sub'><h3 id='e'>a</h3></div></section><section><h2 id='f'>C</h2></section>";
    assert_eq!(all(one, grouped), "1 1.1 1.2 2 2.1 3");
    let two = "main{counter-reset:s} .sub{counter-reset:t} h2{counter-increment:s} h3{counter-increment:t}\
        h2::before{content:counter(s)} h3::before{content:counter(s)'.'counter(t)}";
    assert_eq!(all(two, flat), "1 1.1 1.2 2 2.1 3");
}
#[test]
fn counter_changes_are_not_inherited_except_by_explicit_css_wide_values() {
    let mut d = Document::from_html(
        "counters.html",
        r#"<style>
@layer base,reset; @layer base{#a{counter-set:n 4}} @layer reset{#a{counter-set:revert-layer}}
main{counter-reset:n;counter-increment:n 2} .view::before{content:counters(n,'.')}
#b{counter-increment:inherit} #c{counter-increment:unset} #d{counter-reset:inherit}
</style><main><div class="view" id="a">A</div><div class="view" id="b">B</div><div class="view" id="c">C</div><div class="view" id="d">D</div><div class="view" id="e">E</div></main>"#,
    );
    step(&mut d, |_| {});
    for (name, want) in [("a", "4"), ("b", "6"), ("c", "6"), ("d", "6.0"), ("e", "6.0")] {
        assert_eq!(mark(&d, name, 0), want, "{name}");
    }
}
#[test]
fn counter_program_stays_sparse_and_matches_worker_cascades() {
    let html = format!(
        r#"<style>.red{{color:red}}main{{counter-reset:n}} .row{{counter-increment:n}} .row::before{{content:counter(n)}}</style><main id="root"><div class="row" id="row">Row</div></main><section id="unrelated">{}</section>"#,
        "<span>Unrelated</span>".repeat(2000)
    );
    let mut d = Document::from_html("counters.html", &html);
    d.update(viewport());
    assert!(d.generated_context.visited < 10);
    let evaluations = d.generated_context.evaluations;
    let other = id(&d, "unrelated");
    d.set_class(other, "red", true);
    d.update(viewport());
    assert_eq!(d.generated_context.evaluations, evaluations);
    let row = id(&d, "row");
    d.set_class(row, "red", true);
    d.update(viewport());
    assert_eq!(d.generated_context.evaluations, evaluations);
    let html = format!(
        r#"<style>main{{counter-reset:n}} .row{{counter-increment:n}} .row::before{{content:counter(n)}}</style><main id="root">{}</main>"#,
        r#"<div class="row">Row</div>"#.repeat(800)
    );
    let mut serial = Document::from_html("counters.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("counters.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for reset in ["n 0", "n 100", "reversed(n)", "n -40"] {
        for d in [&mut serial, &mut workers] {
            d.set_attr(id(d, "root"), "style", Some(&format!("counter-reset:{reset}")));
            step(d, |_| {});
        }
        assert_eq!(
            serial.current().unwrap().display_list,
            workers.current().unwrap().display_list
        );
    }
}

#[test]
fn counter_content_returns_after_an_aside_frame_suppresses_every_pseudo() {
    let mut d = Document::from_html(
        "counters.html",
        r#"<style>
main{counter-reset:n}.row{counter-increment:n}.row::before{content:counter(n)}
@media (min-width:900px){.row::before{content:none}}
</style><main><div class="row" id="row">Row</div></main>"#,
    );
    d.update(viewport());
    assert_eq!(mark(&d, "row", 0), "1");
    let mut aside = viewport();
    aside.width = 1000.;
    d.frame(aside);
    assert_eq!(mark(&d, "row", 0), "");
    d.update(viewport());
    assert_eq!(mark(&d, "row", 0), "1");
    assert_eq!(
        d.current().unwrap().display_list.clone(),
        d.frame(viewport()).display_list
    );
}
