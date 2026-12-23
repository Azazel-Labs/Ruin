//! The world map's frames as a renderer gets them: opening a zone eases the map and every marker toward it each
//! frame, and the renderer patches those frames rather than building them again.

use ruin::render::{RenderCore, RenderFallback, RenderPath};
use ruin::{Damage, ListChange, ScaledList};

use crate::samples3d_tests::Page;

/// A front end's render core, fed each frame's damage as the playground feeds its own.
struct Drawn {
    core: RenderCore,
    list: ScaledList,
}

impl Drawn {
    fn new() -> Drawn {
        Drawn {
            core: RenderCore::new(8192),
            list: ScaledList::new(),
        }
    }

    /// Draws the page's frame after `damage`: what the core did, and why and at which element it built whole.
    fn draw(&mut self, page: &mut Page, damage: Damage) -> (RenderPath, Option<RenderFallback>, String) {
        let frame = page.doc.current().unwrap().display_list.clone();
        match self.list.update(&frame, &damage, 1.0) {
            ListChange::Time(t) => self.core.set_time(t),
            ListChange::Patch(list, ranges) => {
                self.core.patch(list, ranges, page.doc.engine_mut());
            }
            ListChange::Splice(list, edit) => {
                self.core.splice(list, edit, page.doc.engine_mut());
            }
            ListChange::Full(list) => self.core.prepare(list, page.doc.engine_mut()),
        }
        page.doc.give_back_damage(damage);
        let update = self.core.last_update();
        let element = update
            .cmd
            .and_then(|cmd| page.doc.command_owner(cmd as usize))
            .map(|n| page.doc.selector(n))
            .unwrap_or_default();
        (update.path, update.fallback, element)
    }
}

/// A zone opened, and the continent again: the map and its markers ease there over a second, the markers fading
/// in and out as they do, and the renderer builds whole only for the zoom (when it doubles, or halves), never for
/// a marker it moves.
#[test]
fn opening_a_zone_patches_the_frames_that_ease_the_map_and_its_markers_there() {
    let mut page = Page::open("map.html");
    let mut drawn = Drawn::new();
    let damage = page.step_damage(|_| ());
    drawn.draw(&mut page, damage);
    for _ in 0..30 {
        let damage = page.step_damage(|_| ());
        drawn.draw(&mut page, damage);
    }
    let mut frames = Vec::new();
    for zone in [Some(4), None, Some(1)] {
        match zone {
            Some(k) => {
                let at = page.middle(&format!("pin-{k}"));
                for down in [true, false] {
                    let damage = page.input_damage(at.0, at.1, Some(down));
                    frames.push(drawn.draw(&mut page, damage));
                }
            }
            None => {
                let at = page.middle("back");
                for down in [true, false] {
                    let damage = page.input_damage(at.0, at.1, Some(down));
                    frames.push(drawn.draw(&mut page, damage));
                }
            }
        }
        for _ in 0..90 {
            let damage = page.step_damage(|_| ());
            frames.push(drawn.draw(&mut page, damage));
        }
    }
    let built: Vec<String> = frames
        .iter()
        .enumerate()
        .filter(|(_, f)| f.0 == RenderPath::Rebuilt)
        .map(|(i, f)| format!("{i}: {:?} {}", f.1, f.2))
        .collect();
    eprintln!(
        "{} frames, built whole {}:\n{}",
        frames.len(),
        built.len(),
        built.join("\n")
    );
    // Built whole for a zoom only (and now and then to compact the gradient stops patches append): a marker
    // moved, with its mask, patches.
    let moved = frames
        .iter()
        .filter(|f| {
            let zoom = matches!(f.1, Some(RenderFallback::TransformZoomed | RenderFallback::StopsGrown));
            f.0 == RenderPath::Rebuilt && !zoom
        })
        .count();
    // 0.208.0 built 12 of them whole, 5 for the player's marker.
    assert!(
        built.len() <= 9,
        "{} frames built whole:\n{}",
        built.len(),
        built.join("\n")
    );
    assert_eq!(
        moved,
        0,
        "frames built whole for more than the zoom:\n{}",
        built.join("\n")
    );
}
