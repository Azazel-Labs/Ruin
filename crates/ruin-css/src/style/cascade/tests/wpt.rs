//! web-platform-tests that read computed styles with JavaScript, which `ruin-conform --wpt` can't run: what each read,
//! as `conform/wpt-reads/record.js` recorded it in a browser, computed here. A test passes when each value it read
//! that its assertions accepted is what Ruin computes, or for the `--actual` and `--expected` pairs of css-mixins,
//! when the two are the same.

use super::*;
use crate::style::computed::{Content, ContentPart};
use crate::style::container::{ContainerKind, QueryContainer, ScrollState};

/// Counts what passes of the reads in the file `RUIN_WPT_READS` names, listing the others.
#[test]
#[ignore = "needs a recording, see conform/wpt-reads/README.md"]
fn recorded_reads() {
    let path = std::env::var("RUIN_WPT_READS").expect("RUIN_WPT_READS names a recording");
    let text = std::fs::read_to_string(path).expect("a recording");
    let mut files: Vec<(&str, [usize; 3])> = Vec::new();
    for test in text.split('\x1d').skip(1) {
        let mut parts = test.split('\x1e');
        let head: Vec<&str> = parts.next().unwrap().split('\x1f').collect();
        let [file, name, status] = head[..] else {
            panic!("{head:?}")
        };
        let reads: Vec<Vec<&str>> = parts.map(|r| r.splitn(5, '\x1f').collect()).collect();
        if files.last().is_none_or(|(f, _)| *f != file) {
            files.push((file, [0; 3]));
        }
        let counts = &mut files.last_mut().unwrap().1;
        let result = if status == "pass" || reads.iter().any(|r| r[2] == "--expected") {
            check(file, &reads)
        } else {
            Err("not accepted by the browser that recorded it".into())
        };
        match result {
            Ok(true) => counts[0] += 1,
            Ok(false) => counts[2] += 1,
            Err(why) => {
                counts[1] += 1;
                println!("FAIL {file} | {name}: {why}");
            }
        }
    }
    let mut total = [0; 3];
    for (file, counts) in &files {
        println!(
            "{file}: {} pass, {} fail, {} read nothing Ruin has",
            counts[0], counts[1], counts[2]
        );
        for (t, c) in total.iter_mut().zip(counts) {
            *t += c;
        }
    }
    println!(
        "total: {} pass, {} fail, {} read nothing Ruin has",
        total[0], total[1], total[2]
    );
}

/// Whether a test's reads pass, `false` when there's nothing to compare.
fn check(file: &str, reads: &[Vec<&str>]) -> Result<bool, String> {
    let mut any = false;
    let mut actual = None;
    // One that's not followed by an `--expected` is what the browser said.
    let alone = |actual: Option<(String, Vec<Diagnostic>, String)>| match actual {
        Some((a, diags, value)) if !same(&a, &value) => Err(format!("`{a}`, not `{value}` {:?}", codes(&diags))),
        _ => Ok(()),
    };
    // A browser says a URL whole, and Ruin keeps it as the page has it.
    let folder = format!(
        "http://wpt.test/{}/",
        file.rsplit_once('/').map_or("", |(folder, _)| folder)
    );
    for r in reads {
        let [path, pseudo, prop, value, html] = r[..] else {
            panic!("{r:?}")
        };
        let value = &*value.replace(&folder, "");
        if path == "none" {
            continue;
        }
        if !pseudo.is_empty() {
            return Ok(false);
        }
        let d = page(html, None);
        let node = at(&d, path);
        let Some(style) = d.styles.get(node) else {
            return Err("not displayed".into());
        };
        if prop.starts_with("--") {
            any = true;
            let found = style
                .custom_property(prop)
                .map(|v| substitute(v, style, 0).unwrap_or_default());
            let found = found.unwrap_or_default();
            if prop == "--actual" {
                alone(actual.replace((found, d.diags, value.to_owned())))?;
                continue;
            }
            if prop == "--expected" {
                let (a, diags, _) = actual.take().unwrap_or_default();
                assert_eq!(
                    found.is_empty(),
                    value.is_empty(),
                    "what's expected is read from the page"
                );
                if !same(&a, &found) {
                    return Err(format!("`{a}`, not `{found}` {:?}", codes(&diags)));
                }
                continue;
            }
            if !same(&found, value) {
                return Err(format!("`{prop}` is `{found}`, not `{value}` {:?}", codes(&d.diags)));
            }
            continue;
        }
        // The same page with the value said outright computes the same style, if it's right.
        let parsed = props::parse(prop, &tokenize(value));
        if parsed.is_err() {
            continue;
        }
        any = true;
        // With no layout here, the size of an empty block in the body stands for `auto`: 800px less the body's margins.
        if (prop, value) == ("width", "784px") && matches!(style.width, Size::Auto)
            || (prop, value) == ("height", "0px") && matches!(style.height, Size::Auto)
        {
            continue;
        }
        // What's never been set isn't kept as what's set to the same is.
        let unset = [
            ("animation-name", "none"),
            ("transition-duration", "0s"),
            ("font-family", "Times New Roman"),
        ];
        let value = if unset.contains(&(prop, value)) {
            "initial"
        } else {
            value
        };
        let said = page(html, Some((path, &format!("{prop}: {value} !important"))));
        let (a, b) = (style, said.styles.get(at(&said, path)).unwrap());
        let mut b = b.clone();
        b.important = a.important;
        b.color_set = a.color_set;
        // Lengths of the element's own font size are kept as they're written.
        let lengths = |s: &ComputedStyle| s.length_ctx(d.styles.root, (800.0, 600.0));
        for (side, width) in b.border_width.iter_mut().enumerate() {
            if a.border_width[side].resolve(0.0, &lengths(a)) == width.resolve(0.0, &lengths(a)) {
                *width = a.border_width[side];
            }
        }
        if let (Size::Length(x), Size::Length(y)) = (&a.width, &b.width)
            && (x.resolve(784.0, &lengths(a)) - y.resolve(784.0, &lengths(a))).abs() < 1.0 / 32.0
        {
            b.width = a.width;
        }
        // `content: attr(name)` is read as it's drawn.
        if let Content::Parts(parts) = &a.content
            && let [ContentPart::Attr(name)] = &**parts
        {
            let read = d.atoms.get(name).and_then(|n| d.tree.element(node)?.attr(n));
            let read: Arc<str> = read.map_or("", |r| &r.value).into();
            if b.content == Content::Parts(Arc::from([ContentPart::Text(read)])) {
                b.content = a.content.clone();
            }
        }
        if *a != b {
            return Err(format!("`{prop}` isn't `{value}` {:?}", codes(&d.diags)));
        }
    }
    alone(actual)?;
    Ok(any)
}

