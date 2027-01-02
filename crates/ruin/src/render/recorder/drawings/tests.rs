//! What a recorder's frames open as, against captures taken at each of them, and what they may take.

use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::document::{Button, Input, Pointer, User};
use crate::paint::capture::Writer;
use crate::render::{CostSource, FrameCosts, FrameRecorder, FrameReport, Recording};

fn viewport() -> Viewport {
    Viewport {
        width: 640.0,
        height: 480.0,
        auto_height: false,
    }
}

fn record(doc: &Document, recorder: &mut FrameRecorder) {
    assert!(recorder.record(doc, &FrameCosts::default(), CostSource::List, 0));
}

fn started() -> FrameRecorder {
    let mut recorder = FrameRecorder::default();
    recorder.start();
    recorder
}

/// A capture as bytes, without what a recorded frame has another of: declarations, and the frames before it.
fn bytes(mut page: PageCapture) -> Vec<u8> {
    page.elements.iter_mut().for_each(|e| e.declarations.clear());
    page.history.drain(..page.history.len() - 1);
    let mut w = Writer::new();
    page.write(&mut w);
    w.bytes
}

/// What the store says it takes, counted again from the frames it holds.
fn recount(d: &Drawings) -> usize {
    let mut lists: Vec<&Arc<Drawing>> = Vec::new();
    let mut causes = 0;
    for h in d.frames.iter().flatten() {
        causes += size_of_val(&*h.causes);
        if lists.last().is_none_or(|l| !Arc::ptr_eq(l, &h.drawing)) {
            lists.push(&h.drawing);
        }
    }
    let mut paths = SlimMap::default();
    for cmd in lists.iter().flat_map(|l| &l.list.cmds) {
        if let Cmd::Path { path, .. } = cmd {
            paths.insert(Arc::as_ptr(path), size_of_val(path.segs()));
        }
    }
    causes
        + lists.iter().map(|l| list_bytes(&l.list)).sum::<usize>()
        + paths.values().sum::<usize>()
        + d.names.values().map(|n| name_bytes(&n.element)).sum::<usize>()
}

#[test]
fn a_recorded_frame_opens_as_the_capture_taken_at_it_did() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut pages: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "html"))
        .collect();
    pages.sort();
    assert!(pages.len() > 50, "{} examples", pages.len());
    let next = AtomicUsize::new(0);
    let some = || {
        let (mut shared, mut gone) = (0, 0);
        while let Some(path) = pages.get(next.fetch_add(1, Ordering::Relaxed)) {
            let (s, g) = opens_as_captured(path);
            shared += s;
            gone += u32::from(g);
        }
        (shared, gone)
    };
    let (shared, gone) = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(some)).collect();
        let counts = threads.into_iter().map(|t| t.join().unwrap());
        counts.fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
    });
    assert!(
        shared > 100 && gone > 50,
        "{shared} frames shared a list, {gone} pages lost an element"
    );
}

