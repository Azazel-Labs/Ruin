use super::*;
use crate::Session;
use crate::protocol::{Edit, Message, Target};

/// The bytes of `examples/<src>`, as the published playground serves them.
fn example(src: &str) -> Result<Vec<u8>, String> {
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(src);
    std::fs::read(file).map_err(|e| e.to_string())
}

/// `page` with every file it names, read from `examples/`: as it is once the browser has fetched them.
pub(crate) fn with_files(mut page: Page) -> Page {
    let mut files = SessionFiles::default();
    loop {
        let wanted = files.files_to_fetch(&mut page);
        if wanted.is_empty() {
            return page;
        }
        for src in wanted {
            files.fetched(&mut page, &src, example(&src));
        }
    }
}

fn load(s: &mut Session, html: &str) {
    let (name, html) = ("files.html".into(), html.into());
    s.message(&Message::Load { name, html }, 0.0);
}

fn page(s: &mut Session) -> &mut Page {
    s.page.as_mut().unwrap()
}

fn height_of(s: &mut Session, id: &str) -> f32 {
    let doc = &mut page(s).doc;
    doc.element_rect(doc.element_by_id(id).unwrap()).unwrap().h
}

/// The codes of the page's errors.
fn errors(s: &mut Session) -> Vec<&'static str> {
    let diagnostics = page(s).doc.diagnostics();
    let errors = diagnostics.iter().filter(|d| d.severity == ruin::Severity::Error);
    errors.map(|d| d.code).collect()
}

#[test]
fn a_page_is_shown_before_its_images_and_takes_each_as_it_comes() {
    let mut s = Session::new();
    let html = r#"<img id="a" src="hero-button.png"><img src="hero-button.png">
        <div style="background: url('moba-icons.webp#xywh=0,0,80,80')"></div>"#;
    load(&mut s, html);
    // Each file once, without its region, and only the first time it's asked.
    assert_eq!(s.files_to_fetch(), ["hero-button.png", "moba-icons.webp"]);
    assert!(s.files_to_fetch().is_empty());
    page(&mut s).update(320.0, 200.0, 0.0);
    assert_eq!(height_of(&mut s, "a"), 0.0);
    assert!(errors(&mut s).is_empty());

    s.file_fetched("hero-button.png", example("hero-button.png"));
    page(&mut s).update(320.0, 200.0, 0.1);
    assert!(height_of(&mut s, "a") > 0.0);
    // One nobody asked for changes nothing.
    s.file_fetched("other.png", example("hero-button.png"));
    assert!(s.files_to_fetch().is_empty());

    // The page loaded again (an edit in the playground) has what came from its first frame; what's still on its way is
    // asked for again.
    load(&mut s, &format!("{html}<p>more</p>"));
    assert_eq!(s.files_to_fetch(), ["moba-icons.webp"]);
    page(&mut s).update(320.0, 200.0, 0.0);
    assert!(height_of(&mut s, "a") > 0.0);
    // A page that doesn't name it lets it go.
    load(&mut s, "<p>none</p>");
    load(&mut s, html);
    assert_eq!(s.files_to_fetch(), ["hero-button.png", "moba-icons.webp"]);
}

#[test]
fn a_file_that_cant_be_had_or_read_is_an_error_where_its_named() {
    let mut s = Session::new();
    load(
        &mut s,
        r#"<img src="gone.png"><img src="broken.png"><lottie src="gone.json"></lottie><lottie src="broken.json"></lottie>"#,
    );
    let mut wanted = s.files_to_fetch();
    wanted.sort();
    assert_eq!(wanted, ["broken.json", "broken.png", "gone.json", "gone.png"]);
    for src in ["gone.png", "gone.json"] {
        s.file_fetched(src, Err("there's no such file".into()));
    }
    for src in ["broken.png", "broken.json"] {
        s.file_fetched(src, Ok(b"not one".to_vec()));
    }
    let mut found = errors(&mut s);
    found.sort_unstable();
    assert_eq!(
        found,
        [
            "missing-animation",
            "missing-animation",
            "missing-image",
            "missing-image"
        ]
    );
    let json = page(&mut s).diagnostics_json();
    assert!(
        json.contains("can't load the image `gone.png`: there's no such file"),
        "{json}"
    );
    // It isn't asked for over and over.
    assert!(s.files_to_fetch().is_empty());
}

#[test]
fn style_sheets_come_together_and_bring_their_own_files() {
    let mut s = Session::new();
    load(
        &mut s,
        r#"<link rel="stylesheet" href="one.css"><link rel="stylesheet" href="two.css"><div id="box"></div>"#,
    );
    assert_eq!(s.files_to_fetch(), ["one.css", "two.css"]);
    // The second first: neither is used until both are here, and then in the page's order.
    let two = "#box { height: 20px; background: url(hero-button.png) }";
    s.file_fetched("two.css", Ok(two.into()));
    page(&mut s).update(320.0, 200.0, 0.0);
    assert_eq!(height_of(&mut s, "box"), 0.0);
    assert!(s.files_to_fetch().is_empty());
    s.file_fetched("one.css", Ok("#box { height: 10px }".into()));
    page(&mut s).update(320.0, 200.0, 0.1);
    assert_eq!(height_of(&mut s, "box"), 20.0);
    assert_eq!(s.files_to_fetch(), ["hero-button.png"]);
    assert!(errors(&mut s).is_empty());
}

#[test]
fn a_font_that_cant_be_had_leaves_the_next_to_fetch() {
    let mut s = Session::new();
    load(
        &mut s,
        "<style>@font-face { font-family: Face; src: url(a.woff2), url(b.ttf) } p { font-family: Face }</style><p>text</p>",
    );
    assert_eq!(s.files_to_fetch(), ["a.woff2"]);
    s.file_fetched("a.woff2", Err("404".into()));
    assert!(errors(&mut s).is_empty());
    assert_eq!(s.files_to_fetch(), ["b.ttf"]);
    s.file_fetched("b.ttf", Ok(ruin::text::INTER.to_vec()));
    assert!(errors(&mut s).is_empty());
    assert!(s.files_to_fetch().is_empty());
}

#[test]
fn an_edit_that_names_a_new_image_has_it_fetched() {
    let mut s = Session::new();
    load(&mut s, r#"<div id="list"></div>"#);
    page(&mut s).update(320.0, 200.0, 0.0);
    assert!(s.files_to_fetch().is_empty());
    let edit = Edit::Insert {
        parent: Target::Id("list".into()),
        html: r#"<img src="hero-button.png">"#.into(),
    };
    assert_eq!(s.message(&Message::Edit { seq: 0, edit }, 0.5), None);
    page(&mut s).update(320.0, 200.0, 0.5);
    assert_eq!(s.files_to_fetch(), ["hero-button.png"]);
}
