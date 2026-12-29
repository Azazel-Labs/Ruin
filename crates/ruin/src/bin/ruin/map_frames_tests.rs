//! The world map's frames as a renderer gets them: opening a zone eases the map and every marker toward it each
//! frame, and the renderer patches those frames rather than building them again.

use ruin::render::{CostSource, RenderCore, RenderFallback, RenderPath};
use ruin::{Damage, ListChange, ScaledList, Toward};
use std::time::{Duration, Instant};

use crate::samples3d_tests::Page;

/// A front end's render core, fed each frame's damage as the playground feeds its own.
struct Drawn {
    core: RenderCore,
    list: ScaledList,
    /// How long the last frame took the list and the core.
    spent: Duration,
}

impl Drawn {
    fn new() -> Drawn {
        Drawn {
            core: RenderCore::new(8192),
            list: ScaledList::new(),
            spent: Duration::ZERO,
        }
    }

    /// Draws the page's frame after `damage`: what the core did, and why and at which element it built whole.
    fn draw(&mut self, page: &mut Page, damage: Damage) -> (RenderPath, Option<RenderFallback>, String) {
        let frame = page.doc.current().unwrap().display_list.clone();
        let start = Instant::now();
        match self.list.update(&frame, &damage, 1.0) {
            ListChange::Time(t) => _ = self.core.set_time(t),
            ListChange::Patch(list, ranges) => {
                self.core.patch(list, ranges, page.doc.engine_mut());
            }
            ListChange::Splice(list, edit) => {
                self.core.splice(list, edit, page.doc.engine_mut());
            }
            ListChange::Full(list) => self.core.prepare(list, page.doc.engine_mut()),
        }
        self.spent = start.elapsed();
        page.doc.give_back_damage(damage);
        let update = self.core.last_update();
        let mut element = update
            .cmd
            .and_then(|cmd| page.doc.command_owner(cmd as usize))
            .map(|n| page.doc.selector(n))
            .unwrap_or_default();
        // Prepared afresh: why the page painted whole, and for which element.
        if update.path == RenderPath::Prepare
            && let Some(last) = page.doc.frame_history().last()
        {
            let at = last.element.map(|n| page.doc.selector(n)).unwrap_or_default();

            element = format!("page {:?} {:?} {at}", last.path, last.fallback);
        }
        (update.path, update.fallback, element)
    }
}

/// A frame drawn: what the core did, why and at which element it built whole, and how long the list and the core
/// took.
type Frame = (RenderPath, Option<RenderFallback>, String, Duration);

/// The frames of zone 4 opened, the continent again, and zone 1, after the page's first 31.
fn zone_frames(page: &mut Page, drawn: &mut Drawn) -> Vec<Frame> {
    for _ in 0..31 {
        let damage = page.step_damage(|_| ());
        drawn.draw(page, damage);
    }
    let mut frames = Vec::new();
    for at in ["pin-4", "back", "pin-1"] {
        let at = page.middle(at);
        for down in [true, false] {
            let damage = page.input_damage(at.0, at.1, Some(down));
            let (path, why, element) = drawn.draw(page, damage);
            frames.push((path, why, element, drawn.spent));
        }
        for _ in 0..90 {
            let damage = page.step_damage(|_| ());
            let (path, why, element) = drawn.draw(page, damage);
            frames.push((path, why, element, drawn.spent));
        }
    }
    frames
}

