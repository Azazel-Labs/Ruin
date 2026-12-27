//! A backend's drawing compared with the CPU renderer's from C.
#![cfg(feature = "gpu")]
#![allow(unsafe_code)]
use ruin_capi::{compare::*, document::*, ffi::*};

/// Half-covered orange on a page that's see-through, 20 by 10.
const PAGE: &std::ffi::CStr = c"<body style='margin: 0; background: rgb(200 100 50 / 50%)'></body>";

#[test]
fn a_backends_pixels_are_compared_in_its_own_layout() {
    // SAFETY: handles are live, and every pointer is to what outlives its call.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        assert_eq!(ruin_document_update(doc, 20, 10, 1.0), RUIN_DAMAGE_FULL);
        let mut cpu = std::mem::zeroed::<RuinImage>();
        assert_eq!(ruin_document_render_cpu(doc, &mut cpu), RUIN_OK);
        let straight = std::slice::from_raw_parts(cpu.pixels, cpu.len).to_vec();
        assert_eq!(straight[..4], [200, 100, 50, 128]);

        let mut out = RuinComparison::default();
        let mut compare = |pixels: &[u8], format| {
            let status = ruin_image_compare(&cpu, pixels.as_ptr(), pixels.len(), 20, 10, format, &mut out);
            assert_eq!(status, RUIN_OK);
            out
        };
        let mut rgba = [100, 50, 25, 128].repeat(200);
        for (pixels, format) in [
            (&straight, RUIN_PIXELS_RGBA),
            (&rgba, RUIN_PIXELS_RGBA_PREMULTIPLIED),
            (&[25, 50, 100, 128].repeat(200), RUIN_PIXELS_BGRA_PREMULTIPLIED),
        ] {
            let same = compare(pixels, format);
            assert!(same.matches && same.off == 0 && same.worst <= 1, "{same:?}");
        }
        // The pixel at 7, 3, its green 90 too much.
        rgba[(3 * 20 + 7) * 4 + 1] += 90;
        let off = compare(&rgba, RUIN_PIXELS_RGBA_PREMULTIPLIED);
        assert!(!off.matches);
        assert_eq!(
            (off.off, off.worst, off.x, off.y, off.bounds),
            (1, 90, 7, 3, [7, 3, 7, 3])
        );
        assert_eq!((off.want, off.drawn), ([100, 50, 25, 128], [100, 140, 25, 128]));

        ruin_image_free(&mut cpu);
        ruin_document_free(doc);
    }
}

#[test]
fn a_picture_of_another_size_differs_and_a_wrong_call_fails() {
    // SAFETY: handles are live; null and wrong lengths are what's tested.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr(), RUIN_NUL);
        ruin_document_update(doc, 20, 10, 1.0);
        let mut cpu = std::mem::zeroed::<RuinImage>();
        assert_eq!(ruin_document_render_cpu(doc, &mut cpu), RUIN_OK);
        let pixels = vec![0u8; 800];
        let at = pixels.as_ptr();
        let mut out = RuinComparison::default();
        assert_eq!(ruin_image_compare(&cpu, at, 800, 10, 20, 1, &mut out), RUIN_OK);
        assert!(!out.matches && out.off == 200 && out.worst == 255, "{out:?}");
        assert_eq!(ruin_image_compare(&cpu, at, 800, 20, 10, 1, &mut out), RUIN_OK);
        assert!(!out.matches, "a blank picture");

        assert_eq!(ruin_image_compare(&cpu, at, 799, 20, 10, 1, &mut out), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_image_compare(&cpu, at, 800, u32::MAX, u32::MAX, 1, &mut out),
            RUIN_ERROR_RANGE
        );
        assert_eq!(ruin_image_compare(&cpu, at, 800, 20, 10, 9, &mut out), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_image_compare(std::ptr::null(), at, 800, 20, 10, 1, &mut out),
            RUIN_ERROR_NULL
        );
        assert_eq!(
            ruin_image_compare(&cpu, std::ptr::null(), 800, 20, 10, 1, &mut out),
            RUIN_ERROR_NULL
        );
        assert_eq!(
            ruin_image_compare(&cpu, at, 800, 20, 10, 1, std::ptr::null_mut()),
            RUIN_ERROR_NULL
        );
        ruin_image_free(&mut cpu);
        ruin_document_free(doc);
    }
}
