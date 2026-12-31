//! A page's frame kept by value: its baked display list, the elements its commands draw for (as text), and what
//! the CPU did to make it and why. What a frame capture holds of the document (see [`Document::capture_page`]);
//! the renderer's side is added by `ruin::render::capture`.

use std::hash::Hash;

use super::*;
use crate::paint::capture::{CaptureError, ListCapture, Reader, Writer};
use crate::text::GlyphFont;

/// No element: a command no box drew, in [`PageCapture::cmd_elements`].
pub const NO_ELEMENT: u32 = u32::MAX;

/// An element a captured frame draws, as text: what it was at capture, with no reference into the page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapturedElement {
    /// Its id's bits ([`NodeId::to_bits`]): [`NodeId::from_bits`] finds it in the page if it's still there.
    pub node: u64,
    /// `tag#id.class`, and its ancestors' down to it, joined by ` > `.
    pub label: String,
    pub path: String,
    /// Where it was made: the Rust (or C) call that made it, or its markup's file, line and column.
    pub site: Option<String>,
    /// The declarations that won the cascade for what it draws (backgrounds, borders, shadows, color, opacity,
    /// filters, transforms, clips), each with where it was written. Empty unless the `inspect` feature is on.
    pub declarations: Vec<CapturedDeclaration>,
}

/// A declaration that styles what a captured element draws.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CapturedDeclaration {
    /// The longhand, and the declaration as written (`box-shadow: 0 0 40px #0ff8`).
    pub property: String,
    pub text: String,
    /// `hud.css:232:5`, or `inline style`.
    pub site: String,
}

/// What the captured update touched, by element ([`PageCapture::elements`] indices).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CapturedDetail {
    pub restyled: Vec<u32>,
    pub relaid: Vec<u32>,
    /// The blocks whose text was laid out again.
    pub texts: Vec<u32>,
    pub repainted: Vec<u32>,
    pub scrolled: Vec<u32>,
    pub translated: Vec<u32>,
    /// Each pass's paint path and why it fell back to it.
    pub passes: Vec<(PaintPath, Option<Fallback>)>,
}

/// A frame of a page, kept by value: its baked display list, the elements its commands draw for and what the CPU
/// did to make it (see [`Document::capture_page`]).
#[derive(Clone, Debug)]
pub struct PageCapture {
    /// The viewport in CSS pixels, the scale to device pixels the list is drawn at, and the clock's time.
    pub viewport: Viewport,
    pub scale: f32,
    pub time: f64,
    /// The list, at `scale`, baked, with its glyph outlines and images.
    pub list: ListCapture,
    pub elements: Vec<CapturedElement>,
    /// Parallel to the list's commands: the element each draws for, or [`NO_ELEMENT`].
    pub cmd_elements: Vec<u32>,
    /// The frame history up to and including the captured update, oldest first.
    pub history: Vec<FrameRecord>,
    /// Why elements were restyled for it: the element, and the cause in words.
    pub causes: Vec<(u32, String)>,
    /// What it touched, when the capture recorded it ([`Document::record_update_detail`] before the update).
    pub detail: Option<CapturedDetail>,
}

/// A frame a recorder kept, to capture as [`Document::capture_page`] would have captured it then.
pub(crate) struct RecordedFrame<'a> {
    pub viewport: Viewport,
    /// Its list, whose own time is that of the first frame that drew it, and the frame's.
    pub list: &'a DisplayList,
    pub time: f64,
    /// What to draw the list at.
    pub scale: f32,
    /// Parallel to the list's commands.
    pub owners: &'a [Option<NodeId>],
    /// Why elements were restyled, in words.
    pub causes: &'a [(NodeId, Arc<str>)],
    pub history: Vec<FrameRecord>,
    /// An element as the recorder named it, if it did.
    pub name: &'a dyn Fn(NodeId) -> Option<CapturedElement>,
}