/// Times the renderer over the zones' frames, for comparing builds (release, a quiet machine): each round, a page
/// opened afresh, prints how many frames built whole and why (prepared afresh where the page painted whole: a
/// marker's layer came or went), and the worst frame's, the 99th percentile's and all the frames' milliseconds.
/// `RUIN_MAP_ROUNDS` rounds (5 by default).
#[test]
#[ignore = "a timing run: cargo test --release --bin ruin map_zoom_timing -- --ignored --nocapture"]
fn map_zoom_timing() {
    let rounds = std::env::var("RUIN_MAP_ROUNDS")
        .ok()
        .and_then(|r| r.parse().ok())
        .unwrap_or(5);
    for round in 0..rounds {
        let mut page = Page::open("map.html");
        let mut drawn = Drawn::new();
        let frames = zone_frames(&mut page, &mut drawn);
        let whole = |f: &&Frame| matches!(f.0, RenderPath::Rebuilt | RenderPath::Prepare);
        let built: Vec<_> = frames.iter().filter(whole).collect();
        let prepared = built.iter().filter(|f| f.0 == RenderPath::Prepare).count();
        let zoomed = built
            .iter()
            .filter(|f| f.1 == Some(RenderFallback::TransformZoomed))
            .count();
        let stops = built.iter().filter(|f| f.1 == Some(RenderFallback::StopsGrown)).count();
        let ms = |d: Duration| d.as_secs_f64() * 1e3;
        let mut times: Vec<f64> = frames.iter().map(|f| ms(f.3)).collect();
        let total: f64 = times.iter().sum();
        times.sort_by(f64::total_cmp);
        let p99 = times[(times.len() * 99).div_ceil(100) - 1];
        let worst = times[times.len() - 1];
        let built_ms: f64 = built.iter().map(|f| ms(f.3)).sum();
        println!(
            "map-zoom round {round} frames {} built {} zoomed {zoomed} stops {stops} prepared {prepared} other {} \
             worst_ms {worst:.3} p99_ms {p99:.3} total_ms {total:.3} built_ms {built_ms:.3}",
            frames.len(),
            built.len(),
            built.len() - zoomed - stops - prepared,
        );
        for (i, f) in frames.iter().enumerate().filter(|(_, f)| whole(f)) {
            println!("  frame {i}: {:?} {:?} {} {:.3} ms", f.0, f.1, f.2, ms(f.3));
        }
    }
}

/// A zone opened, and the continent again: the map and its markers ease there over a second, the markers fading
/// in and out as they do, and the renderer builds whole only for the zoom (when it passes what the paths' programs
/// were cut for), never for a marker it moves; and it's handed a list to prepare afresh only where the page's
/// stacking changes (a marker's z-indexed tip moving between the marker's stacking and the page's as a fade starts
/// or ends) or the hover card is laid out again for a zone it shows first, never for the card fading out.
#[test]
fn opening_a_zone_patches_the_frames_that_ease_the_map_and_its_markers_there() {
    let mut page = Page::open("map.html");
    let mut drawn = Drawn::new();
    let frames = zone_frames(&mut page, &mut drawn);
    let whole: Vec<String> = frames
        .iter()
        .enumerate()
        .filter(|(_, f)| matches!(f.0, RenderPath::Rebuilt | RenderPath::Prepare))
        .map(|(i, f)| format!("{i}: {:?} {:?} {}", f.0, f.1, f.2))
        .collect();
    eprintln!(
        "{} frames, built whole {}:\n{}",
        frames.len(),
        whole.len(),
        whole.join("\n")
    );
    let built = frames.iter().filter(|f| f.0 == RenderPath::Rebuilt).count();
    // Built whole for a zoom only (and now and then to compact the gradient stops patches append, or the instances
    // markers faded out left): a marker moved, with its mask, patches.
    let zoomed = frames
        .iter()
        .filter(|f| f.1 == Some(RenderFallback::TransformZoomed))
        .count();
    // The player's cone, masked, comes back into view with the continent: a mask out of view has no passes.
    let shown = |f: &&Frame| f.1 == Some(RenderFallback::MaskResized) && f.2.contains("cone");
    let shown = frames.iter().filter(shown).count();
    // The card shown for another zone moves there, resized for what it says, with its backdrop's passes, which keep
    // their size while they hold it: it patches.
    let moved = frames
        .iter()
        .filter(|f| {
            use RenderFallback::{DeadInstances, StopsGrown, TransformZoomed};
            f.0 == RenderPath::Rebuilt && !matches!(f.1, Some(TransformZoomed | StopsGrown | DeadInstances))
        })
        .count();
    // 0.208.0 built 12 of them whole, 5 for the player's marker; 0.211.0 built 9, 8 for the zoom, its paths' programs
    // made for a power of two's scales; 0.214.0 built 5, 1 for the card moved to another zone. Now the card's fading
    // and moving patch, and the zoom builds whole only the frame that learns it's zoomed: the map's cut, picked for
    // where its ease is going, holds from the continent to a zone and back.
    assert!(
        built <= 4 && zoomed <= 1 && shown <= 1,
        "{built} frames built whole:\n{}",
        whole.join("\n")
    );
    assert_eq!(
        moved,
        shown,
        "frames built whole for more than the zoom:\n{}",
        whole.join("\n")
    );
    // Prepared afresh: 0.212.0 did 7, 4 for the hover card, which now keeps its fade drawn: fading out patches. It's
    // laid out again for the first zone it shows, with its backdrop in it (1). The other 3 open or close a zone,
    // where markers' fades move their z-indexed tips between their own stacking and the page's: the page is drawn
    // again whole, and in it the player's masked cone.
    let prepared: Vec<_> = frames.iter().filter(|f| f.0 == RenderPath::Prepare).collect();
    let card = prepared.iter().filter(|f| f.2.contains("#card")).count();
    assert!(
        prepared.len() <= 4 && card <= 1,
        "{} frames prepared afresh:\n{}",
        prepared.len(),
        whole.join("\n")
    );
}

