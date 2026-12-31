
use super::*;
use crate::document::{Document, Viewport};
use crate::outline::{details, outline};

#[test]
fn what_a_page_is_reads_back_the_same() {
    let mut page = Document::from_html(
        "menu.html",
        r#"<body><div id="box" title="A box" style="overflow: hidden; pointer-events: none; visibility: hidden"><button
            disabled>Go</button></div><p style="display: none">Gone</p><p>Some <b>text</b></p><table><tr><td>1</table><i style="appearance: host(knob)"></i></body>"#,
    );
    page.update(Viewport {
        width: 320.0,
        height: 200.0,
        auto_height: false,
    });
    let lines = outline(&page);
    let mut w = Writer::new();
    write_lines(&mut w, &lines);
    let mut r = Reader::new(&w.bytes);
    assert_eq!(read_lines(&mut r).unwrap(), lines);
    assert!(r.done());
    for line in &lines {
        let said = details(&page, line.node);
        let mut w = Writer::new();
        write_details(&mut w, &said);
        let mut r = Reader::new(&w.bytes);
        assert_eq!(read_details(&mut r).unwrap(), said);
        assert!(r.done());
    }
}
