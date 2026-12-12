use super::*;
use crate::{document::*, ffi::*, frames::*};
use std::ptr;

const PAGE: &str = "<body style='margin:0;background:#123'><div id='box' style='width:100px;height:40px;background:#f00'>Hello frame</div><main id='rows'></main></body>";
fn page() -> *mut SprigDocument {
    // SAFETY: the input is readable for its supplied length.
    unsafe { sprig_document_from_html(PAGE.as_ptr().cast(), PAGE.len()) }
}
fn pixels(core: &mut SprigCore) -> Vec<u8> {
    let state = core.frame.as_mut().unwrap();
    sprig::paint::cpu::render(&state.mirror.list, &mut state.mirror.glyphs).pixels
}
fn check(doc: &mut SprigDocument, core: &mut SprigCore) {
    let (frame, engine) = doc.doc.current_with_engine().unwrap();
    let expected = frame.display_list.scaled(doc.scale);
    assert_eq!(core.frame.as_ref().unwrap().mirror.list, expected);
    let expected = sprig::paint::cpu::render(&expected, engine);
    assert_eq!(pixels(core), expected.pixels);
}

#[derive(Default, Debug, PartialEq)]
struct Uploads {
    buffers: std::collections::HashMap<sprig::render::Buffer, Vec<u8>>,
    atlas: Vec<u8>,
    atlas_size: u32,
}
impl Uploads {
    fn take(&mut self, core: &RenderCore) {
        for buffer in sprig::render::Buffer::ALL {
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
            self.atlas = vec![0; self.atlas_size as usize * self.atlas_size as usize];
        }
        for w in core.atlas_writes() {
            for y in 0..w.height as usize {
                let start = (w.y as usize + y) * self.atlas_size as usize + w.x as usize;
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
        let recorder = sprig_frame_recorder_new();
        let frame = sprig_frame_new();
        let core = sprig_core_new(1024);
        let direct = sprig_core_new(1024);
        let node = sprig_document_element(doc, c"box".as_ptr(), SPRIG_NUL);
        let rows = (*doc)
            .node(sprig_document_element(doc, c"rows".as_ptr(), SPRIG_NUL))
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
                    sprig_document_set_time(doc, 1.0);
                }
                2 => {
                    (*doc).doc.set_attr(
                        (*doc).node(node).unwrap(),
                        "style",
                        Some("width:100px;height:40px;background:#00f"),
                    );
                }
                3 => {
                    sprig_document_set_text(doc, node, c"New glyphs: Ωλ".as_ptr(), SPRIG_NUL);
                }
                4 => {
                    added = Some((*doc).doc.insert_template(rows, None, &template).unwrap());
                }
                5 => {
                    (*doc).doc.remove(added.take().unwrap()).unwrap();
                }
                7 => {
                    sprig_document_update(doc, 320, 160, 2.0);
                }
                8 => {
                    sprig_core_forget_glyphs(core);
                    sprig_core_set_atlas_budget(core, 256 * 256);
                    assert!(!(*core).core.is_prepared());
                }
                _ => {}
            }
            let scale = if step >= 6 { 2.0 } else { 1.0 };
            assert_ne!(sprig_document_update(doc, 320, 160, scale), SPRIG_DAMAGE_ERROR);
            assert_eq!(sprig_document_record_frame(doc, recorder, frame, step == 9), SPRIG_OK);
            kinds.push((*frame).info.damage);
            assert_eq!(sprig_core_apply_frame(core, frame), SPRIG_OK);
            assert_eq!(sprig_core_update(direct, doc), SPRIG_OK);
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

            sprig_core_clear_writes(core);
            sprig_core_clear_writes(direct);
        }
        assert!(kinds.contains(&SPRIG_DAMAGE_NONE));
        assert!(kinds.contains(&SPRIG_DAMAGE_PAINT));
        assert_eq!(kinds[6], SPRIG_DAMAGE_FULL); // Scale changed.
        assert_eq!(kinds[7], SPRIG_DAMAGE_FULL); // Missed a document update.
        assert_eq!(kinds[8], SPRIG_DAMAGE_NONE); // Cache/budget reset still rebuilt the core.
        assert_eq!(kinds[9], SPRIG_DAMAGE_FULL); // Explicit resync.
        sprig_core_free(core);
        sprig_core_free(direct);
        sprig_frame_free(frame);
        sprig_frame_recorder_free(recorder);
        sprig_document_free(doc);
    }
}

