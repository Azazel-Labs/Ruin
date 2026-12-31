use super::*;

/// A fixture's bytes, and what Pillow decoded it to (straight RGBA), premultiplied.
fn fixture(name: &str, expected: &str) -> (Vec<u8>, Vec<u8>) {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/image/fixtures/");
    let bytes = std::fs::read(format!("{dir}{name}")).expect("the fixture");
    let mut want = std::fs::read(format!("{dir}{expected}.rgba")).expect("its decoding");
    premultiply(&mut want);
    (bytes, want)
}

/// The first pixel where `got` and `want` differ, and both there.
fn first_difference(got: &[u8], want: &[u8], width: u32) -> Option<(u32, u32, [u8; 4], [u8; 4])> {
    let i = got.chunks(4).zip(want.chunks(4)).position(|(a, b)| a != b)?;
    let px = |s: &[u8]| -> [u8; 4] { s[i * 4..i * 4 + 4].try_into().unwrap() };
    Some((i as u32 % width, i as u32 / width, px(got), px(want)))
}

#[test]
fn every_format_decodes_as_pillow_does() {
    let cases = [
        ("rgba.png", "rgba.png"),
        ("rgb.png", "rgb.png"),
        ("gray.png", "gray.png"),
        ("gray_alpha.png", "gray_alpha.png"),
        ("palette.png", "palette.png"),
        ("gray16.png", "gray16.png"),
        ("rgba.qoi", "rgba.qoi"),
        ("rgb.bmp", "rgb.bmp"),
        ("palette.bmp", "palette.bmp"),
        ("mono.bmp", "mono.bmp"),
        ("rgba.tga", "rgba.tga"),
        ("rgba_rle.tga", "rgba_rle.tga"),
        ("rgb.tga", "rgb.tga"),
        ("gray.tga", "gray.tga"),
        ("palette.tga", "palette.tga"),
        ("rgba.dds", "rgba.dds"),
        ("bc1.dds", "bc1.dds"),
        ("bc2.dds", "bc2.dds"),
        ("bc3.dds", "bc3.dds"),
        ("bc4.dds", "bc4.dds"),
        ("bc5.dds", "bc5.dds"),
        ("bc7.dds", "bc7.dds"),
        ("bc7_cut.dds", "bc7_cut.dds"),
        ("rgba.ktx2", "rgba.png"),
        ("bc7.ktx2", "bc7.dds"),
        ("lossless.webp", "lossless.webp"),
        ("lossless_rgb.webp", "lossless_rgb.webp"),
        ("palette.gif", "palette.gif"),
        ("animated.gif", "animated.gif"),
        ("animated.webp", "animated.webp"),
        ("orient1.png", "orient1.png"),
        ("orient2.png", "orient2.png"),
        ("orient3.png", "orient3.png"),
        ("orient4.png", "orient4.png"),
        ("orient5.png", "orient5.png"),
        ("orient6.png", "orient6.png"),
        ("orient7.png", "orient7.png"),
        ("orient8.png", "orient8.png"),
    ];
    // What's between a block's two colors, and 16 bits as 8, round to the nearest, as Direct3D and PNG say to.
    let rounded = ["gray16.png", "bc1.dds", "bc2.dds", "bc3.dds", "bc4.dds", "bc5.dds"];
    let mut wrong = Vec::new();
    for (name, expected) in cases {
        let (bytes, want) = fixture(name, expected);
        let image = match Image::decode(&bytes) {
            Ok(image) => image,
            Err(e) => {
                wrong.push(format!("{name}: {e}"));
                continue;
            }
        };
        let got = image.rgba(0);
        if got.len() != want.len() {
            wrong.push(format!(
                "{name}: {:?}, {} bytes for {}",
                image.size(),
                got.len(),
                want.len()
            ));
        } else if rounded.contains(&name) && got.iter().zip(&want).all(|(a, b)| a.abs_diff(*b) <= 2) {
            // One more, where Pillow leaves the fraction off, or two once a color is multiplied by such an alpha.
        } else if let Some((x, y, g, w)) = first_difference(got, &want, image.width()) {
            wrong.push(format!("{name}: at {x}, {y} {g:?}, Pillow {w:?}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn block_images_keep_their_blocks_and_decode_only_what_is_asked_for() {
    let (bytes, _) = fixture("bc7.dds", "bc7.dds");
    let image = Image::decode(&bytes).unwrap();
    assert_eq!(image.format(), Some(Format::Bc7));
    assert_eq!(
        image.blocks_at(0).map(<[u8]>::len),
        Some(Format::Bc7.level_bytes(64, 32))
    );
    assert_eq!(image.blocks_at(1), None, "the file had one level");
    assert!(!image.has_level(0));
    // Level 2 is halved from level 1, halved from level 0.
    assert_eq!(image.level_size(2), (16, 8));
    assert_eq!(image.rgba(2).len(), 16 * 8 * 4);
    assert!(image.has_level(0) && image.has_level(1));
}

#[test]
fn levels_halve_down_to_a_pixel_averaging_premultiplied_colors() {
    // 3 by 1: the odd column is clamped, so the 1 by 1 level averages the first two.
    let image = Image::from_rgba8(3, 1, vec![255, 0, 0, 255, 0, 0, 255, 0, 0, 255, 0, 255]).unwrap();
    assert_eq!(image.levels(), 2);
    // The clear blue counts for nothing: half the red, half clear.
    assert_eq!(image.rgba(1), &[128, 0, 0, 128]);
    assert_eq!(image.rgba(9), image.rgba(1), "past the last level, the last");
    let big = Image::from_rgba8(100, 40, vec![9; 100 * 40 * 4]).unwrap();
    assert_eq!(big.levels(), 7);
    assert_eq!(big.level_size(6), (1, 1));
    assert_eq!(big.level_for(1.0), 0);
    assert_eq!(big.level_for(1.99), 0);
    assert_eq!(big.level_for(2.0), 1);
    assert_eq!(big.level_for(5.0), 2);
    assert_eq!(big.level_for(1000.0), 6);
    assert_eq!(big.level_for(f32::NAN), 0);
}

#[test]
fn images_are_equal_only_to_themselves() {
    let a = Image::from_rgba8(1, 1, vec![0; 4]).unwrap();
    let b = Image::from_rgba8(1, 1, vec![0; 4]).unwrap();
    assert_eq!(a, a);
    assert_ne!(a, b);
    assert_ne!(a.id(), b.id());
}

#[test]
fn what_is_not_an_image_says_why() {
    let malformed = |bytes: &[u8], kind: &str| match Image::decode(bytes) {
        Err(Error::Malformed(why)) => assert!(why.starts_with(kind), "{why}"),
        other => panic!("{other:?}"),
    };
    if cfg!(feature = "jpeg") {
        malformed(&[0xff, 0xd8, 0xff, 0xe0], "JPEG: ");
    }
    assert!(matches!(
        Image::decode(b"hello there, not an image"),
        Err(Error::Unsupported(_))
    ));
    let avif = Image::decode(b"\0\0\0\x20ftypavif\0\0\0\0avifmif1").unwrap_err();
    assert!(avif.to_string().contains("AVIF"), "{avif}");
    let (dds, _) = fixture("bc1.dds", "bc1.dds");
    malformed(&dds[..140], "DDS: ");
    assert_eq!(Image::from_rgba8(0, 4, Vec::new()).unwrap_err(), Error::Size(0, 4));
    assert!(Image::from_rgba8(2, 2, vec![0; 15]).is_err());
    assert!(Image::from_blocks(8, 8, Format::Bc1, vec![vec![0; 31]], Alpha::Straight).is_err());
    // Every cut of every fixture fails or decodes, never panics.
    for name in [
        "rgba.qoi",
        "rgba_rle.tga",
        "palette.bmp",
        "bc7.ktx2",
        "rgba.ktx2",
        "rgba.dds",
    ] {
        let (bytes, _) = fixture(
            name,
            name.replace(".ktx2", ".png").replace("bc7.png", "bc7.dds").as_str(),
        );
        for cut in 0..bytes.len() {
            let _ = Image::decode(&bytes[..cut]);
        }
    }
}

#[test]
fn lossy_files_decode_within_a_few_levels_of_pillow() {
    let cases = [
        "baseline.jpg",
        "progressive.jpg",
        "gray.jpg",
        "full.jpg",
        "cmyk.jpg",
        "orient6.jpg",
        "lossy.webp",
        "lossy_alpha.webp",
    ];
    let mut wrong = Vec::new();
    for name in cases {
        let (bytes, want) = fixture(name, name);
        let image = match Image::decode(&bytes) {
            Ok(image) => image,
            // Left out of this build, which it says.
            Err(Error::Unsupported(e)) if cfg!(not(feature = "jpeg")) && name.ends_with(".jpg") => {
                assert!(e.contains("Ruin's feature `jpeg`"), "{e}");
                continue;
            }
            Err(e) => {
                wrong.push(format!("{name}: {e}"));
                continue;
            }
        };
        let got = image.rgba(0);
        if got.len() != want.len() {
            wrong.push(format!(
                "{name}: {:?}, {} bytes for {}",
                image.size(),
                got.len(),
                want.len()
            ));
            continue;
        }
        let far = got.iter().zip(&want).map(|(&a, &b)| a.abs_diff(b)).max().unwrap_or(0);
        if far > 3 {
            let at = got.iter().zip(&want).position(|(&a, &b)| a.abs_diff(b) == far).unwrap() / 4;
            let w = image.width() as usize;
            wrong.push(format!("{name}: {far} levels off at {}, {}", at % w, at / w));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn an_animation_gives_its_frames_and_their_times() {
    for name in ["animated.gif", "animated.webp"] {
        let (bytes, _) = fixture(name, name);
        let first = Image::decode(&bytes).unwrap();
        let film = first.animation().unwrap();
        let all = pixelsmelt::read(&bytes, "").unwrap().to_rgba8();
        let one = all.data().len() / film.frames() as usize;
        assert!(film.frames() > 1, "{name}");
        let mut reel = Reel::new(film).unwrap();
        // In order, and out of it.
        for n in (0..film.frames()).chain((0..film.frames()).rev()) {
            let frame = reel.frame(n).unwrap();
            let same = Image::from_rgba8(
                first.width(),
                first.height(),
                all.data()[n as usize * one..][..one].to_vec(),
            );
            assert_eq!(frame.rgba(0), same.unwrap().rgba(0), "{name} {n}");
            assert!(Arc::ptr_eq(frame.animation().unwrap(), film));
            if n == 0 {
                assert_eq!(frame.rgba(0), first.rgba(0));
            }
            // It shows from when it starts until the next does.
            let (at, next) = film.at(film.starts(n));
            assert_eq!(at, n, "{name}");
            if n + 1 < film.frames() {
                assert!((next - film.starts(n + 1)).abs() < 1e-9);
                assert_eq!(film.at(next - 0.001).0, n);
            }
        }
        if film.plays().is_none() {
            assert_eq!(film.at(film.duration() * 1000.0).0, 0);
        }
    }
}

#[test]
fn animations_show_their_first_frame_and_say_so() {
    for (name, animated) in [
        ("animated.gif", true),
        ("animated.webp", true),
        ("palette.gif", false),
        ("lossless.webp", false),
        ("rgba.png", false),
    ] {
        let (bytes, _) = fixture(name, name);
        assert_eq!(Image::decode(&bytes).unwrap().is_animated(), animated, "{name}");
    }
}

#[test]
fn a_gif_frame_smaller_than_its_screen_leaves_the_rest_clear() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/image/fixtures/");
    let image = Image::decode(&std::fs::read(format!("{dir}offset.gif")).unwrap()).unwrap();
    assert_eq!(image.size(), (13, 11));
    let px = |x: usize, y: usize| -> [u8; 4] { image.rgba(0)[(y * 13 + x) * 4..][..4].try_into().unwrap() };
    // The frame is 5 by 4 at (3, 2).
    assert_eq!(px(3, 2), [10, 200, 30, 255]);
    assert_eq!(px(7, 5), [10, 200, 30, 255]);
    assert_eq!(px(2, 2), [0; 4]);
    assert_eq!(px(8, 5), [0; 4]);
    assert_eq!(px(7, 6), [0; 4]);
}

/// A PNG's pixels as its file stores them, premultiplied, and its size: read without turning them upright.
fn stored_png(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(
        png::Transformations::EXPAND | png::Transformations::ALPHA | png::Transformations::STRIP_16,
    );
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut buf).unwrap();
    let mut px = buf[..frame.buffer_size()].to_vec();
    premultiply(&mut px);
    (frame.width, frame.height, px)
}

#[test]
fn turned_images_keep_how_their_file_stored_them() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/image/fixtures/");
    for o in 1..=8u8 {
        let bytes = std::fs::read(format!("{dir}orient{o}.png")).unwrap();
        let image = Arc::new(Image::decode(&bytes).unwrap());
        assert_eq!(image.orientation(), o);
        let encoded = image.as_encoded();
        assert_eq!(Arc::ptr_eq(&image, &encoded), o == 1, "orientation {o}");
        assert!(Arc::ptr_eq(&encoded, &image.as_encoded()), "made once");
        assert_eq!(encoded.orientation(), 1);
        let (w, h, stored) = stored_png(&bytes);
        assert_eq!(encoded.size(), (w, h), "orientation {o}");
        assert!(encoded.rgba(0) == &stored[..], "orientation {o}: pixels as stored");
        // A region of the upright pixels is the same pixels in the stored ones.
        let (uw, uh) = image.size();
        let r = [1, 2, uw / 2, uh / 3];
        let e = image.encoded_region(r);
        let pixel = |img: &Image, x: u32, y: u32| {
            let at = ((y * img.width() + x) * 4) as usize;
            img.rgba(0)[at..at + 4].to_vec()
        };
        let mut upright: Vec<Vec<u8>> = Vec::new();
        for y in r[1]..r[1] + r[3] {
            for x in r[0]..r[0] + r[2] {
                upright.push(pixel(&image, x, y));
            }
        }
        let mut there: Vec<Vec<u8>> = Vec::new();
        for y in e[1]..e[1] + e[3] {
            for x in e[0]..e[0] + e[2] {
                there.push(pixel(&encoded, x, y));
            }
        }
        upright.sort();
        there.sort();
        assert_eq!(upright, there, "orientation {o}: region {r:?} is {e:?}");
    }
}

/// A Zstandard frame of `bytes` as they are.
fn zstd(bytes: &[u8]) -> Vec<u8> {
    // Its size in 8 bytes, and all in one segment, so there's no window to give.
    let mut out = vec![0x28, 0xb5, 0x2f, 0xfd, 0xe0];
    out.extend((bytes.len() as u64).to_le_bytes());
    let blocks = bytes.chunks(1 << 17);
    let last = blocks.len() - 1;
    for (i, raw) in blocks.enumerate() {
        out.extend(&((raw.len() << 3 | usize::from(i == last)) as u32).to_le_bytes()[..3]);
        out.extend(raw);
    }
    out
}

#[test]
fn textures_made_smaller_come_back_as_they_were() {
    let (dds, want) = fixture("bc7.dds", "bc7.dds");
    let blocks = pixelsmelt::read(&dds, "").unwrap();
    let options = pixelsmelt::Ktx2Options {
        zstd: Some(&zstd),
        split: pixelsmelt::Split::On,
        writer: None,
    };
    let image = Image::decode(&blocks.to_ktx2_with(&options).unwrap()).unwrap();
    assert_eq!(image.format(), Some(Format::Bc7));
    assert_eq!(image.blocks_at(0), Some(blocks.data()));
    assert!(image.rgba(0) == want);
}

#[test]
fn blocks_that_no_format_here_has_are_decoded() {
    // ASTC's block of a single color, orange at half alpha.
    let mut block = [0xff; 16];
    block[..2].copy_from_slice(&[0xfc, 0xfd]);
    for (to, v) in block[8..].chunks_mut(2).zip([255u16, 128, 0, 128]) {
        to.copy_from_slice(&(v * 257).to_le_bytes());
    }
    let format = pixelsmelt::Format::Block(pixelsmelt::Block::Astc(6, 6));
    let file = pixelsmelt::Image::flat(format, 5, 3, block.to_vec()).unwrap();
    let image = Image::decode(&file.to_ktx2().unwrap()).unwrap();
    assert_eq!((image.size(), image.format()), ((5, 3), None));
    assert_eq!(image.rgba(0), [128, 64, 0, 128].repeat(15));
}

#[test]
fn an_icon_shows_its_largest_picture() {
    let (png, want) = fixture("rgba.png", "rgba.png");
    let mut ico = vec![0, 0, 1, 0, 2, 0];
    // One of 1 by 1, in bytes that aren't a picture, and the PNG.
    for (w, h, len, at) in [(1, 1, 4, 38), (13, 11, png.len() as u32, 42)] {
        ico.extend([w, h, 0, 0, 1, 0, 32, 0]);
        ico.extend(len.to_le_bytes());
        ico.extend(u32::to_le_bytes(at));
    }
    ico.extend([0; 4]);
    ico.extend(png);
    let image = Image::decode(&ico).unwrap();
    assert_eq!(image.size(), (13, 11));
    assert!(image.rgba(0) == want);
}

#[test]
fn of_a_cube_map_or_a_volume_the_first_picture_shows() {
    let bc4 = pixelsmelt::Format::Block(pixelsmelt::Block::Bc4);
    for (shape, format) in [
        ((1, 6), bc4),
        ((3, 1), bc4),
        ((1, 6), pixelsmelt::Format::GRAY8),
        ((3, 1), pixelsmelt::Format::GRAY8),
    ] {
        let mut whole = pixelsmelt::Shape::volume(4, 4, shape.0);
        whole.faces = shape.1;
        let info = pixelsmelt::Info::new(format, whole);
        let each = info.bytes() as usize / (shape.0 * shape.1) as usize;
        // Each picture gray all over, the first 9 and the next 10.
        let data = (0..shape.0 * shape.1).flat_map(|i| match format {
            pixelsmelt::Format::Block(_) => vec![9 + i as u8, 9 + i as u8, 0, 0, 0, 0, 0, 0],
            _ => vec![9 + i as u8; each],
        });
        let file = pixelsmelt::Image::new(info, data.collect()).unwrap();
        let image = Image::decode(&file.to_ktx2().unwrap()).unwrap();
        assert_eq!(image.size(), (4, 4));
        assert_eq!(image.rgba(0), [9, 9, 9, 255].repeat(16), "{shape:?} {format}");
        assert!(!image.is_animated());
    }
}

#[test]
fn a_picture_cut_short_shows_what_it_has() {
    // Rows of noise, so that half of the file is about half of the rows.
    let mut v = 1u32;
    let noise: Vec<u8> = (0..64 * 64 * 4)
        .map(|i| {
            v = v.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            if i % 4 == 3 { 255 } else { (v >> 16) as u8 }
        })
        .collect();
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, 64, 64);
    encoder.set_color(png::ColorType::Rgba);
    encoder.write_header().unwrap().write_image_data(&noise).unwrap();
    let image = Image::decode(&png[..png.len() * 3 / 4]).unwrap();
    assert_eq!(image.size(), (64, 64));
    let top = 64 * 4 * 32;
    assert!(image.rgba(0)[..top] == noise[..top]);
    assert_eq!(image.rgba(0)[64 * 4 * 63..], [0; 64 * 4]);
}

#[test]
fn a_file_has_no_more_pixels_than_there_is_room_for() {
    // The header of a QOI file with no pixels in it.
    let file = |w: u32, h: u32| [b"qoif", &w.to_be_bytes()[..], &h.to_be_bytes(), &[4, 0]].concat();
    assert_eq!(Image::decode(&file(16384, 8193)).unwrap_err(), Error::Size(16384, 8193));
    // One an app has the texture of takes no room of Ruin's.
    assert!(Image::external(MAX_SIDE, MAX_SIDE, 1).is_ok());
    assert!(Image::external(MAX_SIDE + 1, 1, 1).is_err());
}
