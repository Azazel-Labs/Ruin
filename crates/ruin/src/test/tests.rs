use super::*;
use crate::document::PadButton;

const MENU: &str = r#"<html><head><style>
    body { margin: 0 } button { display: block; width: 200px; height: 40px }
    .cover { position: absolute; left: 0; top: 0; width: 300px; height: 300px; display: none }
    .cover.on { display: block }
</style></head><body>
    <h1>Pause</h1>
    <button id=resume>Resume</button>
    <button id=quit>Quit</button>
    <div class=cover id=cover></div>
</body></html>"#;

#[test]
fn clicks_through_real_input() {
    let mut page = Page::new(MENU);
    let resume = page.get(Role::Button, "Resume");
    page.click(resume);
    assert!(page.activated(resume));
    assert_eq!(page.focused(), Some(resume));
    let events = page.take_events();
    assert!(events.iter().any(|e| e.kind == EventKind::Activated));
    assert!(page.events().is_empty());
}

#[test]
#[should_panic(expected = "can't be pressed")]
fn a_covered_control_cant_be_clicked() {
    let mut page = Page::new(MENU);
    let cover = page.document().element_by_id("cover").unwrap();
    page.document_mut().set_class(cover, "on", true);
    page.settle();
    let quit = page.get(Role::Button, "Quit");
    page.click(quit);
}

#[test]
fn keys_and_pads_move_and_activate() {
    let mut page = Page::new(MENU);
    let (resume, quit) = (page.get(Role::Button, "Resume"), page.get(Role::Button, "Quit"));
    page.press("Tab");
    assert_eq!(page.focused(), Some(resume));
    page.press("Tab");
    assert_eq!(page.focused(), Some(quit));
    page.press("Enter");
    assert!(page.activated(quit));
    page.take_events();
    page.pad(PadButton::Up);
    assert_eq!(page.focused(), Some(resume));
    page.pad(PadButton::South);
    assert!(page.activated(resume));
}

#[test]
fn typing_and_snapshots() {
    let mut page = Page::new(r#"<body><label for=n>Name</label><input id=n><p>Hi <b>there</b></p></body>"#);
    let name = page.get_by_label("Name");
    page.click(name);
    page.type_text("Ada");
    assert!(page.edited(name));
    let p = page.document().tree().node(name).next_sibling().unwrap();
    assert_eq!(page.get_by_text("Hi there"), p);
    page.assert_snapshot(
        r#"
        - label "Name"
        - textbox "Name" [value="Ada"] [focused]
        - paragraph
          - text "Hi"
          - strong "there"
        "#,
    );
}

#[test]
#[should_panic(expected = "no button \"Nope\" on the page")]
fn a_missing_control_shows_the_page() {
    Page::new(MENU).get(Role::Button, "Nope");
}

#[test]
fn time_moves_transitions() {
    let mut page = Page::new(
        r#"<html><head><style>body { margin: 0; background: #fff } #b { width: 100px; height: 100px; background: #f00;
        opacity: 0; transition: opacity 1s linear } #b.on { opacity: 1 }</style></head>
        <body><div id=b></div></body></html>"#,
    )
    .with_size(200.0, 200.0);
    let b = page.document().element_by_id("b").unwrap();
    page.document_mut().set_class(b, "on", true);
    page.settle();
    page.advance(0.5);
    let image = page.render();
    assert_eq!((image.width, image.height), (200, 200));
    let at = |x: u32, y: u32| {
        let i = ((y * image.width + x) * 4) as usize;
        image.pixels[i..i + 4].to_vec()
    };
    let g = at(50, 50)[1];
    assert!((100..=155).contains(&g), "half way from white to red: {:?}", at(50, 50));
    page.advance(1.0);
    let image = page.render();
    let i = ((50 * image.width + 50) * 4) as usize;
    assert!(image.pixels[i + 1] < 10, "red at the end");
}
