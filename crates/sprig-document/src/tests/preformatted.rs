use super::*;

#[test]
fn preformatted_blocks_match_explicit_css_and_preserve_programmatic_newlines() {
    let vp = Viewport {
        width: 220.0,
        height: 160.0,
        auto_height: false,
    };
    let mut doc = Document::from_html(
        "pre.html",
        "<body><pre id='p'>\n  one  two\nthree <b>bold</b></pre><p>After</p></body>",
    );
    let mut expected = Document::from_html(
        "pre-css.html",
        "<body><div id='p' style='display:block;white-space:pre;font-family:monospace;margin:1em 0;user-select:text'>  one  two\nthree <b>bold</b></div><p>After</p></body>",
    );
    for edited in [false, true] {
        if edited {
            for d in [&mut doc, &mut expected] {
                let p = d.element_by_id("p").unwrap();
                let text = d.tree().children(p).next().unwrap();
                d.set_text(text, "\n  changed  text\n");
                assert!(d.tree().node(text).text().unwrap().starts_with('\n'));
            }
        }
        doc.update(vp);
        expected.update(vp);
        let a = doc.current().unwrap().clone();
        let b = expected.current().unwrap().clone();
        assert!(doc.diagnostics().is_empty() && a.diagnostics.is_empty());
        let got = doc.render(&a, 1.5);
        let want = expected.render(&b, 1.5);
        assert!(got.pixels == want.pixels, "preformatted rendering after edit={edited}");
        let fresh = doc.frame(vp);
        assert!(
            doc.render(&fresh, 1.5).pixels == got.pixels,
            "incremental preformatted layout differs from fresh"
        );
    }
}

#[test]
fn whitespace_changes_and_edits_match_fresh_frames() {
    let mut doc = Document::from_html(
        "whitespace.html",
        "<style>body{margin:0} #p{width:50px} #p.preline{white-space:pre-line} #p.pre{white-space:pre} #p.prewrap{white-space:pre-wrap} #p.breakspaces{white-space:break-spaces}</style><div id='p'>  one \t two \n  three  </div>",
    );
    let p = doc.element_by_id("p").unwrap();
    let text = doc.tree().children(p).next().unwrap();
    for class in ["preline", "pre", "prewrap", "breakspaces", "", "preline"] {
        step(&mut doc, |d| {
            d.set_attr(p, "class", Some(class));
        });
        for value in [" short  \n lines ", "a\rb", " \n ", "plain text", "   "] {
            step(&mut doc, |d| {
                d.set_text(text, value);
            });
        }
    }
}