#[test]
fn sequence_errors_leave_the_core_intact_and_full_packets_recover() {
    // SAFETY: independently allocated handles are live, exclusive for mutation, and freed once.
    unsafe {
        let doc = page();
        let recorder = sprig_frame_recorder_new();
        let other = sprig_frame_recorder_new();
        let first = sprig_frame_new();
        let second = sprig_frame_new();
        let third = sprig_frame_new();
        let core = sprig_core_new(1024);
        let mut info = SprigFrameInfo::default();
        assert_eq!(sprig_frame_info(first, &mut info), SPRIG_ERROR_STATE);
        assert_eq!(sprig_core_apply_frame(core, first), SPRIG_ERROR_STATE);
        assert_eq!(
            sprig_document_record_frame(doc, recorder, first, false),
            SPRIG_ERROR_STATE
        );
        sprig_document_update(doc, 320, 160, 1.0);
        assert_eq!(sprig_document_record_frame(doc, recorder, first, false), SPRIG_OK);
        assert_eq!(sprig_document_record_frame(doc, recorder, second, false), SPRIG_OK);
        assert_eq!(sprig_document_record_frame(doc, recorder, third, false), SPRIG_OK);
        assert_eq!((*second).info.damage, SPRIG_DAMAGE_NONE);
        assert_eq!(sprig_core_apply_frame(core, first), SPRIG_OK);
        let before = (*core).frame.as_ref().unwrap().mirror.list.clone();
        let writes: Vec<_> = (*core).core.writes().map(|w| (w.offset, w.data.to_vec())).collect();
        assert_eq!(sprig_core_apply_frame(core, third), SPRIG_ERROR_STATE);
        assert_eq!(sprig_core_apply_frame(core, first), SPRIG_ERROR_STATE);
        assert_eq!((*core).frame.as_ref().unwrap().mirror.list, before);
        assert_eq!(
            (*core)
                .core
                .writes()
                .map(|w| (w.offset, w.data.to_vec()))
                .collect::<Vec<_>>(),
            writes
        );
        assert_eq!(sprig_core_apply_frame(core, second), SPRIG_OK);
        assert_eq!(sprig_core_apply_frame(core, third), SPRIG_OK);
        assert_eq!(sprig_core_apply_frame(core, second), SPRIG_ERROR_STATE);
        // Skip a captured packet, then explicitly recover with a newer full one.
        sprig_document_record_frame(doc, recorder, second, false);
        sprig_document_record_frame(doc, recorder, third, true);
        assert_eq!(sprig_core_apply_frame(core, third), SPRIG_OK);
        assert_eq!(sprig_core_apply_frame(core, first), SPRIG_ERROR_STATE);
        // Each recorder owns its font cursor; another stream starts independently.
        sprig_document_record_frame(doc, other, second, false);
        assert_eq!((*second).info.damage, SPRIG_DAMAGE_FULL);
        assert_eq!(sprig_core_apply_frame(core, second), SPRIG_OK);
        sprig_document_record_frame(doc, recorder, third, false);
        assert_eq!(sprig_core_apply_frame(core, third), SPRIG_ERROR_STATE);
        sprig_document_record_frame(doc, recorder, third, true);
        assert_eq!(sprig_core_apply_frame(core, third), SPRIG_OK);
        // Direct consumption invalidates the stream; a full capture restores it.
        assert_eq!(sprig_core_update(core, doc), SPRIG_OK);
        sprig_document_record_frame(doc, recorder, third, false);
        assert_eq!(sprig_core_apply_frame(core, third), SPRIG_ERROR_STATE);
        sprig_document_record_frame(doc, recorder, third, true);
        assert_eq!(sprig_core_apply_frame(core, third), SPRIG_OK);
        assert_eq!(sprig_frame_info(third, &mut info), SPRIG_OK);
        assert_eq!(info.width, 320);
        assert_eq!(sprig_frame_info(third, ptr::null_mut()), SPRIG_ERROR_NULL);
        assert_eq!(sprig_core_apply_frame(core, ptr::null()), SPRIG_ERROR_NULL);
        sprig_core_free(core);
        sprig_frame_free(first);
        sprig_frame_free(second);
        sprig_frame_free(third);
        sprig_frame_recorder_free(recorder);
        sprig_frame_recorder_free(other);
        sprig_document_free(doc);
    }
}