/// Records eight frames of the page at `path` and opens some: how many shared the list of the one before, and whether
/// an element that was drawn was removed.
fn opens_as_captured(path: &std::path::Path) -> (usize, bool) {
    let name = path.file_stem().unwrap().to_string_lossy().into_owned();
    let mut doc = Document::open(path).unwrap();
    let mut recorder = started();
    let at = Pointer::mouse(320.0, 200.0);
    let (mut taken, mut gone) = (Vec::new(), false);
    for i in 0..8 {
        doc.set_time(f64::from(i) * 0.1);
        match i {
            2 => drop(doc.input(User::FIRST, Input::PointerMove(at))),
            3 => drop(doc.input(
                User::FIRST,
                Input::PointerDown {
                    pointer: at,
                    button: Button::Primary,
                },
            )),
            4 => drop(doc.input(
                User::FIRST,
                Input::PointerUp {
                    pointer: at,
                    button: Button::Primary,
                },
            )),
            5 => drop(doc.input(User::FIRST, Input::Wheel { dx: 0.0, dy: 60.0 })),
            6 => {
                // The last thing drawn goes, and the frames before still name it.
                let last = doc.command_owners().into_iter().rev().flatten().next();
                gone = last.is_some_and(|n| doc.remove(n).is_ok());
            }
            _ => {}
        }
        doc.update(viewport());
        record(&doc, &mut recorder);
        // Few, as a capture draws effects on the CPU: the first, one after the press and one after the removal.
        if [0, 3, 6].contains(&i) {
            // Counted when it's opened, it costs what its list does, as the capture settled it.
            let capture = doc.capture_page(1.0).unwrap();
            let costs = FrameCosts::of_list(&capture.list.list, doc.engine_mut());
            let then = FrameReport::of(&doc, &costs, CostSource::List, 8);
            let later = FrameReport::of_capture(&capture, 8);
            assert_eq!(
                (later.frame, later.total, later.more),
                (then.frame, then.total, then.more),
                "{name}: {i}"
            );
            let elements = |r: &FrameReport| {
                let all = r.elements.iter();
                all.map(|e| (e.cost, e.element.clone(), e.css.clone()))
                    .collect::<Vec<_>>()
            };
            assert_eq!(elements(&later), elements(&then), "{name}: frame {i}");
            taken.push((i as usize, bytes(capture)));
        }
    }
    doc.set_time(5.0);
    doc.update(viewport());
    for (i, taken) in taken {
        let page = recorder.drawings.capture(i, &recorder.frames, &mut doc, 1.0);
        let page = page.unwrap_or_else(|| panic!("{name}: frame {i} has no drawing"));
        assert_eq!(page.history.len(), i + 1);
        assert!(bytes(page) == taken, "{name}: frame {i} opens as another");
    }
    // A file needs no page, and has what the recorder does.
    let saved = recorder.recording();
    let file = saved.save();
    let opened = Recording::load(&file).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(opened == saved && opened.save() == file, "{name}");
    for i in 0..8 {
        let here = recorder.drawings.capture(i, &recorder.frames, &mut doc, 1.0).unwrap();
        let there = opened.capture(i, 1.0).unwrap().page;
        assert!(bytes(there) == bytes(here), "{name}: frame {i} of the file is another");
    }
    let frames = &recorder.drawings.frames;
    let shared = (1..8)
        .filter(|&i| match (&frames[i - 1], &frames[i]) {
            (Some(a), Some(b)) => Arc::ptr_eq(&a.drawing, &b.drawing),
            _ => false,
        })
        .count();
    assert_eq!(recorder.drawings.bytes, recount(&recorder.drawings), "{name}");
    // Let go of one by one, they leave nothing behind.
    for capacity in (1..8).rev() {
        recorder.set_capacity(capacity);
        assert_eq!(recorder.drawings.bytes, recount(&recorder.drawings), "{name}");
    }
    recorder.set_drawing_limit(0);
    let d = &recorder.drawings;
    assert!(
        d.bytes == 0 && d.names.is_empty() && d.paths.is_empty() && d.images.is_empty(),
        "{name}"
    );
    assert!(d.fonts.is_empty() && d.words.is_empty(), "{name}");
    assert_eq!((recorder.frames.len(), recorder.has_drawing(0)), (1, false));
    (shared, gone)
}

const PAGE: &str = r#"<style>body { margin: 0 } #a { width: 90px; height: 40px; background: teal; transition: opacity 1s }
    .dim { opacity: 0.2 }</style><div id="a"></div><p id="b">Text</p>"#;

fn page() -> Document {
    let mut doc = Document::from_html("page.html", PAGE);
    doc.update(viewport());
    doc
}

/// Records a frame of `doc` that says its update took `ms`, `rebuilt` or not.
fn frame(doc: &mut Document, recorder: &mut FrameRecorder, text: &str, ms: u64, rebuilt: bool) {
    let b = doc.element_by_id("b").unwrap();
    doc.set_text(b, text);
    doc.update(viewport());
    let mut report = FrameReport::uncounted(doc);
    report.record.as_mut().unwrap().timings.total = Duration::from_millis(ms);
    report.rebuilt = rebuilt.then(Default::default);
    recorder.push_drawn(doc, report);
}

fn held(recorder: &FrameRecorder) -> Vec<usize> {
    (0..recorder.frames().len())
        .filter(|&i| recorder.has_drawing(i))
        .collect()
}

#[test]
fn a_recorder_can_be_used_after_a_panic_was_caught() {
    fn whole<T: UnwindSafe + RefUnwindSafe>() {}
    whole::<FrameRecorder>();
}

#[test]
fn past_the_limit_the_quickest_frames_lose_their_drawings_first() {
    let (mut doc, mut recorder) = (page(), started());
    for (i, ms) in [3, 9, 1, 5, 2].into_iter().enumerate() {
        frame(&mut doc, &mut recorder, &format!("{i}"), ms, i == 4);
    }
    assert_eq!(held(&recorder), [0, 1, 2, 3, 4]);
    let all = recorder.drawings.bytes();
    let one = list_bytes(&doc.current().unwrap().display_list);
    // Room for two: the frames' elements are the same.
    let two = all - 3 * one + one / 2;
    assert_eq!(recorder.set_drawing_limit(all - 1), Change::Changed);
    assert_eq!(held(&recorder), [0, 1, 3, 4], "the quickest");
    assert_eq!(recorder.set_drawing_limit(all - 1), Change::Unchanged);
    recorder.set_drawing_limit(two);
    assert_eq!(held(&recorder), [1, 4], "the slowest, and the one built again");
    // Full, a frame quicker than those kept isn't copied, and a slower one takes the place of the least.
    frame(&mut doc, &mut recorder, "5", 4, false);
    assert_eq!(held(&recorder), [1, 4]);
    frame(&mut doc, &mut recorder, "6", 10, false);
    assert_eq!(held(&recorder), [4, 6]);
    assert!(recorder.drawings.bytes() <= two);
    // Of frames as quick as each other, the newest stay.
    let (mut doc, mut recorder) = (page(), started());
    recorder.set_drawing_limit(two);
    for i in 0..5 {
        frame(&mut doc, &mut recorder, &format!("{i}"), 0, false);
    }
    assert_eq!(held(&recorder), [3, 4]);
    // One that's too big alone isn't kept, and its report is.
    recorder.set_drawing_limit(one / 2);
    frame(&mut doc, &mut recorder, "big", 99, true);
    assert_eq!((held(&recorder), recorder.frames().len()), (vec![], 6));
    assert!(recorder.capture(5, &mut doc, 1.0).is_none());
}

