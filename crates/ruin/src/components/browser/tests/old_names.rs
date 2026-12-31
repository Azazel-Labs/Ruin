//! Pages of the web's that write properties by the names they had with `-webkit-`.

use super::*;

const PAGE: &str = r#"<!doctype html><html><head><style>
    body { margin: 0; font: 10px/20px sans-serif }
    .row { display: -webkit-box; -webkit-box-pack: justify; width: 200px }
    .row div { width: 30px; height: 10px }
    #two { -webkit-transform: translateX(-5px) }
    .clamp { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; overflow: hidden; width: 60px }
    * { -webkit-tap-highlight-color: transparent }
    @media (max-width: 300px) { #two { -webkit-transform: none } }
</style></head><body style="-webkit-text-size-adjust: 100%">
    <div class="row"><div id="one"></div><div id="two" style="-webkit-margin-end: 20px"></div></div>
    <span class="clamp" id="text">one two three four five six seven eight nine ten eleven twelve</span>
    <p style="-webkit-border-image: url(edge.png) 1"></p>
</body></html>"#;

#[test]
fn a_websites_old_names_are_read_in_its_sheets_and_its_attributes() {
    let mut b = Browser::queued();
    b.show_html("https://a.example/", PAGE);
    b.document_mut().update(VIEW);
    assert!(b.diagnostics().is_empty(), "{:?}", b.diagnostics());
    let at = |b: &Browser, id: &str| {
        let doc = b.document();
        doc.drawn_rect(doc.element_by_id(id).unwrap()).unwrap()
    };
    let [one, two, text] = ["one", "two", "text"].map(|id| at(&b, id));
    assert_eq!((one.x, two.x), (0.0, 145.0));
    assert_eq!((text.w, text.h), (60.0, 40.0), "two lines of text");
    let wanted = std::iter::from_fn(|| b.next_request())
        .map(|r| r.url)
        .collect::<Vec<_>>();
    assert!(wanted.iter().any(|u| u.ends_with("edge.png")), "{wanted:?}");

    // The rules are gathered again when a media query's answer changes: attributes are still read so.
    let narrow = Viewport { width: 250.0, ..VIEW };
    b.document_mut().update(narrow);
    assert_eq!(at(&b, "two").x, 150.0);
    let two = b.document().element_by_id("two").unwrap();
    b.document_mut().set_class(two, "on", true);
    b.document_mut().update(narrow);
    assert_eq!(at(&b, "two").x, 150.0);
    let fresh = b.document_mut().frame(narrow);
    assert_eq!(
        b.document().current().unwrap().display_list.cmds,
        fresh.display_list.cmds
    );
}

#[test]
fn an_ordinary_page_is_told_the_names_arent_supported() {
    let mut doc = Document::from_html("page.html", PAGE);
    doc.update(VIEW);
    let told = doc.diagnostics();
    for part in ["-webkit-transform", "-webkit-tap-highlight-color"] {
        assert!(told.iter().any(|d| d.message.contains(part)), "{part}: {told:?}");
    }
    let [one, two] = ["one", "two"].map(|id| doc.element_rect(doc.element_by_id(id).unwrap()).unwrap());
    // The old box is every page's, for its line clamp, but not what else it had.
    assert_eq!((one.x, two.x, two.y), (0.0, 30.0, 0.0));
}
