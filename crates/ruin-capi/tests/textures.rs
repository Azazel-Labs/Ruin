#![cfg(feature = "gpu")]
#![allow(unsafe_code)]
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, ffi::*, records::*, render::*, textures::*};
use std::ptr;

#[test]
fn bindless_composites_keep_sources_order_and_late_passes_after_resize() {
    // SAFETY: handles are live and views are copied before mutations or shared getters.
    unsafe {
        let doc = ruin_document_from_html(c"<style>body{margin:0;background:#123}div{width:40px;height:16px;background:#def} .layer{opacity:.5}.blur{filter:blur(2px) drop-shadow(2px 1px 1px red)} .glass{backdrop-filter:blur(2px)} .mask{mask-image:linear-gradient(black,transparent)}</style><body><div class='layer'></div><div></div><div class='blur'></div><div class='glass'></div><div class='mask'></div><canvas style='width:30px;height:20px;border-radius:4px'></canvas><img src='engine' style='width:30px;height:20px'></body>".as_ptr(), RUIN_NUL);
        let core = ruin_core_new(1024);
        let image = RuinStr {
            ptr: c"engine".as_ptr(),
            len: RUIN_NUL,
        };
        for (width, key) in [(100, 0x1_0000_0001), (160, 0x2_0000_0001), (80, 7)] {
            assert_eq!(
                ruin_document_set_image_texture(doc, image, 4, 4, key, ptr::null(), 0),
                RUIN_CHANGED
            );
            assert_ne!(ruin_document_update(doc, width, 300, 1.0), RUIN_DAMAGE_ERROR);
            assert_eq!(ruin_core_update(core, doc), RUIN_OK);
            let fresh = ruin_core_new(1024);
            assert_eq!(ruin_core_update(fresh, doc), RUIN_OK);
            let mut count = 0;
            let sources = ruin_core_texture_sources(core, &mut count);
            let sources = std::slice::from_raw_parts(sources, count).to_vec();
            let fresh_sources = ruin_core_texture_sources(fresh, &mut count);
            // Each core numbers its textures itself.
            let places = |s: &[RuinTextureSource]| s.iter().map(|s| (s.instance, s.pass)).collect::<Vec<_>>();
            assert_eq!(
                places(&sources),
                places(std::slice::from_raw_parts(fresh_sources, count))
            );
            // The core's id of the engine's texture, which its write says is the engine's.
            let writes = ruin_core_texture_writes(fresh, &mut count);
            let writes = std::slice::from_raw_parts(writes, count).to_vec();
            assert_eq!(writes.iter().map(|w| w.key).collect::<Vec<_>>(), [key]);
            let mut expected = Vec::new();
            let mut seen = std::collections::BTreeSet::new();
            for source in &sources {
                assert!(source.instance < ruin_core_instance_count(core));
                assert!(seen.insert(source.instance), "one source per instance");
                if source.pass == RUIN_NO_PASS {
                    assert_ne!(source.texture, 0);
                } else {
                    let mut pass = RuinPass::default();
                    assert_eq!(ruin_core_pass(core, source.pass, &mut pass), RUIN_OK);
                    assert_ne!(pass.composited, 0);
                    assert_ne!(pass.target, 0);
                }
            }
            let mut image_count = 0;
            let mut texture_count = 0;
            let mut late_sources = 0;
            let mut masks = 0;
            let expand = |items: &[RuinPassItem]| {
                items
                    .iter()
                    .flat_map(|item| {
                        if matches!(item.kind, RUIN_ITEM_INSTANCES | RUIN_ITEM_IMAGE | RUIN_ITEM_LAYER) {
                            (item.first..item.end)
                                .map(|i| (RUIN_ITEM_INSTANCES, i, 0, 0, 0))
                                .collect::<Vec<_>>()
                        } else {
                            vec![(item.kind, item.first, item.pass, item.mask_pass, item.index)]
                        }
                    })
                    .collect::<Vec<_>>()
            };
            for p in 0..ruin_core_pass_count(core) {
                let mut pass = RuinPass::default();
                assert_eq!(ruin_core_pass(core, p, &mut pass), RUIN_OK);
                let items = ruin_core_pass_items(core, p, &mut count);
                let items = std::slice::from_raw_parts(items, count).to_vec();
                for item in &items {
                    if item.kind == RUIN_ITEM_IMAGE {
                        let mut drawn = (sources.iter()).filter(|s| (item.first..item.end).contains(&s.instance));
                        assert!(drawn.clone().count() > 0 && drawn.all(|s| s.texture == item.texture));
                    }
                    if item.kind == RUIN_ITEM_LAYER {
                        expected.push(RuinTextureSource {
                            instance: item.first,
                            texture: item.texture,
                            pass: item.pass,
                        });
                        if pass.composited == 2 {
                            late_sources += 1;
                        }
                    }
                    if item.kind == RUIN_ITEM_MASKED {
                        masks += 1;
                    }
                }
                ruin_core_pass_items_batched(core, p, &mut count);
                image_count += count;
                let batched = ruin_core_pass_items_bindless(core, p, &mut count);
                let batched = std::slice::from_raw_parts(batched, count).to_vec();
                texture_count += count;
                assert_eq!(expand(&items), expand(&batched));
                let fresh_items = ruin_core_pass_items_bindless(fresh, p, &mut count);
                assert_eq!(batched, std::slice::from_raw_parts(fresh_items, count));
            }
            let layers: Vec<_> = sources.iter().filter(|s| s.pass != RUIN_NO_PASS).copied().collect();
            assert_eq!(layers, expected);
            assert!(late_sources > 0 && masks > 0);
            assert!(
                texture_count < image_count,
                "composites reduce draws beyond image batching"
            );
            ruin_core_free(fresh);
        }
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

#[test]
fn mixed_image_batches_follow_source_replacement_and_keep_draw_order() {
    // SAFETY: views are copied before another getter/mutation and every handle is live.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><div style='display:flex'><img src='a'><img src='atlas'><img src='b'><img src='a'></div><div style='opacity:.5'><img src='b'></div></body>".as_ptr(),
            RUIN_NUL,
        );
        let core = ruin_core_new(1024);
        let pixels = [255, 80, 0, 255].repeat(16);
        let source = |name: &std::ffi::CStr| RuinStr {
            ptr: name.as_ptr(),
            len: RUIN_NUL,
        };
        assert_eq!(
            ruin_document_set_image_rgba(doc, c"atlas".as_ptr(), RUIN_NUL, 4, 4, pixels.as_ptr()),
            RUIN_CHANGED
        );
        assert_eq!(
            ruin_document_set_image_texture(doc, source(c"b"), 4, 4, 0x2_0000_0001, ptr::null(), 0),
            RUIN_CHANGED
        );
        for step in 0..3 {
            if step < 2 {
                assert_eq!(
                    ruin_document_set_image_texture(doc, source(c"a"), 4, 4, 0x1_0000_0001 + step, ptr::null(), 0),
                    RUIN_CHANGED
                );
            } else {
                // A formerly external image becomes an atlas image; its old selectors disappear.
                assert_eq!(
                    ruin_document_set_image_rgba(doc, c"a".as_ptr(), RUIN_NUL, 4, 4, pixels.as_ptr()),
                    RUIN_CHANGED
                );
            }
            assert_ne!(
                ruin_document_update(doc, 100 + step as u32 * 10, 100, 1.0),
                RUIN_DAMAGE_ERROR
            );
            assert_eq!(ruin_core_update(core, doc), RUIN_OK);
            let fresh = ruin_core_new(1024);
            assert_eq!(ruin_core_update(fresh, doc), RUIN_OK);
            let mut count = 0;
            let sources = ruin_core_image_sources(core, &mut count);
            let sources = std::slice::from_raw_parts(sources, count).to_vec();
            assert_eq!(sources.len(), if step < 2 { 4 } else { 2 });
            assert!(
                sources
                    .iter()
                    .all(|s| s.instance < ruin_core_instance_count(core) && s.texture != 0)
            );
            let fresh_sources = ruin_core_image_sources(fresh, &mut count);
            let fresh_sources = std::slice::from_raw_parts(fresh_sources, count);
            // Each core numbers its textures itself.
            let places = |s: &[RuinImageSource]| s.iter().map(|s| s.instance).collect::<Vec<_>>();
            assert_eq!(places(&sources), places(fresh_sources));
            let mut ordinary_count = 0;
            let mut batch_count = 0;
            for pass in 0..ruin_core_pass_count(core) {
                let items = ruin_core_pass_items(core, pass, &mut count);
                let items = std::slice::from_raw_parts(items, count).to_vec();
                ordinary_count += count;
                let batches = ruin_core_pass_items_batched(core, pass, &mut count);
                let batches = std::slice::from_raw_parts(batches, count).to_vec();
                batch_count += count;
                // Expanding runs must preserve every instance and every non-image boundary.
                let expand = |items: &[RuinPassItem]| {
                    items
                        .iter()
                        .flat_map(|i| {
                            if i.kind == RUIN_ITEM_INSTANCES || i.kind == RUIN_ITEM_IMAGE {
                                (i.first..i.end)
                                    .map(|n| (RUIN_ITEM_INSTANCES, n, 0, 0))
                                    .collect::<Vec<_>>()
                            } else {
                                vec![(i.kind, i.first, i.pass, i.index)]
                            }
                        })
                        .collect::<Vec<_>>()
                };
                assert_eq!(expand(&items), expand(&batches));
            }
            // One texture beside the atlas needs no cut: only two of them do.
            assert!(if step < 2 {
                batch_count < ordinary_count
            } else {
                batch_count <= ordinary_count
            });
            ruin_core_free(fresh);
        }
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

#[test]
fn engine_image_sources_cross_c_without_uploading_pixels() {
    // SAFETY: all handles are live and exclusive, and all views last through their calls.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><img src='engine' style='width:20px;height:20px'></body>".as_ptr(),
            RUIN_NUL,
        );
        let core = ruin_core_new(1024);
        let src = RuinStr {
            ptr: c"engine".as_ptr(),
            len: RUIN_NUL,
        };
        let key = 0x1_0000_0001;
        let pixels = [255u8, 0, 0, 255].repeat(4);
        assert_eq!(
            ruin_document_set_image_texture(doc, src, 2, 2, key, pixels.as_ptr(), pixels.len()),
            RUIN_CHANGED
        );
        assert_eq!(
            ruin_document_set_image_texture(doc, src, 2, 2, 0, ptr::null(), 0),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_image_texture(doc, src, 2, 2, key, pixels.as_ptr(), 3),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_ne!(ruin_document_update(doc, 20, 20, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let mut count = 0;
        let items = ruin_core_pass_items(core, 0, &mut count);
        let items = std::slice::from_raw_parts(items, count);
        let image = items.iter().find(|i| i.kind == RUIN_ITEM_IMAGE).unwrap();
        assert!(!(image.first..image.end).is_empty());
        let id = image.texture;
        let writes = ruin_core_texture_writes(core, &mut count);
        let writes = std::slice::from_raw_parts(writes, count);
        assert_eq!(writes.len(), 1);
        let w = writes[0];
        assert_eq!((w.id, w.key, w.width, w.height, w.level), (id, key, 2, 2, 0));
        assert_eq!(
            ruin_core_image_stats(core).textures,
            0,
            "the engine's own isn't counted"
        );
        let mut cpu = RuinImage {
            width: 0,
            height: 0,
            pixels: ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut cpu), RUIN_OK);
        assert_eq!(std::slice::from_raw_parts(cpu.pixels, cpu.len)[..4], [255, 0, 0, 255]);
        ruin_image_free(&mut cpu);
        // Optional CPU pixels are absent: transparent reference, same host key on the GPU.
        assert_eq!(
            ruin_document_set_image_texture(doc, src, 2, 2, key, ptr::null(), 0),
            RUIN_CHANGED
        );
        assert_ne!(ruin_document_update(doc, 20, 20, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(ruin_document_render_cpu(doc, &mut cpu), RUIN_OK);
        assert!(std::slice::from_raw_parts(cpu.pixels, cpu.len).iter().all(|&b| b == 0));
        ruin_image_free(&mut cpu);
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

#[test]
fn pictures_come_as_textures_of_their_own_and_go_when_nothing_draws_them() {
    // SAFETY: all handles are live and exclusive, and all views last through their calls.
    unsafe {
        let doc = ruin_document_from_html(
            c"<body style='margin:0'><img src='photo' style='width:300px;height:200px'><img src='engine' style='width:16px;height:16px'></body>".as_ptr(),
            RUIN_NUL,
        );
        let core = ruin_core_new(1024);
        let pixels = [10u8, 200, 30, 255].repeat(300 * 200);
        assert_eq!(
            ruin_document_set_image_rgba(doc, c"photo".as_ptr(), RUIN_NUL, 300, 200, pixels.as_ptr()),
            RUIN_CHANGED
        );
        let engine = RuinStr {
            ptr: c"engine".as_ptr(),
            len: RUIN_NUL,
        };
        let set =
            |levels, flags| ruin_document_set_image_texture_as(doc, engine, 64, 64, 7, levels, flags, ptr::null(), 0);
        assert_eq!(set(8, 0), RUIN_CHANGE_FAILED, "64 texels have seven levels");
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(set(3, 8), RUIN_CHANGE_FAILED, "no such flag");
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(set(7, RUIN_TEXTURE_LINEAR | RUIN_TEXTURE_OPAQUE), RUIN_CHANGED);
        assert_ne!(ruin_document_update(doc, 400, 300, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let mut count = 0;
        let writes = ruin_core_texture_writes(core, &mut count);
        let writes = std::slice::from_raw_parts(writes, count).to_vec();
        let photo = writes.iter().find(|w| w.key == 0).unwrap();
        assert_eq!((photo.width, photo.height, photo.format), (300, 200, RUIN_TEXEL_RGBA8));
        assert_eq!(std::slice::from_raw_parts(photo.pixels, photo.len), pixels);
        let target = writes.iter().find(|w| w.key == 7).unwrap();
        assert_eq!(
            (target.width, target.level),
            (16, 2),
            "the mip level that suits its size"
        );
        let stats = ruin_core_image_stats(core);
        assert_eq!(
            (stats.textures, stats.bytes, stats.budget),
            (1, 300 * 200 * 4, RUIN_IMAGE_BUDGET)
        );
        assert_eq!(ruin_core_clear_writes(core), RUIN_OK);
        let id = photo.id;
        assert_eq!(ruin_document_remove_image(doc, c"photo".as_ptr(), RUIN_NUL), RUIN_OK);
        assert_ne!(ruin_document_update(doc, 400, 300, 1.0), RUIN_DAMAGE_ERROR);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let drops = ruin_core_texture_drops(core, &mut count);
        assert!(std::slice::from_raw_parts(drops, count).contains(&id));
        assert_eq!(ruin_core_image_stats(core).textures, 0);
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}
