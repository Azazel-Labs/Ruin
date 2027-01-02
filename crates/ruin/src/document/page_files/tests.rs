use std::collections::BTreeMap;

use super::*;
use crate::document::Viewport;

/// Files by their paths, as a game packs them, and which were read.
#[derive(Default)]
struct Pack {
    files: BTreeMap<String, Vec<u8>>,
    read: Vec<String>,
}

impl Pack {
    fn of(files: &[(&str, &[u8])]) -> Pack {
        let files = files.iter().map(|(p, b)| (p.to_string(), b.to_vec())).collect();
        Pack {
            files,
            read: Vec::new(),
        }
    }

    fn get(&mut self, path: &str) -> Result<Vec<u8>, String> {
        self.read.push(path.to_owned());
        self.files
            .get(path)
            .cloned()
            .ok_or_else(|| "it isn't packed".to_owned())
    }

    fn open(&mut self, path: &str) -> (Document, PageFiles) {
        PageFiles::open(path, |p| self.get(p)).unwrap()
    }
}

/// An image of 2 by 2 white pixels, as a TGA file: the bytes say what it is, not its name.
fn dot() -> Vec<u8> {
    let mut file = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 0, 32, 0x28];
    file.extend([255; 16]);
    file
}

/// What `doc` last drew, without the numbers its images were given.
fn drawn(doc: &Document) -> String {
    let list = format!("{:?}", doc.current().unwrap().display_list);
    let mut parts = list.split("Image { id: ");
    let first = parts.next().unwrap().to_owned();
    parts.fold(first, |all, part| {
        all + part.trim_start_matches(|c: char| c.is_ascii_digit())
    })
}

const VIEW: Viewport = Viewport {
    width: 200.0,
    height: 100.0,
    auto_height: false,
};

fn codes(doc: &Document) -> Vec<&'static str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

const PAGE: &[u8] =
    br#"<html><head><link rel="stylesheet" href="hud.css"><link rel="stylesheet" href="../shared/base.css"></head>
    <body><img id="a" src="img/dot.png"><img src="./img/dot.png"><p id="p">text</p></body></html>"#;

fn hud() -> Pack {
    Pack::of(&[
        ("ui/hud.html", PAGE),
        (
            "ui/hud.css",
            b"@font-face { font-family: Face; src: url(gone.woff2), url(../shared/face.ttf) }
            p { font-family: Face; background: url(img/back.png); width: 40px }",
        ),
        ("shared/base.css", b"p { width: 50px }"),
        ("shared/face.ttf", crate::text::INTER),
        ("ui/img/dot.png", &dot()),
        ("ui/img/back.png", &dot()),
    ])
}

#[test]
fn a_page_opens_with_all_it_links_to_from_beside_it() {
    let mut pack = hud();
    let (mut doc, files) = pack.open("ui/hud.html");
    let found = doc.diagnostics();
    assert!(found.is_empty(), "{}", doc.render_diagnostics(&found));
    // Each once, and what a sheet names after it.
    let all = [
        "ui/hud.html",
        "ui/hud.css",
        "shared/base.css",
        "ui/img/dot.png",
        "ui/img/back.png",
        "ui/gone.woff2",
        "shared/face.ttf",
    ];
    let mut read = pack.read.clone();
    read.sort();
    let mut expected = all.to_vec();
    expected.sort();
    assert_eq!(read, expected);
    assert_eq!(files.paths().count(), all.len());
    assert!(files.texts().eq(["ui/hud.html", "ui/hud.css", "shared/base.css"]));
    // The sheets cascade in the page's order.
    doc.update(VIEW);
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.element_rect(p).unwrap().w, 50.0);
}

#[test]
fn what_a_sheet_imports_is_beside_it() {
    let mut pack = Pack::of(&[
        (
            "ui/hud.html",
            br#"<link rel="stylesheet" href="css/main.css"><p id="p">text</p>"#,
        ),
        (
            "ui/css/main.css",
            b"@import '../../shared/base.css'; @import 'gone.css'; @import 'base.css'; p { height: 9px }",
        ),
        ("shared/base.css", b"@import 'more.css'; p { background: url(dot.png) }"),
        ("shared/more.css", b"p { width: 30px }"),
        ("ui/css/base.css", b"@import '../../shared/more.css' print;"),
        ("shared/dot.png", &dot()),
    ]);
    let (mut doc, files) = pack.open("ui/hud.html");
    assert_eq!(codes(&doc), ["missing-stylesheet"]);
    let read = [
        "ui/hud.html",
        "ui/css/main.css",
        "shared/base.css",
        "ui/css/gone.css",
        "ui/css/base.css",
        "shared/more.css",
        "shared/dot.png",
    ];
    assert_eq!(pack.read, read);
    assert!(files.texts().any(|t| t == "shared/more.css"));
    doc.update(VIEW);
    let p = doc.element_by_id("p").unwrap();
    assert_eq!(doc.element_rect(p).unwrap().w, 30.0);
}

