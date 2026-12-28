use super::*;
use crate::ffi::RUIN_CHANGED;
use crate::{document::*, ffi::*, frames::*};
use std::ptr;

const PAGE: &str = "<body style='margin:0;background:#123'><div id='box' style='width:100px;height:40px;background:#f00'>Hello frame</div><main id='rows'></main></body>";
fn page() -> *mut RuinDocument {
    // SAFETY: the input is readable for its supplied length.
    unsafe { ruin_document_from_html(PAGE.as_ptr().cast(), PAGE.len()) }
}
fn pixels(core: &mut RuinCore) -> Vec<u8> {
    let state = core.frame.as_mut().unwrap();
    ruin::paint::cpu::render(&state.mirror.list, &mut state.mirror.glyphs).pixels
}
fn check(doc: &mut RuinDocument, core: &mut RuinCore) {
    let (frame, engine) = doc.doc.current_with_engine().unwrap();
    let expected = frame.display_list.scaled(doc.scale);
    assert_eq!(core.frame.as_ref().unwrap().mirror.list, expected);
    let expected = ruin::paint::cpu::render(&expected, engine);
    assert_eq!(pixels(core), expected.pixels);
}

#[derive(Default, Debug, PartialEq)]
struct Uploads {
    buffers: std::collections::HashMap<ruin::render::Buffer, Vec<u8>>,
    atlas: Vec<u8>,
    atlas_size: u32,
}
impl Uploads {
    fn take(&mut self, core: &RenderCore) {
        for buffer in ruin::render::Buffer::ALL {
            self.buffers
                .entry(buffer)
                .or_default()
                .resize(core.capacity(buffer) as usize, 0);
        }
        for w in core.writes() {
            let offset = w.offset as usize;
            self.buffers.get_mut(&w.buffer).unwrap()[offset..offset + w.data.len()].copy_from_slice(w.data);
        }
        if self.atlas_size != core.atlas_size() {
            self.atlas_size = core.atlas_size();
            self.atlas.clear();
        }
        let layer = self.atlas_size as usize * self.atlas_size as usize;
        self.atlas.resize(layer * core.atlas_layers() as usize, 0);
        for w in core.atlas_writes() {
            for y in 0..w.height as usize {
                let start = w.layer as usize * layer + (w.y as usize + y) * self.atlas_size as usize + w.x as usize;
                self.atlas[start..start + w.width as usize]
                    .copy_from_slice(&w.pixels[y * w.width as usize..(y + 1) * w.width as usize]);
            }
        }
    }
}

#[test]
fn ordered_frames_match_live_pixels_and_core_passes_through_mutations() {
    // SAFETY: all handles are live/exclusive; temporary borrows end before mutation/free.
    unsafe {
        let doc = page();
        let recorder = ruin_frame_recorder_new();
        let frame = ruin_frame_new();
        let core = ruin_core_new(1024);
        let direct = ruin_core_new(1024);
        let node = ruin_document_element(doc, c"box".as_ptr(), RUIN_NUL);
        let rows = (*doc)
            .node(ruin_document_element(doc, c"rows".as_ptr(), RUIN_NUL))
            .unwrap();
        let template = (*doc)
            .doc
            .template("<div style='height:12px;background:#0f0'>row</div>")
            .unwrap();
        let mut added = None;
        let mut kinds = Vec::new();
        let mut uploads = Uploads::default();
        let mut direct_uploads = Uploads::default();
        for step in 0..10 {
            match step {
                1 => {
                    ruin_document_set_time(doc, 1.0);
                }
                2 => {
                    (*doc).doc.set_attr(
                        (*doc).node(node).unwrap(),
                        "style",
                        Some("width:100px;height:40px;background:#00f"),
                    );
                }
                3 => {
                    ruin_document_set_text(doc, node, c"New glyphs: Ωλ".as_ptr(), RUIN_NUL);
                }
                4 => {
                    added = Some((*doc).doc.insert_template(rows, None, &template).unwrap());
                }
                5 => {
                    (*doc).doc.remove(added.take().unwrap()).unwrap();
                }
                7 => {
                    ruin_document_update(doc, 320, 160, 2.0);
                }
                8 => {
                    ruin_core_forget_glyphs(core);
                    ruin_core_set_atlas_budget(core, 256 * 256);
                    assert!(!(*core).core.is_prepared());
                }
                _ => {}
            }
            let scale = if step >= 6 { 2.0 } else { 1.0 };
            assert_ne!(ruin_document_update(doc, 320, 160, scale), RUIN_DAMAGE_ERROR);
            assert_eq!(
                ruin_document_record_frame(
                    doc,
                    recorder,
                    frame,
                    if step == 9 {
                        RUIN_FRAME_KIND_FULL
                    } else {
                        RUIN_FRAME_KIND_CHANGES
                    }
                ),
                RUIN_OK
            );
            kinds.push((*frame).info.damage);
            assert_eq!(ruin_core_apply_frame(core, frame), RUIN_OK);
            assert_eq!(ruin_core_update(direct, doc), RUIN_OK);
            check(&mut *doc, &mut *core);
            assert_eq!(
                format!("{:?}", (*core).core.passes()),
                format!("{:?}", (*direct).core.passes())
            );
            assert_eq!((*core).core.targets(), (*direct).core.targets());
            uploads.take(&(*core).core);
            direct_uploads.take(&(*direct).core);
            if step < 8 {
                assert_eq!(uploads, direct_uploads, "uploaded GPU records/masks at step {step}");
            }

            ruin_core_clear_writes(core);
            ruin_core_clear_writes(direct);
        }
        assert!(kinds.contains(&RUIN_DAMAGE_NONE));
        assert!(kinds.contains(&RUIN_DAMAGE_PAINT));
        assert_eq!(kinds[6], RUIN_DAMAGE_FULL); // Scale changed.
        assert_eq!(kinds[7], RUIN_DAMAGE_FULL); // Missed a document update.
        assert_eq!(kinds[8], RUIN_DAMAGE_NONE); // Cache/budget reset still rebuilt the core.
        assert_eq!(kinds[9], RUIN_DAMAGE_FULL); // Explicit resync.
        ruin_core_free(core);
        ruin_core_free(direct);
        ruin_frame_free(frame);
        ruin_frame_recorder_free(recorder);
        ruin_document_free(doc);
    }
}

