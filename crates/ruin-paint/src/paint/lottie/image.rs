//! Image assets: the pictures image layers show, embedded in the file as base64 or named as files beside it for
//! the host to load.

use super::*;

/// Assets § Image: its size in the composition, and its pixels, once they're read.
#[derive(Clone, Debug)]
pub(crate) struct ImageAsset {
    pub(crate) size: [f32; 2],
    pub(crate) image: Option<Arc<crate::image::Image>>,
    /// The file it's in (folder and name, relative to the animation's), when it isn't embedded.
    pub(crate) file: Option<String>,
}

impl ImageAsset {
    /// The image asset `a` is ([`IMAGE`]): the slot it names (`sid`) instead, when the file has it.
    pub(crate) fn parse(a: &Value, w: &mut Warnings) -> ImageAsset {
        let o = w.obj(a, &IMAGE);
        if let Some(slot) = o.str("sid").and_then(|sid| w.slot(sid))
            && matches!(slot, Value::Object(_))
        {
            return ImageAsset::parse(&slot, w);
        }
        let size = [o.num("w").unwrap_or(0.0), o.num("h").unwrap_or(0.0)];
        let p = o.str("p").unwrap_or_default();
        let (mut image, mut file) = (None, None);
        if let Some(data) = p.strip_prefix("data:") {
            let read = match data.split_once(',') {
                Some((kind, payload)) if kind.ends_with(";base64") => base64(payload),
                _ => Err("it isn't base64".to_string()),
            };
            match read.and_then(|bytes| crate::image::Image::decode(&bytes).map_err(|e| e.to_string())) {
                Ok(i) => image = Some(Arc::new(i)),
                Err(e) => w.add(&format!("an embedded image can't be read: {e}")),
            }
        } else {
            file = Some(format!("{}{p}", o.str("u").unwrap_or_default()));
        }
        ImageAsset { size, image, file }
    }

    /// Draws it at `world`, faded to `opacity`.
    pub(crate) fn draw(&self, world: &Transform, opacity: f32, out: &mut Vec<Cmd>) {
        let Some(image) = &self.image else { return };
        let alpha = (opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        let [w, h] = self.size;
        if alpha == 0 || w <= 0.0 || h <= 0.0 {
            return;
        }
        out.push(Cmd::PushTransform(*world));
        out.push(Cmd::Image {
            image: Arc::clone(image),
            region: [0, 0, image.width(), image.height()],
            tint: [255, 255, 255, alpha],
            tile: Tile {
                origin: [0.0; 2],
                size: [w, h],
                repeat: [false; 2],
                gap: [0.0; 2],
            },
            shape: RRect::new(Rect::new(0.0, 0.0, w, h), [0.0; 4]),
            filter: crate::paint::ImageFilter::Smooth,
            joins: [false; 4],
        });
        out.push(Cmd::PopTransform);
    }
}

/// The bytes base64 `text` holds, whitespace and padding aside.
fn base64(text: &str) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut bits, mut n) = (0u32, 0u32);
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => return Err(format!("`{}` isn't base64", c as char)),
        };
        bits = (bits << 6 | u32::from(v)) & 0xffff;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    Ok(out)
}
