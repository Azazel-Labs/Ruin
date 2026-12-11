use super::*;

#[test]
fn source_newlines_normalize_before_entities_without_changing_diagnostic_spans() {
    let html = "<div title='a\r\nb\rc&#13;'>a\r\nb\rc&#13;d &unknown;</div><pre>\r\nnext</pre>";
    let mut atoms = Atoms::default();
    let m = parse(SourceId(0), html, &mut atoms);
    let text: Vec<_> = m
        .tree
        .descendants(m.tree.root())
        .filter_map(|n| m.tree.node(n).text())
        .collect();
    assert_eq!(text, ["a\nb\nc\rd &unknown;", "next"]);
    let div = m.tree.children(m.tree.root()).next().unwrap();
    assert_eq!(
        m.tree
            .element(div)
            .unwrap()
            .attr(atoms.get("title").unwrap())
            .unwrap()
            .value,
        "a\nb\nc\r"
    );
    let error = m
        .diagnostics
        .iter()
        .find(|d| d.code == "bad-character-reference")
        .unwrap();
    let start = html.find("&unknown;").unwrap();
    assert_eq!(error.span, Span::new(start, start + 9));
}

#[test]
fn pre_ignores_one_normalized_lf_but_not_an_escaped_cr() {
    for (source, want) in [("\r\n\r\nx", "\nx"), ("\rx", "x"), ("&#10;x", "x"), ("&#13;x", "\rx")] {
        let mut atoms = Atoms::default();
        let m = parse(SourceId(0), &format!("<pre>{source}</pre>"), &mut atoms);
        let text: String = m
            .tree
            .descendants(m.tree.root())
            .filter_map(|n| m.tree.node(n).text())
            .collect();
        assert_eq!(text, want, "{source:?}");
    }
}
