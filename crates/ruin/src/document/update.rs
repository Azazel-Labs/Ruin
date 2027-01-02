//! Updates: a live frame that takes in only what changed.

use super::*;
use ruin_css::sort::Sort as _;

mod animated;
mod laid_out;
mod painted;
mod styled;
mod whole;

/// What an update has found out so far, for its stages after.
struct Progress {
    viewport: Viewport,
    media_changed: bool,
    /// Whether the viewport is another size than the live frame's.
    resized: bool,
    /// Whether elements were added, moved or taken out.
    spliced: bool,
    /// Whether an animation or transition draws anything otherwise.
    transitioned: bool,
    /// Whether anything had to be laid out again before those that layout animations move.
    sampled: bool,
    relayout: bool,
    /// Whether anything is drawn otherwise, though it may be where it was.
    restyled: bool,
    /// Whether a view transition runs, and whether the list draws one (which may have just ended).
    running: bool,
    viewing: bool,
    /// Whether the display list can be patched, and if it can't, why.
    patchable: bool,
    why: Option<Fallback>,
    /// Whether the list took the layout's new shape in a splice, and what that did to it, for a renderer to splice in too:
    /// `None` when it can't (a layer came or went), and then the element it was for.
    reshaped: bool,
    reshape: Option<Splice>,
    unspliced: Option<NodeId>,
    /// Whether the layout was made again rather than changed in place.
    replaced: bool,
}

