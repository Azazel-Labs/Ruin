//! Outside markers are independent text leaves; they never reduce the principal text's width.
use super::*;
impl Walk<'_> {
    pub(crate) fn marker(&mut self, owner: NodeId, content: Rect, anchor: Rect, items: Range<u32>) -> Range<u32> {
        let Some(leaf) = self.info[owner.index()].marker else {
            return items;
        };
        let leaf = leaf as usize;
        let p = shape(&mut self.leaves[leaf], self.engine);
        let width = full_width(&p);
        let height = p.height;
        let baseline = p.lines.first().map_or(0.0, |l| l.baseline);
        let y = first_baseline(self.out, self.styles, items.clone()).map_or(content.y, |y| y - baseline);
        let rtl = self
            .styles
            .get(owner)
            .is_some_and(|s| s.direction == TextDirection::Rtl);
        let x = if rtl { anchor.right() } else { anchor.x - width };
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
}
fn first_baseline(out: &LayoutResult, styles: &Styles, items: Range<u32>) -> Option<f32> {
    for item in &out.items[items.start as usize..items.end as usize] {
        match *item {
            Item::Text(i) => {
                let text = &out.texts[i];
                if styles.get(text.owner).is_some_and(|s| s.marker.is_some()) {
                    continue;
                }
                if let Some(line) = text.paragraph.lines.first() {
                    return Some(text.rect.y + line.baseline);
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
                if let Some(y) = first_baseline(out, styles, b.children.clone()) {
                    return Some(y);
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
    let font = engine
        .choose(
            &style.font_family,
            style.font_weight,
            style.font_style == FontStyle::Italic,
        )
        .font;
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
