use super::*;

#[test]
fn trimming_follows_restyles_and_text_changes() {
    let mut doc = Document::from_html(
        "text_box.html",
        r#"
        <style>
            body { margin: 0; font-size: 20px; line-height: 40px }
            p { margin: 0 }
            .trim { text-box: trim-both cap alphabetic }
            .ink { text-box: trim-both ink }
            .pad { padding-top: 3px }
        </style>
        <div id="outer"><div id="inner"><p id="a">First</p><p id="b">Last</p></div></div><p>after</p>
        <div class="row" style="display: flex"><span id="s">label</span></div>
    "#,
    );
    let [outer, inner, a, b, s] = ["outer", "inner", "a", "b", "s"].map(|id| doc.element_by_id(id).unwrap());
    let text = doc.tree().children(a).next().unwrap();
    step(&mut doc, |_| {});
    step(&mut doc, |d| assert!(d.set_class(outer, "trim", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(inner, "pad", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(inner, "pad", false).changed()));
    step(&mut doc, |d| assert!(d.set_text(text, "Changed").changed()));
    step(&mut doc, |d| assert!(d.set_class(outer, "trim", false).changed()));
    step(&mut doc, |d| assert!(d.set_class(outer, "ink", true).changed()));
    step(&mut doc, |d| assert!(d.set_text(text, "xo").changed()));
    step(&mut doc, |d| assert!(d.set_class(b, "trim", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(s, "trim", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(outer, "ink", false).changed()));
}

#[test]
fn trimming_an_inline_element_warns() {
    let mut doc = Document::from_html(
        "text_box_inline.html",
        r#"<style>.trim { text-box: trim-both cap alphabetic }</style>
        <p><span class="trim">inline</span> <span class="trim" style="display: inline-block">boxed</span></p>
        <p class="trim">block</p>"#,
    );
    doc.update(viewport());
    let d = &doc.current().unwrap().diagnostics;
    let codes: Vec<_> = d.iter().map(|d| (d.code, d.message.as_str())).collect();
    assert_eq!(d.len(), 1, "{codes:?}");
    assert_eq!(d[0].code, "unsupported-value");
}
