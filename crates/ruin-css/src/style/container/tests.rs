use super::*;
use crate::dom::{Atoms, Diagnostic, SourceId};
use crate::style::props::{Decl, parse};
use crate::style::sheet::{Origin, StyleSheet, parse_sheet};
use crate::style::token::tokenize;

fn sheet(css: &str) -> (StyleSheet, Vec<&'static str>) {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let s = parse_sheet(css, SourceId(0), 0, Origin::Author, &mut Atoms::default(), &mut diags);
    (s, diags.iter().map(|d| d.code).collect())
}

fn names(list: &[&str]) -> Option<Arc<[Arc<str>]>> {
    Some(list.iter().map(|&n| Arc::from(n)).collect())
}

#[test]
fn container_properties_parse() {
    let p = |name: &str, value: &str| parse(name, &tokenize(value));
    assert_eq!(
        p("container-type", "inline-size"),
        Ok(vec![Decl::ContainerType(ContainerKind::InlineSize)])
    );
    assert_eq!(
        p("container-type", "SIZE"),
        Ok(vec![Decl::ContainerType(ContainerKind::Size)])
    );
    assert!(matches!(
        p("container-type", "scroll-state"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert!(p("container-type", "size inline-size").is_err());
    assert_eq!(
        p("container-name", "card Side"),
        Ok(vec![Decl::ContainerName(names(&["card", "Side"]))])
    );
    assert_eq!(p("container-name", "none"), Ok(vec![Decl::ContainerName(None)]));
    for bad in ["none card", "card none", "and", "not", "or", "default", "card 3", ""] {
        assert!(p("container-name", bad).is_err(), "{bad}");
    }
    assert_eq!(
        p("container", "card / size"),
        Ok(vec![
            Decl::ContainerName(names(&["card"])),
            Decl::ContainerType(ContainerKind::Size)
        ])
    );
    assert_eq!(
        p("container", "none"),
        Ok(vec![
            Decl::ContainerName(None),
            Decl::ContainerType(ContainerKind::Normal)
        ])
    );
    assert!(p("container", "/ size").is_err());
    assert!(p("container", "card /").is_err());
}

#[test]
fn container_rules_parse_into_groups() {
    let (s, codes) = sheet(
        "@container card (inline-size > 10px) and (height < 5em) { a { color: red } }
         @container (width > 1px) { @container side (orientation: portrait) { b { color: red } } }
         .x { @container not ((width > 1px) or (min-height: 2px)) { color: red } }
         c { color: blue }",
    );
    assert!(codes.is_empty(), "{codes:?}");
    assert_eq!(s.containers.len(), 4);
    assert_eq!(s.containers[0].name.as_deref(), Some("card"));
    assert!(s.containers[0].query.block, "height reads the block axis");
    assert_eq!(s.containers[1].name, None);
    assert!(!s.containers[1].query.block);
    assert_eq!(s.containers[2].parent, Some(1));
    assert!(s.containers[2].query.block, "orientation reads both");
    assert_eq!(s.containers[3].parent, None);
    let groups: Vec<_> = s.rules.iter().map(|r| r.container).collect();
    assert_eq!(groups, [Some(0), Some(2), Some(3), None]);

    // Sizes against a container's content box.
    let mut scratch = Vec::new();
    let q = &s.containers[0].query;
    assert!(q.matches_size((11.0, 4.0), &mut scratch));
    assert!(!q.matches_size((10.0, 4.0), &mut scratch));
    assert!(!q.matches_size((11.0, 80.0), &mut scratch));
    let q = &s.containers[3].query;
    assert!(q.matches_size((0.0, 0.0), &mut scratch));
    assert!(!q.matches_size((5.0, 0.0), &mut scratch));
}

#[test]
fn container_rules_report_what_they_cant_answer() {
    for (css, code) in [
        (
            "@container style(--x: 1) { a { color: red } }",
            "unsupported-container-feature",
        ),
        (
            "@container (pointer: fine) { a { color: red } }",
            "unsupported-container-feature",
        ),
        (
            "@container (min-orientation: portrait) { a { color: red } }",
            "unsupported-container-feature",
        ),
        ("@container { a { color: red } }", "invalid-container"),
        ("@container card { a { color: red } }", "invalid-container"),
        (
            "@container none (width > 1px) { a { color: red } }",
            "invalid-container",
        ),
        (
            "@container (width > 1px), (height > 1px) { a { color: red } }",
            "invalid-container",
        ),
        (
            "@container (width > 1px) and (height > 1px) or (width < 9px) { a { color: red } }",
            "invalid-container",
        ),
        ("@container (width > 1px);", "invalid-container"),
    ] {
        let (s, codes) = sheet(css);
        assert_eq!(codes, [code], "{css}");
        // What's unknown is kept, and never holds; what doesn't parse is dropped.
        assert_eq!(
            s.rules.len(),
            usize::from(code == "unsupported-container-feature"),
            "{css}"
        );
    }
}
