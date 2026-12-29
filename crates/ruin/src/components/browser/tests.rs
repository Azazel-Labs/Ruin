use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::document::{Button, Input, Pointer, Severity, User, Viewport};

use super::*;

mod old_names;
mod web_bars;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

/// A made-up site: its files by address, and every address fetched, in order.
#[derive(Clone, Default)]
struct Site {
    files: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    fetched: Arc<Mutex<Vec<String>>>,
}

impl Site {
    fn with(files: &[(&str, &str)]) -> Site {
        let site = Site::default();
        for (url, text) in files {
            site.put(url, text.as_bytes());
        }
        site
    }

    fn put(&self, url: &str, bytes: &[u8]) {
        self.files.lock().unwrap().insert(url.into(), bytes.to_vec());
    }

    fn fetched(&self) -> Vec<String> {
        self.fetched.lock().unwrap().clone()
    }

    fn browser(&self) -> Browser {
        let site = self.clone();
        Browser::new(move |url: &str| {
            site.fetched.lock().unwrap().push(url.into());
            site.files
                .lock()
                .unwrap()
                .get(url)
                .cloned()
                .ok_or_else(|| "not found".to_string())
        })
    }
}

/// A 1×1 red QOI image.
fn qoi() -> Vec<u8> {
    let mut bytes = b"qoif\0\0\0\x01\0\0\0\x01\x04\0".to_vec();
    bytes.extend([0xFF, 255, 0, 0, 255]);
    bytes.extend([0, 0, 0, 0, 0, 0, 0, 1]);
    bytes
}

#[test]
fn its_style_sheet_is_clean() {
    let browser = Site::default().browser();
    assert_eq!(browser.url(), BLANK);
    let problems = browser.diagnostics();
    assert!(
        problems.is_empty(),
        "{}",
        browser.document().render_diagnostics(&problems)
    );
}

