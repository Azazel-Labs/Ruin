use super::*;

#[test]
fn logical_selectors_follow_ancestor_attributes_states_and_sibling_edits() {
    let mut doc = Document::from_html(
        "logical",
        r#"<body style='margin:0'><style>
        .item { display:block; height:20px; width:60px; color:blue; background:white }
        :not(:is(.off, [disabled])) > .row > :where(.item) { color:red }
        .row:is(:first-child, :last-child) > .item { padding:2px }
        :where(:is(#p, #other):hover) .item { width:90px }
        :not(:not(:active)) .item { background:#ddd }
        .item:where(:not(.off))::before { content:'before '; color:inherit }
        </style><div id='p'><div class='row' id='r1'><span class='item'>one</span></div>
        <div class='row'><span class='item'>two</span></div></div></body>"#,
    );
    let parent = doc.element_by_id("p").unwrap();
    let row = doc.element_by_id("r1").unwrap();
    let mut inserted = None;
    let mut cpu = crate::paint::cpu::Renderer::new();
    for action in 0..12 {
        let damage = step(&mut doc, |d| match action {
            1 => {
                d.set_attr(parent, "class", Some("off"));
            }
            2 => {
                d.set_attr(parent, "class", None);
            }
            3 => {
                d.set_attr(parent, "disabled", Some(""));
            }
            4 => {
                d.set_attr(parent, "disabled", None);
            }
            5 => {
                d.set_state(parent, ElementState::HOVER, true);
            }
            6 => {
                d.set_state(parent, ElementState::ACTIVE, true);
            }
            7 => {
                d.set_attr(parent, "id", Some("changed"));
            }
            8 => {
                inserted = Some(d.create_element(parent, Some(row), "div", &[("class", "row")]).unwrap());
            }
            9 => {
                d.remove(inserted.take().unwrap()).unwrap();
            }
            10 => {
                d.set_state(parent, ElementState::ACTIVE, false);
            }
            11 => {
                d.set_attr(parent, "id", Some("other"));
            }
            _ => {}
        });
        let frame = doc.current().unwrap().clone();
        let changed = match &damage {
            Damage::Paint(ranges) => Some(ranges.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        let live = cpu.render(&frame.display_list, doc.engine_mut(), changed).clone();
        assert_eq!(live, doc.render(&frame, 1.0), "action {action}");
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}

const COMPLEX_HTML: &str = r#"<head><style>
.item {width:30px;height:20px;color:blue;background:white}
:is(.on + .item) {width:70px} .item:not(:not([data-ready] ~ .item)) {height:30px}
:is(#lead:hover + .item)::before {content:'hover';color:red}
span:where(#lead:checked ~ .item span) {color:red}
:where(:is(#lead + .item) ~ .item) > span {font-size:22px}
:is(.on + .item):nth-child(3) {padding:2px}
.item:not(:not(.active > #lead + .item)) {background:red}
:is(#lead ~ .item:hover) + .item {border-width:2px;border-style:solid}
</style></head><body><main id='p'><div id='lead'></div>text<!--gap--><div id='b' class='item'><span>One</span></div><div id='c' class='item'><span>Two</span></div><div id='d' class='item'><span>Three</span></div></main><section id='q'><div class='item'><span>Outside</span></div></section></body>"#;

#[test]
fn complex_logical_mutations_and_splices_match_fresh_frames() {
    let mut d = Document::from_html("complex.html", COMPLEX_HTML);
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
fn complex_logical_rules_match_serial_and_worker_frames_after_updates() {
    let html = format!(
        "<style>:is(.on ~ .row) {{width:80px}} :where(.on + .row)::before {{content:'next'}} .row {{width:30px;height:12px}}</style><main><div id='lead'></div>{}</main>",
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
fn nested_adjacent_scope_does_not_restyle_every_following_sibling() {
    let mut d = Document::from_html(
        "scope.html",
        "<style>:is(.on + .row) + .row {color:red}</style><main><div id='a'></div>text<div id='b' class='row'></div><div id='c' class='row'></div><div id='d' class='row'></div></main>",
    );
    d.update(viewport());
    let a = d.element_by_id("a").unwrap();
    let b = d.element_by_id("b").unwrap();
    let c = d.element_by_id("c").unwrap();
    d.set_class(a, "on", true);
    assert_eq!(d.restyle.iter().map(|r| r.node).collect::<Vec<_>>(), [a, b, c]);
    assert!(d.restyle.iter().all(|r| !r.deep));
    step(&mut d, |_| {});
}
