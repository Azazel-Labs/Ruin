use super::*;
use crate::document::Viewport;

const VIEW: Viewport = Viewport {
    width: 300.0,
    height: 100.0,
    auto_height: false,
};

fn open(body: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; font-size: 14px }} p {{ margin: 0 }} #s {{ height: 60px; overflow: auto }}
         ::target-text {{ background: #ff0 }}</style></head><body>{body}</body></html>"
    );
    let mut doc = Document::from_html("fragment.html", &html);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.update(VIEW);
    doc
}

/// The text `fragment` leads to.
fn quoted(doc: &Document, fragment: &str) -> Vec<String> {
    let found = doc.quoted_text(&Quote::all(fragment));
    found.iter().map(|r| doc.range_text(r)).collect()
}

#[test]
fn a_fragment_quotes_whole_words_by_their_ends_and_what_is_around_them() {
    let doc = open(
        "<h2>The cats</h2><p>A cat, the   <b>cat</b>egory of cat food.</p><p>Then a cat sat, on a mat.</p><p>100% of 猫が好き</p>",
    );
    let one = |f: &str, want: &str| assert_eq!(quoted(&doc, f), [want], "{f}");
    one("text=CAT", "cat");
    // Not the "cat" of "category", but over an element's edge and any white space.
    one("text=the%20category", "the category");
    one("text=cat,food", "cat, the category of cat food");
    one(
        "text=cat,mat",
        "cat, the category of cat food.\nThen a cat sat, on a mat",
    );
    one("text=of-,cat", "cat");
    one("text=a-,cat,-sat", "cat");
    one("text=cat,-sat", "cat");
    // What's around it may be in the blocks beside it.
    one("text=food.-,Then", "Then");
    one("text=cat%20food.,-Then%20a", "cat food.");
    // A comma and a percent sign of the text's own are escaped, and one that isn't an escape is as it is.
    one("text=sat%2C%20on", "sat, on");
    one("text=100%25", "100%");
    one("text=100%", "100%");
    // Writing with no spaces has words anywhere.
    one("text=好き", "好き");
    assert_eq!(quoted(&doc, "text=mat&text=cats"), ["mat", "cats"]);
    for none in [
        "text=ca",
        "text=dog",
        "text=cat,-dog",
        "text=dog-,cat",
        "text=mat,cats",
        "text=",
        "text=a,b,c,d",
        "text=%20",
    ] {
        assert!(quoted(&doc, none).is_empty(), "{none}");
    }
}

/// The first place that fits all of it is the one, not the first of its parts.
#[test]
fn a_quote_tries_each_place_its_start_is() {
    let doc = open("<p id='a'>red one. blue one, two. blue two.</p>");
    let quote = Quote::parse("blue-,two").unwrap();
    let r = doc.quoted_text(&[quote])[0];
    assert_eq!(doc.range_text(&r), "two");
    assert_eq!(r.start.at, "red one. blue one, two. blue ".len());
}

#[test]
fn following_a_fragment_marks_targets_and_scrolls() {
    let doc = &mut open(
        "<div id='s'><p id='a'>First</p><p>2</p><p>3</p><p>4</p><p id='b'>Fifth <i>line</i></p><p>6</p><p>7</p></div>
         <p id='caf&eacute;'>x</p>",
    );
    let id = |doc: &Document, id: &str| doc.element_by_id(id).unwrap();
    let step = |doc: &mut Document, f: &str| {
        let to = doc.follow_fragment(f);
        doc.update(VIEW);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(VIEW).display_list, "{f}");
        to
    };
    let (s, plain) = (id(doc, "s"), doc.current().unwrap().display_list.clone());

    let r = step(doc, "a:~:text=fifth%20line").unwrap();
    assert_eq!(doc.target(), Some(id(doc, "b")));
    assert!(doc.scroll_offset(s).1 > 0.0 && r.bottom() <= 60.0, "{r:?}");
    assert_ne!(doc.current().unwrap().display_list, plain);

    // Without the text, the element it names; and no marks.
    step(doc, "a:~:text=sixth").unwrap();
    assert_eq!((doc.target(), doc.scroll_offset(s).1), (Some(id(doc, "a")), 0.0));
    assert_eq!(doc.current().unwrap().display_list, plain);

    step(doc, "caf%C3%A9").unwrap();
    assert_eq!(doc.target(), doc.element_by_id("café"));
    for nowhere in ["", "top", "nowhere", ":~:text=nowhere"] {
        assert_eq!((step(doc, nowhere), doc.target()), (None, None), "{nowhere}");
    }
}

/// However many quotes a link has, however long they are and however often the page almost has them.
#[test]
fn a_link_reads_the_page_a_few_times_for_each_quote() {
    use crate::document::text_range::COMPARED;
    let (run, words) = ("a".repeat(20_000), "a ".repeat(10_000));
    let page = open(&format!("<p>{run}</p><p>{words}</p>"));
    let long = "a".repeat(10_000);
    let many = |q: &str| vec![q; 5000].join("&");
    for (name, link, quotes) in [
        ("many", many("text=zz"), 32),
        ("many with every part", many("text=z-,a,a,-z"), 32),
        ("long", format!("text={long}b"), 1),
        ("long before", format!("text={long}-,b"), 1),
        ("words", format!("text={}b", "a ".repeat(5000)), 1),
        ("no suffix", "text=a,-z".into(), 1),
        ("no end's suffix", "text=a,a,-z".into(), 1),
        ("no prefix", "text=a-,z,a,-a".into(), 1),
    ] {
        COMPARED.set(0);
        assert_eq!(quoted(&page, &link), [""; 0], "{name}");
        let (compared, all) = (COMPARED.get(), 40_000 * 4 * 2 * quotes + 2 * link.len());
        assert!(compared <= all, "{name}: {compared}");
    }
    // What's quoted after too many isn't marked.
    assert_eq!(quoted(&page, &many("text=a")).len(), QUOTES);
}

#[test]
fn a_quote_is_found_where_part_of_it_comes_just_before() {
    let doc = open("<p>so so so what, a a b aab aaab</p><p>one, one two</p><p>two one</p><p> </p><p>two three</p>");
    let one = |f: &str, want: &str| assert_eq!(quoted(&doc, f), [want], "{f}");
    one("text=so%20so%20what", "so so what");
    one("text=a%20b", "a b");
    one("text=aaab", "aaab");
    one("text=one%20two", "one two");
    // Over blocks, one with nothing in it.
    one("text=one-,two%20three", "two three");
    one("text=two,one,-two%20three", "two\ntwo one");
}