fn codes(d: &[Diagnostic]) -> Vec<(&'static str, &str)> {
    d.iter().map(|d| (d.code, &*d.message)).collect()
}

/// Whether two values are the same, but for how they're written.
fn same(a: &str, b: &str) -> bool {
    let plain = |s: &str| -> String {
        let toks = tokenize(s);
        let mut out = String::new();
        for t in crate::style::function::trim(&toks) {
            match t.tok {
                Tok::Whitespace => out.push(' '),
                Tok::Number(n) => out.push_str(&format!("{n:.3}")),
                Tok::Percentage(n) => out.push_str(&format!("{n:.3}%")),
                Tok::Dimension(n, u) => out.push_str(&format!("{n:.3}{u}")),
                _ => out.push_str(&s[t.span.start as usize..t.span.end as usize]),
            }
        }
        out
    };
    let color = |s: &str| {
        let decl = props::parse("color", &tokenize(s)).ok()?.pop()?;
        matches!(decl, Decl::Color(ColorValue::Color(_))).then_some(decl)
    };
    plain(a) == plain(b) || color(a).is_some() && color(a) == color(b)
}

fn at(d: &Doc, path: &str) -> NodeId {
    let html = d
        .tree
        .children(d.tree.root())
        .find(|&n| d.tree.element(n).is_some())
        .expect("an html element");
    path.split(',').filter(|p| !p.is_empty()).fold(html, |n, k| {
        let k: usize = k.parse().unwrap();
        d.tree
            .children(n)
            .filter(|&c| d.tree.element(c).is_some())
            .nth(k)
            .unwrap_or(n)
    })
}

/// Styles a page with the sheets in its `style` elements, and with `extra` declarations on the element at a path.
fn page(html: &str, extra: Option<(&str, &str)>) -> Doc {
    let mut atoms = Atoms::default();
    let mut m = parse(SourceId(0), html, &mut atoms);
    let mut diags = Vec::new();
    let mut sheets = vec![parse_sheet(
        crate::style::USER_AGENT_CSS,
        SourceId(1),
        0,
        Origin::UserAgent,
        &mut atoms,
        &mut diags,
    )];
    let style = atoms.intern("style");
    for b in &m.style_blocks {
        let mut sheet = parse_sheet(&b.text, SourceId(2), 0, Origin::Author, &mut atoms, &mut diags);
        sheet.owner = Some(b.node);
        sheets.push(sheet);
    }
    if let Some((path, css)) = extra {
        let mut d = Doc {
            tree: m.tree,
            atoms: Atoms::default(),
            styles: Styles::default(),
            diags: Vec::new(),
            sheets: Vec::new(),
            index: RuleIndex::default(),
        };
        let node = at(&d, path);
        let e = d.tree.element_mut(node).unwrap();
        match e.attrs.iter_mut().find(|a| a.name == style) {
            Some(a) => a.value = format!("{};{css}", a.value).into(),
            None => e.attrs.push(crate::dom::Attr {
                name: style,
                value: css.into(),
                value_span: Default::default(),
            }),
        }
        m.tree = d.tree;
    }
    let mut index = RuleIndex::new(&sheets, (800.0, 600.0));
    let mut styled = |index: &RuleIndex, diags: &mut Vec<Diagnostic>| {
        compute(
            CascadeInput {
                tree: &m.tree,
                atoms: &mut atoms,
                sheets: &sheets,
                index,
                source: SourceId(0),
                viewport: (800.0, 600.0),
                fonts: None,
            },
            diags,
        )
    };
    let mut styles = styled(&index, &mut diags);
    // A container is as big as it says, or as wide as a block in the body.
    if index.container_queries() {
        for _ in 0..2 {
            let px = |s: &Size, auto: f32| match s {
                Size::Length(Length::Px(px)) => *px,
                _ => auto,
            };
            let containers = m.tree.descendants(m.tree.root()).filter_map(|n| {
                let s = styles.get(n)?;
                let size = (px(&s.width, 784.0), px(&s.height, 0.0));
                let container = s.container.clone();
                (container.kind != ContainerKind::Normal).then_some((
                    n,
                    QueryContainer {
                        container,
                        size,
                        state: ScrollState::default(),
                    },
                ))
            });
            let containers = containers.collect();
            index.set_containers(&sheets, containers, false, &mut Vec::new());
            styles = styled(&index, &mut Vec::new());
        }
    }
    Doc {
        tree: m.tree,
        atoms,
        styles,
        diags,
        sheets,
        index,
    }
}
