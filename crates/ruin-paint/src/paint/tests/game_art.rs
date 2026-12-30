//! Game art: sprites named by `#xywh=` fragments, their regions in mip levels, tints, and a border image cut in
//! nine.

use super::*;
use crate::style::border_image::{BorderImage, ImageRepeat, ImageWidth, Outset, Slice};
use border_image::{Piece, pieces};

fn image(w: u32, h: u32) -> Arc<image::Image> {
    Arc::new(image::Image::from_rgba8(w, h, vec![255; (w * h * 4) as usize]).unwrap())
}

const CTX: LengthCtx = LengthCtx {
    font_size: 16.0,
    line_height: 19.2,
    root_font_size: 16.0,
    root_line_height: 19.2,
    viewport: (100.0, 100.0),
    container: (100.0, 100.0),
    units: crate::style::values::FontUnits::DEFAULT,
    root_units: crate::style::values::FontUnits::DEFAULT,
};

#[test]
fn a_partial_image_antialiases_a_shared_edge_only_once() {
    let mut engine = TextEngine::new();
    for offset in [0.0, 0.25, 0.5, 0.75] {
        let shape = Rect::new(3.0 + offset, 3.0 + offset, 12.0, 12.0);
        let tile = Tile {
            origin: [shape.x, shape.y],
            size: [7.0, 9.0],
            repeat: [false; 2],
            gap: [0.0; 2],
        };
        let mut list = DisplayList {
            size: (20.0, 20.0),
            cmds: vec![Cmd::Image {
                image: image(1, 1),
                region: [0, 0, 1, 1],
                tint: [255; 4],
                tile,
                shape: RRect::new(shape, [0.0; 4]),
                filter: ImageFilter::Smooth,
                joins: [false; 4],
            }],
            ..DisplayList::default()
        };
        let actual = cpu::render(&list, &mut engine);
        list.cmds = vec![Cmd::Fill {
            joins: [false; 4],
            shape: RRect::new(tile.bounds(shape), [0.0; 4]),
            paint: Paint::Solid(Color::WHITE),
        }];
        let expected = cpu::render(&list, &mut engine);
        assert!(actual == expected, "fractional offset {offset}");
    }
}

/// An image drawn texel for pixel, moved by whole pixels, reads its texels directly: the same pixels as the general
/// path's blend, plain, tinted, repeated, cut to a region, in a rounded box, under a rounded clip, a translation and
/// opacity, and a hair off whole pixels (where it takes the general path).
#[test]
fn an_image_drawn_texel_for_pixel_matches_the_general_path() {
    use std::sync::atomic::Ordering;
    let mut engine = TextEngine::new();
    // Premultiplied texels of every kind: opaque, translucent and clear.
    let (w, h) = (13u32, 11u32);
    let rgba: Vec<u8> = (0..w * h)
        .flat_map(|i| {
            let a = [255, 128, 0, 200, 37][(i % 5) as usize] as u32;
            [
                (i * 37) % 256 * a / 255,
                (i * 91) % 256 * a / 255,
                (i * 53) % 256 * a / 255,
                a,
            ]
            .map(|v| v as u8)
        })
        .collect();
    let img = Arc::new(image::Image::from_rgba8(w, h, rgba).unwrap());
    // What's drawn: how far off whole pixels, its corners' radii, tint, whether it repeats, its region, and whether
    // it's clipped and faded.
    type Case = (f32, [f32; 4], [u8; 4], bool, [u32; 4], bool, bool);
    let cases: Vec<(&str, Case)> = vec![
        ("plain", (0.0, [0.0; 4], [255; 4], false, [0, 0, w, h], false, false)),
        (
            "tinted",
            (0.0, [0.0; 4], [200, 120, 255, 180], false, [0, 0, w, h], false, false),
        ),
        (
            "rounded",
            (0.0, [4.0, 2.0, 5.0, 3.0], [255; 4], false, [0, 0, w, h], false, false),
        ),
        ("repeated", (0.0, [0.0; 4], [255; 4], true, [0, 0, w, h], false, false)),
        ("region", (0.0, [0.0; 4], [255; 4], false, [3, 2, 7, 6], false, false)),
        ("clipped", (0.0, [0.0; 4], [255; 4], false, [0, 0, w, h], true, false)),
        (
            "faded and moved",
            (0.0, [3.0; 4], [255; 4], false, [0, 0, w, h], true, true),
        ),
        (
            "off whole pixels",
            (0.25, [0.0; 4], [255; 4], false, [0, 0, w, h], false, false),
        ),
    ];
    for (what, (off, radii, tint, repeat, region, clip, faded)) in cases {
        let size = [region[2] as f32, region[3] as f32];
        let shape = Rect::new(
            5.0 + off,
            4.0,
            if repeat { 31.0 } else { size[0] },
            if repeat { 25.0 } else { size[1] },
        );
        let tile = Tile {
            origin: [shape.x, shape.y],
            size,
            repeat: [repeat; 2],
            gap: [0.0; 2],
        };
        let mut cmds = Vec::new();
        if clip {
            cmds.push(Cmd::PushClip(RRect::new(Rect::new(7.0, 6.0, 20.0, 16.0), [6.0; 4])));
        }
        if faded {
            cmds.push(Cmd::PushOpacity { opacity: 0.6 });
            cmds.push(Cmd::PushTransform([1.0, 0.0, 0.0, 1.0, 3.0, -2.0]));
        }
        cmds.push(Cmd::Image {
            image: img.clone(),
            region,
            tint,
            tile,
            shape: RRect::new(shape, radii),
            filter: ImageFilter::Smooth,
            joins: [false; 4],
        });
        if faded {
            cmds.push(Cmd::PopTransform);
            cmds.push(Cmd::PopOpacity);
        }
        if clip {
            cmds.push(Cmd::PopClip);
        }
        let list = DisplayList {
            size: (48.0, 40.0),
            cmds,
            ..DisplayList::default()
        };
        let direct = cpu::render(&list, &mut engine);
        cpu::GENERAL_IMAGES.store(true, Ordering::Relaxed);
        let general = cpu::render(&list, &mut engine);
        cpu::GENERAL_IMAGES.store(false, Ordering::Relaxed);
        assert!(direct == general, "{what}");
        assert!(direct.pixels.iter().any(|&v| v != 0), "{what}: drew nothing");
    }
}

