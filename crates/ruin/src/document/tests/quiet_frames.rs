//! Frames where nothing changed take a short way ([`Document::is_quiet`]); every other test of an update sees that it
//! never does where there was something to draw, as a debug build takes the long way too.

use super::*;

/// A change to a page of a list, by its name.
type Edit = (&'static str, fn(&mut Document));

#[test]
fn a_page_is_quiet_once_drawn_and_after_no_change() {
    let html = "<style>.on{color:red}#fade{transition:opacity 1s linear}.dim{opacity:0.5}\
                #list{height:40px;overflow:scroll}#list p{height:30px}</style>\
                <div id='list'><p id='a'>one</p><p id='b'>two</p></div><p id='fade'>three</p>";
    let changes: [Edit; 7] = [
        ("a class", |d| {
            assert!(d.set_attr(node(d, "a"), "class", Some("on")).changed())
        }),
        ("a text", |d| assert!(d.set_text(node(d, "a"), "four").changed())),
        ("a scroll", |d| {
            assert!(d.scroll_to(node(d, "list"), (0.0, 10.0)).changed())
        }),
        ("a transition's start", |d| {
            assert!(d.set_attr(node(d, "fade"), "class", Some("dim")).changed())
        }),
        ("an element out", |d| d.remove(node(d, "b")).unwrap()),
        ("another color scheme", |d| {
            let mut p = d.media_preferences();
            p.color_scheme = ColorScheme::Dark;
            d.set_media_preferences(p);
        }),
        ("another size", |_| {}),
    ];
    for (what, change) in changes {
        let mut doc = Document::from_html("quiet", html);
        assert!(!doc.is_quiet(viewport()), "a page not drawn yet");
        doc.update(viewport());
        doc.update(viewport());
        assert!(doc.is_quiet(viewport()), "before {what}");
        change(&mut doc);
        let mut view = viewport();
        if what == "another size" {
            view.width -= 1.0;
        }
        assert!(!doc.is_quiet(view), "{what}");
        doc.update(view);
        if what == "a transition's start" {
            assert!(!doc.is_quiet(view), "while it runs");
            doc.set_time(2.0);
            doc.update(view);
        }
        doc.update(view);
        assert!(doc.is_quiet(view), "after {what}");
    }
}

fn node(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}