#[test]
fn packets_own_fonts_and_pixels_after_the_document_dies_and_cross_threads() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<SprigFrame>();
    fn send<T: Send>() {}
    send::<SprigFrameRecorder>();
    // SAFETY: all handles are live and exclusive; boxes reclaim the frame exactly once for transfer.
    let (packet, expected) = unsafe {
        let doc = page();
        let recorder = sprig_frame_recorder_new();
        let frame = sprig_frame_new();
        let image = (*doc)
            .doc
            .template("<img src='owned' style='width:24px;height:24px'>")
            .unwrap();
        let body = (*doc).doc.tree().root();
        (*doc).doc.insert_template(body, None, &image).unwrap();
        let rgba = [255, 128, 0, 255].repeat(16);
        assert_eq!(
            sprig_document_set_image_rgba(doc, c"owned".as_ptr(), SPRIG_NUL, 4, 4, rgba.as_ptr()),
            SPRIG_OK
        );
        sprig_document_update(doc, 320, 160, 1.0);
        sprig_document_record_frame(doc, recorder, frame, false);
        let (live, engine) = (*doc).doc.current_with_engine().unwrap();
        let expected = sprig::paint::cpu::render(&live.display_list, engine).pixels;
        sprig_document_free(doc);
        sprig_frame_recorder_free(recorder);
        (Box::from_raw(frame), expected)
    };
    std::thread::spawn(move || {
        let core = sprig_core_new(1024);
        // SAFETY: the frame is owned by this thread; the core is local and exclusive.
        unsafe {
            assert_eq!(sprig_core_apply_frame(core, &*packet), SPRIG_OK);
            drop(packet);
            assert_eq!(pixels(&mut *core), expected);
            sprig_core_free(core);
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
        let recorder = sprig_frame_recorder_new();
        let frame = sprig_frame_new();
        let core = sprig_core_new(1024);
        sprig_document_update(doc, 320, 160, 1.0);
        sprig_document_record_frame(doc, recorder, frame, false);
        assert_eq!(sprig_core_apply_frame(core, frame), SPRIG_OK);
        sprig_document_keep_state_from(next, doc);
        sprig_document_free(doc);
        let node = sprig_document_element(next, c"box".as_ptr(), SPRIG_NUL);
        sprig_document_set_text(next, node, c"Replacement page".as_ptr(), SPRIG_NUL);
        sprig_document_update(next, 200, 100, 1.25);
        sprig_document_record_frame(next, recorder, frame, false);
        assert_eq!((*frame).info.damage, SPRIG_DAMAGE_FULL);
        (*core).view = Some(((512, 256), (8.0, 4.0)));
        (*core).core.set_view((512, 256), (8.0, 4.0));
        assert_eq!(sprig_core_apply_frame(core, frame), SPRIG_OK);
        check(&mut *next, &mut *core);
        assert_eq!((*core).core.view(), Some(((512, 256), (8.0, 4.0))));
        sprig_core_free(core);
        sprig_frame_free(frame);
        sprig_frame_recorder_free(recorder);
        sprig_document_free(next);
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
        let doc = sprig_document_from_html(html.as_ptr().cast(), html.len());
        let recorder = sprig_frame_recorder_new();
        let frame = sprig_frame_new();
        let core = sprig_core_new(1024);
        let list = (*doc).doc.element_by_id("list").unwrap();
        let mut splices = 0;
        for y in [0.0, 400.0, 900.0, 300.0, 0.0] {
            (*doc).doc.scroll_to(list, (0.0, y));
            sprig_document_update(doc, 320, 160, 1.0);
            assert_eq!(sprig_document_record_frame(doc, recorder, frame, false), SPRIG_OK);
            splices += usize::from((*frame).info.damage == SPRIG_DAMAGE_SPLICE);
            assert_eq!(sprig_core_apply_frame(core, frame), SPRIG_OK);
            check(&mut *doc, &mut *core);
            let fresh = (*doc).doc.frame(sprig::Viewport {
                width: 320.0,
                height: 160.0,
                auto_height: false,
            });
            let (_, engine) = (*doc).doc.current_with_engine().unwrap();
            assert_eq!(
                pixels(&mut *core),
                sprig::paint::cpu::render(&fresh.display_list, engine).pixels
            );
            sprig_core_clear_writes(core);
        }
        assert!(splices >= 3, "must exercise real splices, got {splices}");
        sprig_core_free(core);
        sprig_frame_free(frame);
        sprig_frame_recorder_free(recorder);
        sprig_document_free(doc);
    }
}

#[test]
fn producer_and_renderer_recycle_packets_while_advancing_independently() {
    use std::sync::mpsc::sync_channel;
    let (send, receive) = sync_channel::<(Box<SprigFrame>, Vec<u8>)>(2);
    let (back, spare) = sync_channel::<Box<SprigFrame>>(2);
    let render = std::thread::spawn(move || {
        let core = sprig_core_new(1024);
        for (frame, expected) in receive {
            // SAFETY: this thread owns the core and the packet until it returns the packet to the producer.
            unsafe {
                assert_eq!(sprig_core_apply_frame(core, &*frame), SPRIG_OK);
                assert_eq!(pixels(&mut *core), expected);
                sprig_core_clear_writes(core);
            }
            back.send(frame).unwrap();
        }
        // SAFETY: the render thread exclusively owns the core and is done with it.
        unsafe { sprig_core_free(core) };
    });
    // SAFETY: this thread exclusively owns document/recorder and each spare until sending it.
    unsafe {
        let doc = page();
        let recorder = sprig_frame_recorder_new();
        let mut free = vec![Box::from_raw(sprig_frame_new()), Box::from_raw(sprig_frame_new())];
        let node = sprig_document_element(doc, c"box".as_ptr(), SPRIG_NUL);
        for i in 0..12 {
            let mut frame = free.pop().unwrap_or_else(|| spare.recv().unwrap());
            let text = format!("Frame {i}");
            sprig_document_set_text(doc, node, text.as_ptr().cast(), text.len());
            sprig_document_update(doc, 320, 160, 1.0);
            assert_eq!(sprig_document_record_frame(doc, recorder, &mut *frame, false), SPRIG_OK);
            let (live, engine) = (*doc).doc.current_with_engine().unwrap();
            let expected = sprig::paint::cpu::render(&live.display_list, engine).pixels;
            send.send((frame, expected)).unwrap();
        }
        sprig_document_free(doc);
        sprig_frame_recorder_free(recorder);
    }
    drop(send);
    render.join().unwrap();
}