#[test]
fn sequence_errors_leave_the_core_intact_and_full_packets_recover() {
    // SAFETY: independently allocated handles are live, exclusive for mutation, and freed once.
    unsafe {
        let doc = page();
        let recorder = ruin_frame_recorder_new();
        let other = ruin_frame_recorder_new();
        let first = ruin_frame_new();
        let second = ruin_frame_new();
        let third = ruin_frame_new();
        let core = ruin_core_new(1024);
        let mut info = RuinFrameInfo::default();
        assert_eq!(ruin_frame_info(first, &mut info), RUIN_ERROR_STATE);
        assert_eq!(ruin_core_apply_frame(core, first), RUIN_ERROR_STATE);
        assert_eq!(
            ruin_document_record_frame(doc, recorder, first, RUIN_FRAME_KIND_CHANGES),
            RUIN_ERROR_STATE
        );
        ruin_document_update(doc, 320, 160, 1.0);
        assert_eq!(
            ruin_document_record_frame(doc, recorder, first, RUIN_FRAME_KIND_CHANGES),
            RUIN_OK
        );
        assert_eq!(
            ruin_document_record_frame(doc, recorder, second, RUIN_FRAME_KIND_CHANGES),
            RUIN_OK
        );
        assert_eq!(
            ruin_document_record_frame(doc, recorder, third, RUIN_FRAME_KIND_CHANGES),
            RUIN_OK
        );
        assert_eq!((*second).info.damage, RUIN_DAMAGE_NONE);
        assert_eq!(ruin_core_apply_frame(core, first), RUIN_OK);
        let before = (*core).frame.as_ref().unwrap().mirror.list.clone();
        let writes: Vec<_> = (*core).core.writes().map(|w| (w.offset, w.data.to_vec())).collect();
        assert_eq!(ruin_core_apply_frame(core, third), RUIN_ERROR_STATE);
        assert_eq!(ruin_core_apply_frame(core, first), RUIN_ERROR_STATE);
        assert_eq!((*core).frame.as_ref().unwrap().mirror.list, before);
        assert_eq!(
            (*core)
                .core
                .writes()
                .map(|w| (w.offset, w.data.to_vec()))
                .collect::<Vec<_>>(),
            writes
        );
        assert_eq!(ruin_core_apply_frame(core, second), RUIN_OK);
        assert_eq!(ruin_core_apply_frame(core, third), RUIN_OK);
        assert_eq!(ruin_core_apply_frame(core, second), RUIN_ERROR_STATE);
        // Skip a captured packet, then explicitly recover with a newer full one.
        ruin_document_record_frame(doc, recorder, second, RUIN_FRAME_KIND_CHANGES);
        ruin_document_record_frame(doc, recorder, third, RUIN_FRAME_KIND_FULL);
        assert_eq!(ruin_core_apply_frame(core, third), RUIN_OK);
        assert_eq!(ruin_core_apply_frame(core, first), RUIN_ERROR_STATE);
        // Each recorder owns its font cursor; another stream starts independently.
        ruin_document_record_frame(doc, other, second, RUIN_FRAME_KIND_CHANGES);
        assert_eq!((*second).info.damage, RUIN_DAMAGE_FULL);
        assert_eq!(ruin_core_apply_frame(core, second), RUIN_OK);
        ruin_document_record_frame(doc, recorder, third, RUIN_FRAME_KIND_CHANGES);
        assert_eq!(ruin_core_apply_frame(core, third), RUIN_ERROR_STATE);
        ruin_document_record_frame(doc, recorder, third, RUIN_FRAME_KIND_FULL);
        assert_eq!(ruin_core_apply_frame(core, third), RUIN_OK);
        // Direct consumption invalidates the stream; a full capture restores it.
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        ruin_document_record_frame(doc, recorder, third, RUIN_FRAME_KIND_CHANGES);
        assert_eq!(ruin_core_apply_frame(core, third), RUIN_ERROR_STATE);
        ruin_document_record_frame(doc, recorder, third, RUIN_FRAME_KIND_FULL);
        assert_eq!(ruin_core_apply_frame(core, third), RUIN_OK);
        assert_eq!(ruin_frame_info(third, &mut info), RUIN_OK);
        assert_eq!(info.width, 320);
        assert_eq!(ruin_frame_info(third, ptr::null_mut()), RUIN_ERROR_NULL);
        assert_eq!(ruin_core_apply_frame(core, ptr::null()), RUIN_ERROR_NULL);
        ruin_core_free(core);
        ruin_frame_free(first);
        ruin_frame_free(second);
        ruin_frame_free(third);
        ruin_frame_recorder_free(recorder);
        ruin_frame_recorder_free(other);
        ruin_document_free(doc);
    }
}

