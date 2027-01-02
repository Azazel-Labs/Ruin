use super::*;

const HTML: &str = r#"<head><style>
.item {width:30px;height:20px;color:blue;background:white}
.on + .item {width:70px} [data-ready] ~ .item {height:30px}
#lead:hover + .item::before {content:'hover';color:red}
#lead:checked ~ .item span {color:red}
#lead + .item ~ .item > span {font-size:22px}
.on + .item:nth-child(3) {padding:2px}
.active > #lead + .item {background:red}
#lead ~ .item:hover + .item {border-width:2px;border-style:solid}
</style></head><body><main id='p'><div id='lead'></div>text<!--gap--><div id='b' class='item'><span>One</span></div><div id='c' class='item'><span>Two</span></div><div id='d' class='item'><span>Three</span></div></main><section id='q'><div class='item'><span>Outside</span></div></section></body>"#;

#[test]
fn sibling_mutations_and_splices_match_fresh_frames() {
    let mut d = Document::from_html("siblings.html", HTML);
    let p = d.element_by_id("p").unwrap();
    let q = d.element_by_id("q").unwrap();
    let a = d.element_by_id("lead").unwrap();
    let b = d.element_by_id("b").unwrap();
    let c = d.element_by_id("c").unwrap();
    let mut extra = None;
    for action in 0..18 {
        step(&mut d, |d| match action {
            1 => {
                d.set_class(a, "on", true);
            }
            2 => {
                d.set_attr(a, "data-ready", Some(""));
            }
            3 => {
                d.set_state(a, ElementState::HOVER, true);
            }
            4 => {
                d.set_state(a, ElementState::CHECKED, true);
            }
            5 => {
                d.set_class(p, "active", true);
            }
            6 => {
                d.set_state(b, ElementState::HOVER, true);
            }
            7 => {
                extra = Some(d.create_element(p, Some(b), "div", &[]).unwrap());
            }
            8 => {
                d.remove(extra.take().unwrap()).unwrap();
            }
            9 => {
                d.move_node(c, p, Some(b)).unwrap();
            }
            10 => {
                d.move_node(a, q, None).unwrap();
            }
            11 => {
                d.move_node(a, p, Some(c)).unwrap();
            }
            12 => {
                d.set_attr(a, "id", Some("other"));
            }
            13 => {
                d.set_attr(a, "id", Some("lead"));
            }
            14 => {
                d.set_attr(a, "data-ready", None);
            }
            15 => {
                d.set_class(a, "on", false);
            }
            16 => {
                d.remove(a).unwrap();
            }
            17 => {
                d.create_text(p, Some(c), "text").unwrap();
            }
            _ => {}
        });
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    }
}

#[test]
fn adjacent_invalidation_stops_after_the_required_element_siblings() {
    let mut d = Document::from_html(
        "scope.html",
        "<style>.on + .row + .row {color:red}</style><main><div id='a'></div>text<div id='b' class='row'></div><div id='c' class='row'></div><div id='d' class='row'></div></main>",
    );
    d.update(viewport());
    let a = d.element_by_id("a").unwrap();
    let b = d.element_by_id("b").unwrap();
    let c = d.element_by_id("c").unwrap();
    d.set_class(a, "on", true);
    assert_eq!(d.restyle.iter().map(|r| r.node).collect::<Vec<_>>(), [a, b, c]);
    assert!(d.restyle.iter().all(|r| !r.deep));
    step(&mut d, |_| {});
    d.set_class(a, "unrelated", true);
    assert_eq!(d.restyle.len(), 1);
    step(&mut d, |_| {});
}

#[test]
fn sibling_rules_match_serial_and_worker_frames_after_updates() {
    let html = format!(
        "<style>.on ~ .row {{width:80px}} .on + .row::before {{content:'next'}} .row {{width:30px;height:12px}}</style><main><div id='lead'></div>{}</main>",
        "<div class='row'>Row</div>".repeat(800)
    );
    let mut serial = Document::from_html("workers.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("workers.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for on in [false, true, false] {
        for d in [&mut serial, &mut workers] {
            let a = d.element_by_id("lead").unwrap();
            d.set_class(a, "on", on);
            d.update(viewport());
        }
        assert_eq!(
            serial.current().unwrap().display_list,
            workers.current().unwrap().display_list
        );
        assert_eq!(
            workers.current().unwrap().display_list.clone(),
            workers.frame(viewport()).display_list
        );
    }
}

#[test]
fn several_mutations_before_update_do_not_reuse_old_sibling_results() {
    let mut d = Document::from_html("queued.html", HTML);
    step(&mut d, |_| {});
    let a = d.element_by_id("lead").unwrap();
    let b = d.element_by_id("b").unwrap();
    let c = d.element_by_id("c").unwrap();
    let q = d.element_by_id("q").unwrap();
    step(&mut d, |d| {
        d.set_class(a, "on", true);
        d.set_state(a, ElementState::CHECKED, true);
        d.remove(b).unwrap();
        d.move_node(c, q, None).unwrap();
        d.set_class(a, "on", false);
    });
    step(&mut d, |d| {
        d.set_class(a, "on", true);
    });
}

#[test]
fn root_level_sibling_splices_restyle_descendant_subjects() {
    let mut d = Document::from_html(
        "roots.html",
        "<style>#lead + section span {color:red}</style><div id='lead'></div><section><span>Target</span></section>",
    );
    let a = d.element_by_id("lead").unwrap();
    step(&mut d, |_| {});
    step(&mut d, |d| {
        d.remove(a).unwrap();
    });
}