/// Collects elements, each once, by what tells them apart: a page's by their ids, a file's by their numbers in it.
struct Elements<'a, K> {
    /// The element as text; `None` for one there's nothing to say of.
    name: &'a dyn Fn(K) -> Option<CapturedElement>,
    index: FastMap<K, u32>,
    list: Vec<CapturedElement>,
}

impl<'a, K: Copy + Eq + Hash> Elements<'a, K> {
    fn new(name: &'a dyn Fn(K) -> Option<CapturedElement>) -> Elements<'a, K> {
        Elements {
            name,
            index: FastMap::default(),
            list: Vec::new(),
        }
    }

    fn of(&mut self, node: K) -> Option<u32> {
        if let Some(&i) = self.index.get(&node) {
            return Some(i);
        }
        let i = self.list.len() as u32;
        self.list.push((self.name)(node)?);
        self.index.insert(node, i);
        Some(i)
    }

    fn all(&mut self, nodes: &[K]) -> Vec<u32> {
        let mut out: Vec<u32> = nodes.iter().filter_map(|&n| self.of(n)).collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

/// What a capture is put together from. `K` tells its elements apart.
pub(crate) struct Assembly<'a, K> {
    pub viewport: Viewport,
    pub scale: f32,
    pub time: f64,
    pub list: ListCapture,
    /// Parallel to the list's commands.
    pub owners: &'a [Option<K>],
    pub causes: Vec<(K, String)>,
    pub history: Vec<FrameRecord>,
    /// The element as text; `None` for one there's nothing to say of.
    pub name: &'a dyn Fn(K) -> Option<CapturedElement>,
}

impl<K: Copy + Eq + Hash> Assembly<'_, K> {
    pub(crate) fn capture(self) -> PageCapture {
        self.capture_with(|_| None)
    }

    fn capture_with(self, detail: impl FnOnce(&mut Elements<'_, K>) -> Option<CapturedDetail>) -> PageCapture {
        let mut elements = Elements::new(self.name);
        let owners = self.owners.iter();
        let cmd_elements = owners
            .map(|o| o.and_then(|n| elements.of(n)).unwrap_or(NO_ELEMENT))
            .collect();
        let causes = self.causes.into_iter();
        let causes = causes.filter_map(|(n, c)| Some((elements.of(n)?, c))).collect();
        let detail = detail(&mut elements);
        PageCapture {
            viewport: self.viewport,
            scale: self.scale,
            time: self.time,
            list: self.list,
            elements: elements.list,
            cmd_elements,
            history: self.history,
            causes,
            detail,
        }
    }
}

impl Document {
    /// Where a node is written in the page, for a message about it: `hud.html:12:5`, its line and column. A copy of a
    /// template is where the template is, and an element code made is where the code is, if it said
    /// ([`Document::set_site`]). `None` when nothing says, and for a node that's gone.
    pub fn written_at(&self, node: NodeId) -> Option<String> {
        let n = self.tree.get(node)?;
        let source = self.sources().get(n.source?);
        if !source.is_placed() {
            return None;
        }
        let (line, column) = source.line_col(n.span.start);
        Some(format!("{}:{line}:{column}", source.name))
    }

    /// The element each command of the live frame's display list draws for (`None` for what no element drew:
    /// the canvas color), by the command's index: empty before the first update. What a renderer's costs
    /// ([`crate::render::FrameCosts::by_element`]) are summed by.
    pub fn command_owners(&self) -> Vec<Option<NodeId>> {
        let Some((frame, index)) = self.current.as_ref() else {
            return Vec::new();
        };
        index.owners(&frame.layout, frame.display_list.cmds.len())
    }

    /// The element command `cmd` of the live frame's display list draws for, one of [`Document::command_owners`].
    pub fn command_owner(&self, cmd: usize) -> Option<NodeId> {
        let (frame, index) = self.current.as_ref()?;
        index.owner(&frame.layout, frame.display_list.cmds.len(), cmd)
    }

    /// Captures the live frame by value, its list drawn at `scale` (see [`PageCapture`]), or `None` before the
    /// first update. What the last update touched is in it if [`Document::record_update_detail`] was called
    /// before that update (this takes it).
    pub fn capture_page(&mut self, scale: f32) -> Option<PageCapture> {
        let detail = self.history.detail.take();
        let (frame, index) = self.current.as_ref()?;
        let owners = index.owners(&frame.layout, frame.display_list.cmds.len());
        let scaled;
        let list = if scale == 1.0 {
            &frame.display_list
        } else {
            scaled = frame.display_list.scaled(scale);
            &scaled
        };
        let viewport = frame.viewport;
        let list = ListCapture::record(list, &mut self.engine);
        let history = self.frame_history().copied().collect();
        let name = |n: NodeId| self.tree.get(n).is_some().then(|| self.name_element(n));
        let causes = self.history.last_causes.iter();
        let assembly = Assembly {
            viewport,
            scale,
            time: self.media.time,
            list,
            owners: &owners,
            causes: causes.map(|&(n, c)| (n, c.describe(&self.atoms))).collect(),
            history,
            name: &name,
        };
        let mut capture = assembly.capture_with(|elements| {
            detail.map(|d| CapturedDetail {
                restyled: elements.all(&d.restyled),
                relaid: elements.all(&d.relaid),
                texts: elements.all(&d.texts),
                repainted: elements.all(&d.repainted),
                scrolled: elements.all(&d.scrolled),
                translated: elements.all(&d.translated),
                passes: d.passes,
            })
        });
        self.declarations(&mut capture.elements, viewport);
        Some(capture)
    }

    /// Captures a frame that a recorder kept of this page. An element's declarations are as they are now: none for one
    /// that's gone.
    pub(crate) fn capture_recorded(&mut self, frame: RecordedFrame<'_>) -> PageCapture {
        let mut list = match frame.scale {
            1.0 => frame.list.clone(),
            scale => frame.list.scaled(scale),
        };
        list.time = frame.time;
        let list = ListCapture::record(&list, &mut self.engine);
        let causes = frame.causes.iter();
        let assembly = Assembly {
            viewport: frame.viewport,
            scale: frame.scale,
            time: frame.time,
            list,
            owners: frame.owners,
            causes: causes.map(|(n, c)| (*n, c.to_string())).collect(),
            history: frame.history,
            name: frame.name,
        };
        let mut capture = assembly.capture();
        self.declarations(&mut capture.elements, frame.viewport);
        capture
    }

    /// Element `node`, which the page has, as text: all of a [`CapturedElement`] but its declarations.
    pub(crate) fn name_element(&self, node: NodeId) -> CapturedElement {
        let mut chain: Vec<String> = self
            .tree
            .ancestors(node)
            .filter(|&a| self.tree.element(a).is_some())
            .map(|a| self.selector(a))
            .collect();
        chain.reverse();
        let label = self.selector(node);
        chain.push(label.clone());
        CapturedElement {
            node: node.to_bits(),
            label,
            path: chain.join(" > "),
            site: self.site(node).map(|s| s.to_string()).or_else(|| self.written_at(node)),
            declarations: Vec::new(),
        }
    }

    #[cfg(not(feature = "inspect"))]
    pub(crate) fn declarations(&self, _: &mut [CapturedElement], _: Viewport) {}

    /// Each element's winning declarations for what it draws (backgrounds, borders, shadows, color, opacity,
    /// filters, transforms, clips), each with where it was written, as `viewport` styles them.
    #[cfg(feature = "inspect")]
    pub(crate) fn declarations(&self, elements: &mut [CapturedElement], viewport: Viewport) {
        let nodes: Vec<Option<NodeId>> = elements.iter().map(|e| NodeId::from_bits(e.node)).collect();
        for (e, found) in elements.iter_mut().zip(self.drawn_declarations_at(&nodes, viewport)) {
            e.declarations = found;
        }
    }

    /// Every font the page has loaded, in the order that display lists number them ([`TextEngine::glyph_fonts`]).
    pub(crate) fn glyph_fonts(&self) -> &[GlyphFont] {
        self.engine.glyph_fonts()
    }

    /// What `cause` says in words.
    pub(crate) fn cause_in_words(&self, cause: RestyleCause) -> String {
        cause.describe(&self.atoms)
    }

    /// The elements `nodes`, by value, as a frame capture keeps them (see [`CapturedElement`]): each once, in the
    /// order given, leaving out those the page no longer has. What a renderer's frame report
    /// ([`crate::render::FrameReport`]) names its elements with.
    pub fn captured_elements(&self, nodes: &[NodeId]) -> Vec<CapturedElement> {
        let Some(frame) = self.current() else {
            return Vec::new();
        };
        let viewport = frame.viewport;
        let name = |n| self.tree.get(n).is_some().then(|| self.name_element(n));
        let mut elements = Elements::new(&name);
        for &n in nodes {
            elements.of(n);
        }
        let mut list = elements.list;
        self.declarations(&mut list, viewport);
        list
    }

    #[cfg(feature = "inspect")]
    fn drawn_declarations_at(&self, nodes: &[Option<NodeId>], viewport: Viewport) -> Vec<Vec<CapturedDeclaration>> {
        const DRAWN: [&str; 17] = [
            "background",
            "border",
            "box-shadow",
            "color",
            "opacity",
            "filter",
            "backdrop-filter",
            "transform",
            "clip-path",
            "mask",
            "outline",
            "text-shadow",
            "overflow",
            "isolation",
            "mix-blend-mode",
            "effect",
            "-webkit-text-stroke",
        ];
        let mut atoms = self.atoms.clone();
        let mut index = RuleIndex::new(&self.sheets, self.media_environment(viewport)).on_web(self.imports.web);
        index.set_registered(&self.sheets, self.registered.clone());
        let mut out = vec![Vec::new(); nodes.len()];
        for (&node, found) in nodes.iter().zip(&mut out) {
            let Some(node) = node else {
                continue;
            };
            let Some(report) = crate::style::cascade::inspect::inspect(
                CascadeInput {
                    tree: &self.tree,
                    atoms: &mut atoms,
                    sheets: &self.sheets,
                    index: &index,
                    source: self.page,
                    viewport: (viewport.width, viewport.height),
                    fonts: Some(&mut self.measurer()),
                },
                node,
            ) else {
                continue;
            };
            for d in &report.declarations {
                let name = d.resolved.longhand_name();
                if d.node != node || d.status != CascadeStatus::Selected || !DRAWN.iter().any(|p| name.starts_with(p)) {
                    continue;
                }
                let (text, site) = match &d.site {
                    DeclarationSite::Sheet { source, span, .. } => {
                        let src = self.sources().get(*source);
                        let (line, column) = src.line_col(span.start);
                        let raw = src.text.get(span.start as usize..span.end as usize).unwrap_or_default();
                        (raw.trim().to_string(), format!("{}:{line}:{column}", src.name))
                    }
                    DeclarationSite::Inline => (format!("{name}: {:?}", d.resolved), "inline style".to_string()),
                    DeclarationSite::Presentation => (
                        format!("{name}: {:?}", d.resolved),
                        "presentation attribute".to_string(),
                    ),
                };
                found.push(CapturedDeclaration {
                    property: name.to_string(),
                    text,
                    site,
                });
            }
        }
        out
    }
}

impl PageCapture {
    /// The element command `cmd` draws for.
    pub fn element_of(&self, cmd: usize) -> Option<&CapturedElement> {
        let &i = self.cmd_elements.get(cmd)?;
        self.elements.get(i as usize)
    }

    /// The captured update's record: the history's last.
    pub fn record(&self) -> Option<&FrameRecord> {
        self.history.last()
    }

    /// Writes it (see [`ruin::paint::capture::wire`]).
    pub fn write(&self, w: &mut Writer) {
        w.f32(self.viewport.width);
        w.f32(self.viewport.height);
        w.bool(self.viewport.auto_height);
        w.f32(self.scale);
        w.f64(self.time);
        self.list.write(w);
        w.len(self.elements.len());
        for e in &self.elements {
            e.write(w);
        }
        w.len(self.cmd_elements.len());
        for &e in &self.cmd_elements {
            w.u32(e);
        }
        w.len(self.history.len());
        for r in &self.history {
            write_record(w, r);
        }
        w.len(self.causes.len());
        for (e, c) in &self.causes {
            w.u32(*e);
            w.str(c);
        }
        w.bool(self.detail.is_some());
        if let Some(d) = &self.detail {
            for list in [
                &d.restyled,
                &d.relaid,
                &d.texts,
                &d.repainted,
                &d.scrolled,
                &d.translated,
            ] {
                w.len(list.len());
                for &e in list {
                    w.u32(e);
                }
            }
            w.len(d.passes.len());
            for (path, why) in &d.passes {
                w.str(path.name());
                w.opt_str(why.map(Fallback::name));
            }
        }
    }

    /// Reads what [`PageCapture::write`] wrote. `render_name` gives back the renderer's names a
    /// [`RenderNote`] holds (unknown ones are dropped).
    pub fn read(
        r: &mut Reader<'_>,
        render_name: &dyn Fn(&str) -> Option<&'static str>,
    ) -> Result<PageCapture, CaptureError> {
        let viewport = Viewport {
            width: r.f32()?,
            height: r.f32()?,
            auto_height: r.bool()?,
        };
        let scale = r.f32()?;
        let time = r.f64()?;
        let list = ListCapture::read(r)?;
        let n = r.len(21)?;
        let mut elements = Vec::with_capacity(n);
        for _ in 0..n {
            elements.push(CapturedElement::read(r)?);
        }
        let element = |r: &mut Reader<'_>| -> Result<u32, CaptureError> {
            let e = r.u32()?;
            if e != NO_ELEMENT && e as usize >= n {
                return Err(r.error(format!("element {e} of {n}")));
            }
            Ok(e)
        };
        let k = r.len(4)?;
        let cmd_elements = (0..k).map(|_| element(r)).collect::<Result<Vec<_>, _>>()?;
        let k = r.len(8)?;
        let history = (0..k)
            .map(|_| read_record(r, render_name))
            .collect::<Result<Vec<_>, _>>()?;
        let k = r.len(8)?;
        let causes = (0..k)
            .map(|_| Ok((element(r)?, r.str()?)))
            .collect::<Result<Vec<_>, CaptureError>>()?;
        let detail = if r.bool()? {
            let mut lists: [Vec<u32>; 6] = Default::default();
            for list in &mut lists {
                let k = r.len(4)?;
                *list = (0..k).map(|_| element(r)).collect::<Result<Vec<_>, _>>()?;
            }
            let k = r.len(5)?;
            let mut passes = Vec::with_capacity(k);
            for _ in 0..k {
                let path = r.str()?;
                let path = PaintPath::from_name(&path).ok_or_else(|| r.error(format!("{path} isn't a paint path")))?;
                let why = r.opt_str()?.and_then(|w| Fallback::from_name(&w));
                passes.push((path, why));
            }
            let [restyled, relaid, texts, repainted, scrolled, translated] = lists;
            Some(CapturedDetail {
                restyled,
                relaid,
                texts,
                repainted,
                scrolled,
                translated,
                passes,
            })
        } else {
            None
        };
        Ok(PageCapture {
            viewport,
            scale,
            time,
            list,
            elements,
            cmd_elements,
            history,
            causes,
            detail,
        })
    }
}

impl CapturedElement {
    /// Writes it (see [`ruin::paint::capture::wire`]).
    pub fn write(&self, w: &mut Writer) {
        w.u64(self.node);
        w.str(&self.label);
        w.str(&self.path);
        w.opt_str(self.site.as_deref());
        w.len(self.declarations.len());
        for d in &self.declarations {
            d.write(w);
        }
    }

