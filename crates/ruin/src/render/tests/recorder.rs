use super::*;
use crate::Toward;
use crate::document::{PaintPath, RenderNote};
use crate::render::capture::{CaptureFile, FrameCapture};

const PAGE: &str = r#"<style>body { margin: 0 } #glow { position: absolute; top: 0; width: 40px; height: 40px;
    box-shadow: 0 0 20px red; background: teal }</style><div id="glow"></div><p>Text</p>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 200.0,
        height: 120.0,
        auto_height: false,
    }
}

/// Moves the glow to `x` and runs an update; `rebuilt`, the host says its renderer built the frame again for it.
fn frame(doc: &mut Document, x: u32, rebuilt: bool) {
    let glow = doc.element_by_id("glow").unwrap();
    doc.set_attr(glow, "style", Some(&format!("left: {x}px")));
    doc.update(viewport());
    if rebuilt {
        doc.note_render(RenderNote {
            path: "rebuilt",
            fallback: Some(RenderFallback::PassChanged.name()),
            element: Some(glow),
            ..RenderNote::default()
        });
    }
}

fn record(doc: &mut Document, recorder: &mut FrameRecorder) -> bool {
    if !recorder.wants(doc) {
        return false;
    }
    let list = doc.current().unwrap().display_list.clone();
    let costs = FrameCosts::of_list(&list, doc.engine_mut());
    recorder.record(doc, &costs, CostSource::List, 10)
}

/// A recorder that recorded frames with the glow at 0, 30, ... 150 px, the third and fifth built again.
fn recorded(capacity: usize) -> (Document, FrameRecorder) {
    let mut doc = Document::from_html("page.html", PAGE);
    doc.update(viewport());
    let mut recorder = FrameRecorder::new(capacity);
    recorder.start();
    for (i, x) in (0..6).map(|i| (i, i * 30)) {
        frame(&mut doc, x, i == 2 || i == 4);
        assert!(record(&mut doc, &mut recorder), "frame {i}");
    }
    (doc, recorder)
}

#[test]
fn a_recorder_keeps_only_the_last_frames_and_nothing_while_off() {
    let mut doc = Document::from_html("page.html", PAGE);
    doc.update(viewport());
    let mut recorder = FrameRecorder::new(4);
    // Off, it wants nothing: a host counts no costs.
    assert!(!recorder.wants(&doc));
    assert!(!record(&mut doc, &mut recorder));
    recorder.push(FrameReport::default());
    assert!(recorder.frames().is_empty());
    let (_, recorder) = recorded(4);
    let frames: Vec<u64> = recorder.frames().iter().map(|r| r.frame).collect();
    assert_eq!(frames, [3, 4, 5, 6], "the last four of six");
    assert!(
        recorder
            .frames()
            .iter()
            .all(|r| r.record.is_some_and(|r| r.path != PaintPath::None))
    );
    // A frame is recorded once; with no update since, nothing more.
    let (mut doc, mut recorder) = recorded(4);
    assert!(!record(&mut doc, &mut recorder));
    // Fewer frames kept from now on: the oldest go.
    recorder.set_capacity(2);
    assert_eq!(recorder.frames().iter().map(|r| r.frame).collect::<Vec<_>>(), [5, 6]);
    // Stopped, it keeps them; started again, it starts afresh.
    recorder.stop();
    doc.update(viewport());
    assert!(!record(&mut doc, &mut recorder));
    assert_eq!(recorder.frames().len(), 2);
    recorder.start();
    assert!(recorder.frames().is_empty());
}

#[test]
fn stepping_goes_one_frame_at_a_time_and_from_hitch_to_hitch() {
    let (_, recorder) = recorded(10);
    assert_eq!(recorder.frames().len(), 6);
    // From the live frame, back is the newest; steps stop at the ends.
    assert_eq!(recorder.step(None, -1), Some(5));
    assert_eq!(recorder.step(Some(5), 1), Some(5));
    assert_eq!(recorder.step(Some(1), -3), Some(0));
    assert_eq!(recorder.step(Some(2), 1), Some(3));
    // Rebuilt frames are the third and fifth recorded.
    let rebuilt: Vec<usize> = (0..6).filter(|&i| recorder.frames()[i].rebuilt.is_some()).collect();
    assert_eq!(rebuilt, [2, 4]);
    assert_eq!(recorder.step_rebuilt(None, Toward::Previous), Some(4));
    assert_eq!(recorder.step_rebuilt(Some(4), Toward::Previous), Some(2));
    assert_eq!(recorder.step_rebuilt(Some(2), Toward::Previous), None);
    assert_eq!(recorder.step_rebuilt(Some(0), Toward::Next), Some(2));
    assert_eq!(recorder.step_rebuilt(Some(4), Toward::Next), None);
    let why = recorder.frames()[2].rebuilt.as_ref().unwrap();
    assert_eq!(why.render, Some(RenderFallback::PassChanged));
    assert_eq!(why.element.as_ref().map(|e| e.label.as_str()), Some("div#glow"));
    assert_eq!(FrameRecorder::new(3).step(None, -1), None, "nothing recorded");
}

#[test]
fn an_old_frame_picks_what_it_drew_where_it_drew_it() {
    let (doc, recorder) = recorded(10);
    let glow = doc.element_by_id("glow").unwrap();
    // The glow moved on to 150 px; the first frame has it at 0, the fourth at 90.
    let at = |i: usize, x: f32| recorder.frames()[i].element_at(x, 20.0).and_then(|e| e.cost.node);
    assert_eq!(at(0, 20.0), Some(glow));
    assert_ne!(at(0, 110.0), Some(glow));
    assert_eq!(at(3, 110.0), Some(glow));
    assert_eq!(
        recorder.frames()[3].element_at(110.0, 20.0).unwrap().rect,
        Some([90.0, 0.0, 40.0, 40.0])
    );
}

#[test]
fn a_recording_saves_and_opens_again_as_it_was_and_a_frame_capture_still_does() {
    let (mut doc, recorder) = recorded(10);
    let recording = recorder.recording();
    let bytes = recording.save();
    assert_eq!(Recording::load(&bytes).unwrap(), recording);
    // The file opens as a recording; a frame capture's as a frame.
    let Ok(CaptureFile::Recording(opened)) = CaptureFile::load(&bytes) else {
        panic!("a recording")
    };
    let mut again = FrameRecorder::new(2);
    again.open(opened);
    assert!(!again.is_recording());
    assert_eq!(again.frames().len(), 6, "all its frames, whatever the capacity");
    assert_eq!(again.frames()[4], recorder.frames()[4]);
    let capture = FrameCapture::next_frame(&mut doc, viewport(), 1.0);
    let Ok(CaptureFile::Frame(frame)) = CaptureFile::load(&capture.save()) else {
        panic!("a frame capture")
    };
    assert_eq!(frame.table.draws.len(), capture.table.draws.len());
    // Bytes that aren't one, or cut short, are errors, not panics.
    assert!(Recording::load(b"RUIN-REC").is_err());
    for cut in [9, 16, bytes.len() / 2, bytes.len() - 1] {
        assert!(Recording::load(&bytes[..cut]).is_err(), "cut at {cut}");
    }
    let mut extra = bytes.clone();
    extra.push(0);
    assert!(Recording::load(&extra).is_err());
}