#[test]
fn packets_own_fonts_and_pixels_after_the_document_dies_and_cross_threads() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<RuinFrame>();
    fn send<T: Send>() {}
    send::<RuinFrameRecorder>();
    // SAFETY: all handles are live and exclusive; boxes reclaim the frame exactly once for transfer.
    let (packet, expected) = unsafe {
        let doc = page();
        let recorder = ruin_frame_recorder_new();
        let frame = ruin_frame_new();
        let image = (*doc)
            .doc
            .template("<img src='owned' style='width:24px;height:24px'>")
            .unwrap();
        let body = (*doc).doc.tree().root();
        (*doc).doc.insert_template(body, None, &image).unwrap();
        let rgba = [255, 128, 0, 255].repeat(16);
        assert_eq!(
            ruin_document_set_image_rgba(doc, c"owned".as_ptr(), RUIN_NUL, 4, 4, rgba.as_ptr()),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 320, 160, 1.0);
        ruin_document_record_frame(doc, recorder, frame, RUIN_FRAME_KIND_CHANGES);
        let (live, engine) = (*doc).doc.current_with_engine().unwrap();
        let expected = ruin::paint::cpu::render(&live.display_list, engine).pixels;
        ruin_document_free(doc);
        ruin_frame_recorder_free(recorder);
        (Box::from_raw(frame), expected)
    };
    std::thread::spawn(move || {
        let core = ruin_core_new(1024);
        // SAFETY: the frame is owned by this thread; the core is local and exclusive.
        unsafe {
            assert_eq!(ruin_core_apply_frame(core, &*packet), RUIN_OK);
            drop(packet);
            assert_eq!(pixels(&mut *core), expected);
            ruin_core_free(core);
        }
    })
    .join()
    .unwrap();
}

#[test]
fn reload_resets_font_identity_and_preserves_explicit_view() {
    // SAFETY: all handles are live/exclusive and independent; outputs are local.
    unsafe {
        let doc = page();
        let next = page();
        let recorder = ruin_frame_recorder_new();
        let frame = ruin_frame_new();
        let core = ruin_core_new(1024);
        ruin_document_update(doc, 320, 160, 1.0);
        ruin_document_record_frame(doc, recorder, frame, RUIN_FRAME_KIND_CHANGES);
        assert_eq!(ruin_core_apply_frame(core, frame), RUIN_OK);
        ruin_document_keep_state_from(next, doc);
        ruin_document_free(doc);
        let node = ruin_document_element(next, c"box".as_ptr(), RUIN_NUL);
        ruin_document_set_text(next, node, c"Replacement page".as_ptr(), RUIN_NUL);
        ruin_document_update(next, 200, 100, 1.25);
        ruin_document_record_frame(next, recorder, frame, RUIN_FRAME_KIND_CHANGES);
        assert_eq!((*frame).info.damage, RUIN_DAMAGE_FULL);
        (*core).view = Some(((512, 256), (8.0, 4.0)));
        (*core).core.set_view((512, 256), (8.0, 4.0));
        assert_eq!(ruin_core_apply_frame(core, frame), RUIN_OK);
        check(&mut *next, &mut *core);
        assert_eq!((*core).core.view(), Some(((512, 256), (8.0, 4.0))));
        ruin_core_free(core);
        ruin_frame_free(frame);
        ruin_frame_recorder_free(recorder);
        ruin_document_free(next);
    }
}