#[test]
fn fragments_name_regions_of_an_image() {
    let sheet = image(64, 32);
    let region = |src: &str| Sprite::of(sheet.clone(), src).map(|s| s.region);
    assert_eq!(region("sheet.png"), Some([0, 0, 64, 32]));
    assert_eq!(region("sheet.png#xywh=16,8,16,16"), Some([16, 8, 16, 16]));
    assert_eq!(region("sheet.png#xywh=pixel:16,8,16,16"), Some([16, 8, 16, 16]));
    assert_eq!(region("sheet.png#xywh=percent:50,50,50,50"), Some([32, 16, 32, 16]));
    assert_eq!(region("sheet.png#t=3&xywh=0,0,8,8"), Some([0, 0, 8, 8]));
    // Cut to the image; outside it, nothing.
    assert_eq!(region("sheet.png#xywh=56,24,16,16"), Some([56, 24, 8, 8]));
    assert_eq!(region("sheet.png#xywh=64,0,16,16"), None);
    // A fragment that doesn't parse names all of it.
    for bad in [
        "#xywh=1,2,3",
        "#xywh=1,2,3,4,5",
        "#xywh=-1,0,4,4",
        "#xywh=em:1,1,1,1",
        "#other",
    ] {
        assert_eq!(region(&format!("sheet.png{bad}")), Some([0, 0, 64, 32]), "{bad}");
    }
    // A part of a sprite is in the sprite's coordinates, and cut to it.
    let s = Sprite::of(sheet.clone(), "s#xywh=16,8,16,16").unwrap();
    assert_eq!(s.part([4, 4, 100, 2]).map(|p| p.region), Some([20, 12, 12, 2]));
    assert_eq!(s.part([16, 0, 4, 4]), None);
    // The media look an address up by its file, unless it was loaded under the whole address.
    let mut media = Media::default();
    media.sources.insert("sheet.png".into(), sheet.clone());
    assert_eq!(media.upright_sprite("sheet.png#xywh=0,0,4,4").unwrap().size(), (4, 4));
    assert!(media.upright_sprite("other.png#xywh=0,0,4,4").is_none());
    media.sources.insert("odd#name.png".into(), image(3, 3));
    assert_eq!(media.upright_sprite("odd#name.png").unwrap().size(), (3, 3));
}

