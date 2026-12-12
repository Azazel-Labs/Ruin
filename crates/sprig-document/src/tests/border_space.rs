use super::*;

/// Deliberately enumerate copies in the oracle; production coverage integrates the periodic mask.
fn covered(start: f32, length: f32, tile: f32, pixel: u32, scale: f32) -> f32 {
    let count = (length / tile).floor() as u32;
    let gap = (length - count as f32 * tile) / (count + 1) as f32;
    let a = pixel as f32 / scale;
    let b = (pixel + 1) as f32 / scale;
    (0..count)
        .map(|i| {
            let x = start + gap + i as f32 * (tile + gap);
            (b.min(x + tile) - a.max(x)).max(0.0) * scale
        })
        .sum::<f32>()
        .clamp(0.0, 1.0)
}

#[test]
fn border_space_pixels_keep_end_gaps_whole_tiles_and_each_sides_scale() {
    let mut doc = Document::from_html(
        "border-space.html",
        "<style>body{margin:0;background:white}#b{box-sizing:border-box;border-style:solid;border-image-source:url(tile);border-image-repeat:space}</style><body><div id='b'></div></body>",
    );
    doc.set_image(
        "tile",
        Arc::new(sprig_image::Image::from_rgba8(24, 24, [255, 0, 0, 255].repeat(24 * 24)).unwrap()),
    );
    let b = doc.element_by_id("b").unwrap();
    let vp = Viewport {
        width: 1040.0,
        height: 130.0,
        auto_height: false,
    };
    for (width, height, borders) in [
        (25.0, 25.0, [10.0; 4]),
        (35.0, 35.0, [10.0; 4]),
        (40.0, 40.0, [10.0; 4]),
        (105.0, 65.0, [10.0; 4]),
        (1005.0, 109.0, [10.0; 4]),
        (129.0, 97.0, [2.0, 6.0, 8.0, 4.0]),
    ] {
        let [top, right, bottom, left] = borders;
        for fill in ["", " fill"] {
            let css = format!(
                "width:{width}px;height:{height}px;border-width:{top}px {right}px {bottom}px {left}px;border-image-slice:8{fill}"
            );
            doc.set_attr(b, "style", Some(&css));
            doc.update(vp);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            let live = doc.current().unwrap().clone();
            let images = live
                .display_list
                .cmds
                .iter()
                .filter(|c| matches!(c, Cmd::Image { .. }))
                .count();
            assert!(images <= 9, "{images} commands for {css}");
            let fresh = doc.frame(vp);
            for scale in [1.0, 2.0] {
                let image = doc.render(&live, scale);
                assert_eq!(image.pixels, doc.render(&fresh, scale).pixels, "{css}");
                // Sample the interior of each edge. Corners cannot obscure the gaps here.
                for (horizontal, start, length, tile, cross) in [
                    (true, left, width - left - right, top, top / 2.0),
                    (true, left, width - left - right, bottom, height - bottom / 2.0),
                    (false, top, height - top - bottom, left, left / 2.0),
                    (false, top, height - top - bottom, right, width - right / 2.0),
                ] {
                    for pixel in (start * scale) as u32..((start + length) * scale) as u32 {
                        let c = (cross * scale) as u32;
                        let actual = if horizontal {
                            image.pixel(pixel, c)
                        } else {
                            image.pixel(c, pixel)
                        };
                        let gray = (255.0 * (1.0 - covered(start, length, tile, pixel, scale))).round() as u8;
                        assert_eq!(
                            actual[0], 255,
                            "{css}, horizontal={horizontal}, tile={tile}, pixel={pixel}, scale={scale}: {actual:?}"
                        );
                        assert!(
                            actual[1].abs_diff(gray) <= 1 && actual[2].abs_diff(gray) <= 1,
                            "{css}, horizontal={horizontal}, tile={tile}, pixel={pixel}, scale={scale}: {actual:?}, expected gray {gray}"
                        );
                    }
                }
            }
        }
    }
}