#[test]
fn loads_what_a_page_links_to() {
    let site = Site::with(&[
        (
            "https://x.org/docs/a.html",
            "<html><head><title> The\n  page </title><link rel=stylesheet href=../css/site.css></head>\
             <body><img src=img/dot.qoi><p class=lead>Hi</p></body></html>",
        ),
        ("https://x.org/css/site.css", ".lead { color: red }"),
    ]);
    site.put("https://x.org/docs/img/dot.qoi", &qoi());
    let mut b = site.browser();
    b.navigate("https://x.org/docs/a.html").unwrap();
    assert_eq!(
        site.fetched(),
        [
            "https://x.org/docs/a.html",
            "https://x.org/css/site.css",
            "https://x.org/docs/img/dot.qoi"
        ]
    );
    assert_eq!(b.title().as_deref(), Some("The page"));
    let errors: Vec<_> = b
        .diagnostics()
        .into_iter()
        .filter(|d| d.severity == Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{}", b.document().render_diagnostics(&errors));
    let frame = b.document_mut().frame(VIEW);
    let p = b.document().tree().descendants(b.document().tree().root()).find(|&n| {
        b.document()
            .tree()
            .element(n)
            .is_some_and(|e| b.document().atoms().get("p") == Some(e.tag))
    });
    let color = frame.styles.get(p.unwrap()).unwrap().color;
    assert!(color.r > 0.99 && color.g < 0.01 && color.b < 0.01, "{color:?}");
}

#[test]
fn loads_what_a_sheet_imports() {
    let site = Site::with(&[
        ("https://x.org/a.html", "<link rel=stylesheet href=css/a.css><p>Hi</p>"),
        (
            "https://x.org/css/a.css",
            "@import 'b.css'; @import url(//cdn.x.org/c.css); @import 'data:text/css,p%7Bcolor:red%7D';",
        ),
        (
            "https://x.org/css/b.css",
            "@import '//cdn.x.org/c.css' print; @import '/d.css';",
        ),
        ("https://cdn.x.org/c.css", ""),
        ("https://x.org/d.css", "p { background: url(dot.qoi) }"),
    ]);
    site.put("https://x.org/dot.qoi", &qoi());
    let mut b = site.browser();
    b.navigate("https://x.org/a.html").unwrap();
    assert_eq!(
        site.fetched(),
        [
            "https://x.org/a.html",
            "https://x.org/css/a.css",
            "https://x.org/css/b.css",
            "https://cdn.x.org/c.css",
            "https://x.org/d.css",
            "https://x.org/dot.qoi",
        ]
    );
    assert!(!b.diagnostics().iter().any(|d| d.code == "missing-stylesheet"));
}

#[test]
fn data_addresses_need_no_fetch() {
    let site = Site::with(&[(
        "https://x.org/",
        "<link rel=stylesheet href=\"data:text/css,p%7Bcolor:red%7D\"><p>red</p>",
    )]);
    let mut b = site.browser();
    b.navigate("https://x.org/").unwrap();
    assert_eq!(site.fetched(), ["https://x.org/"]);
    assert!(!b.diagnostics().iter().any(|d| d.code == "missing-stylesheet"));
    b.navigate("data:text/html,%3Ctitle%3EInline%3C/title%3E").unwrap();
    assert_eq!(b.title().as_deref(), Some("Inline"));
}

#[test]
fn a_base_href_moves_relative_links() {
    let site = Site::with(&[
        (
            "https://x.org/a/page.html",
            "<head><base href=https://cdn.x.org/v2/><link rel=stylesheet href=s.css></head>",
        ),
        ("https://cdn.x.org/v2/s.css", ""),
    ]);
    let mut b = site.browser();
    b.navigate("https://x.org/a/page.html").unwrap();
    assert_eq!(site.fetched()[1], "https://cdn.x.org/v2/s.css");
}

#[test]
fn what_it_cant_load_is_reported_not_fatal() {
    let site = Site::with(&[(
        "https://x.org/",
        "<link rel=stylesheet href=gone.css><img src=gone.png><blink>old</blink><p style=\"zoom: 2\">text</p>",
    )]);
    let mut b = site.browser();
    b.navigate("https://x.org/").unwrap();
    let codes: Vec<&str> = b.diagnostics().iter().map(|d| d.code).collect();
    for code in ["missing-stylesheet", "missing-image", "unknown-element"] {
        assert!(codes.contains(&code), "{code} in {codes:?}");
    }
    // It's still drawn.
    let frame = b.document_mut().frame(VIEW);
    assert!(!frame.display_list.cmds.is_empty());
}

#[test]
fn a_page_that_cant_be_had_says_why() {
    let mut b = Site::default().browser();
    let error = b.navigate("https://x.org/missing").unwrap_err();
    assert_eq!(error, "not found");
    assert_eq!(b.url(), "https://x.org/missing");
    assert_eq!(b.title().as_deref(), Some("Can't open the page"));
}

#[test]
fn history_goes_back_and_forward() {
    let site = Site::with(&[
        ("https://x.org/1", "one"),
        ("https://x.org/2", "two"),
        ("https://x.org/3", "three"),
    ]);
    let mut b = site.browser();
    assert!(!b.can_go_back());
    b.navigate("https://x.org/1").unwrap();
    b.navigate("2").unwrap();
    b.navigate("/3").unwrap();
    assert_eq!(b.url(), "https://x.org/3");
    b.back().unwrap().unwrap();
    b.back().unwrap().unwrap();
    assert_eq!(b.url(), "https://x.org/1");
    assert!(b.can_go_forward());
    b.forward().unwrap().unwrap();
    assert_eq!(b.url(), "https://x.org/2");
    // Going somewhere new drops what was ahead.
    b.navigate("1").unwrap();
    assert!(!b.can_go_forward());
    b.back().unwrap().unwrap();
    b.back().unwrap().unwrap();
    b.back().unwrap().unwrap();
    assert_eq!(b.url(), BLANK);
    assert!(b.back().is_none());
}

#[test]
fn links_go_where_they_say() {
    let site = Site::with(&[("https://x.org/a", "<p id=end>a</p>"), ("https://x.org/b", "b")]);
    let mut b = site.browser();
    b.navigate("https://x.org/a").unwrap();
    assert_eq!(
        b.follow("mailto:me@x.org"),
        Some(Navigation::External("mailto:me@x.org".into()))
    );
    assert_eq!(b.follow("javascript:void(0)"), None);
    assert_eq!(
        b.follow("#end"),
        Some(Navigation::Scrolled("https://x.org/a#end".into()))
    );
    assert_eq!(b.url(), "https://x.org/a#end");
    assert_eq!(b.follow("b"), Some(Navigation::Loaded("https://x.org/b".into())));
    assert_eq!(
        b.follow("c"),
        Some(Navigation::Failed {
            url: "https://x.org/c".into(),
            error: "not found".into()
        })
    );
    assert_eq!(b.url(), "https://x.org/c");
}

#[test]
fn clicking_a_link_follows_it() {
    let site = Site::with(&[
        (
            "https://x.org/",
            "<body style=\"margin: 0\"><a id=go href=next.html><span>Next</span></a></body>",
        ),
        ("https://x.org/next.html", "<title>Next</title>"),
    ]);
    let mut b = site.browser();
    b.navigate("https://x.org/").unwrap();
    let doc = b.document_mut();
    doc.update(VIEW);
    let link = doc.element_by_id("go").unwrap();
    let r = doc.drawn_rect(link).unwrap();
    let p = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
    let user = User::FIRST;
    doc.input(user, Input::PointerMove(p));
    doc.input(
        user,
        Input::PointerDown {
            pointer: p,
            button: Button::Primary,
        },
    );
    doc.input(
        user,
        Input::PointerUp {
            pointer: p,
            button: Button::Primary,
        },
    );
    assert_eq!(b.poll(), Some(Navigation::Loaded("https://x.org/next.html".into())));
    assert_eq!(b.title().as_deref(), Some("Next"));
    // Read once.
    assert_eq!(b.poll(), None);
}

#[test]
fn a_fragment_scrolls_the_page_once_its_laid_out() {
    let site = Site::with(&[(
        "https://x.org/long",
        "<body style=\"margin: 0\"><div style=\"height: 2000px\"></div><h2 id=part>Part</h2></body>",
    )]);
    let mut b = site.browser();
    b.navigate("https://x.org/long#part").unwrap();
    b.document_mut().update(VIEW);
    assert_eq!(b.poll(), None);
    b.document_mut().update(VIEW);
    let part = b.document().element_by_id("part").unwrap();
    let r = b.document().drawn_rect(part).unwrap();
    assert!(r.y >= 0.0 && r.y < VIEW.height, "{r:?}");
}

#[test]
fn a_table_has_columns_as_wide_as_what_they_hold() {
    let site = Site::with(&[(
        "https://x.org/table",
        "<body style=\"margin: 0\"><table cellpadding=0><tr><td id=a><div style=\"width: 20px; height: 10px\"></div>\
         <td id=b><div style=\"width: 120px; height: 10px\"></div></tr>\
         <tr><td id=c><div style=\"width: 50px; height: 10px\"></div><td id=d>x</tr>\
         <tr><td id=e colspan=2>both</tr></table></body>",
    )]);
    let mut b = site.browser();
    b.navigate("https://x.org/table").unwrap();
    b.document_mut().update(VIEW);
    let rect = |id: &str| {
        let doc = b.document();
        doc.element_rect(doc.element_by_id(id).unwrap()).unwrap()
    };
    // A column is as wide as its widest cell, in every row, with 2px around each.
    for (id, x, width) in [
        ("a", 2., 50.),
        ("b", 54., 120.),
        ("c", 2., 50.),
        ("d", 54., 120.),
        ("e", 2., 172.),
    ] {
        let r = rect(id);
        assert_eq!((r.x, r.w), (x, width), "{id}: {r:?}");
    }
}

/// A link may quote the text it leads to; and one that leads nowhere goes to the top once, leaving the page to scroll.
#[test]
fn a_fragment_quotes_text_or_goes_to_the_top_once() {
    let page = "<style>html { height: 100%; overflow: auto }</style><body style=\"margin: 0\">\
                <div style=\"height: 2000px\"></div><p id=p>Some words here</p><div style=\"height: 900px\"></div></body>";
    let site = Site::with(&[("https://x.org/long", page)]);
    let mut b = site.browser();
    b.navigate("https://x.org/long#:~:text=words%20here").unwrap();
    for _ in 0..2 {
        b.poll();
        b.document_mut().update(VIEW);
    }
    let p = b.document().element_by_id("p").unwrap();
    assert_eq!(b.document().target(), Some(p));
    let html = b.document().tree().ancestors(p).nth(1).unwrap();
    let offset = |b: &Browser| b.document().scroll_offset(html).1;
    assert!(offset(&b) > 1000.0);
    b.follow("#nowhere");
    b.poll();
    b.document_mut().update(VIEW);
    assert_eq!((offset(&b), b.document().target()), (0.0, None));
    b.document_mut().scroll_to(html, (0.0, 300.0));
    b.poll();
    assert_eq!(offset(&b), 300.0);
}

/// An engine that keeps what it's given.
#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<Ran>>>);

/// A script's address, code and type.
type Ran = (Option<String>, String, String);

impl Scripting for Recorder {
    fn run(&mut self, doc: &mut Document, script: &Script) {
        self.0
            .lock()
            .unwrap()
            .push((script.url.clone(), script.text.clone(), script.kind.clone()));
        // An engine changes the page as any code does.
        if script.text.contains("greet") {
            let body = doc.body().unwrap();
            doc.create_text(body, None, "hello").unwrap();
        }
    }
}

#[test]
fn scripts_go_to_the_engine_in_order() {
    let page = "<head><script src=lib.js></script><script type=Module>greet()</script></head>\
                <body><noscript>Turn scripts on</noscript><script type=application/ld+json>{}</script></body>";
    let site = Site::with(&[("https://x.org/", page), ("https://x.org/lib.js", "lib()")]);
    let mut b = site.browser();
    b.navigate("https://x.org/").unwrap();
    assert_eq!(b.scripts_skipped(), 3);

    let recorder = Recorder::default();
    b.set_scripting(Some(Box::new(recorder.clone())));
    b.reload().unwrap();
    assert_eq!(b.scripts_skipped(), 0);
    assert_eq!(
        *recorder.0.lock().unwrap(),
        [
            (Some("https://x.org/lib.js".into()), "lib()".into(), String::new()),
            (None, "greet()".into(), "module".into()),
            (None, "{}".into(), "application/ld+json".into()),
        ]
    );
    let text: String = {
        let tree = b.document().tree();
        let body = b.document().body().unwrap();
        tree.children(body).filter_map(|n| tree.get(n)?.text()).collect()
    };
    assert!(text.contains("hello"), "{text}");
}

#[test]
fn a_script_that_cant_be_fetched_is_reported() {
    let site = Site::with(&[("https://x.org/", "<script src=gone.js></script>")]);
    let mut b = site.browser();
    b.set_scripting(Some(Box::new(Recorder::default())));
    b.navigate("https://x.org/").unwrap();
    assert!(b.diagnostics().iter().any(|d| d.code == "missing-script"));
}

#[test]
fn shown_markup_links_like_a_fetched_page() {
    let site = Site::with(&[("https://x.org/s.css", "")]);
    let mut b = site.browser();
    b.show_html("https://x.org/made.html", "<link rel=stylesheet href=s.css><p>made</p>");
    assert_eq!(site.fetched(), ["https://x.org/s.css"]);
    assert_eq!(b.url(), "https://x.org/made.html");
}

#[test]
fn files_reads_only_under_its_root() {
    let dir = std::env::temp_dir().join(format!("ruin-browser-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("site")).unwrap();
    std::fs::write(
        dir.join("site/index.html"),
        "<title>Local</title><a href=../secret.txt>x</a>",
    )
    .unwrap();
    std::fs::write(dir.join("secret.txt"), "no").unwrap();
    let mut b = Browser::new(Files::under(dir.join("site")));
    b.navigate(&url::file_url(&dir.join("site/index.html"))).unwrap();
    assert_eq!(b.title().as_deref(), Some("Local"));
    assert!(matches!(b.follow("../secret.txt"), Some(Navigation::Failed { .. })));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// Moves `/docs` to `/docs/`, as a web server does a folder.
struct Redirects;

impl Fetch for Redirects {
    fn fetch(&mut self, url: &str) -> Result<Vec<u8>, String> {
        self.fetch_followed(url).map(|(bytes, _)| bytes)
    }

    fn fetch_followed(&mut self, url: &str) -> Result<(Vec<u8>, Option<String>), String> {
        match url {
            "https://x.org/docs" => Ok((
                b"<title>Docs</title><a href=intro.html>Intro</a>".to_vec(),
                Some("https://x.org/docs/".into()),
            )),
            "https://x.org/docs/" => Ok((b"<title>Docs</title>".to_vec(), None)),
            "https://x.org/docs/intro.html" => Ok((b"<title>Intro</title>".to_vec(), None)),
            _ => Err("not found".into()),
        }
    }
}

#[test]
fn a_redirected_page_links_from_where_it_landed() {
    let mut b = Browser::new(Redirects);
    b.navigate("https://x.org/docs#start").unwrap();
    assert_eq!(b.url(), "https://x.org/docs/#start");
    assert_eq!(
        b.follow("intro.html"),
        Some(Navigation::Loaded("https://x.org/docs/intro.html".into()))
    );
    b.back().unwrap().unwrap();
    assert_eq!(b.url(), "https://x.org/docs/#start");
}

/// Takes every request the browser has, by address.
fn requests(b: &mut Browser) -> Vec<Request> {
    std::iter::from_fn(|| b.next_request()).collect()
}

#[test]
fn a_host_answers_in_its_own_time() {
    let mut b = Browser::queued();
    b.show_html("https://x.org/old", "<title>Old</title>");
    assert_eq!(b.title().as_deref(), Some("Old"));

    b.navigate("https://x.org/new#end").unwrap();
    assert!(b.is_loading());
    assert_eq!(b.loading_url(), Some("https://x.org/new#end"));
    let page = requests(&mut b);
    assert_eq!(page.len(), 1);
    assert_eq!(
        (page[0].url.as_str(), page[0].kind),
        ("https://x.org/new", RequestKind::Page)
    );
    assert_eq!(b.poll(), None);

    b.respond(
        page[0].id,
        Ok(Response::new(
            "<title>New</title><link rel=stylesheet href=a.css><img src=dot.qoi><p id=end>end</p>",
        )),
    );
    // The old page stays until the new one's style sheets are in.
    assert_eq!(b.title().as_deref(), Some("Old"));
    let sheets = requests(&mut b);
    assert_eq!(sheets.len(), 1);
    assert_eq!(
        (sheets[0].url.as_str(), sheets[0].kind),
        ("https://x.org/a.css", RequestKind::StyleSheet)
    );

    // From another thread, taken at the next poll.
    let responder = b.responder();
    let id = sheets[0].id;
    std::thread::spawn(move || responder.respond(id, Ok(Response::new("p { color: red }"))))
        .join()
        .unwrap();
    assert_eq!(b.title().as_deref(), Some("Old"));
    assert_eq!(b.poll(), Some(Navigation::Loaded("https://x.org/new#end".into())));
    assert_eq!(b.title().as_deref(), Some("New"));
    assert!(!b.is_loading());
    assert_eq!(b.url(), "https://x.org/new#end");

    // Images are asked for once the page is shown.
    let images = requests(&mut b);
    assert_eq!(images.len(), 1);
    assert_eq!(
        (images[0].url.as_str(), images[0].kind),
        ("https://x.org/dot.qoi", RequestKind::Image)
    );
    b.respond(images[0].id, Ok(Response::new(qoi())));
    assert!(b.document().wanted_images().is_empty());
    assert!(b.diagnostics().iter().all(|d| d.severity != Severity::Error));
}

#[test]
fn answers_for_a_page_left_are_dropped() {
    let mut b = Browser::queued();
    b.navigate("https://x.org/a").unwrap();
    let a = requests(&mut b);
    b.navigate("https://x.org/b").unwrap();
    let bs = requests(&mut b);
    assert!(!b.wants(a[0].id));
    assert!(b.wants(bs[0].id));
    b.respond(a[0].id, Ok(Response::new("<title>A</title>")));
    assert!(b.is_loading());
    b.respond(bs[0].id, Ok(Response::new("<title>B</title>")));
    assert_eq!(b.title().as_deref(), Some("B"));
    assert_eq!(b.poll(), Some(Navigation::Loaded("https://x.org/b".into())));
}

#[test]
fn a_failure_the_host_reports_shows_why() {
    let mut b = Browser::queued();
    assert_eq!(
        b.follow("https://x.org/a"),
        Some(Navigation::Requested("https://x.org/a".into()))
    );
    let r = requests(&mut b);
    b.respond(r[0].id, Err("offline".into()));
    assert_eq!(
        b.poll(),
        Some(Navigation::Failed {
            url: "https://x.org/a".into(),
            error: "offline".into()
        })
    );
    assert_eq!(b.title().as_deref(), Some("Can't open the page"));
}

#[test]
fn data_addresses_are_never_requests() {
    let mut b = Browser::queued();
    b.show_html(
        "https://x.org/",
        "<link rel=stylesheet href=\"data:text/css,p%7Bcolor:red%7D\"><title>Here</title>",
    );
    assert!(requests(&mut b).is_empty());
    assert_eq!(b.title().as_deref(), Some("Here"));
}

#[test]
fn scripts_wait_their_turn() {
    let recorder = Recorder::default();
    let mut b = Browser::queued();
    b.set_scripting(Some(Box::new(recorder.clone())));
    b.show_html(
        "https://x.org/",
        "<script src=first.js></script><script>second()</script>",
    );
    let r = requests(&mut b);
    assert_eq!(
        (r[0].url.as_str(), r[0].kind),
        ("https://x.org/first.js", RequestKind::Script)
    );
    // The inline script after it waits for it.
    assert!(recorder.0.lock().unwrap().is_empty());
    b.respond(r[0].id, Ok(Response::new("first()")));
    let ran: Vec<String> = recorder
        .0
        .lock()
        .unwrap()
        .iter()
        .map(|(_, text, _)| text.clone())
        .collect();
    assert_eq!(ran, ["first()", "second()"]);
}

/// What the host set on a page, and the fonts it gave the browser, carry on to the pages after it.
#[test]
fn a_new_page_keeps_the_hosts_settings() {
    let site = Site::with(&[("https://a.test/", "<p>One"), ("https://a.test/two", "<p>Two")]);
    let mut b = site.browser();
    assert_eq!(b.pages_shown(), 1);
    b.navigate("https://a.test/").unwrap();
    let input = crate::document::MediaInput {
        pointer: crate::document::PointerAccuracy::Fine,
        hover: true,
        any_coarse: false,
        any_fine: true,
        any_hover: true,
    };
    b.document_mut().set_media_input(input);
    let font = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/InterVariable.ttf")).unwrap();
    let info = FaceInfo {
        weight: 100,
        italic: false,
        variable_weight: Some((100, 900)),
    };
    assert!(!b.add_font("Mine", b"not a font".to_vec(), info));
    assert!(b.add_font("Mine", font, info));
    b.navigate("two").unwrap();
    assert_eq!(b.pages_shown(), 3);
    assert_eq!(b.document().media_input(), input);
    assert_eq!(b.fonts.len(), 1);
}

#[test]
fn a_pages_font_files_are_asked_for_one_at_a_time_until_one_loads() {
    let mut b = Browser::queued();
    b.navigate("https://x.org/type/").unwrap();
    let page = requests(&mut b);
    let html = "<style>@font-face { font-family: Box; src: url(gone.woff2), url(f/ahem.ttf) } p { font-family: Box }</style><p>x</p>";
    b.respond(page[0].id, Ok(Response::new(html)));
    assert!(matches!(b.poll(), Some(Navigation::Loaded(_))));
    let ask = |b: &mut Browser| -> Vec<(String, RequestKind, RequestId)> {
        requests(b).into_iter().map(|r| (r.url, r.kind, r.id)).collect()
    };
    let first = ask(&mut b);
    assert_eq!(first.len(), 1);
    assert_eq!(
        (first[0].0.as_str(), first[0].1),
        ("https://x.org/type/gone.woff2", RequestKind::Font)
    );
    b.respond(first[0].2, Err("404".into()));
    let next = ask(&mut b);
    assert_eq!(next.len(), 1, "the rule's next file");
    assert_eq!(next[0].0, "https://x.org/type/f/ahem.ttf");
    b.respond(
        next[0].2,
        Ok(Response::new(
            include_bytes!("../../../../../conform/fonts/Ahem.ttf").to_vec(),
        )),
    );
    assert!(ask(&mut b).is_empty());
    assert!(b.document().wanted_fonts().is_empty());
    assert!(
        b.diagnostics().iter().all(|d| d.code != "missing-font"),
        "{:?}",
        b.diagnostics()
    );
}