#[test]
fn a_region_halves_with_each_level_and_never_empties() {
    let r = cpu::level_region([16, 8, 16, 16], 0, (64, 32));
    assert_eq!(r, ((16, 8), (16, 16)));
    assert_eq!(cpu::level_region([16, 8, 16, 16], 1, (32, 16)), ((8, 4), (8, 8)));
    assert_eq!(cpu::level_region([16, 8, 16, 16], 3, (8, 4)), ((2, 1), (2, 2)));
    // An odd region rounds to the nearest texel, and a tiny one keeps a texel, inside the level.
    assert_eq!(cpu::level_region([3, 0, 1, 1], 2, (16, 8)), ((1, 0), (1, 1)));
    assert_eq!(cpu::level_region([63, 31, 1, 1], 6, (1, 1)), ((0, 0), (1, 1)));
}

#[test]
fn a_tint_multiplies_premultiplied() {
    assert_eq!(cpu::tint_factors([255; 4]), [1.0; 4]);
    let t = cpu::tint_factors([255, 0, 51, 128]);
    let a = 128.0 / 255.0;
    assert_eq!(t, [a, 0.0, 0.2 * a, a]);
}

fn frame(slice: f32, width: [ImageWidth; 4], repeat: [ImageRepeat; 2], fill: bool) -> BorderImage {
    BorderImage {
        source: Some(BgImage::Url("f.png".into())),
        slice: [Slice::Number(slice); 4],
        fill,
        width,
        outset: [Outset::Number(0.0); 4],
        repeat,
    }
}

fn cut(bi: &BorderImage, size: (u32, u32), rect: Rect, border: [f32; 4]) -> Vec<Piece> {
    let mut out = Vec::new();
    pieces(bi, size, 1.0, rect, border, &CTX, |p| out.push(p));
    out
}

#[test]
fn a_border_image_stretches_its_nine_pieces() {
    let bi = frame(8.0, [ImageWidth::Number(1.0); 4], [ImageRepeat::Stretch; 2], true);
    let p = cut(&bi, (24, 24), Rect::new(10.0, 20.0, 100.0, 60.0), [4.0; 4]);
    assert_eq!(p.len(), 9);
    // Corners: the image's 8 px corners in the box's 4 px ones.
    assert_eq!(p[0].part, [0.0, 0.0, 8.0, 8.0]);
    assert_eq!(p[0].shape, Rect::new(10.0, 20.0, 4.0, 4.0));
    assert_eq!(p[8].part, [16.0, 16.0, 8.0, 8.0]);
    assert_eq!(p[8].shape, Rect::new(106.0, 76.0, 4.0, 4.0));
    // The top side stretched along it; the middle filled.
    assert_eq!(p[1].part, [8.0, 0.0, 8.0, 8.0]);
    assert_eq!(p[1].shape, Rect::new(14.0, 20.0, 92.0, 4.0));
    assert_eq!(p[1].tile.size, [92.0, 4.0]);
    assert_eq!(p[4].shape, Rect::new(14.0, 24.0, 92.0, 52.0));
    assert!(p.iter().all(|p| p.tile.repeat == [false; 2]));
    // Each meets its neighbors edge to edge, so its pixels there aren't antialiased; the outer sides are.
    assert_eq!(p[0].joins, [false, true, true, false]);
    assert_eq!(p[1].joins, [false, true, true, true]);
    assert_eq!(p[4].joins, [true; 4]);
    assert_eq!(p[8].joins, [true, false, false, true]);
    // Without `fill`, no middle, and the sides' inner edges meet nothing.
    let open = frame(8.0, [ImageWidth::Number(1.0); 4], [ImageRepeat::Stretch; 2], false);
    let p = cut(&open, (24, 24), Rect::new(0.0, 0.0, 100.0, 60.0), [4.0; 4]);
    assert_eq!(p.len(), 8);
    assert_eq!(p[1].joins, [false, true, false, true]);
}

