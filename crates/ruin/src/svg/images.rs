//! Embed only the pixels of the requested sprite. The rest of the sheet stays private.

use super::*;
use crate::image::Image;
use paint::{ImageFilter, RRect, Tile};

impl Writer {
    pub(super) fn image(
        &mut self,
        source: &Image,
        (region, tint): ([u32; 4], [u8; 4]),
        tile: &Tile,
        bounds: RRect,
        filter: ImageFilter,
    ) -> Result<(), String> {
        if !source.has_cpu_pixels() {
            return Err("image has no CPU pixels".into());
        }
        let key = (source.id(), region, tint);
        let [_, _, width, height] = region;
        let id = if let Some(&id) = self.images.get(&key) {
            id
        } else {
            let png = sprite(source, region, tint)?;
            let id = self.id();
            writeln!(
                self.defs,
                r#"<image id="r{id}" width="{width}" height="{height}" preserveAspectRatio="none" href="{png}"/>"#
            )
            .unwrap();
            self.images.insert(key, id);
            id
        };
        let [x, y] = tile.origin;
        let sx = tile.size[0] / width as f32;
        let sy = tile.size[1] / height as f32;
        let sampling = match filter {
            ImageFilter::Smooth => "auto",
            ImageFilter::Crisp => "crisp-edges",
            ImageFilter::Pixelated => "pixelated",
        };
        let element = format!(
            r##"<use href="#r{id}" transform="matrix({sx} 0 0 {sy} {x} {y})" opacity="{}" image-rendering="{sampling}"/>"##,
            self.alpha
        );
        if tile.repeat == [false; 2] {
            self.clip(&format!("{}/>", shape(bounds)));
            self.body.push_str(&element);
            self.end()?;
        } else {
            let pattern = self.pattern(tile, bounds.rect, &element);
            writeln!(self.body, "{} {pattern}/>", shape(bounds)).unwrap();
        }
        Ok(())
    }
}

fn sprite(source: &Image, [x, y, w, h]: [u32; 4], tint: [u8; 4]) -> Result<String, String> {
    let (width, height) = source.size();
    if w == 0 || h == 0 || x >= width || y >= height || w > width - x || h > height - y {
        return Err("invalid image region".into());
    }
    let pixels = source.pixels(0);
    let mut rgba = Vec::with_capacity(w as usize * h as usize * 4);
    for row in y..y + h {
        let i = (row as usize * width as usize + x as usize) * 4;
        for p in pixels[i..i + w as usize * 4].as_chunks::<4>().0 {
            // The display list stores premultiplied sRGB. PNG stores straight channels.
            let a = u32::from(p[3]);
            for k in 0..3 {
                let v = u32::from(p[k]) * u32::from(tint[k]);
                rgba.push(((v + a / 2) / a.max(1)).min(255) as u8);
            }
            rgba.push(((a * u32::from(tint[3]) + 127) / 255) as u8);
        }
    }
    embedded(w, h, &rgba)
}

/// Pixels of straight alpha, as the PNG in a `data:` URL.
pub(super) fn embedded(w: u32, h: u32, rgba: &[u8]) -> Result<String, String> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, w, h);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(rgba))
        .map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(bytes.len().div_ceil(3) * 4);
    crate::base64::base64(&bytes, &mut out);
    Ok(format!("data:image/png;base64,{}", String::from_utf8(out).unwrap()))
}