#[test]
fn frames_share_a_list_only_when_nothing_changed_and_none_was_missed() {
    let (mut doc, mut recorder) = (page(), started());
    let list = |r: &FrameRecorder| Arc::as_ptr(&r.drawings.frames.back().unwrap().as_ref().unwrap().drawing);
    record(&doc, &mut recorder);
    let first = list(&recorder);
    doc.set_time(0.1);
    doc.update(viewport());
    record(&doc, &mut recorder);
    assert_eq!(list(&recorder), first, "only the clock moved");
    // A taller window draws the same, on a larger page.
    let tall = Viewport {
        height: 500.0,
        ..viewport()
    };
    doc.update(tall);
    record(&doc, &mut recorder);
    let last = recorder.frames().len() - 1;
    assert_eq!(recorder.capture(last, &mut doc, 1.0).unwrap().size, (640, 500));
    doc.update(viewport());
    // An update the recorder didn't see changed the page, and the next changed nothing.
    let b = doc.element_by_id("b").unwrap();
    doc.set_text(b, "Changed");
    doc.update(viewport());
    doc.update(viewport());
    record(&doc, &mut recorder);
    assert_ne!(list(&recorder), first);
    // Frames of one list draw it at their own times: here, halfway through a fade.
    let a = doc.element_by_id("a").unwrap();
    doc.set_class(a, "dim", true);
    let mut shots = Vec::new();
    let from = recorder.frames().len();
    for i in 0..4 {
        doc.set_time(1.0 + f64::from(i) * 0.3);
        doc.update(viewport());
        record(&doc, &mut recorder);
        shots.push(doc.capture_page(1.0).unwrap().list.render().pixels);
    }
    assert_ne!(shots[1], shots[2], "it fades");
    for (i, shot) in shots.iter().enumerate() {
        let capture = recorder.capture(from + i, &mut doc, 1.0).unwrap();
        assert!(capture.render().pixels == *shot, "frame {i}");
    }
}

#[test]
fn a_recorded_frame_opens_at_a_scale_and_for_its_own_page_alone() {
    let (mut doc, mut recorder) = (page(), started());
    record(&doc, &mut recorder);
    let taken = bytes(doc.capture_page(1.5).unwrap());
    let capture = recorder.capture(0, &mut doc, 1.5).unwrap();
    assert_eq!(capture.size, (960, 720));
    assert!(bytes(capture.page) == taken);
    assert!(
        recorder.capture(0, &mut page(), 1.5).is_none(),
        "another page's fonts aren't its"
    );
    assert!(recorder.capture(1, &mut doc, 1.5).is_none());
    // A report alone has no drawing.
    recorder.push(FrameReport::default());
    assert_eq!(held(&recorder), [0]);
    // A file's frame opens at any scale, whatever page is there.
    let file = recorder.recording();
    assert!(file.has_drawing(0) && !file.has_drawing(1));
    assert!(bytes(file.capture(0, 1.5).unwrap().page) == taken);
    assert!(file.capture(1, 1.5).is_none() && file.capture(2, 1.5).is_none());
    recorder.open(file);
    assert_eq!((held(&recorder), recorder.frames().len()), (vec![0], 2));
    assert!(bytes(recorder.capture(0, &mut page(), 1.5).unwrap().page) == taken);
}