#[test]
fn border_image_sides_repeat_round_and_space() {
    let rect = Rect::new(0.0, 0.0, 100.0, 50.0);
    let widths = [ImageWidth::Length(Length::Px(10.0)); 4];
    // Tiles scale with the side: 8 px cut drawn 10 px wide, so 10 px tiles; the 80 px top fits 8.
    let top = |repeat: ImageRepeat| {
        let bi = frame(8.0, widths, [repeat, ImageRepeat::Stretch], false);
        cut(&bi, (24, 24), rect, [0.0; 4])
            .into_iter()
            .filter(|p| p.part == [8.0, 0.0, 8.0, 8.0])
            .collect::<Vec<_>>()
    };
    let r = top(ImageRepeat::Repeat);
    assert_eq!(r.len(), 1);
    assert_eq!(
        (r[0].tile.origin[0], r[0].tile.size[0], r[0].tile.repeat[0]),
        (45.0, 10.0, true)
    );
    assert_eq!(r[0].shape, Rect::new(10.0, 0.0, 80.0, 10.0));
    // Round: 80 / 10 tiles exactly; with a 75 px side, 7.5 rounds to 8 squeezed ones.
    assert_eq!(top(ImageRepeat::Round)[0].tile.size[0], 10.0);
    let bi = frame(8.0, widths, [ImageRepeat::Round; 2], false);
    let squeezed = cut(&bi, (24, 24), Rect::new(0.0, 0.0, 95.0, 50.0), [0.0; 4]);
    assert_eq!(squeezed[1].tile.size[0], 75.0 / 8.0);
    // Space: whole tiles and equal gaps in one command, including a gap at either end.
    let s = top(ImageRepeat::Space);
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].shape.w, 80.0);
    assert!(s[0].tile.repeat[0]);
    assert_eq!(s[0].tile.gap[0], 0.0);
    let bi = frame(8.0, widths, [ImageRepeat::Space, ImageRepeat::Stretch], false);
    let spaced = cut(&bi, (24, 24), Rect::new(0.0, 0.0, 105.0, 50.0), [0.0; 4]);
    let top: Vec<_> = spaced.iter().filter(|p| p.part == [8.0, 0.0, 8.0, 8.0]).collect();
    assert_eq!(top.len(), 1);
    // Spaced tiles meet nothing along the side; the corners meet only the sides down from them.
    assert!(
        spaced
            .iter()
            .filter(|p| p.part == [8.0, 0.0, 8.0, 8.0])
            .all(|p| p.joins == [false; 4])
    );
    assert_eq!(spaced[0].joins, [false, false, true, false]);
    let gap = 5.0 / 9.0;
    assert!((top[0].tile.origin[0] - (10.0 + gap)).abs() < 1e-4);
    assert!((top[0].tile.gap[0] - gap).abs() < 1e-4);
}

#[test]
fn spaced_borders_have_bounded_commands_and_empty_regions_do_not_join() {
    let bi = frame(
        8.0,
        [ImageWidth::Length(Length::Px(10.0)); 4],
        [ImageRepeat::Space; 2],
        true,
    );
    let many = cut(&bi, (24, 24), Rect::new(0.0, 0.0, 1005.0, 1005.0), [0.0; 4]);
    assert_eq!(many.len(), 9, "98 copies on both axes still use nine pieces");
    let middle = &many[4];
    assert_eq!(middle.tile.size, [10.0; 2]);
    assert_eq!(middle.tile.repeat, [true; 2]);
    assert!((middle.tile.gap[0] - 5.0 / 99.0).abs() < 1e-6);
    assert_eq!(middle.tile.gap[0], middle.tile.gap[1]);
    assert_eq!(middle.joins, [false; 4]);
    let empty = cut(&bi, (24, 24), Rect::new(0.0, 0.0, 25.0, 25.0), [0.0; 4]);
    assert_eq!(empty.len(), 4, "only the corners fit");
    assert!(empty.iter().all(|p| p.joins == [false; 4]));
}

#[test]
fn opposite_border_sides_scale_their_own_tiles() {
    let widths = [2.0, 6.0, 8.0, 4.0].map(|n| ImageWidth::Length(Length::Px(n)));
    let bi = frame(8.0, widths, [ImageRepeat::Space; 2], true);
    let p = cut(&bi, (24, 24), Rect::new(0.0, 0.0, 129.0, 97.0), [0.0; 4]);
    assert_eq!(p.len(), 9);
    assert_eq!(p[1].tile.size, [2.0, 2.0]);
    assert_eq!(p[7].tile.size, [8.0, 8.0]);
    assert_eq!(p[3].tile.size, [4.0, 4.0]);
    assert_eq!(p[5].tile.size, [6.0, 6.0]);
    assert_eq!(p[4].tile.size, [2.0, 4.0], "center borrows top/left scaling");
    for (index, length, tile, count) in [(1, 119.0, 2.0, 59.0), (7, 119.0, 8.0, 14.0)] {
        assert!((p[index].tile.gap[0] - (length - count * tile) / (count + 1.0)).abs() < 1e-6);
    }
}

