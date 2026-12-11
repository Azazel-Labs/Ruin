#![allow(unsafe_code)]
use sprig_capi::{document::*, ffi::*, records::*, render::*, textures::*};
use std::ptr;

#[test]
fn mixed_image_batches_follow_source_replacement_and_keep_draw_order() {
    // SAFETY: views are copied before another getter/mutation and every handle is live.
    unsafe {
        let doc = sprig_document_from_html(
            c"<body style='margin:0'><div style='display:flex'><img src='a'><img src='atlas'><img src='b'><img src='a'></div><div style='opacity:.5'><img src='b'></div></body>".as_ptr(),
            SPRIG_NUL,
        );
        let core = sprig_core_new(1024);
        let pixels = [255, 80, 0, 255].repeat(16);
        let source = |name: &std::ffi::CStr| SprigStr {
            ptr: name.as_ptr(),
            len: SPRIG_NUL,
        };
        assert_eq!(
            sprig_document_set_image_rgba(doc, c"atlas".as_ptr(), SPRIG_NUL, 4, 4, pixels.as_ptr()),
            SPRIG_OK
        );
        assert_eq!(
            sprig_document_set_image_texture(doc, source(c"b"), 4, 4, 0x2_0000_0001, ptr::null(), 0),
            SPRIG_OK
        );
        for step in 0..3 {
            if step < 2 {
                assert_eq!(
                    sprig_document_set_image_texture(doc, source(c"a"), 4, 4, 0x1_0000_0001 + step, ptr::null(), 0),
                    SPRIG_OK
                );
            } else {
                // A formerly external image becomes an atlas image; its old selectors disappear.
                assert_eq!(
                    sprig_document_set_image_rgba(doc, c"a".as_ptr(), SPRIG_NUL, 4, 4, pixels.as_ptr()),
                    SPRIG_OK
                );
            }
            assert_ne!(
                sprig_document_update(doc, 100 + step as u32 * 10, 100, 1.0),
                SPRIG_DAMAGE_ERROR
            );
            assert_eq!(sprig_core_update(core, doc), SPRIG_OK);
            let fresh = sprig_core_new(1024);
            assert_eq!(sprig_core_update(fresh, doc), SPRIG_OK);
            let mut count = 0;
            let sources = sprig_core_image_sources(core, &mut count);
            let sources = std::slice::from_raw_parts(sources, count).to_vec();
            assert_eq!(sources.len(), if step < 2 { 4 } else { 2 });
            assert!(
                sources
                    .iter()
                    .all(|s| s.instance < sprig_core_instance_count(core) && s.reserved == 0)
            );
            let fresh_sources = sprig_core_image_sources(fresh, &mut count);
            assert_eq!(sources, std::slice::from_raw_parts(fresh_sources, count));
            let mut ordinary_count = 0;
            let mut batch_count = 0;
            for pass in 0..sprig_core_pass_count(core) {
                let items = sprig_core_pass_items(core, pass, &mut count);
                let items = std::slice::from_raw_parts(items, count).to_vec();
                ordinary_count += count;
                let batches = sprig_core_pass_items_batched(core, pass, &mut count);
                let batches = std::slice::from_raw_parts(batches, count).to_vec();
                batch_count += count;
                // Expanding runs must preserve every instance and every non-image boundary.
                let expand = |items: &[SprigPassItem]| {
                    items
                        .iter()
                        .flat_map(|i| {
                            if i.kind == SPRIG_ITEM_INSTANCES || i.kind == SPRIG_ITEM_IMAGE {
                                (i.first..i.end)
                                    .map(|n| (SPRIG_ITEM_INSTANCES, n, 0, 0))
                                    .collect::<Vec<_>>()
                            } else {
                                vec![(i.kind, i.first, i.pass, i.index)]
                            }
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(expand(&items), expand(&batches));
            }
            assert!(batch_count < ordinary_count);
            sprig_core_free(fresh);
        }
        sprig_core_free(core);
        sprig_document_free(doc);
    }
}

#[test]
fn engine_image_sources_cross_c_without_uploading_pixels() {
    // SAFETY: all handles are live and exclusive, and all views last through their calls.
    unsafe {
        let doc = sprig_document_from_html(
            c"<body style='margin:0'><img src='engine' style='width:20px;height:20px'></body>".as_ptr(),
            SPRIG_NUL,
        );
        let core = sprig_core_new(1024);
        let src = SprigStr {
            ptr: c"engine".as_ptr(),
            len: SPRIG_NUL,
        };
        let key = 0x1_0000_0001;
        let pixels = [255u8, 0, 0, 255].repeat(4);
        assert_eq!(
            sprig_document_set_image_texture(doc, src, 2, 2, key, pixels.as_ptr(), pixels.len()),
            SPRIG_OK
        );
        assert_eq!(
            sprig_document_set_image_texture(doc, src, 2, 2, 0, ptr::null(), 0),
            SPRIG_ERROR_RANGE
        );
        assert_eq!(
            sprig_document_set_image_texture(doc, src, 2, 2, key, pixels.as_ptr(), 3),
            SPRIG_ERROR_RANGE
        );
        assert_ne!(sprig_document_update(doc, 20, 20, 1.0), SPRIG_DAMAGE_ERROR);
        assert_eq!(sprig_core_update(core, doc), SPRIG_OK);
        let mut count = 0;
        let items = sprig_core_pass_items(core, 0, &mut count);
        let items = std::slice::from_raw_parts(items, count);
        let image = items.iter().find(|i| i.kind == SPRIG_ITEM_IMAGE).unwrap();
        assert_eq!(image.texture, key);
        assert_eq!(image.end, image.first + 1);
        let mut cpu = SprigImage {
            width: 0,
            height: 0,
            pixels: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(sprig_document_render_cpu(doc, &mut cpu), SPRIG_OK);
        assert_eq!(std::slice::from_raw_parts(cpu.pixels, cpu.len)[..4], [255, 0, 0, 255]);
        sprig_image_free(&mut cpu);
        // Optional CPU pixels are absent: transparent reference, same host key on the GPU.
        assert_eq!(
            sprig_document_set_image_texture(doc, src, 2, 2, key, ptr::null(), 0),
            SPRIG_OK
        );
        assert_ne!(sprig_document_update(doc, 20, 20, 1.0), SPRIG_DAMAGE_ERROR);
        assert_eq!(sprig_document_render_cpu(doc, &mut cpu), SPRIG_OK);
        assert!(std::slice::from_raw_parts(cpu.pixels, cpu.len).iter().all(|&b| b == 0));
        sprig_image_free(&mut cpu);
        sprig_core_free(core);
        sprig_document_free(doc);
    }
}