/// Recorded while a zone opens, the map's frames step back to the zoom that was built again: why, for which
/// element, and what each element cost then; it saves and opens again the same.
#[test]
fn a_recording_of_a_zone_opening_steps_back_to_the_frame_built_again() {
    let mut page = Page::open("map.html");
    let mut drawn = Drawn::new();
    for _ in 0..30 {
        let damage = page.step_damage(|_| ());
        drawn.draw(&mut page, damage);
    }
    let mut recorder = ruin::render::FrameRecorder::new(120);
    recorder.start();
    let mut record = |page: &mut Page, drawn: &mut Drawn, damage: Damage| {
        drawn.draw(page, damage);
        page.doc.note_render(drawn.core.last_update().note());
        let list = drawn.list.get().unwrap().0;
        let costs = drawn.core.costs(list);
        assert!(
            recorder.record(&page.doc, &costs, CostSource::Renderer, 40),
            "each frame recorded once"
        );
    };
    let at = page.middle("pin-4");
    for down in [true, false] {
        let damage = page.input_damage(at.0, at.1, Some(down));
        record(&mut page, &mut drawn, damage);
    }
    for _ in 0..20 {
        let damage = page.step_damage(|_| ());
        record(&mut page, &mut drawn, damage);
    }
    let frames = recorder.frames();
    assert_eq!(frames.len(), 22);
    let hitch = recorder
        .step_rebuilt(None, Toward::Previous)
        .expect("the zoom was built again");
    let first = recorder
        .step_rebuilt(Some(0), Toward::Next)
        .or(frames[0].rebuilt.is_some().then_some(0));
    let why = frames[hitch].rebuilt.as_ref().unwrap();
    assert!(why.render.is_some(), "{why:?}");
    eprintln!(
        "hitches: {:?}",
        (0..frames.len())
            .filter(|&i| frames[i].rebuilt.is_some())
            .map(|i| recorder.describe(i))
            .collect::<Vec<_>>()
    );
    assert!(first.is_some_and(|f| f <= hitch));
    // The frame built again names what it drew, by value, and picks it where it was.
    let report = &frames[hitch];
    assert!(report.drawn && !report.elements.is_empty());
    let costliest = report
        .elements
        .iter()
        .find(|e| e.rect.is_some() && e.element.is_some())
        .unwrap();
    let [x, y, w, h] = costliest.rect.unwrap();
    assert!(report.element_at(x + w / 2.0, y + h / 2.0).is_some());
    let bytes = recorder.recording().save();
    assert_eq!(ruin::render::Recording::load(&bytes).unwrap(), recorder.recording());
}
