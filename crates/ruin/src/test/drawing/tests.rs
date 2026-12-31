
use super::*;

fn image(width: u32, height: u32, pixels: &[[u8; 4]]) -> Image {
    Image {
        width,
        height,
        pixels: pixels.as_flattened().to_vec(),
    }
}

/// The difference between two pixels whose colors aren't premultiplied.
fn straight(a: [u8; 4], b: [u8; 4]) -> u8 {
    let b = image(1, 1, &[b]);
    Drawing::from(&b).compare(&image(1, 1, &[a])).worst
}

#[test]
fn see_through_pixels_differ_by_what_shows() {
    assert_eq!(straight([23, 32, 43, 21], [24, 36, 36, 21]), 1);
    assert_eq!(straight([255, 0, 0, 0], [0, 255, 255, 0]), 0);
    assert_eq!(straight([23, 32, 43, 255], [24, 36, 36, 255]), 7);
    // A faint mark that's lost is an error, a black one on white too.
    assert_eq!(straight([0, 0, 0, 21], [0, 0, 0, 0]), 21);
    assert_eq!(straight([255, 255, 255, 21], [0, 0, 0, 0]), 21);
    assert!(straight([255, 0, 0, 21], [0, 255, 0, 21]) > ROUNDING);
    // Over black alone this would pass: alpha and the premultiplied color each differ by three.
    assert_eq!(straight([77, 77, 77, 10], [0, 0, 0, 13]), 6);
}

#[test]
fn premultiplied_pixels_compare_with_straight_ones() {
    // Half-covered orange; clear, whatever its color; and an opaque pixel 4 off in blue.
    let cpu = image(3, 1, &[[200, 100, 50, 128], [255, 255, 255, 0], [10, 20, 30, 255]]);
    let rgba = [100, 50, 25, 128, 0, 0, 0, 0, 10, 20, 34, 255];
    let bgra = [25, 50, 100, 128, 0, 0, 0, 0, 34, 20, 10, 255];
    let drawn = Drawing::premultiplied(3, 1, &rgba);
    let turned = Drawing {
        pixels: &bgra,
        format: Pixels::BgraPremultiplied,
        ..drawn
    };
    let compared = drawn.compare(&cpu);
    assert_eq!(compared, turned.compare(&cpu));
    assert_eq!(
        (compared.off, compared.worst, compared.bounds),
        (1, 4, Some([2, 0, 2, 0]))
    );
    let spot = compared.worst_at.unwrap();
    assert_eq!((spot.x, spot.y, spot.want[2], spot.drawn[2]), (2, 0, 30, 34));
    assert!(!compared.matches());
    assert!(compared.within(0.5, 2.0));
    assert!(
        compared.to_string().contains("1 pixels off by more than 3"),
        "{compared}"
    );
}

#[test]
fn one_pixel_in_a_thousand_may_be_off() {
    let cpu = image(100, 20, &[[0, 0, 0, 255]; 2000]);
    let mut drawn = cpu.clone();
    drawn.pixels[..8].copy_from_slice(&[255; 8]);
    assert!(Drawing::from(&drawn).compare(&cpu).matches());
    drawn.pixels[8..12].copy_from_slice(&[255; 4]);
    assert!(!Drawing::from(&drawn).compare(&cpu).matches());
}

#[test]
fn what_isnt_a_picture_of_the_page_doesnt_match() {
    let cpu = image(2, 2, &[[9, 9, 9, 1]; 4]);
    let nothing = [0; 16];
    let blank = Drawing::premultiplied(2, 2, &nothing).compare(&cpu);
    assert!(blank.blank && !blank.matches() && blank.off == 0, "{blank}");
    for drawn in [
        Drawing::premultiplied(4, 1, &nothing),
        Drawing::premultiplied(2, 2, &nothing[..12]),
        Drawing::premultiplied(0, 0, &[]),
        Drawing::premultiplied(u32::MAX, u32::MAX, &nothing),
    ] {
        let compared = drawn.compare(&cpu);
        assert!(!compared.within(1.0, 255.0) && compared.off == 4, "{compared}");
    }
    // A page that shows nothing is drawn right by drawing nothing.
    let clear = image(2, 2, &[[0; 4]; 4]);
    assert!(Drawing::premultiplied(2, 2, &nothing).compare(&clear).matches());
}

#[test]
fn pictures_are_saved_for_a_look() {
    let dir = std::env::temp_dir().join(format!("ruin-drawing-{}", std::process::id()));
    let cpu = image(2, 1, &[[200, 100, 50, 128], [10, 20, 30, 255]]);
    let drawn = [100, 50, 25, 128, 10, 20, 34, 255];
    Drawing::premultiplied(2, 1, &drawn)
        .save(&cpu, &dir, "hud (hover)")
        .unwrap();
    let read = |what: &str| {
        let bytes = std::fs::read(dir.join(format!("hud--hover--{what}.png"))).unwrap();
        crate::image::Image::decode(&bytes).unwrap().rgba(0).to_vec()
    };
    // Ruin keeps what it decodes premultiplied.
    assert_eq!(read("cpu"), [100, 50, 25, 128, 10, 20, 30, 255]);
    assert_eq!(read("gpu"), drawn);
    assert_eq!(read("diff"), [0, 0, 0, 255, 64, 64, 64, 255]);
    std::fs::remove_dir_all(&dir).unwrap();
}
