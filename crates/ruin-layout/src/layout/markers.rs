//! Outside markers are independent text leaves; they never reduce the principal text's width.
use super::*;
impl Walk<'_> {
    /// Reads out the marker of `owner`, the element of box `node`, before `items`, what's in it: its border box is
    /// `rect`, and its content box `content`. It goes outside its borders, beside its first line, and in beside a
    /// float as far as that line is.
    pub(crate) fn marker(
        &mut self,
        (owner, node): (NodeId, crate::flow::NodeId),
        content: Rect,
        rect: Rect,
        items: Range<u32>,
    ) -> Range<u32> {
        let of = node;
        let Some(leaf) = self.info[owner.index()].marker.map(LeafAt::get) else {
            return items;
        };
        self.part();
        let leaf = leaf as usize;
        let p = shape(&mut self.leaves[leaf], self.engine);
        let width = full_width(&p);
        let height = p.height;
        let baseline = p.lines.first().map_or(0.0, |l| l.baseline);
        let line = first_line(self.out, self.styles, items.clone());
        let y = line.map_or(content.y, |l| l.baseline - baseline);
        let rtl = self
            .styles
            .get(owner)
            .is_some_and(|s| s.direction == TextDirection::Rtl);
        // A float in the item moves its text and not its marker: only those around it are looked for.
        let beside = match line {
            Some(l) if !l.inset => [None; 2],
            _ => self.beside_floats(of, rect, Rect::new(content.x, y, content.w, height)),
        };
        let x = match (rtl, beside) {
            (true, [_, None]) => rect.right(),
            (true, [_, Some(edge)]) => rect.right() - (content.right() - edge).max(0.0),
            (false, [None, _]) => rect.x - width,
            (false, [Some(edge), _]) => rect.x - width + (edge - content.x).max(0.0),
        };
        let text = self.text(leaf, Rect::new(x, y, width, height), false, None);
        self.reach(y + height);
        let node = self.leaves[leaf].node;
        if self.boxes.kids_of(node).is_empty() {
            self.out.items.insert(items.start as usize, Item::Text(text));
            return items.start..items.end + 1;
        }
        // Child ranges precede their parents in the flat item tree. Save the principal body's
        // final range while recording marker descendants, then append both parent ranges together.
        debug_assert_eq!(items.end as usize, self.out.items.len());
        let base = self.flow.len();
        self.flow
            .extend_from_slice(&self.out.items[items.start as usize..items.end as usize]);
        self.out.items.truncate(items.start as usize);
        let marker = self.collect(node, (x, y), Holds::Nothing);
        self.out.items.insert(marker.start as usize, Item::Text(text));
        self.out.items.extend_from_slice(&self.flow[base..]);
        self.flow.truncate(base);
        marker.start..self.out.items.len() as u32
    }

    /// The sides of the floats that `line`, the first line of a list item, is beside: those held by the boxes around
    /// the item, box `node` at `rect`, in its formatting context. (Not those in a block before the item, which reach
    /// out of it: the marker is drawn over one.)
    fn beside_floats(&self, node: crate::flow::NodeId, rect: Rect, line: Rect) -> [Option<f32>; 2] {
        let mut beside = [None::<f32>; 2];
        if self.plain || self.cols.is_some() {
            return beside;
        }
        let boxes = self.boxes;
        // One that floats itself, or that keeps floats out, has none beside its text.
        if !lets_floats_in(boxes.style(node)) {
            return beside;
        }
        let (mut at, mut x, mut y) = (node, rect.x, rect.y);
        while let Some(parent) = boxes.parent(at) {
            // Where the box around it is.
            let l = boxes.layout(at);
            (x, y) = (x - l.location.x, y - l.location.y);
            for &kid in boxes.kids_of(parent) {
                let float = boxes.style(kid).float;
                if float == crate::flow::Float::None {
                    continue;
                }
                let l = boxes.layout(kid);
                let (top, bottom) = (
                    y + l.location.y - l.margin.top,
                    y + l.location.y + l.size.height + l.margin.bottom,
                );
                if bottom <= line.y || top >= line.bottom() {
                    continue;
                }
                if float == crate::flow::Float::Left {
                    let edge = x + l.location.x + l.size.width + l.margin.right;
                    beside[0] = Some(beside[0].map_or(edge, |e| e.max(edge)));
                } else {
                    let edge = x + l.location.x - l.margin.left;
                    beside[1] = Some(beside[1].map_or(edge, |e| e.min(edge)));
                }
            }
            if !lets_floats_in(boxes.style(parent)) {
                break;
            }
            at = parent;
        }
        beside
    }
}