    /// Reads what [`CapturedElement::write`] wrote.
    pub fn read(r: &mut Reader<'_>) -> Result<CapturedElement, CaptureError> {
        let node = r.u64()?;
        let label = r.str()?;
        let path = r.str()?;
        let site = r.opt_str()?;
        let k = r.len(12)?;
        let declarations = (0..k)
            .map(|_| CapturedDeclaration::read(r))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(CapturedElement {
            node,
            label,
            path,
            site,
            declarations,
        })
    }
}

impl CapturedDeclaration {
    /// Writes it (see [`ruin::paint::capture::wire`]).
    pub fn write(&self, w: &mut Writer) {
        w.str(&self.property);
        w.str(&self.text);
        w.str(&self.site);
    }

    /// Reads what [`CapturedDeclaration::write`] wrote.
    pub fn read(r: &mut Reader<'_>) -> Result<CapturedDeclaration, CaptureError> {
        Ok(CapturedDeclaration {
            property: r.str()?,
            text: r.str()?,
            site: r.str()?,
        })
    }
}

/// Writes frame record `r` (see [`ruin::paint::capture::wire`]): without the element paint fell back for, and
/// its render note without the command and the element, which name the page's.
pub(crate) fn write_record(w: &mut Writer, r: &FrameRecord) {
    w.u64(r.frame);
    w.f64(r.time);
    let t = &r.timings;
    for d in [t.style, t.animate, t.layout, t.paint, t.total] {
        w.u64(d.as_nanos() as u64);
    }
    w.str(r.path.name());
    w.opt_str(r.fallback.map(Fallback::name));
    for n in [
        r.restyled,
        r.relaid,
        r.texts,
        r.repainted,
        r.class_causes,
        r.state_causes,
        r.other_causes,
        r.scrolled,
        r.translated,
        r.cmds,
        r.changed,
    ] {
        w.u32(n);
    }
    w.bool(r.resized);
    w.bool(r.render.is_some());
    if let Some(n) = &r.render {
        w.str(n.path);
        w.opt_str(n.fallback);
        w.u64(n.uploaded);
        w.u64(n.instances);
    }
}

/// Reads what [`write_record`] wrote. `render_name` gives back the renderer's names its note holds.
pub(crate) fn read_record(
    r: &mut Reader<'_>,
    render_name: &dyn Fn(&str) -> Option<&'static str>,
) -> Result<FrameRecord, CaptureError> {
    let frame = r.u64()?;
    let time = r.f64()?;
    let mut t = [std::time::Duration::ZERO; 5];
    for d in &mut t {
        *d = std::time::Duration::from_nanos(r.u64()?);
    }
    let path = r.str()?;
    let path = PaintPath::from_name(&path).ok_or_else(|| r.error(format!("{path} isn't a paint path")))?;
    let fallback = r.opt_str()?.and_then(|w| Fallback::from_name(&w));
    let mut n = [0u32; 11];
    for v in &mut n {
        *v = r.u32()?;
    }
    let resized = r.bool()?;
    let render = if r.bool()? {
        let path = r.str()?;
        let fallback = r.opt_str()?;
        let (uploaded, instances) = (r.u64()?, r.u64()?);
        render_name(&path).map(|path| RenderNote {
            path,
            fallback: fallback.as_deref().and_then(render_name),
            cmd: None,
            element: None,
            uploaded,
            instances,
        })
    } else {
        None
    };
    let [style, animate, layout, paint, total] = t;
    let [
        restyled,
        relaid,
        texts,
        repainted,
        class_causes,
        state_causes,
        other_causes,
        scrolled,
        translated,
        cmds,
        changed,
    ] = n;
    Ok(FrameRecord {
        frame,
        time,
        timings: UpdateTimings {
            style,
            animate,
            layout,
            paint,
            total,
        },
        path,
        fallback,
        element: None,
        restyled,
        relaid,
        texts,
        repainted,
        class_causes,
        state_causes,
        other_causes,
        scrolled,
        translated,
        cmds,
        changed,
        resized,
        render,
    })
}
