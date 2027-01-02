//! Masks, and clips whose parts are more than added together, which SVG's `clipPath` can't say but a mask can.

use super::*;
use paint::{ClipOp, ClipPart, ClipPath};

/// A mask whose own drawing is being written.
pub(super) struct Open {
    id: usize,
    /// How faded what it masks is.
    alpha: f32,
    inverted: bool,
}

impl Writer {
    /// The page, in the coordinates things are drawn in now.
    fn whole_page(&self) -> Rect {
        let (w, h) = self.page;
        let back = vector::invert(&self.at()).unwrap_or(vector::IDENTITY);
        let [x0, y0, x1, y1] = vector::bounds(&back, [0., 0., w, h]);
        Rect::new(x0, y0, x1 - x0, y1 - y0)
    }

    pub(super) fn open_mask(&mut self, luminance: bool, inverted: bool) {
        let id = self.id();
        // What it masks is faded, not what it's made of.
        let alpha = std::mem::replace(&mut self.alpha, 1.);
        self.masks.push(Open { id, alpha, inverted });
        let page = geometry::area(self.whole_page());
        // Turned inside out, it's read by how see-through the filter leaves it.
        let kind = if luminance && !inverted { "luminance" } else { "alpha" };
        writeln!(
            self.body,
            r#"<mask id="r{id}" mask-type="{kind}" maskUnits="userSpaceOnUse" {page}>"#
        )
        .unwrap();
        // Nothing in the mask is around it.
        self.groups.push(Group {
            attrs: String::new(),
            kind: Kind::Layer,
        });
        if inverted {
            let (row, backing) = if luminance {
                ("-.2125 -.7154 -.0721 0 1", 1)
            } else {
                ("0 0 0 -1 1", 0)
            };
            let none = "0 0 0 0 0 ".repeat(3);
            let filter = self.shared_as(
                format!(r#"<feColorMatrix type="matrix" values="{none}{row}"/>"#),
                |id, turn| {
                    format!(r#"<filter id="r{id}" color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" {page}>{turn}</filter>"#)
                },
            );
            // The rectangle is there so that the filter has something to work on everywhere.
            writeln!(
                self.body,
                r##"<g filter="url(#r{filter})"><rect {page} fill="#000" fill-opacity="{backing}"/>"##
            )
            .unwrap();
        }
    }

    pub(super) fn mask_content(&mut self) -> Result<(), String> {
        let Open { id, alpha, inverted } = self.masks.pop().ok_or("missing mask")?;
        self.groups.pop();
        self.alpha = alpha;
        if inverted {
            self.body.push_str("</g>");
        }
        writeln!(self.body, "</mask>").unwrap();
        self.group(&format!(r#"mask="url(#r{id})""#), Kind::Layer);
        Ok(())
    }

    /// Opens a clip whose parts are taken from one another: a picture of it in grays, each part blended with the
    /// ones before as it's combined with them.
    pub(super) fn combined_clip(&mut self, clip: &ClipPath) {
        let at = vector::concat(&self.at(), &clip.transform);
        // Parts cover the page's whole pixels around the clip, turned or not.
        let area = clip
            .parts
            .iter()
            .filter_map(|p| paint::edges::bounds_through(&p.path, &at))
            .reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
        let back = vector::invert(&self.at());
        let (Some([x0, y0, x1, y1]), Some(back)) = (area, back) else {
            return self.clip("");
        };
        let (x0, y0, x1, y1) = (x0.floor(), y0.floor(), x1.ceil(), y1.ceil());
        let around = format!(
            "{}{}",
            geometry::area(Rect::new(x0, y0, x1 - x0, y1 - y0)),
            matrix(&back)
        );
        let mut parts = String::new();
        for part in clip.parts.iter().filter(|p| p.alpha > 0.) {
            write!(parts, "<g{}>", part_blend(part.op)).unwrap();
            let (under, over) = part_grays(part);
            let (under, over) = (gray(under), gray(over));
            write!(parts, r#"<rect {around} fill="{under}"/>"#).unwrap();
            write!(
                parts,
                r#"<path d="{}" fill-rule="{}"{} fill="{over}"/></g>"#,
                path(&part.path),
                geometry::rule(part.rule),
                matrix(&clip.transform)
            )
            .unwrap();
        }
        let page = vector::bounds(&back, [x0, y0, x1, y1]);
        let page = geometry::area(Rect::new(page[0], page[1], page[2] - page[0], page[3] - page[1]));
        let id = self.shared_as(parts, |id, parts| {
            format!(
                r##"<mask id="r{id}" maskUnits="userSpaceOnUse" {page}><rect {around} fill="#000"/>{parts}</mask>"##
            )
        });
        self.group(&format!(r#"mask="url(#r{id})""#), Kind::Clip);
    }
}

fn part_blend(op: ClipOp) -> &'static str {
    match op {
        ClipOp::Union => r#" style="mix-blend-mode:lighten""#,
        ClipOp::Subtract => r#" style="mix-blend-mode:multiply""#,
        ClipOp::Intersect => r#" style="mix-blend-mode:darken""#,
        ClipOp::Difference => r#" style="mix-blend-mode:difference""#,
    }
}

/// How white a part is around its path and in it. One that's taken away leaves what it doesn't cover.
fn part_grays(part: &ClipPart) -> (f32, f32) {
    let (around, inside) = if part.inverted {
        (part.alpha, 0.)
    } else {
        (0., part.alpha)
    };
    if part.op == ClipOp::Subtract {
        (1. - around, 1. - inside)
    } else {
        (around, inside)
    }
}

fn gray(v: f32) -> String {
    let v = (v.clamp(0., 1.) * 255.).round() as u8;
    format!("#{v:02x}{v:02x}{v:02x}")
}