/// Whether the floats around a box are around what's in it too: it's a block with no formatting context of its own.
fn lets_floats_in(s: &crate::flow::Style) -> bool {
    use crate::flow::{AlignContentKeyword, Display, Float, Position};
    s.display == Display::Block
        && s.float == Float::None
        && !matches!(s.position, Position::Absolute | Position::Fixed)
        && !(s.overflow.x.is_scroll_container() || s.overflow.y.is_scroll_container())
        && !s.contain.establishes_independent_formatting_context()
        && s.align_content.keyword == AlignContentKeyword::Normal
}

/// A list item's first line: where its baseline is, and whether a float is beside it.
#[derive(Clone, Copy)]
struct First {
    baseline: f32,
    inset: bool,
}

fn first_line(out: &LayoutResult, styles: &Styles, items: Range<u32>) -> Option<First> {
    for item in &out.items[items.start as usize..items.end as usize] {
        match *item {
            Item::Text(i) => {
                let text = &out.texts[i];
                if styles.get(text.owner).is_some_and(|s| s.marker.is_some()) {
                    continue;
                }
                if let Some(line) = text.paragraph.lines.first() {
                    return Some(First {
                        baseline: text.rect.y + line.baseline,
                        inset: line.inset != [0.0; 2],
                    });
                }
            }
            Item::Box(i) => {
                let b = &out.boxes[i];
                if styles
                    .get(b.node)
                    .is_some_and(|s| s.float != Float::None || s.position.out_of_flow())
                {
                    continue;
                }
                if let Some(line) = first_line(out, styles, b.children.clone()) {
                    return Some(line);
                }
            }
        }
    }
    None
}

/// An empty list item still establishes its principal line strut. This is content height,
/// so explicit height and the usual min/max constraints continue to take precedence. Returns where the strut's
/// baseline is, from the top of the content box (`None` where a height is set).
pub(crate) fn empty_strut(
    style: &ComputedStyle,
    engine: &mut TextEngine,
    flow: &mut crate::flow::Style,
) -> Option<f32> {
    if style.height != Size::Auto {
        return None;
    }
    let font = engine.choose_for(style).font;
    let (ascent, descent, natural) = engine.metrics(font);
    let height = style.line_height_px(natural);
    flow.size.height = crate::flow::Dimension::length(height);
    // As a line of text in it would be set (see `Builder::leaf_content`).
    Some(crate::text::LineStrut::new(ascent * style.font_size, descent * style.font_size, height).above)
}

/// Unwrapped marker contents, including preserved separator spaces.
pub(crate) fn shape(leaf: &mut Leaf, engine: &mut TextEngine) -> Arc<Paragraph> {
    if let Some(p) = leaf.fitting(engine, None) {
        p.clone()
    } else {
        engine
            .layout_unaligned(
                &leaf.content.text,
                &leaf.content.runs,
                &leaf.params(None, crate::text::TextAlign::Left),
            )
            .0
    }
}
pub(crate) fn full_width(p: &Paragraph) -> f32 {
    // Include the separator even when an authored whitespace policy lets it hang outside content_width.
    p.lines
        .iter()
        .map(|line| p.glyphs[line.glyphs.clone()].iter().map(|g| g.advance).sum::<f32>())
        .fold(p.content_width, f32::max)
}
