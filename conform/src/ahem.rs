//! Ahem as browsers draw it for these tests: each pixel wholly or not at all.
//!
//! Ahem's letters are boxes, there to be compared with a box's background: `X` is a square of 1em, a fifth of it under
//! the baseline. At 16 pixels its edges are between pixels. Firefox and Safari have a rule that this one font
//! isn't antialiased (<https://bugzilla.mozilla.org/show_bug.cgi?id=1494715>), as these tests need.
use std::sync::Arc;

use ruin::paint::vector::{FillRule, IDENTITY, Path, PathStyle, Seg};
use ruin::paint::{Brush, Cmd, DisplayList};
use ruin::text::{FontId, GlyphSource, Outline, OutlineSegment};

/// The number of `X` in Ahem.
const X: u32 = 58;

/// The box an outline is, its left, bottom, right and top in ems from its origin, up; `None` when it's anything else.
fn square(outline: &Outline) -> Option<[f32; 4]> {
    let [contour] = &**outline else {
        return None;
    };
    let mut b = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for seg in contour {
        let OutlineSegment::Line([p, q]) = *seg else {
            return None;
        };
        if p[0] != q[0] && p[1] != q[1] {
            return None;
        }
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    (contour.len() == 4).then_some(b)
}

/// Whether `font` is Ahem, by its `X`.
fn is_ahem(engine: &mut dyn GlyphSource, font: FontId) -> bool {
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    square(&engine.outline(font, X)).is_some_and(|b| b.iter().zip([0.0, -0.2, 1.0, 0.8]).all(|(&a, b)| near(a, b)))
}

/// `list` with Ahem's letters as boxes of whole pixels: a pixel is theirs when its center is. Those that are blurred,
/// slanted, outlined, scaled or turned off the pixel axes stay as they are.
pub fn whole(list: &DisplayList, engine: &mut dyn GlyphSource) -> DisplayList {
    let mut list = list.clone();
    // The offset from the page's pixel grid, in the glyph's axes. A vertical line turns a quarter turn,
    // so take the offset back through that turn before rounding the edges of its letters.
    let mut moved = vec![Some([0.0, 0.0])];
    for cmd in &mut list.cmds {
        match cmd {
            Cmd::PushTransform(t) => moved.push(match (moved.last(), *t) {
                (Some(Some([x, y])), [1.0, 0.0, 0.0, 1.0, dx, dy]) => Some([x + dx, y + dy]),
                (Some(Some([x, y])), [0.0, 1.0, -1.0, 0.0, dx, dy]) => Some([y + dy, -(x + dx)]),
                (Some(Some([x, y])), [0.0, -1.0, 1.0, 0.0, dx, dy]) => Some([-(y + dy), x + dx]),
                _ => None,
            }),
            Cmd::PushProjection(_) => moved.push(None),
            Cmd::PopTransform | Cmd::PopProjection => _ = moved.pop(),
            Cmd::Glyphs {
                font,
                size,
                color,
                skew,
                blur,
                stroke,
                origin,
                glyphs,
                ..
            } if *skew == 0.0 && *blur == 0.0 && *stroke == 0.0 && is_ahem(engine, *font) => {
                let Some(&Some([dx, dy])) = moved.last() else {
                    continue;
                };
                let mut segs = Vec::new();
                let mut boxes = true;
                for g in &list.glyphs[glyphs.range()] {
                    let outline = engine.outline(*font, g.glyph);
                    if outline.is_empty() {
                        continue;
                    }
                    let Some(b) = square(&outline) else {
                        boxes = false;
                        break;
                    };
                    let x = |em: f32| (dx + origin[0] + g.x + em * *size).round() - dx;
                    let y = |em: f32| (dy + origin[1] + g.y - em * *size).round() - dy;
                    let [l, t, r, b] = [x(b[0]), y(b[3]), x(b[2]), y(b[1])];
                    segs.extend([
                        Seg::Move([l, t]),
                        Seg::Line([r, t]),
                        Seg::Line([r, b]),
                        Seg::Line([l, b]),
                        Seg::Close,
                    ]);
                }
                if boxes && !segs.is_empty() {
                    *cmd = Cmd::Path {
                        path: Arc::new(Path::from_segs(segs)),
                        transform: IDENTITY,
                        style: PathStyle::Fill(FillRule::NonZero),
                        brush: Brush::Solid(*color),
                    };
                }
            }
            _ => {}
        }
    }
    list
}

#[cfg(test)]
mod tests {
    use ruin::{Document, FaceInfo};

    use super::*;

    #[test]
    fn an_x_in_a_vertical_line_matches_a_whole_square() {
        let font = crate::ahem(&crate::home()).unwrap();
        let draw = |css: &str, text: &str| {
            let html = format!(
                "<style>body{{margin:0;height:32px}}div{{position:absolute;left:0;top:0;
                 width:16px;height:16px;font:16px/1 Ahem;color:black;{css}}}</style><div>{text}</div>"
            );
            let mut doc = Document::from_html("t", &html);
            doc.add_font("Ahem", font.clone(), FaceInfo::default());
            let frame = doc.frame(crate::VIEWPORT);
            let list = whole(&frame.display_list, doc.engine_mut());
            ruin::paint::cpu::render(&list, doc.engine_mut())
        };
        let square = draw("margin:1px 0 0 0;background:black", "");
        for mode in ["vertical-rl", "vertical-lr", "sideways-lr"] {
            let css = format!("writing-mode:{mode};top:1px");
            let actual = draw(&css, "X");
            assert!(actual == square, "{mode}");
        }
    }

    #[test]
    fn letters_cover_whole_pixels() {
        let mut doc = Document::from_html("t", "<p style='margin: 3px; font: 16px/1 Ahem'>XX</p>");
        doc.add_font("Ahem", crate::ahem(&crate::home()).unwrap(), FaceInfo::default());
        let frame = doc.frame(crate::VIEWPORT);
        let list = whole(&frame.display_list, doc.engine_mut());
        let paths: Vec<_> = (list.cmds.iter())
            .filter_map(|c| match c {
                Cmd::Path { path, .. } => Some(path.segs().to_vec()),
                _ => None,
            })
            .collect();
        assert_eq!(paths.len(), 1, "{:?}", list.cmds);
        assert_eq!(paths[0].len(), 10);
        for seg in &paths[0] {
            if let Seg::Move(p) | Seg::Line(p) = seg {
                assert_eq!([p[0].fract(), p[1].fract()], [0.0; 2]);
            }
        }
    }
}
