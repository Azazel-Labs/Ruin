//! What the parser makes of a page, and what it says about it.
use super::*;

fn parse_str(s: &str) -> (Markup, Atoms) {
    let mut atoms = Atoms::default();
    let m = parse(SourceId(0), s, &mut atoms);
    (m, atoms)
}

/// The tree as `tag(children)` and quoted text, for compact assertions.
fn shape(m: &Markup, atoms: &Atoms) -> String {
    fn walk(t: &Tree, atoms: &Atoms, id: NodeId, out: &mut String) {
        match &t.node(id).kind {
            NodeKind::Document => {}
            NodeKind::Text(s) => {
                out.push_str(&format!("{s:?}"));
                return;
            }
            NodeKind::Element(e) => out.push_str(atoms.name(e.tag)),
        }
        let kids: Vec<_> = t.children(id).collect();
        if !kids.is_empty() {
            out.push('(');
            for (i, k) in kids.into_iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                walk(t, atoms, k, out);
            }
            out.push(')');
        }
    }
    let mut s = String::new();
    walk(&m.tree, atoms, m.tree.root(), &mut s);
    s
}

fn codes(m: &Markup) -> Vec<&'static str> {
    m.diagnostics.iter().map(|d| d.code).collect()
}

/// Text after a tag that never closed is read as its attributes, and may be in any script.
#[test]
fn a_character_out_of_place_in_a_tag_is_told_of_whole() {
    let html = "<p — naïve 日本</p>";
    let (m, _) = parse_str(html);
    let bad = m.diagnostics.iter().find(|d| d.code == "bad-attribute").unwrap();
    assert_eq!(&html[bad.span.start as usize..bad.span.end as usize], "—");
    for d in &m.diagnostics {
        assert!(html.get(d.span.start as usize..d.span.end as usize).is_some(), "{d:?}");
    }
}

