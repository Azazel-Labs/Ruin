//! Frame reports ([`FrameReport`]).

use super::*;
use crate::document::{
    CapturedDeclaration, CapturedElement, Document, Fallback, FrameRecord, NodeId, PaintPath, RenderNote,
};

/// A frame's report, kept by value: what its costliest elements cost the GPU, with the CSS that draws it, why the
/// frame was built again and what its update took. It holds no reference into the page, so it stays readable
/// after the page has moved on: the inspector's Cost section shows one, and a recorder can keep the last frames'
/// to step back through after a hitch. Made only when asked for ([`FrameReport::of`]), from costs counted only
/// when asked for ([`RenderCore::costs`], [`FrameCosts::of_list`]).
///
/// ```
/// use ruin::document::{Document, Viewport};
/// use ruin::render::{CostSource, FrameCosts, FrameReport};
///
/// let mut doc = Document::from_html(
///     "page.html",
///     r#"<body style="margin: 0"><div id="glow" style="width: 40px; height: 40px; box-shadow: 0 0 30px red"></div></body>"#,
/// );
/// doc.update(Viewport { width: 128.0, height: 128.0, auto_height: false });
/// let list = doc.current().unwrap().display_list.clone();
/// let costs = FrameCosts::of_list(&list, doc.engine_mut());
/// let report = FrameReport::of(&doc, &costs, CostSource::List, 10);
/// let first = &report.elements[0];
/// assert_eq!(first.element.as_ref().unwrap().label, "div#glow");
/// // Picking against the report finds the element at a point, whether or not the page still has it.
/// assert_eq!(report.element_at(20.0, 20.0).map(|e| e.cost.node), Some(first.cost.node));
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FrameReport {
    /// The update it reports, and that update's record (its stages' times, its paint path and why, what the
    /// renderer did) when the page keeps a frame history ([`Document::set_frame_history`]).
    pub frame: u64,
    pub record: Option<FrameRecord>,
    /// Whether the costs are the renderer's that drew the frame ([`RenderCore::costs`]), or the list's drawn
    /// afresh, every layer drawn ([`FrameCosts::of_list`]).
    pub drawn: bool,
    /// The whole frame's costs.
    pub total: CommandCost,
    /// The costliest elements, costliest first, and how many cheaper ones are left out.
    pub elements: Vec<ReportedElement>,
    pub more: usize,
    /// Why the frame was built again when it was asked to change in place, and for which element.
    pub rebuilt: Option<Rebuild>,
}

/// An element of a [`FrameReport`]: what it cost, and what it was at that frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportedElement {
    pub cost: ElementCost,
    /// The element as text, as a frame capture keeps it; `None` for what no element drew (the canvas color).
    pub element: Option<CapturedElement>,
    /// The winning declaration that draws what costs it most (`box-shadow: 0 0 60px #0008`). Only found with the
    /// `inspect` feature, which keeps where declarations were written.
    pub css: Option<CapturedDeclaration>,
    /// Where it was drawn, in page pixels (`x`, `y`, width, height), moved by scrolling and transforms
    /// ([`Document::drawn_rect`]).
    pub rect: Option<[f32; 4]>,
}

/// Why a frame was built again: the renderer's reason ([`RenderUpdate::fallback`]), paint's (its path and
/// reason), and the element the renderer's was one of, else the one paint's was for, and that element as text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rebuild {
    pub render: Option<RenderFallback>,
    pub paint: Option<(PaintPath, Fallback)>,
    pub node: Option<NodeId>,
    pub element: Option<CapturedElement>,
}

/// Where a frame's costs come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CostSource {
    /// Counted from its list as if it were drawn afresh, every layer drawn ([`FrameCosts::of_list`]).
    List,
    /// The renderer's that drew it ([`RenderCore::costs`]).
    Renderer,
}

ruin_css::when!(CostSource: Renderer else List);

impl FrameReport {
    /// Reports `page`'s live frame from `costs`, counted for it (`from` saying how),
    /// keeping its `elements` costliest. Before the first update it reports nothing.
    pub fn of(page: &Document, costs: &FrameCosts, from: CostSource, elements: usize) -> FrameReport {
        let drawn = from == CostSource::Renderer;
        let all = costs.by_element(&page.command_owners());
        let record = page.frame_history().last().copied();
        let rebuilt = record.as_ref().and_then(why_rebuilt);
        let rebuilt_node = rebuilt.as_ref().and_then(|r| r.node);
        let mut nodes: Vec<NodeId> = all.iter().take(elements).filter_map(|e| e.node).collect();
        nodes.extend(rebuilt_node);
        let captured = page.captured_elements(&nodes);
        let find = |node: Option<NodeId>| {
            let bits = node?.to_bits();
            captured.iter().find(|c| c.node == bits).cloned()
        };
        let reported = all
            .iter()
            .take(elements)
            .map(|&cost| {
                let element = find(cost.node);
                let rect = cost.node.and_then(|n| page.drawn_rect(n)).map(|r| [r.x, r.y, r.w, r.h]);
                let mut e = ReportedElement {
                    cost,
                    element,
                    css: None,
                    rect,
                };
                let properties = e.properties();
                e.css = e.element.as_ref().and_then(|el| {
                    el.declarations
                        .iter()
                        .find(|d| properties.iter().any(|p| d.property.starts_with(p)))
                        .cloned()
                });
                e
            })
            .collect();
        FrameReport {
            frame: record.map_or(0, |r| r.frame),
            record,
            drawn,
            total: costs.total,
            more: all.len().saturating_sub(elements),
            elements: reported,
            rebuilt: rebuilt.map(|r| Rebuild {
                element: find(r.node),
                ..r
            }),
        }
    }