#[test]
fn files_come_in_any_order_and_the_page_is_the_same() {
    let mut pack = hud();
    let (mut whole, _) = pack.open("ui/hud.html");
    let html = String::from_utf8(PAGE.to_vec()).unwrap();
    let mut doc = Document::from_html("ui/hud.html", &html);
    let mut files = PageFiles::new("ui/hud.html", &doc);
    let mut waiting = files.wanted(&mut doc);
    assert!(files.waits_for("ui/hud.css"));
    assert!(files.wanted(&mut doc).is_empty(), "each is asked for once");
    // The last asked for first; a frame in between shows what's there.
    while let Some(path) = waiting.pop() {
        match pack.get(&path) {
            Ok(bytes) => files.give(&mut doc, &path, Ok(&bytes)),
            Err(why) => files.give(&mut doc, &path, Err(why)),
        }
        assert!(!files.waits_for(&path));
        waiting.extend(files.wanted(&mut doc));
        doc.update(VIEW);
    }
    whole.update(VIEW);
    assert_eq!(drawn(&doc), drawn(&whole));
    assert!(doc.diagnostics().is_empty());
    // One nobody waits for changes nothing.
    files.give(&mut doc, "ui/other.png", Ok(&dot()));
    assert!(files.paths().all(|p| p != "ui/other.png"));
}