#[test]
fn scrolling_splices_apply_incrementally_and_match_a_fresh_frame() {
    let rows: String = (0..100).map(|i| format!("<div class='row'>Row {i}</div>")).collect();
    let html = format!(
        "<style>body{{margin:0}} .list{{height:100px;overflow-y:scroll}} .row{{height:20px;background:#fff;border-bottom:1px solid #ddd}}</style><div class='list' id='list'>{rows}</div>"
    );
    // SAFETY: input strings live through parsing, handles are exclusively owned until cleanup.
    unsafe {
        let doc = ruin_document_from_html(html.as_ptr().cast(), html.len());
        let recorder = ruin_frame_recorder_new();
        let frame = ruin_frame_new();
        let core = ruin_core_new(1024);
        let list = (*doc).doc.element_by_id("list").unwrap();
        let mut splices = 0;
        for y in [0.0, 400.0, 900.0, 300.0, 0.0] {
            (*doc).doc.scroll_to(list, (0.0, y));
            ruin_document_update(doc, 320, 160, 1.0);
            assert_eq!(
                ruin_document_record_frame(doc, recorder, frame, RUIN_FRAME_KIND_CHANGES),
                RUIN_OK
            );
            splices += usize::from((*frame).info.damage == RUIN_DAMAGE_SPLICE);
            assert_eq!(ruin_core_apply_frame(core, frame), RUIN_OK);
            check(&mut *doc, &mut *core);
            let fresh = (*doc).doc.frame(ruin::Viewport {
                width: 320.0,
                height: 160.0,
                auto_height: false,
            });
            let (_, engine) = (*doc).doc.current_with_engine().unwrap();
            assert_eq!(
                pixels(&mut *core),
                ruin::paint::cpu::render(&fresh.display_list, engine).pixels
            );
            ruin_core_clear_writes(core);
        }
        assert!(splices >= 3, "must exercise real splices, got {splices}");
        ruin_core_free(core);
        ruin_frame_free(frame);
        ruin_frame_recorder_free(recorder);
        ruin_document_free(doc);
    }
}

#[test]
fn producer_and_renderer_recycle_packets_while_advancing_independently() {
    use std::sync::mpsc::sync_channel;
    let (send, receive) = sync_channel::<(Box<RuinFrame>, Vec<u8>)>(2);
    let (back, spare) = sync_channel::<Box<RuinFrame>>(2);
    let render = std::thread::spawn(move || {
        let core = ruin_core_new(1024);
        for (frame, expected) in receive {
            // SAFETY: this thread owns the core and the packet until it returns the packet to the producer.
            unsafe {
                assert_eq!(ruin_core_apply_frame(core, &*frame), RUIN_OK);
                assert_eq!(pixels(&mut *core), expected);
                ruin_core_clear_writes(core);
            }
            back.send(frame).unwrap();
        }
        // SAFETY: the render thread exclusively owns the core and is done with it.
        unsafe { ruin_core_free(core) };
    });
    // SAFETY: this thread exclusively owns document/recorder and each spare until sending it.
    unsafe {
        let doc = page();
        let recorder = ruin_frame_recorder_new();
        let mut free = vec![Box::from_raw(ruin_frame_new()), Box::from_raw(ruin_frame_new())];
        let node = ruin_document_element(doc, c"box".as_ptr(), RUIN_NUL);
        for i in 0..12 {
            let mut frame = free.pop().unwrap_or_else(|| spare.recv().unwrap());
            let text = format!("Frame {i}");
            ruin_document_set_text(doc, node, text.as_ptr().cast(), text.len());
            ruin_document_update(doc, 320, 160, 1.0);
            assert_eq!(
                ruin_document_record_frame(doc, recorder, &mut *frame, RUIN_FRAME_KIND_CHANGES),
                RUIN_OK
            );
            let (live, engine) = (*doc).doc.current_with_engine().unwrap();
            let expected = ruin::paint::cpu::render(&live.display_list, engine).pixels;
            send.send((frame, expected)).unwrap();
        }
        ruin_document_free(doc);
        ruin_frame_recorder_free(recorder);
    }
    drop(send);
    render.join().unwrap();
}