/// A recording of a fade, a glow drawn by an effect and a picture, and what each of its frames looked like.
fn moving() -> (Document, FrameRecorder, Vec<Vec<u8>>) {
    let html = PAGE.replace(
        "<p id",
        r#"<img src="shot" width="20" height="20"><div style="width: 30px; height: 30px; filter: blur(2px);
            background: linear-gradient(red, blue)">In</div><p id"#,
    );
    let mut doc = Document::from_html("page.html", &html);
    let picture = Image::from_rgba8(20, 20, [9, 200, 90, 255].repeat(400)).unwrap();
    doc.set_image("shot", Arc::new(picture));
    doc.update(viewport());
    let mut recorder = started();
    let a = doc.element_by_id("a").unwrap();
    doc.set_class(a, "dim", true);
    let mut shots = Vec::new();
    for i in 0..5 {
        doc.set_time(1.0 + f64::from(i) * 0.2);
        doc.update(viewport());
        record(&doc, &mut recorder);
        shots.push(doc.capture_page(1.0).unwrap().list.render().pixels.to_vec());
    }
    (doc, recorder, shots)
}

#[test]
fn a_files_frames_draw_at_their_own_times() {
    let (_, recorder, shots) = moving();
    let file = Recording::load(&recorder.recording().save()).unwrap();
    assert_ne!(shots[1], shots[3], "it fades");
    for (i, shot) in shots.iter().enumerate() {
        assert!(
            file.capture(i, 1.0).unwrap().render().pixels[..] == shot[..],
            "frame {i}"
        );
    }
}

#[test]
fn a_file_recorded_on_keeps_what_it_had() {
    let (mut doc, recorder, shots) = moving();
    let first = recorder.recording();
    let mut again = FrameRecorder::default();
    again.open(Recording::load(&first.save()).unwrap());
    assert!(again.recording() == first, "saved again, it's the same");
    // Another page's frame, after the file's.
    again.resume();
    let mut other = page();
    frame(&mut other, &mut again, "Other", 1, false);
    let both = Recording::load(&again.recording().save()).unwrap();
    assert_eq!(both.frames().len(), 6);
    assert!(both.capture(2, 1.0).unwrap().render().pixels[..] == shots[2][..]);
    let live = other.capture_page(1.0).unwrap().list.render().pixels;
    assert!(both.capture(5, 1.0).unwrap().render().pixels == live);
    // A file's drawings aren't the recorder's to let go of, until their frames are.
    again.set_drawing_limit(0);
    assert_eq!(held(&again), [0, 1, 2, 3, 4]);
    again.set_capacity(2);
    assert_eq!((held(&again), again.frames().len()), (vec![0], 2));
    assert!(again.capture(0, &mut doc, 1.0).unwrap().render().pixels[..] == shots[4][..]);
}

#[test]
fn a_damaged_file_is_an_error_and_never_a_panic() {
    let (_, recorder, _) = moving();
    let file = recorder.recording().save();
    for cut in (0..file.len()).step_by(file.len() / 400 + 1) {
        assert!(Recording::load(&file[..cut]).is_err(), "cut at {cut}");
    }
    // What a changed bit leaves readable gives its frames, however odd.
    for i in 0..600 {
        let mut bad = file.clone();
        let at = 12 + (i * 7919) % (file.len() - 12);
        bad[at] ^= 1 << (i % 8);
        if let Ok(opened) = Recording::load(&bad) {
            for (kept, k) in opened.drawn.iter().flatten() {
                assert!(kept.capture(*k, 1.0, Vec::new()).is_some(), "bit {} of {at}", i % 8);
            }
        }
    }
}

#[test]
fn a_version_2_file_opens_with_reports_alone() {
    let (_, recorder, _) = moving();
    let reports = Recording::new(recorder.frames().iter().cloned().collect());
    let mut old = reports.save();
    // What was drawn is a count of nothing, then a no for each frame.
    old.truncate(old.len() - 4 - 5);
    let version = old.iter().position(|&b| b == 3).unwrap();
    old[version] = 2;
    let opened = Recording::load(&old).unwrap();
    assert_eq!(opened, reports);
    assert!((0..5).all(|i| !opened.has_drawing(i)));
}

#[test]
fn a_picture_counts_once_the_page_has_let_go_of_it() {
    let html = r#"<body style="margin: 0"><img id="i" src="shot" width="64" height="64"></body>"#;
    let mut doc = Document::from_html("page.html", html);
    let mut recorder = started();
    let mut show = |shade: u8, recorder: &mut FrameRecorder| {
        let picture = Image::from_rgba8(64, 64, vec![shade; 64 * 64 * 4]).unwrap();
        doc.set_image("shot", Arc::new(picture));
        doc.update(viewport());
        record(&doc, recorder);
        recorder.drawings.bytes() - recorder.drawings.bytes
    };
    let size = 64 * 64 * 4;
    assert_eq!(show(0, &mut recorder), 0, "the page has it anyway");
    assert_eq!(show(100, &mut recorder), size);
    assert_eq!(show(200, &mut recorder), 2 * size);
    let limit = size + size / 2 + recorder.drawings.bytes;
    recorder.set_drawing_limit(limit);
    assert!(recorder.drawings.bytes() <= limit && held(&recorder).len() < 3);
}