#[test]
fn pre_ignores_just_the_immediate_first_newline_and_keeps_markup() {
    for newline in ["\n", "\r\n", "&#10;", "&#xA;"] {
        let (m, atoms) = parse_str(&format!("<pre>{newline}\n  a <b>b</b> &lt;c&gt;</pre>"));
        assert!(m.diagnostics.is_empty());
        assert_eq!(shape(&m, &atoms), r#"(pre("\n  a " b("b") " <c>"))"#);
    }
    let (m, atoms) = parse_str("<pre>\r  a</pre>");
    assert_eq!(shape(&m, &atoms), r#"(pre("  a"))"#);
    for html in ["<pre><!--comment-->\n x</pre>", "<pre><b></b>\n x</pre>"] {
        let (m, _) = parse_str(html);
        let text = m
            .tree
            .descendants(m.tree.root())
            .filter_map(|n| m.tree.node(n).text())
            .collect::<String>();
        assert_eq!(text, "\n x");
    }
}

#[test]
fn parses_elements_attributes_and_text() {
    let (m, atoms) =
        parse_str(r#"<!doctype html><div id="a" class="x  y"><p>Hi &amp; <b>bye</b></p><br><img src="i.png"/></div>"#);
    assert_eq!(shape(&m, &atoms), r#"(div(p("Hi & " b("bye")) br img))"#);
    let div = m.tree.children(m.tree.root()).next().unwrap();
    let e = m.tree.element(div).unwrap();
    assert_eq!(e.id.map(|a| atoms.name(a)), Some("a"));
    assert_eq!(e.classes.iter().map(|&c| atoms.name(c)).collect::<Vec<_>>(), ["x", "y"]);
    assert!(codes(&m).is_empty(), "{:?}", codes(&m));
}

#[test]
fn collects_style_blocks_and_links() {
    let src = "<head><link rel=\"StyleSheet\" href=\"a.css\" media=\"screen\"><style media=\"print\">p { color: red }</style></head>";
    let (m, atoms) = parse_str(src);
    assert_eq!(m.style_links.len(), 1);
    assert_eq!(m.style_links[0].href, "a.css");
    assert_eq!(m.style_links[0].after_blocks, 0);
    let media = atoms.get("media").unwrap();
    assert_eq!(
        m.tree
            .element(m.style_links[0].node)
            .unwrap()
            .attr(media)
            .unwrap()
            .value,
        "screen"
    );
    assert_eq!(m.style_blocks.len(), 1);
    let b = &m.style_blocks[0];
    assert_eq!(b.text, "p { color: red }");
    assert_eq!(m.tree.element(b.node).unwrap().attr(media).unwrap().value, "print");
    assert_eq!(&src[b.offset as usize..][..1], "p");
    assert!(m.diagnostics.is_empty());
}

#[test]
fn reports_unclosed_and_stray_tags_where_they_are() {
    let (m, atoms) = parse_str("<div><span>a</div></p>");
    assert_eq!(shape(&m, &atoms), r#"(div(span("a")))"#);
    assert_eq!(codes(&m), ["unclosed-element", "stray-end-tag"]);
    assert_eq!(m.diagnostics[0].span, Span::new(5, 11));
    let (m, _) = parse_str("<section><p>x</p>");
    assert_eq!(codes(&m), ["unclosed-element"]);
}

#[test]
fn body_closes_the_head() {
    let (m, atoms) = parse_str("<html><head><title>t</title><head/><body><p>x</p></body></html>");
    assert_eq!(shape(&m, &atoms), r#"(html(head(title("t")) body(p("x"))))"#);
    assert_eq!(codes(&m), ["duplicate-head"]);
    let (m, atoms) = parse_str("<html><head><style></style><body>y</body></html>");
    assert_eq!(shape(&m, &atoms), r#"(html(head(style) body("y")))"#);
    assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
}

#[test]
fn suggests_known_names() {
    let (m, _) = parse_str(r#"<dvi clas="a"></dvi>"#);
    let help: Vec<_> = m.diagnostics.iter().map(|d| d.help.clone().unwrap()).collect();
    assert_eq!(codes(&m), ["unknown-element", "unknown-attribute"]);
    assert_eq!(help[0], "did you mean `<div>`?");
    assert_eq!(help[1], "did you mean `class`?");
}

/// A table's parts are known, and those HTML lets a page leave open are closed as it does.
#[test]
fn a_tables_parts_close_each_other() {
    let (m, _) = parse_str(
        "<table><caption>c</caption><colgroup><col></colgroup><thead><tr><th>a</th></tr></thead><tbody><tr><td \
         colspan=\"2\" rowspan=\"0\">b</td></tr></tbody></table>",
    );
    assert_eq!(codes(&m), [""; 0], "{:?}", m.diagnostics);
    let (m, atoms) = parse_str("<table><thead><tr><th>a<th>b<tbody><tr><td>c<tr><td>d</table>");
    assert_eq!(codes(&m), ["implied-end-tag"; 9], "{:?}", m.diagnostics);
    let tag = |n| m.tree.element(n).map(|e| atoms.name(e.tag).to_string());
    let table = m.tree.children(m.tree.root()).next().unwrap();
    let groups: Vec<_> = m.tree.children(table).collect();
    assert_eq!(
        groups.iter().map(|&g| tag(g).unwrap()).collect::<Vec<_>>(),
        ["thead", "tbody"]
    );
    assert_eq!(m.tree.children(groups[1]).count(), 2);
    for (html, parts) in [
        ("<table><colgroup><td>a</table>", ["colgroup", "td"]),
        ("<table><caption>c<td>a</table>", ["caption", "td"]),
    ] {
        let (m, atoms) = parse_str(html);
        let table = m.tree.children(m.tree.root()).next().unwrap();
        let tag = |n| atoms.name(m.tree.element(n).unwrap().tag).to_string();
        assert_eq!(m.tree.children(table).map(tag).collect::<Vec<_>>(), parts, "{html}");
    }
}

/// HTML's own form attributes that Ruin leaves to the app say so: they aren't the page's own data.
#[test]
fn form_attributes_say_what_to_do_instead() {
    let (m, _) = parse_str("<form><fieldset><legend>Name</legend><input></fieldset></form>");
    assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
    for name in ["action", "autocomplete", "enctype", "formaction", "pattern"] {
        let (m, _) = parse_str(&format!("<input {name}=\"x\">"));
        assert_eq!(codes(&m), ["unknown-attribute"], "{name}");
        let help = m.diagnostics[0].help.as_deref().unwrap();
        assert!(
            help.contains("your code") || help.contains("no browser"),
            "{name}: {help}"
        );
    }
    let (m, _) = parse_str("<fieldset disabled></fieldset>");
    assert_eq!(codes(&m), ["unsupported-attribute"]);
    // A dialog's form is the one kind whose method does something.
    for name in ["method", "formmethod"] {
        let (m, _) = parse_str(&format!("<form><button {name}=\"Dialog\">Close</button></form>"));
        assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
        let (m, _) = parse_str(&format!("<form><button {name}=\"post\">Send</button></form>"));
        assert_eq!(codes(&m), ["unsupported-attribute"], "{name}");
        assert!(m.diagnostics[0].help.as_deref().unwrap().contains("your code"));
    }
}

/// No element of HTML's that Ruin doesn't know is taken for another's typo.
#[test]
fn html_isnt_a_typo() {
    for name in [
        "audio", "base", "bdi", "bdo", "data", "datalist", "desc", "details", "dialog", "dir", "embed", "fieldset",
        "filter", "font", "hgroup", "iframe", "image", "legend", "map", "menu", "meter", "mpath", "noscript", "object",
        "output", "pattern", "picture", "progress", "search", "set", "source", "summary", "template", "track", "tt",
        "video", "view", "wbr",
    ] {
        let (m, _) = parse_str(&format!("<{name}></{name}>"));
        let help = m.diagnostics.iter().filter_map(|d| d.help.as_deref());
        assert!(
            !help.into_iter().any(|h| h.contains("did you mean")),
            "{name}: {:?}",
            m.diagnostics
        );
    }
}

/// A custom element's name (a hyphen in it) is the page's to give, with whatever attributes it reads.
#[test]
fn takes_custom_elements_and_their_attributes() {
    let (m, atoms) = parse_str(r#"<my-knob steps="5" value="2"><span>x</span></my-knob>"#);
    assert_eq!(shape(&m, &atoms), r#"(my-knob(span("x")))"#);
    assert!(m.diagnostics.is_empty(), "{:?}", m.diagnostics);
    let (m, _) = parse_str(r#"<myknob steps="5"></myknob><ruin-knob></ruin-knob>"#);
    assert_eq!(codes(&m), ["unknown-element", "unknown-attribute", "unknown-element"]);
}

/// Names are looked up once each, but every use of one is told about: an unknown or planned name each time it
/// appears, the same name as a tag and as an attribute apart, and SVG's capitals kept quiet.
#[test]
fn tells_every_use_of_a_name() {
    let (m, atoms) = parse_str(
        r#"<dvi clas="a"></dvi><dvi clas="b" class="c"></dvi><scene style="x"></scene>
           <style></style><scene style="y"></scene><svg viewBox="0 0 1 1"></svg><div title="t" data-x="1"></div>"#,
    );
    assert_eq!(
        codes(&m),
        [
            "unknown-element",
            "unknown-attribute",
            "unknown-element",
            "unknown-attribute",
            "planned-element",
            "planned-element"
        ]
    );
    assert_eq!(m.diagnostics[2].span, Span::new(21, 24));
    let svg = m
        .tree
        .descendants(m.tree.root())
        .find(|&n| m.tree.element(n).is_some_and(|e| atoms.name(e.tag) == "svg"))
        .unwrap();
    let attrs = &m.tree.element(svg).unwrap().attrs;
    assert_eq!(atoms.name(attrs[0].name), "viewbox");
}

#[test]
fn attributes_are_lowercase_and_a_components_inputs_may_have_capitals() {
    let (m, atoms) = parse_str("<x-card showHealth='{{false}}' bind:displayName='{{name}}' CLASS='a'/>");
    assert_eq!(codes(&m), ["uppercase-name"]);
    let host = m
        .tree
        .descendants(m.tree.root())
        .find_map(|n| m.tree.element(n).filter(|e| atoms.name(e.tag) == "x-card"))
        .unwrap();
    assert_eq!(
        host.attrs.iter().map(|a| atoms.name(a.name)).collect::<Vec<_>>(),
        ["showhealth", "bind:displayname", "class"]
    );
}

#[test]
fn warns_but_reads_sloppy_markup() {
    let (m, atoms) = parse_str("<DIV class=a>x &foo; &amp</DIV>");
    assert_eq!(shape(&m, &atoms), r#"(div("x &foo; &amp"))"#);
    assert_eq!(
        codes(&m),
        [
            "uppercase-name",
            "unquoted-attribute",
            "bad-character-reference",
            "bad-character-reference",
            "uppercase-name"
        ]
    );
}

#[test]
fn reads_left_out_end_tags_as_html_does() {
    let (m, atoms) = parse_str("<ul><li>a<li>b</ul><select><option>red<option>green</select>");
    assert_eq!(
        shape(&m, &atoms),
        r#"(ul(li("a") li("b")) select(option("red") option("green")))"#
    );
    assert!(codes(&m).iter().all(|&c| c == "implied-end-tag"), "{:?}", codes(&m));
    assert_eq!(codes(&m).len(), 4);
    let (m, atoms) = parse_str("<p>one<p>two<div>x</div><dl><dt>t<dd>d</dl>");
    assert_eq!(shape(&m, &atoms), r#"(p("one") p("two") div("x") dl(dt("t") dd("d")))"#);
    let (m, atoms) = parse_str("<table><tr><td>1<td>2<tr><td>3</table>");
    assert_eq!(shape(&m, &atoms), r#"(table(tr(td("1") td("2")) tr(td("3"))))"#);
    let (m, atoms) = parse_str("<ruby>a<rp>(<rt>x<rp>)<rb>b<rt>y</ruby>");
    assert_eq!(
        shape(&m, &atoms),
        r#"(ruby("a" rp("(") rt("x") rp(")") rb("b") rt("y")))"#
    );
    assert!(codes(&m).iter().all(|&c| c == "implied-end-tag"), "{:?}", codes(&m));
    // An item in a nested list stays in it, and other elements left open are still errors.
    let (m, atoms) = parse_str("<ul><li>a<ul><li>b</ul></li></ul><div><span>x</div>");
    assert_eq!(shape(&m, &atoms), r#"(ul(li("a" ul(li("b")))) div(span("x")))"#);
    assert_eq!(codes(&m), ["implied-end-tag", "unclosed-element"]);
}

#[test]
fn decodes_every_named_and_numeric_reference() {
    let (m, atoms) =
        parse_str("<p>a&ZeroWidthSpace;b &NotEqualTilde; &bsol;&quot; &#x41;&#66; &#128; &#0; &#xD800;</p>");
    assert_eq!(shape(&m, &atoms), r#"(p("a\u{200b}b ≂\u{338} \\\" AB € � �"))"#);
    assert!(codes(&m).is_empty());
    // Names are matched exactly, case and all.
    let (m, _) = parse_str("<p>&zerowidthspace; &#; &#x;</p>");
    assert_eq!(codes(&m), ["bad-character-reference"; 3]);
}

#[test]
fn aria_is_read_and_what_isnt_is_said() {
    let (m, _) = parse_str(
        r#"<div role="dialog" aria-label="Settings" aria-modal="true"><p role="status" aria-live="polite">ok</p></div>"#,
    );
    assert!(codes(&m).is_empty(), "{:?}", m.diagnostics);
    let (m, _) = parse_str(r#"<div role="dialgo" aria-flowto="x"><span role="button presentation">a</span></div>"#);
    assert_eq!(codes(&m), ["unknown-role", "planned-attribute"]);
    assert!(m.diagnostics[0].message.contains("dialgo"));
}

#[test]
fn recognizes_explicit_direction_and_reports_automatic_direction() {
    let (m, _) = parse_str(r#"<div dir="ltr"><p dir="rtl">123!</p><p dir="auto">text</p></div>"#);
    assert_eq!(codes(&m), ["planned-attribute-value"]);
    assert!(m.diagnostics[0].message.contains("automatic paragraph direction"));
}

#[test]
fn svg_identity_and_html_integration_points_are_kept_on_elements() {
    let (m, atoms) =
        parse_str("<div><svg><g/><title><span>x</span></title><desc><b>y</b></desc></svg><span>z</span></div>");
    let namespaces: Vec<_> = m
        .tree
        .descendants(m.tree.root())
        .filter_map(|n| {
            let e = m.tree.element(n)?;
            Some((atoms.name(e.tag), e.namespace))
        })
        .collect();
    use Namespace::{Html, Svg};
    assert_eq!(
        namespaces,
        [
            ("div", Html),
            ("svg", Svg),
            ("g", Svg),
            ("title", Svg),
            ("span", Html),
            ("desc", Svg),
            ("b", Html),
            ("span", Html)
        ]
    );
    let mut atoms = Atoms::default();
    let fragment = parse_in(SourceId(0), "<g><circle/></g>", &mut atoms, Svg);
    assert!(
        fragment
            .tree
            .descendants(fragment.tree.root())
            .all(|n| fragment.tree.element(n).is_none_or(|e| e.namespace == Svg))
    );
}

#[test]
fn svg_pattern_attributes_report_bad_values_and_unsupported_uses_at_their_source() {
    let source = r##"<svg>
        <pattern id="p" width="0" height="25%" patternUnits="userSpaceOnUse" patternContentUnits="objectBoundingBox"
          patternTransform="rotate(90) translate(5, 5)"/>
        <pattern width="-1" height="1px%" x="Infinity" patternUnits="unknown" patternContentUnits="object"
          patternTransform="rotate(2,3)" href="#p"/>
        <pattern patternTransform="scale(1e38) scale(10)"/>
        <rect patternTransform="scale(2)"/>
        </svg>"##;
    let (markup, _) = parse_str(source);
    let found: Vec<_> = markup
        .diagnostics
        .iter()
        .map(|d| {
            assert!(d.help.is_some());
            (d.code, &source[d.span.start as usize..d.span.end as usize])
        })
        .collect();
    assert_eq!(
        found,
        [
            ("unsupported-attribute-value", "-1"),
            ("unsupported-attribute-value", "1px%"),
            ("unsupported-attribute-value", "Infinity"),
            ("unsupported-attribute-value", "unknown"),
            ("unsupported-attribute-value", "object"),
            ("unsupported-attribute-value", "rotate(2,3)"),
            ("unsupported-attribute", "href"),
            ("unsupported-attribute-value", "scale(1e38) scale(10)"),
            ("unsupported-attribute", "patternTransform"),
        ]
    );
}