#[test]
fn what_cant_be_had_is_reported_where_its_named_and_asked_for_once() {
    let mut pack = Pack::of(&[
        (
            "a.html",
            br#"<link rel="stylesheet" href="gone.css"><link rel="stylesheet" href="b.css">
            <img src="gone.png"><img src="broken.png"><lottie src="gone.json"></lottie><div id="more"></div>"#,
        ),
        ("b.css", b"\xff\xfe"),
        ("broken.png", b"not one"),
    ]);
    assert_eq!(
        PageFiles::open("none.html", |p| pack.get(p)).err().as_deref(),
        Some("it isn't packed")
    );
    let (mut doc, mut files) = pack.open("a.html");
    let mut found = codes(&doc);
    found.sort_unstable();
    assert_eq!(
        found,
        [
            "missing-animation",
            "missing-image",
            "missing-image",
            "missing-stylesheet",
            "missing-stylesheet"
        ]
    );
    pack.read.clear();
    files.load(&mut doc, |p| pack.get(p));
    assert!(pack.read.is_empty());

    // A change that names a new one has it read, and nothing else.
    pack.files.insert("new.png".into(), dot());
    let more = doc.element_by_id("more").unwrap();
    doc.insert_html(more, None, r#"<img src="new.png">"#).unwrap();
    files.load(&mut doc, |p| pack.get(p));
    assert_eq!(pack.read, ["new.png"]);
    assert_eq!(codes(&doc).len(), 5);
}

#[test]
fn a_changed_file_is_noticed_and_one_being_written_is_not() {
    let mut pack = hud();
    let (_, files) = pack.open("ui/hud.html");
    assert!(!files.changed(|p| pack.get(p)));
    for path in ["ui/hud.html", "ui/hud.css", "ui/img/dot.png"] {
        let was = pack.files.insert(path.into(), Vec::new()).unwrap();
        assert!(!files.changed(|p| pack.get(p)), "{path} is empty for a moment");
        pack.files.insert(path.into(), b"else".to_vec());
        assert!(files.changed(|p| pack.get(p)), "{path}");
        assert!(files.differs(path, b"else"));
        pack.files.insert(path.into(), was);
    }
    assert!(!files.changed(|p| pack.get(p)));
    // One that wasn't there.
    pack.files.insert("ui/gone.woff2".into(), b"font".to_vec());
    assert!(files.changed(|p| pack.get(p)));
}

#[test]
fn files_are_beside_the_page() {
    for (page, address, path) in [
        ("", "img/a.png", "img/a.png"),
        ("hud.html", "hud.css", "hud.css"),
        ("ui/hud.html", "hud.css", "ui/hud.css"),
        ("ui/hud.html", "./img/a.png", "ui/img/a.png"),
        ("ui/hud.html", "../fonts/a.ttf", "fonts/a.ttf"),
        ("hud.html", "../fonts/a.ttf", "../fonts/a.ttf"),
        ("../ui/hud.html", "../../a.ttf", "../../a.ttf"),
        ("/game/ui/hud.html", "../a.ttf", "/game/a.ttf"),
        ("C:\\game\\hud.html", "a.ttf", "C:/game/a.ttf"),
        ("C:\\game\\hud.html", "D:/a.ttf", "D:/a.ttf"),
        ("res://hud.html", "a.ttf", "res://a.ttf"),
        ("res://ui/hud.html", "../a.ttf", "res://a.ttf"),
        (
            "https://example.com/ui/hud.html",
            "a.ttf",
            "https://example.com/ui/a.ttf",
        ),
        ("ui/hud.html", "https://example.com/a.ttf", "https://example.com/a.ttf"),
        (
            "ui/hud.html",
            "data:image/png;base64,AA//",
            "data:image/png;base64,AA//",
        ),
        ("ui/hud.html", "/a.ttf", "/a.ttf"),
    ] {
        assert_eq!(beside(page, address), path, "{address} from {page}");
    }
}

/// What's read once the page is open is in the page's folder.
#[cfg(all(feature = "window", feature = "derive"))]
#[test]
fn what_is_read_later_is_in_the_pages_folder() {
    let read = |page: &str, address: &str| {
        let folder = beside(page, "-");
        is_in(folder.trim_end_matches('-'), &beside(page, address))
    };
    for page in [
        "p.html",
        "ui/p.html",
        "/home/me/ui/p.html",
        r"C:\me\ui\p.html",
        "//host/share/p.html",
    ] {
        for address in [
            "a.png",
            "icons/a.png",
            "./a.png",
            "icons/../a.png",
            ".hidden.png",
            r"icons\a.png",
        ] {
            assert!(read(page, address), "{address} from {page}");
        }
        for address in [
            "../a.png",
            "//other/share/a.png",
            r"\\other\share\a.png",
            r"icons\..\..\a.png",
            r"..\a.png",
            ".. /a.png",
            "/etc/a.png",
            "D:/a.png",
            "D:a.png",
            "a.png:b",
            "file:///a.png",
        ] {
            assert!(!read(page, address), "{address} from {page}");
        }
    }
    assert!(read("/home/me/ui/p.html", "/home/me/ui/a.png"));
    assert!(read("ui/p.html", "../ui/a.png"));
}

/// A page opened from disk gets the pictures that its values name, and each that's missing is said once.
#[cfg(all(feature = "window-software", feature = "derive"))]
#[test]
fn a_picture_that_a_value_names_is_read_from_disk_once_it_has_one() {
    use crate::bind::{Bindings, Data, Model};
    let page = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples/bag.html");
    let mut doc = Document::from_html(
        page,
        r#"{{for item in items key item.id}}<img src="{{item.icon}}">{{/for}}"#,
    );
    let mut files = Later::new(&mut doc);
    assert_eq!(files.load(&mut doc), []);
    let item = |id: i32, icon: &str| Data::map([("id", id.into()), ("icon", icon.into())]);
    let mut binds = Bindings::new();
    let items = binds.var(Data::List(vec![item(1, "badge.svg")]));
    let model = Model::new(&binds);
    model.data("items", &items);
    let root = doc.tree().root();
    assert!(model.bind(&mut binds, &mut doc, root).errors.is_empty());
    binds.flush(&mut doc);
    assert_eq!(doc.wanted_images(), ["badge.svg"]);
    assert_eq!(files.load(&mut doc), []);
    assert!(!doc.wanted_images().contains(&"badge.svg".to_owned()));
    items.set(Data::List(vec![item(1, "badge.svg"), item(2, "none.svg")]));
    binds.flush(&mut doc);
    let wrong = files.load(&mut doc);
    assert_eq!(wrong.iter().map(|d| d.code).collect::<Vec<_>>(), ["missing-image"]);
    items.set(Data::List(vec![item(3, "none.svg"), item(4, "leaf.svg")]));
    binds.flush(&mut doc);
    assert_eq!(files.load(&mut doc), []);
    assert!(!doc.wanted_images().contains(&"leaf.svg".to_owned()));
}
