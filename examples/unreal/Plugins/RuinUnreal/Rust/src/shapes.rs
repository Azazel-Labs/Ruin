//! `ruin::shapes` as the numbers and text that pass between Rust and C++: `URuinViewBase::GetShapes` reads them.

use ruin::paint::vector::FillRule;
use ruin::shapes::{Shape, ShapeKind};
use ruin::{Document, NodeId};

/// Floats in [`Shapes::numbers`] for each shape.
pub const NUMBERS: usize = 21;

/// The shapes of a frame, from the first drawn to the last, and the elements they're of.
#[derive(Default)]
pub struct Shapes {
    shapes: Vec<Shape>,
    elements: Vec<NodeId>,
}

impl Shapes {
    pub fn of(doc: &mut Document) -> Shapes {
        let shapes = doc.shapes();
        let mut elements: Vec<NodeId> = shapes.iter().map(|s| s.element).collect();
        elements.sort_unstable();
        elements.dedup();
        Shapes { shapes, elements }
    }

    /// [`NUMBERS`] for each shape: its element's place in [`Shapes::names`], its kind (an `ERuinShapeKind`), its key 16 bits
    /// at a time from the highest, the transform from the outline's units to the page's CSS pixels (a, b, c, d, e, f),
    /// its color, sRGB-encoded with straight alpha, and whether it's cut off (1 or 0) and where: left, top, right, bottom.
    pub fn numbers(&self) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.shapes.len() * NUMBERS);
        for s in &self.shapes {
            let element = self.elements.binary_search(&s.element).unwrap_or_default();
            let kind = match s.kind {
                ShapeKind::Letter => 0.0,
                ShapeKind::Box => 1.0,
                ShapeKind::Border => 2.0,
                ShapeKind::Path => 3.0,
            };
            out.extend([element as f32, kind]);
            out.extend([48, 32, 16, 0].map(|at| (s.key >> at & 0xffff) as f32));
            out.extend(s.to_page);
            out.extend([s.color.r, s.color.g, s.color.b, s.color.a]);
            out.extend(s.clip.map_or([0.0; 5], |c| [1.0, c.x, c.y, c.right(), c.bottom()]));
        }
        out
    }

    /// A line for each element: the `id` it has or the nearest one around it has, a tab, and `tag#id.class`.
    pub fn names(&self, doc: &Document) -> String {
        let mut out = String::new();
        for &node in &self.elements {
            let id = doc
                .attr(node, "id")
                .or_else(|| doc.tree().ancestors(node).find_map(|a| doc.attr(a, "id")))
                .unwrap_or_default();
            let label = doc
                .captured_elements(&[node])
                .pop()
                .map(|e| e.label)
                .unwrap_or_default();
            out += id;
            out.push('\t');
            out += &label;
            out.push('\n');
        }
        out
    }

    /// The curves of shape `i`: the width of the line along them (0 when they're filled), whether they're filled by the
    /// even-odd rule, then for each contour how many points it has, whether it's closed, and the points.
    pub fn outline(&self, i: usize) -> Vec<f32> {
        let Some(shape) = self.shapes.get(i) else {
            return Vec::new();
        };
        let outline = shape.outline();
        let flag = |on: bool| f32::from(u8::from(on));
        let mut out = vec![outline.stroke, flag(outline.rule == FillRule::EvenOdd)];
        for c in &outline.contours {
            out.extend([c.points.len() as f32, flag(c.closed)]);
            out.extend(c.points.iter().flatten());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::Viewport;

    #[test]
    fn shapes_are_told_in_numbers() {
        let mut doc = Document::from_html(
            "menu",
            r#"<style>
                #list { position: absolute; left: 10px; top: 20px; width: 200px; height: 60px; overflow: hidden; }
                button { border: 0; padding: 0; background: none; color: #f00; font-size: 40px; }
               </style>
               <div id="list"><button id="go"><span class="word">Oi</span></button></div>"#,
        );
        doc.update(Viewport {
            width: 400.0,
            height: 200.0,
            auto_height: false,
        });
        let shapes = Shapes::of(&mut doc);
        let numbers = shapes.numbers();
        assert_eq!(numbers.len(), 2 * NUMBERS);
        let o = &numbers[..NUMBERS];
        assert_eq!(shapes.names(&doc).lines().nth(o[0] as usize), Some("go\tspan.word"));
        assert_eq!(o[1], 0.0);
        let key = o[2..6].iter().fold(0u64, |key, &part| key << 16 | part as u64);
        assert_eq!(key, shapes.shapes[0].key);
        assert_eq!(o[6..12], shapes.shapes[0].to_page);
        assert_eq!(o[12..16], [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(o[16..], [1.0, 10.0, 20.0, 210.0, 80.0]);
        // An O has a hole.
        let outline = shapes.outline(0);
        let second = 4 + outline[2] as usize * 2;
        assert_eq!((outline[0], outline[1], outline[3]), (0.0, 0.0, 1.0));
        assert_eq!(outline.len(), second + 2 + outline[second] as usize * 2);
        assert!(shapes.outline(2).is_empty());
    }
}