#[test]
fn border_image_widths_outsets_and_cuts() {
    // Sides too wide for the box shrink together; a cut past the image is all of it.
    let mut bi = frame(
        8.0,
        [ImageWidth::Length(Length::Px(40.0)); 4],
        [ImageRepeat::Stretch; 2],
        false,
    );
    let p = cut(&bi, (24, 24), Rect::new(0.0, 0.0, 100.0, 50.0), [0.0; 4]);
    assert_eq!(p[0].shape, Rect::new(0.0, 0.0, 25.0, 25.0));
    // `auto` is the cut's size; a percentage is of the area; outsets grow the area.
    bi.width = [
        ImageWidth::Auto,
        ImageWidth::Length(Length::Percent(10.0)),
        ImageWidth::Number(2.0),
        ImageWidth::Auto,
    ];
    bi.outset = [
        Outset::Number(1.0),
        Outset::Length(Length::Px(5.0)),
        Outset::Number(0.0),
        Outset::Number(0.0),
    ];
    let p = cut(&bi, (24, 24), Rect::new(0.0, 10.0, 100.0, 50.0), [3.0; 4]);
    // The area: 3 px up, 5 px right: 105 by 53 from (0, 7).
    assert_eq!(p[0].shape, Rect::new(0.0, 7.0, 8.0, 8.0));
    assert_eq!(p[2].shape, Rect::new(105.0 - 10.5, 7.0, 10.5, 8.0));
    assert_eq!(p[5].shape.h, 6.0);
    bi.slice = [
        Slice::Percent(200.0),
        Slice::Number(0.0),
        Slice::Number(0.0),
        Slice::Number(0.0),
    ];
    let p = cut(&bi, (24, 24), Rect::new(0.0, 10.0, 100.0, 50.0), [3.0; 4]);
    assert!(p.iter().all(|p| p.part[3] == 24.0), "{p:?}");
    assert_eq!(border_image::outsets(&bi, [3.0; 4], &CTX), [3.0, 5.0, 0.0, 0.0]);
}

#[test]
fn spaced_gradient_pixels_integrate_both_tile_edges() {
    let shape = Rect::new(-10.0, 0.0, 100.0, 10.0);
    for (size, gap) in [(3.0, 0.5), (0.125, 0.125)] {
        let tile = Tile {
            origin: [0.0; 2],
            size: [size, 10.0],
            repeat: [true, false],
            gap: [gap, 0.0],
        };
        let paint = Paint::Linear {
            start: [0.0; 2],
            end: [size, 0.0],
            repeat: false,
            tile: Some(Arc::new(tile)),
            stops: vec![
                Stop {
                    offset: 0.0,
                    color: Color::rgba(0.0, 0.0, 0.0, 1.0),
                },
                Stop {
                    offset: 1.0,
                    color: Color::rgba(1.0, 1.0, 1.0, 1.0),
                },
            ]
            .into(),
        };
        for x in [
            size + gap * 0.5 - 0.00001,
            size + gap * 0.5,
            size + gap * 0.5 + 0.00001,
            0.7,
            -0.2,
        ] {
            let p = [x, 5.0];
            let actual = cpu::spaced_paint(&paint, &tile, shape, p, [1.0; 2]);
            let coverage = tile.gap_coverage(shape, p, [1.0; 2]);
            // Independent numerical integration of a black-to-white ramp over a one-pixel box.
            let mut expected = [0.0f32; 2];
            for i in 0..10000 {
                let at = x - 0.5 + (i as f32 + 0.5) / 10000.0;
                let phase = at.rem_euclid(size + gap);
                if phase < size {
                    expected[0] += phase / size / 10000.0;
                    expected[1] += 1.0 / 10000.0;
                }
            }
            assert!((actual[0] * coverage - expected[0]).abs() < 0.001, "{size} {gap} {x}");
            assert!((actual[3] * coverage - expected[1]).abs() < 0.001);
        }
    }
}