impl Document {
    /// Brings the live frame up to date with every change since the last update, for `viewport`, and returns
    /// what changed in its display list. The first update, and any after a style sheet or font was added,
    /// runs the whole pipeline.
    ///
    /// It also starts the next frame's [`Document::events`], and lists where animations got to in
    /// [`Document::animation_events`].
    pub fn update(&mut self, viewport: Viewport) -> Damage {
        profiling::scope!("ruin update");
        let total = Total::start(self.timing.on || self.history.on);
        if self.timing.on {
            self.timing.last = UpdateTimings::default();
        }
        self.history.pending.resized = self.current.as_ref().is_some_and(|f| f.0.viewport != viewport);
        self.done_reading();
        self.follow_color_scheme();
        self.finish_view_transition();
        self.finish_leaving();
        self.sync_focus_domain();
        self.next_frame_events();
        self.next_frame_drops();
        self.sync_selects();
        self.sync_areas();
        #[cfg(feature = "code-editor")]
        self.sync_code(viewport);
        self.sync_touch_tools();
        self.sync_scene_hover();
        self.sync_scenes();
        self.sync_fits();
        self.sync_bars();
        self.sync_skips(viewport, true);
        self.input.page_moved = false;
        let mut damage = self.update_pass(viewport);
        self.settle_containers(&mut damage, viewport);
        // Scroll buttons and markers show where their scroll containers are, as this layout and scroll has them.
        for _ in 0..carousel::PASSES {
            if damage == Damage::None && !self.carousels.stale || !self.sync_carousels() {
                break;
            }
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        // An initial target may have scrolled what a scroll-state query asks of.
        if self.carousels.any() && self.index.as_ref().is_some_and(RuleIndex::scroll_queries) {
            self.settle_containers(&mut damage, viewport);
        }
        self.tree.parts_shown();
        if self.place_view_transition() {
            self.update_pass(viewport);
            damage = Damage::Full;
        }
        let pointed = self.point_kept_pointers() | self.point_resting_pointers(&damage);
        if self.sync_deferred_focus() | self.sync_navigation_focus() | pointed {
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        #[cfg(feature = "code-editor")]
        if self.has_code_editors() {
            damage = self.settle_code(damage, viewport);
        }
        // Carets and on-screen keyboards go where the text and fields were laid out, an open select's list
        // under it, and labels pinned in 3D views where their points are seen: translates, painted by a second pass with nothing to restyle or lay out but a selection's
        // width.
        let marks = (self.fields.placing() || self.selections.in_fields()) && self.place_marks();
        let pickers = self.selects.any_open() && self.place_pickers();
        // What a finger selected has its handles where the carets and the scrolls just put its ends.
        let tools = self.placing_touch_tools() && self.place_touch_tools();
        // Scenes whose colors come from custom properties this frame's styles changed are drawn again, cameras that
        // keep something in view are placed for the size their boxes were laid out, and labels pinned in 3D views
        // go where their points are seen through them.
        let scenes = self.sync_scenes();
        let fits = self.sync_fits();
        let pins = self.place_pins();
        if marks || pickers || tools || pins || scenes || fits {
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        if self.page_scrollbar() {
            damage = self.joined(damage, Self::paint_page_bar, viewport);
        }
        if self.films.any() {
            damage = self.play_films(damage, viewport);
        }
        self.access_edits += u64::from(!matches!(damage, Damage::None));
        self.sync_look_warnings();
        self.sync_transition_events();
        self.drop_gone_touch_controls();
        if self.timing.on {
            self.timing.last.total = total.elapsed();
        }
        if self.history.on {
            self.history.pending.timings.total = total.elapsed();
            let cmds = self.current.as_ref().map_or(0, |f| f.0.display_list.cmds.len());
            self.history.finish(self.media.time, cmds);
        }
        self.pictures += u64::from(damage != Damage::None);
        damage
    }

    /// [`Document::update`]'s work, with the changes it takes in and its lists. Its laps charge each stage's time
    /// to `watch`; what comes after the last is the caller's to charge (paint's).
    pub(crate) fn update_with(&mut self, viewport: Viewport, work: &mut UpdateWork, watch: &mut Stopwatch) -> Damage {
        let environment = self.media_environment(viewport);
        // `env()`, `light-dark()` and `AccentColor` read the variables, the preferred color scheme and the accent.
        let environment_changed = self
            .index
            .as_ref()
            .is_some_and(|index| crate::style::environment_differs(&index.environment(), &environment));
        let media_changed = self
            .index
            .as_mut()
            .is_some_and(|index| index.update_media(&self.sheets, environment));
        if let Some(why) = self.starts_over(viewport, media_changed) {
            #[cfg(feature = "inspect")]
            {
                self.motion_captures.restyled = true;
            }
            self.history.path(PaintPath::Full, Some(why));
            self.current = Some(self.run(viewport, true, watch));
            return Damage::Full;
        }
        let (frame, _) = self.current.as_ref().expect("a live frame");
        let mut so_far = Progress {
            viewport,
            media_changed,
            resized: frame.viewport != viewport,
            spliced: false,
            transitioned: false,
            sampled: false,
            relayout: false,
            restyled: false,
            running: false,
            viewing: false,
            patchable: false,
            why: None,
            reshaped: false,
            reshape: None,
            unspliced: None,
            replaced: false,
        };
        if media_changed || (environment_changed && frame.styles.reads_environment) {
            work.roots.clear();
            work.roots.extend(
                self.tree
                    .children(self.tree.root())
                    .map(|node| RestyleRoot { node, deep: true }),
            );
        }
        self.mark_splices(work);
        self.restyle_roots(viewport, work);
        watch.lap(Stage::Style);
        so_far.spliced = !self.splices.is_empty();
        so_far.transitioned = self.animate_restyled(&so_far, work);
        watch.lap(Stage::Animate);
        let turned = self.find_unlaid(&mut so_far, work);
        let places = self.find_unpainted(&mut so_far, work);
        let followed = self.follow_scrolls(&so_far, work);
        self.input.page_moved |= so_far.relayout || !work.scrolled.is_empty();
        if so_far.relayout {
            self.lay_out(&mut so_far, &turned, places, work, watch);
        } else if !so_far.restyled
            && !followed
            && !self.selections.stale
            && (so_far.patchable || (work.scrolled.is_empty() && so_far.viewing == so_far.running))
            && let Some(damage) = self.paint_scrolls(&mut so_far, work, watch)
        {
            return damage;
        }
        self.highlight_texts(&mut so_far, work);
        work.nodes.extend_from_slice(&work.scrolled);
        if so_far.patchable
            && let Some(damage) = self.patch_paint(&mut so_far, work)
        {
            return damage;
        }
        self.repaint(&so_far)
    }

    /// Why the live frame can't be brought up to date, if it can't: everything's run again.
    fn starts_over(&self, viewport: Viewport, media_changed: bool) -> Option<Fallback> {
        let Some((frame, _)) = &self.current else {
            return Some(Fallback::FirstFrame);
        };
        if self.index.is_none() || self.restructured {
            return Some(Fallback::Restructured);
        }
        let resized = frame.viewport != viewport;
        (resized && frame.styles.viewport_dependent && !media_changed).then_some(Fallback::ViewportResized)
    }
}
