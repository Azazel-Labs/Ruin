use super::*;

const HTML: &str = r#"<style>
.row {width:90px;height:20px;color:blue;background:white}
[hidden] {display:none}
.row:nth-child(odd of .eligible) {width:120px}
.row:nth-last-child(2 of .eligible) {height:30px}
.row:nth-child(2 of .eligible,.other) > span {color:red}
.row:nth-last-child(odd of :not([hidden])) {background:#fdd}
.row:nth-child(even of .on > .row) {padding:3px}
.row:nth-last-child(2 of .eligible + .row) span {font-size:19px}
.row:nth-child(2 of .eligible ~ .row)::before {content:'filtered';color:#606}
.row:nth-last-child(1 of :hover-by(2)) > span {background:#eee}
.row:nth-child(2 of [data-ready]) ~ .row {border-width:1px;border-style:solid}
.row:nth-last-child(1 of #renamed) + .row span {text-decoration:underline}
.row:nth-last-child(1 of :nth-child(odd of .eligible)) > span {font-weight:700}
</style><main id='p' class='on'><div id='a' class='row eligible'><span>A</span></div>text<!--gap--><div id='b' class='row'><span>B</span></div><div id='c' class='row eligible'><span>C</span></div><div id='d' class='row other'><span>D</span></div><div id='e' class='row eligible'><span>E</span></div></main><section id='q'><div class='row eligible'><span>Outside</span></div></section>"#;

#[test]
fn filtered_nth_live_membership_and_splices_match_fresh_frames() {
    let mut d = Document::from_html("filtered.html", HTML);
    let p = d.element_by_id("p").unwrap();
    let q = d.element_by_id("q").unwrap();
    let a = d.element_by_id("a").unwrap();
    let b = d.element_by_id("b").unwrap();
    let c = d.element_by_id("c").unwrap();
    let e = d.element_by_id("e").unwrap();
    let mut extra = None;
    for action in 0..24 {
        step(&mut d, |d| match action {
            1 => {
                d.set_class(b, "eligible", true);
            }
            2 => {
                d.set_class(a, "eligible", false);
            }
            3 => {
                d.set_attr(c, "hidden", Some(""));
            }
            4 => {
                d.set_attr(c, "hidden", None);
            }
            5 => {
                d.set_class(p, "on", false);
            }
            6 => {
                d.set_class(p, "on", true);
            }
            7 => {
                d.set_hovered(User::new(2).unwrap(), Some(e));
            }
            8 => {
                d.set_hovered(User::new(2).unwrap(), Some(b));
            }
            9 => {
                d.set_attr(a, "data-ready", Some(""));
                d.set_attr(c, "data-ready", Some(""));
            }
            10 => {
                d.set_attr(b, "data-ready", Some(""));
            }
            11 => {
                d.set_attr(c, "id", Some("renamed"));
            }
            12 => {
                extra = Some(
                    d.create_element(p, Some(b), "div", &[("class", "row eligible")])
                        .unwrap(),
                );
            }
            13 => {
                d.remove(extra.take().unwrap()).unwrap();
            }
            14 => {
                d.move_node(e, p, Some(b)).unwrap();
            }
            15 => {
                d.move_node(a, q, None).unwrap();
            }
            16 => {
                d.move_node(a, p, Some(c)).unwrap();
            }
            17 => {
                d.set_class(b, "eligible", false);
                d.set_class(e, "eligible", false);
            }
            18 => {
                d.set_attr(a, "data-ready", None);
                d.set_attr(b, "data-ready", None);
            }
            19 => {
                d.set_hovered(User::new(2).unwrap(), None);
            }
            20 => {
                d.remove(c).unwrap();
            }
            21 => {
                d.set_class(a, "eligible", true);
            }
            22 => {
                d.move_node(a, q, None).unwrap();
                d.set_class(b, "eligible", true);
            }
            23 => {
                d.set_attr(p, "class", Some("on"));
            }
            _ => {}
        });
        assert!(d.diagnostics().is_empty(), "action {action}: {:?}", d.diagnostics());
    }
}

#[test]
fn filtered_nth_restyles_only_the_relevant_sibling_directions() {
    for (selector, changed, expected, deep) in [
        (":nth-child(2 of .eligible)", "b", "bcd", false),
        (":nth-last-child(2 of .eligible)", "c", "abc", false),
        (":nth-last-child(2 of .eligible + .row) span", "b", "abc", true),
        (":nth-child(2 of .eligible) span", "b", "bcd", true),
    ] {
        let mut d = Document::from_html(
            "scope.html",
            &format!(
                "<style>{selector} {{color:red}}</style><main><div id='a' class='row'><span>A</span></div><div id='b' class='row'><span>B</span></div><div id='c' class='row'><span>C</span></div><div id='d' class='row'><span>D</span></div></main>"
            ),
        );
        d.update(viewport());
        let changed = d.element_by_id(changed).unwrap();
        d.set_class(changed, "eligible", true);
        let mut actual: Vec<_> = d.restyle.iter().map(|r| r.node).collect();
        actual.sort();
        let mut want: Vec<_> = expected
            .chars()
            .map(|id| d.element_by_id(&id.to_string()).unwrap())
            .collect();
        want.sort();
        assert_eq!(actual, want, "{selector}");
        assert!(d.restyle.iter().all(|r| r.deep == deep), "{selector}");
        step(&mut d, |_| {});
    }
}

#[test]
fn filtered_nth_frames_agree_on_serial_and_worker_pools() {
    let html = format!(
        "<style>.row {{width:30px;height:12px}} :nth-child(odd of .eligible) {{width:80px}} :nth-last-child(2 of .eligible) {{color:red}}</style><main>{}</main>",
        (0..800)
            .map(|i| format!("<div id='r{i}' class='row eligible'>Row</div>"))
            .collect::<String>()
    );
    let mut serial = Document::from_html("workers.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("workers.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for on in [true, false, true] {
        for d in [&mut serial, &mut workers] {
            let n = d.element_by_id("r400").unwrap();
            d.set_class(n, "eligible", on);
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
