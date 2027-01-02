//! Files written into the page, as `data:` addresses: pictures, style sheets, fonts and animations.

use super::*;
use crate::PageFiles;

/// A red picture of one pixel by one.
const DOT: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const RING: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='30' height='20'%3E%3Crect width='30' height='20' fill='%23f00'/%3E%3C/svg%3E";

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for three in bytes.chunks(3) {
        let bits = (0..3).fold(0, |bits, i| bits << 8 | u32::from(*three.get(i).unwrap_or(&0)));
        for i in 0..=three.len() {
            out.push(char::from(LETTERS[(bits >> (18 - 6 * i)) as usize & 63]));
        }
    }
    out
}

/// A page with one of each, and a file of its own beside it.
fn page() -> String {
    let font = base64(include_bytes!("../../../fonts/InterSubset.woff2"));
    let anim = r#"{"v":"5.7","fr":30,"ip":0,"op":30,"w":40,"h":10,"layers":[]}"#.replace('"', "%22");
    format!(
        r#"<html><head><link rel="stylesheet" href="data:text/css,%23css%7Bwidth:77px%7D">
        <style>@font-face {{ font-family: written; src: url(data:font/woff2;base64,{font}) }}
        body {{ margin: 0; font-family: written }} #back {{ background: url({DOT}) }} #back::before {{ content: url("{RING}") }}</style>
        </head><body><img id="dot" src="{DOT}"><img id="ring" src="{RING}"><img src="file.png"><div id="css">a</div><div id="back"></div>
        <lottie id="anim" src="data:application/json,{anim}"></lottie></body></html>"#
    )
}

fn looks_right(doc: &mut Document) {
    step(doc, |_| {});
    let found = doc.diagnostics();
    let errors: Vec<_> = (found.iter()).filter(|d| !d.message.contains("file.png")).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let size = |id: &str| {
        let node = doc.element_by_id(id).unwrap();
        let r = doc.current().unwrap().layout.box_of(node).unwrap().rect;
        (r.w, r.h)
    };
    assert_eq!(size("dot"), (1.0, 1.0));
    assert_eq!(size("ring"), (30.0, 20.0));
    assert_eq!(size("css").0, 77.0);
    assert!(doc.wanted_fonts().is_empty() && doc.wanted_animations().is_empty());
    assert!(doc.wanted_images().iter().all(|i| i == "file.png"));
}

#[test]
fn a_page_reads_what_is_written_into_it() {
    let mut doc = Document::from_html("page.html", &page());
    let mut asked = Vec::new();
    doc.load_links_with(|href| Err(format!("asked for {href}")));
    doc.load_animations_with(|src| Err(format!("asked for {src}")));
    doc.load_images_with(|src| {
        asked.push(src.to_string());
        Err("none".into())
    });
    doc.load_fonts_with(|src| Err(format!("asked for {src}")));
    assert_eq!(asked, ["file.png"]);
    looks_right(&mut doc);
}

#[test]
fn a_host_with_files_of_its_own_is_not_asked() {
    let mut asked = Vec::new();
    let html = page();
    let (mut doc, mut files) = PageFiles::open("ui/page.html", |path| {
        asked.push(path.to_string());
        if path == "ui/page.html" {
            Ok(html.clone().into_bytes())
        } else {
            Err("none".into())
        }
    })
    .unwrap();
    assert_eq!(asked, ["ui/page.html", "ui/file.png"]);
    assert_eq!(files.paths().collect::<Vec<_>>(), asked, "none of them is watched");
    looks_right(&mut doc);
    // One a change brings is read at the next look.
    let img = doc.element_by_id("dot").unwrap();
    let other = RING.replace("30", "44");
    step(&mut doc, |d| {
        d.set_attr(img, "src", Some(&other));
        assert!(files.wanted(d).is_empty());
    });
    assert_eq!(doc.current().unwrap().layout.box_of(img).unwrap().rect.w, 44.0);
}

#[test]
fn one_that_is_wrong_is_an_error_that_is_short() {
    let long = "A".repeat(4001);
    let cut = RING.replace("%23", "#");
    let html = format!(r#"<body><img src="data:image/png;base64,{long}"><img src="{cut}"></body>"#);
    let mut doc = Document::from_html("page.html", &html);
    doc.load_images_with(|src| panic!("asked for {src}"));
    let found = doc.diagnostics();
    let said: Vec<_> = (found.iter())
        .filter(|d| d.code == "missing-image" || d.message.contains("(unclosed-tag)"))
        .collect();
    assert_eq!(said.len(), 2, "{found:?}");
    assert!(
        said[0].message.contains("cut short") && said[0].message.len() < 200,
        "{}",
        said[0].message
    );
    assert!(
        said[1].help.as_ref().is_some_and(|h| h.contains("%23")),
        "{:?}",
        said[1]
    );
}
