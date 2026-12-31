//! What an element's box is made of, in pixels: its content, and the padding, border and margin around it.

use crate::document::{Document, NodeId};
use crate::layout::{Rect, TableMark, inline_padding, inline_side};
use crate::style::computed::{Display, WritingMode};
use crate::style::values::Size;

/// How big an element's content is, and the padding, border and margin around it, in page pixels as they were last laid
/// out: `auto` and percentages are worked out, and transforms aren't in them.
///
/// Sides are top, right, bottom, left. One is `None` where CSS gives the element no such edge: a table's row has none of
/// the three, a cell has no margin, a table whose cells share borders has no padding, and an inline element's margins are
/// only before and after its text.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoxSizes {
    /// The width and height inside the padding; an inline element's are what its text covers.
    pub content: [f32; 2],
    /// Whether the width, and the height, is a length or a percentage in its style, rather than what's in it or around it
    /// made it.
    pub set: [bool; 2],
    pub padding: [Option<f32>; 4],
    pub border: [Option<f32>; 4],
    pub margin: [Option<f32>; 4],
}

/// Element `node`'s [`BoxSizes`]: `None` when it isn't laid out, and for a shape in an `svg`, which has no box.
pub(super) fn box_sizes(page: &Document, node: NodeId) -> Option<BoxSizes> {
    let frame = page.current()?;
    let style = frame.styles.get(node)?;
    let layout = &frame.layout;
    let own = layout.box_index(node);
    let mark = own.and_then(|i| layout.table_mark(i));
    let Some(i) = own.filter(|_| !matches!(mark, Some(TableMark::Split { .. }))) else {
        return inline_sizes(page, node);
    };
    let (b, rect, margin) = (&layout.boxes[i], page.drawn_box(node)?, page.used_margin(node)?);
    let (mut rect, mut padding, mut margin) = (rect, b.padding.map(Some), margin.map(Some));
    let mut border = b.border.map(Some);
    if let Some(TableMark::Table {
        captions, collapsed, ..
    }) = mark
    {
        // Its captions are outside its border.
        rect = rect.inset(*captions);
        if *collapsed {
            padding = [None; 4];
        }
    }
    match style.display {
        Display::TableCell => margin = [None; 4],
        Display::TableCaption => {}
        d if d.is_table_part() => (padding, border, margin) = ([None; 4], [None; 4], [None; 4]),
        _ => {}
    }
    let content = rect
        .inset(border.map(Option::unwrap_or_default))
        .inset(padding.map(Option::unwrap_or_default));
    Some(BoxSizes {
        content: [content.w.max(0.0), content.h.max(0.0)],
        set: [&style.width, &style.height].map(|s| matches!(s, Size::Length(_))),
        padding,
        border,
        margin,
    })
}

/// The sizes of an element that's in the lines of a text, with no box of its own.
fn inline_sizes(page: &Document, node: NodeId) -> Option<BoxSizes> {
    let frame = page.current()?;
    let style = frame.styles.get(node)?;
    let Rect { w, h, .. } = page.element_rect(node)?;
    // Percentages are of the width its text was laid out in.
    let text = frame
        .layout
        .texts
        .iter()
        .find(|t| t.content.spans.iter().any(|s| s.node == node))?;
    let (width, samples) = (text.align_width, &frame.styles.layout_samples);
    let ctx = style.length_ctx(frame.styles.root, (frame.viewport.width, frame.viewport.height));
    let border = [0, 1, 2, 3].map(|i| style.border_px(i, &ctx));
    let padding = [0, 1, 2, 3].map(|i| inline_padding(node, style, i, &ctx, samples).at(width));
    // Margins along its lines move what's beside it; the two across them do nothing.
    let along = match style.writing_mode {
        WritingMode::HorizontalTb => [false, true, false, true],
        _ => [true, false, true, false],
    };
    let margin = [0, 1, 2, 3].map(|i| {
        let side = inline_side(node, style, i, &ctx, samples).at(width);
        along[i].then(|| side - border[i] - padding[i])
    });
    Some(BoxSizes {
        content: [w, h],
        set: [false; 2],
        padding: padding.map(Some),
        border: border.map(Some),
        margin,
    })
}
