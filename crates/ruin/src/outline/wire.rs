//! An outline and an element's details as bytes, for a link to another computer ([`crate::remote`]).

use super::{BoxSizes, BuiltBy, Details, Line, SourceLocation};
use crate::document::{CodeSite, NodeId, Rect, SourceId, Span};
use crate::paint::capture::{CaptureError, Reader, Writer};

/// The names [`super::details`] gives in [`Details::style`]: a name that isn't one of them is left out.
const STYLES: [&str; 19] = [
    "display",
    "position",
    "width",
    "height",
    "margin",
    "padding",
    "border-width",
    "flex-direction",
    "gap",
    "overflow",
    "color",
    "background-color",
    "font",
    "opacity",
    "transform",
    "visibility",
    "pointer-events",
    "appearance",
    "the look's value",
];

/// The words of [`Details::state`].
const STATES: [&str; 9] = [
    "focused",
    "focusable",
    "hovered",
    "disabled",
    "not displayed",
    "hidden",
    "clips",
    "passes the pointer",
    "drawn by the app",
];

pub(crate) fn write_node(w: &mut Writer, node: Option<NodeId>) {
    w.u64(node.map_or(0, NodeId::to_bits));
}

pub(crate) fn read_node(r: &mut Reader<'_>) -> Result<Option<NodeId>, CaptureError> {
    Ok(NodeId::from_bits(r.u64()?))
}

pub(crate) fn write_lines(w: &mut Writer, lines: &[Line]) {
    w.len(lines.len());
    for l in lines {
        write_node(w, Some(l.node));
        w.u32(u32::from(l.depth));
        w.str(&l.label);
        w.str(&l.site);
    }
}

pub(crate) fn read_lines(r: &mut Reader<'_>) -> Result<Vec<Line>, CaptureError> {
    let n = r.len(20)?;
    let mut lines: Vec<Line> = Vec::with_capacity(n);
    for _ in 0..n {
        let node = read_node(r)?.ok_or_else(|| r.error("an element without an id"))?;
        let depth = u16::try_from(r.u32()?).map_err(|_| r.error("an element too deep"))?;
        let (label, site) = (r.str()?, r.str()?);
        if let Some(before) = lines.last_mut()
            && depth > before.depth
        {
            (before.kids, before.open) = (true, true);
        }
        lines.push(Line {
            node,
            depth,
            label,
            site,
            kids: false,
            open: false,
            dim: false,
        });
    }
    Ok(lines)
}

pub(crate) fn write_strs(w: &mut Writer, strs: &[String]) {
    w.len(strs.len());
    for s in strs {
        w.str(s);
    }
}

pub(crate) fn read_strs(r: &mut Reader<'_>) -> Result<Vec<String>, CaptureError> {
    let n = r.len(4)?;
    (0..n).map(|_| r.str()).collect()
}

fn write_site(w: &mut Writer, site: &CodeSite) {
    w.str(&site.file);
    w.u32(site.line);
    w.u32(site.column);
    w.opt_str(site.function.as_deref());
}

fn read_site(r: &mut Reader<'_>) -> Result<CodeSite, CaptureError> {
    Ok(CodeSite {
        file: r.str()?.into(),
        line: r.u32()?,
        column: r.u32()?,
        function: r.opt_str()?.map(Into::into),
    })
}

pub(crate) fn write_details(w: &mut Writer, d: &Details) {
    w.str(&d.selector);
    w.bool(d.source.is_some());
    if let Some(s) = &d.source {
        w.u32(s.source.0);
        w.u32(s.span.start);
        w.u32(s.span.end);
        w.str(&s.name);
        w.u32(s.line);
        w.u32(s.column);
        w.str(&s.excerpt);
    }
    w.bool(d.built.site.is_some());
    if let Some(site) = &d.built.site {
        write_site(w, site);
    }
    w.bool(d.built.own);
    w.len(d.built.chain.len());
    for (label, site) in &d.built.chain {
        w.str(label);
        write_site(w, site);
    }
    w.bool(d.rect.is_some());
    if let Some(r) = d.rect {
        w.f32s(&[r.x, r.y, r.w, r.h]);
    }
    w.bool(d.sizes.is_some());
    if let Some(s) = &d.sizes {
        w.f32s(&s.content);
        w.bool(s.set[0]);
        w.bool(s.set[1]);
        for side in [s.padding, s.border, s.margin].as_flattened() {
            w.bool(side.is_some());
            w.f32s(&[side.unwrap_or_default()]);
        }
    }
    w.len(d.attrs.len());
    for (name, value) in &d.attrs {
        w.str(name);
        w.str(value);
    }
    w.len(d.style.len());
    for (name, value) in &d.style {
        w.str(name);
        w.str(value);
    }
    w.str(&d.text);
    w.len(d.state.len());
    for s in &d.state {
        w.str(s);
    }
}

fn read_sizes(r: &mut Reader<'_>) -> Result<BoxSizes, CaptureError> {
    let mut sizes = BoxSizes {
        content: r.f32s::<2>()?,
        set: [r.bool()?, r.bool()?],
        ..BoxSizes::default()
    };
    for ring in [&mut sizes.padding, &mut sizes.border, &mut sizes.margin] {
        for side in ring {
            let there = r.bool()?;
            let [px] = r.f32s::<1>()?;
            *side = there.then_some(px);
        }
    }
    Ok(sizes)
}

pub(crate) fn read_details(r: &mut Reader<'_>) -> Result<Details, CaptureError> {
    let selector = r.str()?;
    let source = if r.bool()? {
        Some(SourceLocation {
            source: SourceId(r.u32()?),
            span: Span {
                start: r.u32()?,
                end: r.u32()?,
            },
            name: r.str()?,
            line: r.u32()?,
            column: r.u32()?,
            excerpt: r.str()?,
        })
    } else {
        None
    };
    let site = r.bool()?.then(|| read_site(r)).transpose()?;
    let own = r.bool()?;
    let n = r.len(17)?;
    let chain = (0..n)
        .map(|_| Ok((r.str()?, read_site(r)?)))
        .collect::<Result<Vec<_>, CaptureError>>()?;
    let rect = r.bool()?.then(|| r.f32s::<4>()).transpose()?;
    let sizes = r.bool()?.then(|| read_sizes(r)).transpose()?;
    let n = r.len(8)?;
    let attrs = (0..n)
        .map(|_| Ok((r.str()?, r.str()?)))
        .collect::<Result<Vec<_>, CaptureError>>()?;
    let known = |names: &[&'static str], name: &str| names.iter().copied().find(|n| *n == name);
    let mut style = Vec::new();
    for _ in 0..r.len(8)? {
        let (name, value) = (r.str()?, r.str()?);
        style.extend(known(&STYLES, &name).map(|n| (n, value)));
    }
    let text = r.str()?;
    let mut state = Vec::new();
    for _ in 0..r.len(4)? {
        let word = r.str()?;
        state.extend(known(&STATES, &word));
    }
    Ok(Details {
        selector,
        source,
        built: BuiltBy { site, own, chain },
        rect: rect.map(|[x, y, w, h]| Rect { x, y, w, h }),
        sizes,
        attrs,
        style,
        text,
        state,
    })
}

#[cfg(test)]
mod tests {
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
}
