use super::*;

const HTML: &str = "<style>#c {width:10px;height:10px} #c:hover {height:30px} @media (pointer:coarse) {#c {width:20px}} @media (any-pointer:fine) {#c {width:30px}} @media (pointer:coarse) and (any-pointer:fine) {#c {width:40px}} @media (resolution >= 2dppx) {#c {width:60px}} @media (any-hover:none) {#c::before {content:'Touch'}}</style><div id='c'></div>";

fn check(d: &mut Document, width: f32) {
    d.update(viewport());
    assert_eq!(d.element_rect(d.element_by_id("c").unwrap()).unwrap().w, width);
    let live = d.current().unwrap().display_list.clone();
    let boxes: Vec<_> = d
        .current()
        .unwrap()
        .layout
        .boxes
        .iter()
        .map(|b| (b.node, b.rect))
        .collect();
    let fresh = d.frame(viewport());
    assert_eq!(live, fresh.display_list);
    assert_eq!(
        boxes,
        fresh.layout.boxes.iter().map(|b| (b.node, b.rect)).collect::<Vec<_>>()
    );
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn pointer_capabilities_resolution_and_actual_hover_remain_independent() {
    let mut d = Document::from_html("devices.html", HTML);
    check(&mut d, 10.0);
    let input = MediaInput {
        pointer: PointerAccuracy::Coarse,
        hover: false,
        any_coarse: true,
        any_fine: true,
        any_hover: true,
    };
    d.set_media_input(input);
    check(&mut d, 40.0);
    let c = d.element_by_id("c").unwrap();
    d.set_hovered(User::FIRST, Some(c));
    check(&mut d, 40.0);
    assert_eq!(
        d.element_rect(c).unwrap().h,
        30.0,
        "hover:none does not prevent an actual :hover state"
    );
    assert_eq!(d.media_input(), input, "interaction does not replace host capabilities");
    d.set_media_resolution(MediaResolution::dppx(2.0).unwrap());
    check(&mut d, 60.0);
    d.set_media_resolution(MediaResolution::dppx(3.0).unwrap());
    assert_eq!(d.update(viewport()), Damage::None, "same effective query mask");
    let mut reload = Document::from_html("devices.html", HTML);
    reload.keep_state_from(&d);
    assert_eq!(reload.media_input(), input);
    assert_eq!(reload.media_resolution(), d.media_resolution());
    check(&mut reload, 60.0);
    d.set_media_resolution(MediaResolution::default());
    check(&mut d, 40.0);
    d.set_media_input(MediaInput::default());
    check(&mut d, 10.0);
}

#[test]
fn device_conditions_gate_sheets_and_keyframes() {
    let mut d = Document::from_html(
        "gates.html",
        "<style>#c {width:20px;height:10px;animation:fade 2s infinite}</style><style media='(resolution >= 2x) and (any-pointer:fine)'>#c {width:40px} @keyframes fade {from {opacity:.2} to {opacity:1}}</style><div id='c'></div>",
    );
    check(&mut d, 20.0);
    assert!(d.transitions().is_empty());
    d.set_media_resolution(MediaResolution::dppx(2.0).unwrap());
    check(&mut d, 20.0);
    d.set_media_input(MediaInput {
        any_fine: true,
        ..MediaInput::default()
    });
    check(&mut d, 40.0);
    assert_eq!(d.transitions().len(), 1);
    d.set_media_input(MediaInput::default());
    check(&mut d, 20.0);
    assert!(d.transitions().is_empty());
}

#[test]
fn device_changes_match_serial_and_worker_frames() {
    let html = format!(
        "<style>.row {{width:30px}} @media (any-pointer:coarse) and (resolution > 1x) {{.row {{width:80px}} .row::before {{content:'Touch'}}}}</style>{}",
        "<div class='row'>Device</div>".repeat(800)
    );
    let mut serial = Document::from_html("workers.html", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("workers.html", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for (coarse, ratio) in [(false, 1.0), (true, 2.0), (true, 1.0), (false, 3.0)] {
        for d in [&mut serial, &mut workers] {
            d.set_media_input(MediaInput {
                any_coarse: coarse,
                ..MediaInput::default()
            });
            d.set_media_resolution(MediaResolution::dppx(ratio).unwrap());
            d.update(viewport());
        }
        let live = workers.current().unwrap().display_list.clone();
        assert_eq!(live, serial.current().unwrap().display_list);
        assert_eq!(live, workers.frame(viewport()).display_list);
    }
}
