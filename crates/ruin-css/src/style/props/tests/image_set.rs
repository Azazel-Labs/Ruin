//! `image-set()`: what's valid in one, and which of its images a screen shows.
use super::*;

/// The layer `background-image: value` computes to on a screen of `density`.
fn layer(value: &str, density: f32) -> BgImage {
    let mut s = ComputedStyle::default();
    let root = Root {
        density,
        ..Root::default()
    };
    for d in parse_str("background-image", value).unwrap_or_else(|e| panic!("{value}: {e:?}")) {
        apply(&mut s, &d, &ComputedStyle::default(), root, (800.0, 600.0));
    }
    s.background_image.unwrap()[0].clone()
}

/// The file and density [`layer`] draws, if it draws a file.
fn file(value: &str, density: f32) -> Option<(String, f32)> {
    layer(value, density).picture().map(|(src, d)| (src.to_string(), d))
}

#[test]
fn a_set_takes_images_densities_and_types() {
    for value in [
        "image-set(url(a.png))",
        "image-set('a.png' 1x)",
        "-webkit-image-set(url(a.png) 1x, 'b.png' 2x)",
        "IMAGE-SET(url(a.png) 192dpi, url(b.png) 40dpcm)",
        "image-set('a.png' calc(2x * 3))",
        "image-set('a.png' calc(-1 * 1x))",
        "image-set('a.png' 0x)",
        "image-set('a.png' type('image/png'))",
        "image-set('a.png' type('image/png') 2x, 'a.png' 2x type('image/x-none'))",
        "image-set(linear-gradient(red, blue) 1x, url('') 2x)",
        "url(a.png), image-set('b.png' 2x)",
    ] {
        for name in ["background-image", "background"] {
            assert!(parse_str(name, value).is_ok(), "{name}: {value}");
        }
    }
    for value in [
        "image-set()",
        "image-set(none)",
        "image-set(none, url(a.png) 1x)",
        "image-set(url(a.png) 1x,)",
        "image-set(url(a.png) 1x 2x)",
        "image-set(url(a.png) 1x url(b.png))",
        "image-set(url(a.png) -1x)",
        "image-set(url(a.png) 1)",
        "image-set(url(a.png) 1px)",
        "image-set(url(a.png) infinite)",
        "image-set(url(a.png) calc(3 * 4))",
        "image-set(url(a.png) type(image/png))",
        "image-set(url(a.png) type('image/png') type('image/png'))",
        "image-set(url(a.png) type('image/png' 'image/png'))",
        "image-set(type('image/png') url(a.png) 1x)",
        "image-set(image-set(url(a.png)) 2x)",
    ] {
        for name in ["background-image", "list-style-image", "border-image-source"] {
            assert!(parse_str(name, value).is_err(), "{name}: {value}");
        }
    }
}

#[test]
fn a_screen_shows_the_lowest_density_thats_enough_for_it() {
    // In any order, and the first of two alike.
    let set = "image-set('c.png' 3x, 'a.png' 1x, 'b.png' 2x, 'other.png' 2x, 'd.heic' 1.5x type('image/heic'))";
    for (density, src, own) in [
        (0.5, "a.png", 1.0),
        (1.0, "a.png", 1.0),
        (1.25, "b.png", 2.0),
        (2.0, "b.png", 2.0),
        (2.5, "c.png", 3.0),
        (4.0, "c.png", 3.0),
        (f32::INFINITY, "c.png", 3.0),
    ] {
        assert_eq!(file(set, density), Some((src.to_string(), own)), "{density}");
    }
    assert!(matches!(
        layer("image-set('a.png' 1x, linear-gradient(red, blue) 2x)", 2.0),
        BgImage::Gradient(_)
    ));
}

#[test]
fn a_set_with_nothing_to_show_draws_nothing() {
    for value in [
        "image-set('a.png' 0x)",
        "image-set('a.png' calc(-1 * 1x))",
        "image-set('a.png' type('image/x-none'))",
        "image-set('a.png' 1x, url('') 2x)",
    ] {
        assert_eq!(layer(value, 2.0), BgImage::Set(Arc::from([])), "{value}");
    }
    // Where the empty address isn't the one picked, the other shows.
    assert_eq!(
        file("image-set('a.png' 1x, url('') 2x)", 1.0),
        Some(("a.png".to_string(), 1.0))
    );
}

#[test]
fn a_page_can_show_each_file_it_reads() {
    let Decl::BackgroundImage(Some(layers)) = &parse_str(
        "background-image",
        "image-set('a.png' 1x, 'b.heic' 2x type('image/heic'), 'c.png' 0x, linear-gradient(red, blue) 3x, 'd.ktx2' 4x type('image/ktx2'))",
    )
    .unwrap()[0] else {
        panic!("an image")
    };
    let mut files = Vec::new();
    layers[0].each_file(&mut |src| files.push(src.to_string()));
    assert_eq!(files, ["a.png", "d.ktx2"]);
}
