use super::*;

#[test]
fn inserted_inline_diagnostics_keep_the_fragments_source() {
    let mut doc = Document::from_html("page.html", "<body></body>");
    let body = doc.body().unwrap();
    doc.update(viewport());
    let fragment = "\n<div style='colr: red; width: 40px'>Text</div>";
    step(&mut doc, |doc| {
        doc.insert_html(body, None, fragment).unwrap();
    });
    let check = |doc: &Document, diagnostics: &[Diagnostic]| {
        let diagnostic = diagnostics.iter().find(|d| d.code == "unknown-property").unwrap();
        let source = doc.sources().get(diagnostic.source);
        assert_eq!(source.name, "inserted html");
        assert_eq!(source.text, fragment);
        assert_eq!(source.line_col(diagnostic.span.start), (2, 13));
        assert!(doc.render_diagnostics(diagnostics).contains("inserted html:2:13"));
    };
    check(&doc, &doc.current().unwrap().diagnostics);
    let fresh = doc.frame(viewport());
    check(&doc, &fresh.diagnostics);
}

#[test]
fn cloned_template_inline_errors_refer_to_the_template() {
    let mut doc = Document::from_html("page.html", "<body></body>");
    let body = doc.body().unwrap();
    let html = "\n <div style='widht: 20px'>Template</div>";
    let template = doc.template(html).unwrap();
    step(&mut doc, |doc| {
        doc.insert_template(body, None, &template).unwrap();
    });
    let diagnostic = doc
        .current()
        .unwrap()
        .diagnostics
        .iter()
        .find(|d| d.code == "unknown-property")
        .unwrap();
    let source = doc.sources().get(diagnostic.source);
    assert_eq!(source.name, "template");
    assert_eq!(source.text, html);
    assert_eq!(source.line_col(diagnostic.span.start), (2, 14));
}
