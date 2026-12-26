use super::arrow::Arrow;
use super::copy::{Picture, copy, lay};
use super::*;
use crate::document::Image;

#[test]
fn a_page_goes_on_the_screen_only_where_there_is_no_desktop() {
    let set = |names: &'static [&str]| move |name: &str| names.contains(&name);
    assert!(wants(KmsHost::Auto, set(&[])));
    assert!(!wants(KmsHost::Auto, set(&["DISPLAY"])));
    assert!(!wants(KmsHost::Auto, set(&["WAYLAND_DISPLAY"])));
    assert!(!wants(KmsHost::Auto, set(&["WAYLAND_SOCKET"])));
    assert!(wants(KmsHost::Always, set(&["DISPLAY"])));
    assert!(!wants(KmsHost::Never, set(&[])));
}

#[test]
fn dense_screens_are_scaled_and_small_ones_keep_room() {
    // A 24-inch monitor, a 27-inch 4K one, a laptop's 14 inches at 2880x1800, a 55-inch television.
    assert_eq!(scale_for((1920, 1080), Some((531, 299))), 1.0);
    assert_eq!(scale_for((3840, 2160), Some((597, 336))), 1.5);
    assert_eq!(scale_for((2880, 1800), Some((302, 189))), 2.5);
    assert_eq!(scale_for((3840, 2160), Some((1210, 680))), 1.0);
    // A 7-inch panel on a small computer, and a handheld's.
    assert_eq!(scale_for((800, 480), Some((154, 86))), 1.0);
    assert_eq!(scale_for((800, 1280), Some((95, 152))), 1.5);
    // One that doesn't say, says it wrong, or gives its shape for its size.
    assert_eq!(scale_for((3840, 2160), None), 1.0);
    assert_eq!(scale_for((3840, 2160), Some((160, 90))), 1.0);
    assert_eq!(scale_for((3840, 2160), Some((0, 0))), 1.0);
    assert_eq!(scale_for((3840, 2160), Some((300, 300))), 1.0);
}

/// A picture whose pixels say where they are, both ways a picture comes.
fn pictures(size: (u32, u32)) -> (Image, Vec<u32>) {
    let mut image = Image {
        width: size.0,
        height: size.1,
        ..Image::default()
    };
    let mut flat = Vec::new();
    for y in 0..size.1 {
        for x in 0..size.0 {
            let (r, g, b) = (x as u8 * 3, y as u8 * 5, 77);
            image.pixels.extend([r, g, b, 255]);
            flat.push(u32::from_be_bytes([0, r, g, b]));
        }
    }
    (image, flat)
}

#[test]
fn a_piece_of_the_picture_is_copied_into_rows_of_the_screens_own_length() {
    let size = (20, 10);
    let pitch = 20 * 4 + 16;
    let (image, flat) = pictures(size);
    for picture in [Picture::Image(&image), Picture::Flat(&flat)] {
        let mut memory = vec![9u8; pitch * 10];
        // It reaches past the right and bottom edges, where there's nothing to copy.
        copy(picture, size, (15, 6, 50, 50), &mut memory, pitch);
        for y in 0..10usize {
            for x in 0..pitch / 4 {
                let pixel = &memory[y * pitch + x * 4..][..4];
                if (15..20).contains(&x) && y >= 6 {
                    assert_eq!(pixel, [77, y as u8 * 5, x as u8 * 3, 0], "{x},{y}");
                } else {
                    assert_eq!(pixel, [9; 4], "{x},{y}");
                }
            }
        }
        // Nothing of it's on the screen.
        copy(picture, size, (30, 30, 5, 5), &mut memory, pitch);
    }
}

#[test]
fn the_arrow_is_white_with_a_dark_edge_and_stops_at_the_screens_edges() {
    let size = (40, 40);
    let (mut image, _) = pictures(size);
    image.pixels.fill(120);
    let at = |memory: &[u8], x: usize, y: usize| memory[(y * 40 + x) * 4];
    for scale in [1.0, 2.0] {
        let arrow = Arrow::new(scale);
        let mut memory = vec![120u8; 40 * 40 * 4];
        let rect = lay(&arrow, (10.0, 10.0), Picture::Image(&image), size, &mut memory, 160).unwrap();
        let place = |x: f32, y: f32| at(&memory, 10 + (x * scale) as usize, 10 + (y * scale) as usize);
        assert!(place(3.0, 9.0) > 240, "its middle is white at {scale}");
        assert!(place(0.2, 8.0) < 60, "its edge is dark at {scale}");
        assert_eq!(at(&memory, 2, 2), 120, "it's nowhere else");
        // All of it is in the rect it says, so it can be put back.
        for y in 0..40 {
            for x in 0..40 {
                let inside =
                    (rect.0..rect.0 + rect.2).contains(&(x as u32)) && (rect.1..rect.1 + rect.3).contains(&(y as u32));
                assert!(inside || at(&memory, x, y) == 120, "{x},{y} at {scale}");
            }
        }
        // Partly off every edge, and all the way off.
        for tip in [(-5.0, -5.0), (0.0, 0.0), (39.0, 39.0)] {
            lay(&arrow, tip, Picture::Image(&image), size, &mut memory, 160);
        }
        let gone = lay(&arrow, (300.0, 5.0), Picture::Image(&image), size, &mut memory, 160);
        assert_eq!(gone, None);
    }
}
