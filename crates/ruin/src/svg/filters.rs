//! Filters. Ruin's blurs and shadows keep to the page's pixels however what's in them is turned or stretched, while SVG's
//! turn with it, so their lengths are taken back through the transforms around them.

use super::*;

impl Writer {
    /// A blur of a shape within `bounds`, as an attribute for it.
    pub(super) fn blur(&mut self, sigma: f32, bounds: Rect) -> String {
        if sigma <= 0. {
            return String::new();
        }
        let id = self.shared_as(format!(r#"<feGaussianBlur stdDeviation="{sigma}"/>"#), |id, blur| {
            format!(
                r#"<filter id="r{id}" filterUnits="userSpaceOnUse" {}>{blur}</filter>"#,
                geometry::area(bounds)
            )
        });
        format!(r#" filter="url(#r{id})""#)
    }

    /// `steps` as an attribute for what they change, which draws within `drawn` of the page.
    pub(super) fn filter(&mut self, steps: &[FilterStep], drawn: Option<[f32; 4]>) -> Result<String, String> {
        let at = self.at();
        let scale = paint::filter_scale(vector::max_scale(&at));
        // No step leaves it as it is, where a filter with nothing in it would show nothing. And a transform that flattens
        // everything shows nothing, filtered or not.
        if steps.is_empty() {
            return Ok(String::new());
        }
        let (Some(back), Some(drawn)) = (vector::invert(&at), drawn) else {
            return Ok(String::new());
        };
        let reach = paint::scaled_filter_reach(steps, scale) + 1.;
        let (w, h) = self.page;
        let region = [
            drawn[0].max(-reach) - reach,
            drawn[1].max(-reach) - reach,
            drawn[2].min(w + reach) + reach,
            drawn[3].min(h + reach) + reach,
        ];
        if region[0] >= region[2] || region[1] >= region[3] {
            return Ok(String::new());
        }
        let local = Local {
            // The lengths of a page pixel along the axes here.
            pixel: [at[0].hypot(at[1]), at[2].hypot(at[3])].map(|v| scale / v),
            back: [back[0], back[1], back[2], back[3], 0., 0.],
            scale,
        };
        let mut made = String::new();
        for (i, step) in steps.iter().enumerate() {
            local.step(&mut made, i, step)?;
        }
        let [x0, y0, x1, y1] = vector::bounds(&back, region);
        let area = geometry::area(Rect::new(x0, y0, x1 - x0, y1 - y0));
        let id = self.shared_as(made, |id, steps| {
            format!(r#"<filter id="r{id}" color-interpolation-filters="sRGB" filterUnits="userSpaceOnUse" {area}>{steps}</filter>"#)
        });
        Ok(format!(r#" filter="url(#r{id})""#))
    }
}

/// How the page's lengths are where a filter is.
struct Local {
    pixel: [f32; 2],
    back: Transform,
    scale: f32,
}

impl Local {
    fn blur(&self, sigma: f32) -> String {
        let [x, y] = self.pixel.map(|p| sigma * p);
        if (x - y).abs() <= x * 1e-4 {
            x.to_string()
        } else {
            format!("{x} {y}")
        }
    }

    fn offset(&self, [x, y]: [f32; 2]) -> [f32; 2] {
        vector::apply(&self.back, [x * self.scale, y * self.scale])
    }

    /// Writes step `i`, which reads what the one before it made.
    fn step(&self, out: &mut String, i: usize, step: &FilterStep) -> Result<(), String> {
        let input = if i == 0 {
            "SourceGraphic".to_string()
        } else {
            format!("s{}", i - 1)
        };
        match *step {
            FilterStep::Blur(s) => {
                let s = self.blur(s);
                write!(
                    out,
                    r#"<feGaussianBlur in="{input}" stdDeviation="{s}" result="s{i}"/>"#
                )
                .unwrap();
            }
            FilterStep::Matrix(m) => {
                // SVG matrices act on straight RGBA, Ruin's on premultiplied RGBA.
                if m[12..15] != [0.; 3] {
                    return Err("filter with color-dependent alpha".into());
                }
                let a = m[15];
                let k = if a == 0. { 0. } else { 1. / a };
                let mut values = String::new();
                for row in m[..12].as_chunks::<4>().0 {
                    let [r, g, b, a] = row.map(|v| v * k);
                    write!(values, "{r} {g} {b} 0 {a} ").unwrap();
                }
                write!(
                    out,
                    r#"<feColorMatrix in="{input}" type="matrix" values="{values}0 0 0 {a} 0" result="s{i}"/>"#
                )
                .unwrap();
            }
            FilterStep::Shadow { offset, sigma, color } => {
                let (s, [x, y]) = (self.blur(sigma), self.offset(offset));
                let flood = ink("flood", color, 1.);
                write!(
                    out,
                    r#"<feDropShadow in="{input}" dx="{x}" dy="{y}" stdDeviation="{s}" {flood} result="s{i}"/>"#
                )
                .unwrap();
            }
            FilterStep::ShadowOnly { offset, sigma, color } => {
                let (s, [x, y]) = (self.blur(sigma), self.offset(offset));
                let Color { r, g, b, a } = color;
                write!(
                    out,
                    r#"<feColorMatrix in="{input}" type="matrix" values="0 0 0 0 {r} 0 0 0 0 {g} 0 0 0 0 {b} 0 0 0 {a} 0"/><feGaussianBlur stdDeviation="{s}"/><feOffset dx="{x}" dy="{y}" result="s{i}"/>"#
                )
                .unwrap();
            }
            FilterStep::Tritone {
                dark,
                midtone,
                bright,
                blend,
            } => {
                let [r, g, b] = paint::TRITONE_LUMA;
                let gray = format!("{r} {g} {b} 0 0 ").repeat(3);
                write!(
                    out,
                    r#"<feColorMatrix in="{input}" type="matrix" values="{gray}0 0 0 1 0"/><feComponentTransfer result="t{i}">"#
                )
                .unwrap();
                let tones = [dark, midtone, bright].map(|c| [c.r, c.g, c.b]);
                for (k, channel) in ["R", "G", "B"].into_iter().enumerate() {
                    let [d, m, b] = tones.map(|t| t[k]);
                    write!(out, r#"<feFunc{channel} type="table" tableValues="{d} {m} {b}"/>"#).unwrap();
                }
                let blend = blend.clamp(0., 1.);
                write!(
                    out,
                    r#"</feComponentTransfer><feComposite in="t{i}" in2="{input}" operator="arithmetic" k1="0" k2="{}" k3="{blend}" k4="0" result="s{i}"/>"#,
                    1. - blend
                )
                .unwrap();
            }
        }
        Ok(())
    }
}