    /// Reports update `record` of `page`'s history without its costs, which weren't counted: next to nothing to make, so
    /// every frame's can be.
    #[cfg(feature = "remote")]
    pub(crate) fn of_record(page: &Document, record: &FrameRecord) -> FrameReport {
        FrameReport {
            frame: record.frame,
            record: Some(*record),
            rebuilt: rebuild_of(page, record),
            ..FrameReport::default()
        }
    }

    /// Whether the frame's costs were counted: a report of its update alone has none.
    #[cfg_attr(not(feature = "reflector"), allow(dead_code))]
    pub(crate) fn counted(&self) -> bool {
        self.drawn || !self.elements.is_empty() || self.total != CommandCost::default()
    }

    /// Adds what the renderer did with the frame, learned after it was reported (from a renderer on another
    /// thread), and why it was built again, if it was. `page` names the element.
    pub(crate) fn note_render(&mut self, page: &Document, note: RenderNote) {
        let Some(record) = &mut self.record else { return };
        record.render = Some(note);
        self.rebuilt = rebuild_of(page, record);
    }

    /// The element drawn at page point (`x`, `y`) among those reported: the smallest whose drawn box holds it.
    /// What picking reads for a frame the page has moved on from.
    pub fn element_at(&self, x: f32, y: f32) -> Option<&ReportedElement> {
        self.elements
            .iter()
            .filter(|e| e.element.is_some())
            .filter_map(|e| {
                let [rx, ry, w, h] = e.rect?;
                (x >= rx && y >= ry && x < rx + w && y < ry + h).then_some((w * h, e))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, e)| e)
    }

    /// `e`'s part of the frame's cost, fragments, instances and layer textures.
    pub fn share(&self, e: &ElementCost) -> CostShare {
        CostShare::of(e, &self.total)
    }
}

impl ReportedElement {
    /// The CSS properties that draw what costs it most, as the longhands they start ([`ElementCost::css`]): for
    /// an SVG element, whose shapes are drawn as glyphs are, `fill` and `stroke` in place of text's.
    pub fn properties(&self) -> &'static [&'static str] {
        let svg = self.element.as_ref().is_some_and(|e| {
            let tag = e.label.split(['#', '.']).next().unwrap_or_default();
            SVG_SHAPES.contains(&tag)
        });
        if svg && matches!(u32::from(self.cost.kind), GLYPH | PATH) {
            &["fill", "stroke", "stroke-width"]
        } else {
            self.cost.css()
        }
    }
}

/// The SVG elements whose shapes are drawn as outlines.
const SVG_SHAPES: [&str; 10] = [
    "svg", "g", "path", "rect", "circle", "ellipse", "line", "polyline", "polygon", "use",
];

impl CostShare {
    /// `e`'s part of `total`.
    pub fn of(e: &ElementCost, total: &CommandCost) -> CostShare {
        let part = |a: f64, b: f64| if b > 0.0 { a / b } else { 0.0 };
        CostShare {
            cost: part(e.cost, total.cost),
            fragments: part(e.fragments as f64, total.fragments as f64),
            instances: part(f64::from(e.instances), f64::from(total.instances)),
            layer_pixels: part(e.layer_pixels as f64, total.layer_pixels as f64),
        }
    }
}

/// Why `page`'s frame `record` was built again, if it was, with the element as text.
fn rebuild_of(page: &Document, record: &FrameRecord) -> Option<Rebuild> {
    why_rebuilt(record).map(|r| Rebuild {
        element: r.node.and_then(|n| page.captured_elements(&[n]).into_iter().next()),
        ..r
    })
}

/// Why frame `r` was built again when it was asked to change in place, if it was: the renderer's reason and
/// paint's (a list paint built again, or spliced in a way a renderer takes whole), and the element the
/// renderer's was one of, else the one paint's was for (its [`Rebuild::element`] left for a report to fill in).
/// The first frame has nothing to change, so it's never built again.
pub fn why_rebuilt(r: &FrameRecord) -> Option<Rebuild> {
    let render = r.render.and_then(|n| RenderFallback::from_name(n.fallback?));
    let whole = matches!(r.path, PaintPath::Reshape | PaintPath::Rebuild | PaintPath::Full);
    let paint = r
        .fallback
        .filter(|&f| f != Fallback::FirstFrame && whole)
        .map(|f| (r.path, f));
    (render.is_some() || paint.is_some()).then(|| Rebuild {
        render,
        paint,
        node: match render {
            Some(_) => r.render.and_then(|n| n.element),
            None => paint.and(r.element),
        },
        element: None,
    })
}
