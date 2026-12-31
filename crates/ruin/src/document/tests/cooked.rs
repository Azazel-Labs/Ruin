//! Pages cooked ahead are the pages their text is.

use super::*;
use crate::cook::{self, Cooked, NotCooked};
use crate::dom::tree::numbered_alike;

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples")
}

/// The page at `path`, cooked and opened with what that made, and opened from its text.
fn both(path: &Path) -> (Arc<Cooked>, [Document; 2]) {
    // Another test may have the same page open, and a long sheet is parsed once for all that do: these have a text and a
    // place of their own, so that what's read of them is what was cooked.
    let html = format!("<!-- cooked -->{}", std::fs::read_to_string(path).unwrap());
    let name = path.display().to_string();
    let dir = path.parent().unwrap();
    let read = |href: &str| {
        let text = std::fs::read_to_string(dir.join(href)).map_err(|e| e.to_string())?;
        Ok(format!("{text}/* cooked */"))
    };
    let page = cook::page(&name, &html, read);
    assert!(
        page.diagnostics.is_empty(),
        "{}",
        diag::render_text(&page.diagnostics, &page.sources)
    );
    let cooked = Arc::new(Cooked::read(page.bytes).unwrap());
    // Each picture is one of its own, and what draws it says which: the second page has the first's.
    let mut images: Vec<(String, Arc<image::Image>)> = Vec::new();
    let docs = [None, Some(&cooked)].map(|cooked| {
        let mut doc = numbered_alike(|| Document::from_cooked(&name, &html, cooked));
        doc.load_links_with(|href| Ok((href.to_owned(), read(href)?)));
        doc.load_animations(dir);
        for (src, image) in images.drain(..) {
            doc.set_image(&src, image);
        }
        doc.load_images(dir);
        images.extend(doc.media.sources.iter().map(|(src, i)| (src.clone(), Arc::clone(i))));
        doc.load_fonts(dir);
        doc.define_layout("radial", crate::layout::custom::Radial);
        doc
    });
    (cooked, docs)
}

#[test]
fn every_example_is_the_same_cooked() {
    let mut pages: Vec<_> = std::fs::read_dir(examples())
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    assert!(pages.len() > 50);
    // Four at a time: it's half a minute's work in an unoptimized build.
    std::thread::scope(|s| {
        for pages in pages.chunks(pages.len().div_ceil(4)) {
            s.spawn(|| pages.iter().for_each(|page| same_cooked(page)));
        }
    });
}

fn same_cooked(path: &Path) {
    let page = path.display();
    let (cooked, [mut parsed, mut read]) = both(path);
    let (texts, used) = cooked.used();
    assert_eq!(used, texts, "{page}: all of it is read cooked");
    assert!(parsed.atoms.names().eq(read.atoms.names()), "{page}: names");
    assert_eq!(format!("{:?}", parsed.tree), format!("{:?}", read.tree), "{page}: tree");
    assert_eq!(
        format!("{:?}", parsed.sheets),
        format!("{:?}", read.sheets),
        "{page}: rules"
    );
    let frames = [&mut parsed, &mut read].map(|d| d.frame(viewport()));
    assert_eq!(frames[0].diagnostics, frames[1].diagnostics, "{page}");
    assert_eq!(frames[0].display_list, frames[1].display_list, "{page}");
    assert_eq!(parsed.diagnostics(), read.diagnostics(), "{page}");
    // It's needed no more once the page is drawn.
    read.update(viewport());
    drop(read);
    assert_eq!(Arc::strong_count(&cooked), 1, "{page}");
}

/// `page!` puts a page in the program, with its style sheets.
#[cfg(feature = "components")]
#[test]
fn a_page_in_the_program_is_cooked_as_it_compiles() {
    let mut doc = crate::page!("cooked/menu.html");
    assert!(doc.was_cooked());
    assert_eq!(doc.diagnostics(), []);
    let frame = doc.frame(viewport());
    let menu = doc.element_by_id("menu").unwrap();
    let rect = frame.layout.box_of(menu).unwrap().rect;
    assert_eq!((rect.w, rect.h), (120.0, 30.0));
}

/// What a page is cooked with is Ruin as it's built for the compiler, whose features aren't the program's: so a page asks
/// for the same images cooked as it does from its text.
#[cfg(feature = "components")]
#[test]
fn a_page_in_the_program_asks_for_the_images_its_text_does() {
    let mut cooked = crate::page!("cooked/photo.html");
    let mut parsed = Document::from_html("photo.html", include_str!("cooked/photo.html"));
    assert!(cooked.was_cooked() && !parsed.was_cooked());
    for doc in [&mut cooked, &mut parsed] {
        doc.update(viewport());
        let mut wanted = doc.wanted_images();
        wanted.sort();
        assert_eq!(wanted, ["art.webp", "photo.jpg"]);
        assert_eq!(doc.diagnostics(), []);
    }
}

/// A page changed since it was cooked, and a sheet replaced while it's open, are what their text says now.
#[test]
fn what_changed_is_parsed() {
    let html = r#"<style>#a { height: 10px }</style><link rel="stylesheet" href="a.css"><div id="a"></div>"#;
    let css = "#a { width: 10px }";
    let page = cook::page("p.html", html, |_| Ok(css.into()));
    let cooked = Arc::new(Cooked::read(page.bytes).unwrap());
    let size = |doc: &mut Document| {
        let frame = doc.frame(viewport());
        let a = doc.element_by_id("a").unwrap();
        let rect = frame.layout.box_of(a).unwrap().rect;
        (rect.w, rect.h)
    };
    let open = |html: &str, css: &str| {
        let mut doc = Document::from_cooked("p.html", html, Some(&cooked));
        doc.load_links_with(|href| Ok((href.into(), css.into())));
        doc
    };
    let mut doc = open(html, css);
    assert_eq!((size(&mut doc), cooked.used()), ((10.0, 10.0), (3, 3)));
    doc.set_stylesheet("a.css", "#a { width: 20px }");
    assert_eq!((size(&mut doc), cooked.used().1), ((20.0, 10.0), 3));
    // The sheets are each on their own: what's the same still is.
    let mut doc = open(html, "#a { width: 30px }");
    assert_eq!((size(&mut doc), cooked.used().1), ((30.0, 10.0), 5));
    let mut doc = open(&html.replace("height: 10px", "height: 40px"), css);
    assert_eq!((size(&mut doc), cooked.used().1), ((10.0, 40.0), 6));
    assert_eq!(Cooked::read(html.as_bytes().to_vec()).err(), Some(NotCooked::Other));
}
