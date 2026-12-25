//! Building frames: a fresh one, or an update that repaints only what changed.

use super::*;

/// Lays a document out: with where its images are opaque, which a float's shape can be.
pub(super) fn layouter(images: &Arc<ShapeImages>) -> Layouter {
    let mut l = Layouter::default();
    l.set_opaque_rows(Arc::clone(images) as _);
    l
}

impl Document {
    /// Computes styles, lays out and paints, from scratch.
    pub fn frame(&mut self, viewport: Viewport) -> Frame {
        profiling::scope!("ruin frame");
        self.sync_selects();
        self.sync_areas();
        self.sync_scenes();
        self.sync_fits();
        let live = self.catch_up_animations();
        let mut frame = self.run(viewport, false, &mut Stopwatch::start(false)).0;
        // The first frame of a page never updated: its scroll buttons and markers show where it's scrolled too.
        if self.current.is_none() && (self.tree.has_beside() || self.carousels.any()) {
            self.carousels
                .styled(&self.tree, &frame.styles, self.tree.descendants(self.tree.root()));
            for _ in 0..carousel::PASSES {
                self.current = Some((frame, PaintIndex::default()));
                let changed = self.sync_carousels();
                frame = self.current.take().expect("the frame just put there").0;
                if !changed {
                    break;
                }
                frame = self.run(viewport, false, &mut Stopwatch::start(false)).0;
            }
        }
        // Cameras that keep something in view are placed for the size this layout gave their boxes.
        if self.fit_views(&frame.layout) {
            frame = self.run(viewport, false, &mut Stopwatch::start(false)).0;
        }
        if let Some((tracks, animating)) = live {
            (self.media.tracks, self.animating) = (tracks, animating);
        }
        frame
    }

    /// Where the clock was moved past the start or end of one of several animations of a property and there has been
    /// no update since, puts the tracks drawn now in place, and returns the live ones, which the next update still
    /// has to change.
    fn catch_up_animations(&mut self) -> Option<(Vec<Track>, animate::Animating)> {
        if !self.animating.overlap_due(self.media.time) {
            return None;
        }
        let (frame, _) = self.current.as_ref()?;
        let index = self.index.as_ref()?;
        let live = (self.media.tracks.clone(), self.animating.clone());
        self.animating.sync_overlaps(
            &mut self.media,
            &animate::Ctx {
                styles: &frame.styles,
                sheets: &self.sheets,
                index,
                tree: &self.tree,
                #[cfg(feature = "event-trace")]
                atoms: &self.atoms,
                #[cfg(feature = "event-trace")]
                frame: self.events.frame,
                viewport: (frame.viewport.width, frame.viewport.height),
                layout: &frame.layout,
            },
            &[],
            &mut Vec::new(),
        );
        Some(live)
    }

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
        self.finish_view_transition();
        self.sync_focus_domain();
        self.next_frame_events();
        self.next_frame_drops();
        self.sync_interests();
        self.sync_selects();
        self.sync_areas();
        self.sync_touch_tools();
        self.sync_scene_hover();
        self.sync_scenes();
        self.sync_fits();
        self.sync_bars();
        self.sync_skips(viewport, true);
        let mut damage = self.update_pass(viewport);
        // `@container` queries answer from the last layout: what's in a container whose answers it changed is
        // styled and laid out again. So is what it left out that's near the view, where the layout put it.
        for _ in 1..containers::PASSES {
            if !(self.sync_containers() | self.sync_skips(viewport, false) || self.reveal_skipped()) {
                break;
            }
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        // Scroll buttons and markers show where their scroll containers are, as this layout and scroll has them.
        for _ in 0..carousel::PASSES {
            if damage == Damage::None && !self.carousels.stale || !self.sync_carousels() {
                break;
            }
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        if self.place_view_transition() {
            self.update_pass(viewport);
            damage = Damage::Full;
        }
        self.tree.parts_shown();
        if self.sync_deferred_focus() | self.sync_navigation_focus() {
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        // Carets and on-screen keyboards go where the text and fields were laid out, an open select's list
        // under it, and labels pinned in 3D views where their points are seen: translates, painted by a second pass with nothing to restyle or lay out but a selection's
        // width.
        let marks = self.fields.placing() && self.place_marks();
        let pickers = self.selects.any_open() && self.place_pickers();
        let panels = self.any_panel_open() && self.place_panels();
        // What a finger selected has its handles where the carets and the scrolls just put its ends.
        let tools = self.placing_touch_tools() && self.place_touch_tools();
        // Scenes whose colors come from custom properties this frame's styles changed are drawn again, cameras that
        // keep something in view are placed for the size their boxes were laid out, and labels pinned in 3D views
        // go where their points are seen through them.
        let scenes = self.sync_scenes();
        let fits = self.sync_fits();
        let pins = self.place_pins();
        if marks || pickers || panels || tools || pins || scenes || fits {
            damage = self.joined(damage, Self::update_pass, viewport);
        }
        damage = self.joined(damage, Self::paint_page_bar, viewport);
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
        damage
    }

    /// Runs another `pass` of an update that changed `before` so far: what both changed.
    fn joined(&mut self, before: Damage, pass: fn(&mut Self, Viewport) -> Damage, viewport: Viewport) -> Damage {
        let after = pass(self, viewport);
        let now = self.current.as_ref().map_or(0, |f| f.0.display_list.cmds.len());
        field::join(before, after, now)
    }

    pub(crate) fn update_pass(&mut self, viewport: Viewport) -> Damage {
        profiling::scope!("ruin update pass");
        #[cfg(feature = "inspect")]
        {
            self.motion_captures.restyled = false;
        }
        let mut work = std::mem::take(&mut self.work);
        std::mem::swap(&mut self.restyle, &mut work.roots);
        self.restyle_at.clear();
        std::mem::swap(&mut self.texts_changed, &mut work.texts_changed);
        std::mem::swap(&mut self.svgs_changed, &mut work.svgs_changed);
        std::mem::swap(&mut self.scrolled, &mut work.scrolled);
        std::mem::swap(&mut self.translated, &mut work.translated);
        work.translated.sort_unstable();
        work.translated.dedup();
        std::mem::swap(&mut self.repainted, &mut work.repainted);
        work.repainted.sort_unstable();
        work.repainted.dedup();
        self.note_asked(&work);
        let mut watch = Stopwatch::start(self.timing.on || self.history.on);
        let damage = self.update_with(viewport, &mut work, &mut watch);
        // What an update does after its last lap is paint's.
        watch.lap(Stage::Paint);
        if self.timing.on {
            watch.add_to(&mut self.timing.last);
        }
        if self.history.on {
            watch.add_to(&mut self.history.pending.timings);
        }
        self.note_done(&work, &damage);
        self.skip.stale |= damage != Damage::None;
        work.clear();
        self.work = work;
        #[cfg(feature = "inspect")]
        self.sync_motion_captures(viewport);
        damage
    }

    /// [`Document::update`]'s work, with the changes it takes in and its lists. Its laps charge each stage's time
    /// to `watch`; what comes after the last is the caller's to charge (paint's).
    pub(crate) fn update_with(&mut self, viewport: Viewport, work: &mut UpdateWork, watch: &mut Stopwatch) -> Damage {
        let UpdateWork {
            roots,
            texts_changed,
            svgs_changed,
            scrolled,
            translated,
            repainted,
            moved,
            nodes,
            recolored,
            only_moved,
            texts,
            changes,
            path,
            entering,
            tied: _,
        } = work;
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
        let Some((frame, paint_index)) = self
            .current
            .as_mut()
            .filter(|_| self.index.is_some() && !self.restructured)
        else {
            #[cfg(feature = "inspect")]
            {
                self.motion_captures.restyled = true;
            }
            let why = if self.current.is_none() {
                Fallback::FirstFrame
            } else {
                Fallback::Restructured
            };
            self.history.path(PaintPath::Full, Some(why));
            self.current = Some(self.run(viewport, true, watch));
            return Damage::Full;
        };
        let resized = frame.viewport != viewport;
        if resized && frame.styles.viewport_dependent && !media_changed {
            #[cfg(feature = "inspect")]
            {
                self.motion_captures.restyled = true;
            }
            self.history.path(PaintPath::Full, Some(Fallback::ViewportResized));
            self.current = Some(self.run(viewport, true, watch));
            return Damage::Full;
        }
        if media_changed || (environment_changed && frame.styles.reads_environment) {
            roots.clear();
            roots.extend(
                self.tree
                    .children(self.tree.root())
                    .map(|node| RestyleRoot { node, deep: true }),
            );
        }
        // What was added or moved is styled whole. When a selector tests where a child is among its siblings, so
        // are the elements it was added to if one tests it of an ancestor; if selectors test it only of the
        // element they style, each child of theirs is matched again, and its subtree restyled as its style says.
        let spliced = !self.splices.is_empty();
        if spliced {
            let index = self.index.as_ref().expect("the rule index");
            let positional = index.positional() || frame.styles.tree_counting;
            let deep = index.positional_ancestors();
            let parents: &[NodeId] = if positional && deep { &self.splices.parents } else { &[] };
            for &node in self.splices.inserted.iter().chain(&self.splices.moved).chain(parents) {
                if node == self.tree.root() {
                    // A fragment can have several root elements. The document node itself is not styled,
                    // so dependency invalidation must start at its element children.
                    roots.extend(
                        self.tree
                            .children(node)
                            .filter(|&n| self.tree.element(n).is_some())
                            .map(|node| RestyleRoot { node, deep: true }),
                    );
                    continue;
                }
                if self.tree.element(node).is_none() {
                    continue;
                }
                match roots.iter_mut().find(|r| r.node == node) {
                    Some(r) => r.deep = true,
                    None => roots.push(RestyleRoot { node, deep: true }),
                }
            }
            // A `:has()` above what changed can find something else now.
            for &p in &self.splices.parents {
                index.restyle_has_children(&self.tree, p, |node, deep| {
                    match roots.iter_mut().find(|r| r.node == node) {
                        Some(r) => r.deep |= deep,
                        None => roots.push(RestyleRoot { node, deep }),
                    }
                });
            }
            self.splices.inserted.sort_unstable();
            if positional && !deep {
                for &p in &self.splices.parents {
                    if self.tree.get(p).is_none() {
                        continue;
                    }
                    for node in self.tree.children(p) {
                        // What was added is styled whole already; anything else in twice is only styled twice.
                        if self.tree.element(node).is_some() && self.splices.inserted.binary_search(&node).is_err() {
                            roots.push(RestyleRoot { node, deep: false });
                        }
                    }
                }
            }
        }
        // Custom properties' transitions and animations at the clock's time: the elements whose samples changed are
        // restyled with them first, which is no change of style for transitions to start from.
        if !self.media.properties.is_empty()
            || !self.animating.custom().is_empty()
            || !frame.styles.custom_samples.is_empty()
            || !self.input.touch.at_rest()
        {
            let samples = property::samples(&self.media, &self.animating, &self.input.touch);
            let resampled = property::changed(&frame.styles.custom_samples, &samples, &self.tree);
            frame.styles.custom_samples = samples;
            property::Restyle {
                tree: &mut self.tree,
                atoms: &mut self.atoms,
                sheets: &self.sheets,
                index: self.index.as_ref().expect("the rule index"),
                page: self.page,
                viewport: (viewport.width, viewport.height),
                context: &mut self.generated_context,
                media: &self.media,
                engine: &mut self.engine,
            }
            .run(
                &mut frame.styles,
                &resampled,
                &mut frame.diagnostics,
                changes,
                Some((&mut self.splices, &mut *texts_changed, spliced)),
            );
        }
        if !roots.is_empty() {
            #[cfg(feature = "inspect")]
            {
                self.motion_captures.restyled = true;
            }
            profiling::scope!("ruin restyle", &format!("{} roots", roots.len()));
            frame.styles.leaving = true;
            crate::style::restyle_into(
                CascadeInput {
                    tree: &self.tree,
                    atoms: &mut self.atoms,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    source: self.page,
                    viewport: (viewport.width, viewport.height),
                    fonts: Some(&mut |s| self.engine.font_units(s)),
                },
                &mut frame.styles,
                roots,
                &mut frame.diagnostics,
                changes,
            );
            frame.styles.leaving = false;
        }
        // Generated boxes follow their elements' new styles; one made or taken away is a splice.
        if !frame.styles.generated.is_empty()
            || self.tree.has_generated()
            || self.tree.has_beside()
            || !self.generated_context.is_idle()
        {
            let restyled: Vec<NodeId> = changes.iter().map(|c| c.node).collect();
            generated::sync(
                &mut self.tree,
                &mut self.atoms,
                &mut frame.styles,
                &restyled,
                Some(generated::Changed {
                    splices: &mut self.splices,
                    changes,
                    texts: texts_changed,
                }),
                &mut self.generated_context,
                spliced,
                &self.media,
            );
        } else {
            self.generated_context.clear();
        }
        watch.lap(Stage::Style);
        let spliced = !self.splices.is_empty();
        if !self.splices.removed.is_empty() {
            self.animating.retain(
                &self.media,
                &self.tree,
                #[cfg(feature = "event-trace")]
                (&self.atoms, self.events.frame),
            );
            self.media.tracks.retain(|t| self.tree.get(t.node).is_some());
            self.media.ramps.retain(|r| self.tree.get(r.node).is_some());
        }
        // Keyframe animations start, change or stop with the styles, and end with the clock; so do transitions.
        // The boxes whose drawing that changes (painted or not, in a layer or not) are painted again.
        let mut media_nodes: Vec<NodeId> = if media_changed {
            self.tree
                .descendants(self.tree.root())
                .chain(
                    self.tree
                        .generated_owners()
                        .flat_map(|n| self.tree.generated(n).into_iter().flatten()),
                )
                .chain(self.tree.scroll_parts())
                .collect()
        } else {
            Vec::new()
        };
        media_nodes.sort_unstable();
        media_nodes.dedup();
        // Of the boxes translated, or moved by a transform animation paint follows, those that only moved, unless
        // something else changes them too (see below): what animations and transitions repaint goes with them.
        // (Those whose text stroke's width animates draw their text again: few, and those of most pages none.)
        let strokes = self
            .media
            .tracks
            .iter()
            .any(|t| t.property == Animatable::TextStrokeWidth);
        only_moved.extend(
            translated
                .iter()
                .filter(|&&n| !strokes || self.media.track(n, Animatable::TextStrokeWidth).is_none()),
        );
        let mut animated = (media_changed || !changes.is_empty() || !self.animating.idle(&self.media))
            && self.animating.sync(
                &mut self.media,
                &animate::Ctx {
                    styles: &frame.styles,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    tree: &self.tree,
                    #[cfg(feature = "event-trace")]
                    atoms: &self.atoms,
                    #[cfg(feature = "event-trace")]
                    frame: self.events.frame,
                    viewport: (viewport.width, viewport.height),
                    layout: &frame.layout,
                },
                changes
                    .iter()
                    .filter(|_| !media_changed)
                    .map(|c| c.node)
                    .chain(media_nodes)
                    .chain(self.splices.removed.iter().copied()),
                translated,
            );
        // Scroll-driven animations of what scrolled move with it, without a restyle.
        if !scrolled.is_empty() {
            animated |= self.animating.follow(
                &mut self.media,
                &animate::Ctx {
                    styles: &frame.styles,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    tree: &self.tree,
                    #[cfg(feature = "event-trace")]
                    atoms: &self.atoms,
                    #[cfg(feature = "event-trace")]
                    frame: self.events.frame,
                    viewport: (viewport.width, viewport.height),
                    layout: &frame.layout,
                },
                Some(scrolled.as_slice()),
                translated,
            );
        }
        // Transitions of registered custom properties start from what restyled elements were; with them and the
        // keyframe animations just started, the elements whose samples changed are restyled again.
        let registry = self.index.as_ref().expect("the rule index").registry().clone();
        if !frame.styles.transition_from.is_empty() || !self.media.properties.is_empty() {
            property::transition(
                &mut self.media,
                &registry,
                &self.tree,
                &frame.styles,
                (viewport.width, viewport.height),
                &frame.styles.transition_from,
            );
        }
        if !self.media.properties.is_empty()
            || !self.animating.custom().is_empty()
            || !frame.styles.custom_samples.is_empty()
            || !self.input.touch.at_rest()
        {
            let samples = property::samples(&self.media, &self.animating, &self.input.touch);
            let resampled = property::changed(&frame.styles.custom_samples, &samples, &self.tree);
            frame.styles.custom_samples = samples;
            if !resampled.is_empty() {
                let before = changes.len();
                let spliced = !self.splices.is_empty();
                property::Restyle {
                    tree: &mut self.tree,
                    atoms: &mut self.atoms,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    page: self.page,
                    viewport: (viewport.width, viewport.height),
                    context: &mut self.generated_context,
                    media: &self.media,
                    engine: &mut self.engine,
                }
                .run(
                    &mut frame.styles,
                    &resampled,
                    &mut frame.diagnostics,
                    changes,
                    Some((&mut self.splices, &mut *texts_changed, spliced)),
                );
                animated |= self.animating.sync(
                    &mut self.media,
                    &animate::Ctx {
                        styles: &frame.styles,
                        sheets: &self.sheets,
                        index: self.index.as_ref().expect("the rule index"),
                        tree: &self.tree,
                        #[cfg(feature = "event-trace")]
                        atoms: &self.atoms,
                        #[cfg(feature = "event-trace")]
                        frame: self.events.frame,
                        viewport: (viewport.width, viewport.height),
                        layout: &frame.layout,
                    },
                    changes[before..].iter().map(|c| c.node),
                    translated,
                );
            }
        }
        let mut from = std::mem::take(&mut frame.styles.transition_from);
        let transitioned = animated
            | (!from.is_empty() || !self.media.tracks.is_empty() || !self.media.ramps.is_empty())
            && transition(
                &mut self.media,
                TransitionCtx {
                    tree: &self.tree,
                    styles: &frame.styles,
                    layout: &frame.layout,
                    viewport: (viewport.width, viewport.height),
                    registry: &registry,
                },
                &mut from,
                !changes.is_empty(),
                translated,
                entering,
            );
        frame.styles.transition_from = from;
        watch.lap(Stage::Animate);
        // A restyled box may clip what it didn't: what scrolled containers' content reaches is measured again.
        if !changes.is_empty() {
            self.extents.clear();
            self.extents_stale = true;
        }
        // What layout has to take in: styles that change it (or that appeared or went away), and text; but for
        // what was added, which is laid out from its new styles and text.
        moved.extend(changes.iter().filter(|c| c.layout).map(|c| c.node));
        // An `img` whose `image-orientation` changed may have turned its image's natural size.
        if !self.media.images.is_empty() {
            for c in changes.iter().filter(|c| c.layout) {
                if let Some(image) = self.media.images.get(&c.node) {
                    let size = natural_size(&frame.styles, c.node, image);
                    frame.styles.natural_sizes.insert(c.node, size);
                }
            }
        }
        moved.append(texts_changed);
        // Layout transitions and animations move their boxes with the clock: the elements whose sampled values
        // changed (or whose tracks started or ended) are laid out and painted again, as restyled ones are.
        let sampled = moved.len();
        frame
            .styles
            .layout_samples
            .resample(&self.media.tracks, self.media.time, moved);
        if moved.len() > sampled {
            let (tree, styles) = (&self.tree, &frame.styles);
            let animated: Vec<NodeId> = moved
                .drain(sampled..)
                .filter(|&n| tree.get(n).is_some() && styles.get(n).is_some())
                .collect();
            moved.extend_from_slice(&animated);
            nodes.extend_from_slice(&animated);
        }
        if spliced && !self.splices.inserted.is_empty() {
            let (tree, inserted) = (&self.tree, &self.splices.inserted);
            // Siblings are in what was added or not alike: the answer for the last one's parent is kept.
            let mut last: Option<(NodeId, bool)> = None;
            moved.retain(|&n| {
                if inserted.binary_search(&n).is_ok() {
                    return false;
                }
                let Some(p) = tree.get(n).and_then(|n| n.parent()) else {
                    return true;
                };
                let added = match last {
                    Some((q, added)) if q == p => added,
                    _ => {
                        let added = std::iter::once(p)
                            .chain(tree.ancestors(p))
                            .any(|a| inserted.binary_search(&a).is_ok());
                        last = Some((p, added));
                        added
                    }
                };
                !added
            });
        }
        // What's in content left out isn't laid out, and boxes whose content is left out now, or put back, are made
        // again.
        let mut turned = std::mem::take(&mut self.skip.turned);
        skip::turn(&self.tree, frame, &self.layouter, moved, &mut turned);
        let relayout = resized || spliced || !moved.is_empty() || !turned.is_empty();
        let size = (viewport.width, viewport.height);
        // What paint has to redo: the restyled elements, and what moved.
        nodes.extend(changes.iter().map(|c| c.node));
        self.carousels
            .styled(&self.tree, &frame.styles, changes.iter().map(|c| c.node));
        self.looks
            .sync(&self.tree, &frame.styles, changes.iter().map(|c| c.node));
        // Boxes with a transition of `layout` go to where a change puts them from where they are.
        let restyled = changes.iter().map(|c| c.node);
        self.gliders.sync(&self.tree, &frame.styles, restyled);
        let places =
            (relayout && !resized && (spliced || sampled > 0)).then(|| self.gliders.places(&frame.layout, &self.media));
        // What's drawn in an svg is painted with the svg's box (in a document with one).
        if self.has_svg
            && let Some(svg) = self.atoms.get("svg")
        {
            svg_roots(&self.tree, svg, nodes, path, svgs_changed);
            // What reads from an svg (a use, a clip path, a gradient) is repainted when any svg changes.
            let readers = paint_index.readers();
            if !readers.is_empty()
                && svgs_changed
                    .iter()
                    .any(|&n| self.tree.element(n).is_some_and(|e| e.tag == svg))
            {
                nodes.extend_from_slice(readers);
            }
        }
        // Moved boxes are repainted as restyled ones are.
        let restyled = !changes.is_empty()
            || !svgs_changed.is_empty()
            || !translated.is_empty()
            || !repainted.is_empty()
            || transitioned;
        // Boxes restyled in their colors alone, laid out where they were, are recolored in place (paint tells apart
        // those a translate or a transition moved, which may give them a transform).
        if !relayout && svgs_changed.is_empty() && scrolled.is_empty() {
            recolored.extend(
                changes
                    .iter()
                    .filter(|c| c.recolor && repainted.binary_search(&c.node).is_err())
                    .map(|c| c.node),
            );
            recolored.sort_unstable();
        }
        discrete::repaint_widths(
            &self.tree,
            &frame.styles,
            &self.media,
            &frame.display_list.tracks,
            translated,
            nodes,
        );
        nodes.append(translated);
        nodes.append(repainted);
        // A view transition draws the page's boxes elsewhere than they're laid out, which a patch follows only while
        // they stay where they are.
        let viewing = self.media.view_transition.is_some();
        let mut patchable = !viewing || !relayout;
        // Why the list is built again, if it is.
        let mut why = (!patchable).then_some(Fallback::ViewTransition);
        // Whether the list took the layout's new shape in a splice, and what it did to the list, for a renderer to
        // splice in too (`None` when it can't: a layer came or went).
        let mut reshaped = false;
        let mut reshape = None;
        // The element the reshape's splice was for, when a renderer can't take it.
        let mut unspliced = None;
        // Whether the layout was made again rather than changed in place.
        let mut replaced = false;
        // Scrolling moves the anchored boxes whose anchors scroll, and may show or hide them.
        let followed = !relayout
            && !scrolled.is_empty()
            && !self.movers.anchored.is_empty()
            && anchored::follow(
                &self.movers,
                self.page_scroll,
                &self.looks.placed,
                &frame.layout,
                &mut self.media,
                nodes,
                only_moved,
            );
        if relayout {
            self.scroll_ranges.clear();
            // What's in view stays there, whatever becomes of what's above it.
            let (page, turns) = (self.page_scroll.1, !turned.is_empty());
            self.anchoring
                .find(&self.tree, frame, &self.media, page, changes, turns);
            frame.viewport = viewport;
            // Structure edits are spliced into the layout tree (or it's built again).
            if spliced || !turned.is_empty() {
                let splice = crate::layout::Splice {
                    parents: &self.splices.parents,
                    removed: &self.splices.removed,
                    turned: &turned,
                };
                self.layouter.splice(
                    &self.tree,
                    &self.atoms,
                    &frame.styles,
                    &mut self.engine,
                    viewport,
                    splice,
                    &mut frame.layout,
                );
                self.splices.clear();
            }
            // Texts that move nothing are laid out again in place; anything else makes a new layout, compared
            // with the old for what moved.
            let boxes = nodes.len();
            let made = self.layouter.update(
                &self.tree,
                &self.atoms,
                &frame.styles,
                &mut self.engine,
                viewport,
                moved,
                &mut frame.layout,
                nodes,
                texts,
            );
            // Text of another wording where nothing moves is patched during a view transition too.
            if viewing && made.is_none() && nodes.len() == boxes && !resized && !spliced {
                (patchable, why) = (true, None);
            }
            match made {
                Some(layout) => {
                    replaced = true;
                    let old = std::mem::replace(&mut frame.layout, layout);
                    enter(&mut self.media, &frame.styles, &frame.layout, size, entering);
                    let (restyled, laid_out) = (nodes.len(), texts.len());
                    patchable = !viewing && layout_moves(&old, &frame.layout, paint_index, &frame.styles, nodes, texts);
                    if !patchable {
                        nodes.truncate(restyled);
                        texts.truncate(laid_out);
                    }
                    let (input, page) = (&mut self.input, &mut self.page_scroll);
                    nodes.extend(
                        self.anchoring
                            .hold(&frame.layout, &mut self.media, input, page, viewport.height),
                    );
                    clamp_scrolls(
                        &self.tree,
                        &frame.styles,
                        &frame.layout,
                        &mut self.media,
                        nodes,
                        &mut self.scroll_ranges,
                        &mut self.extents,
                        true,
                        None,
                    );
                    self.extents_stale = false;
                    (self.gliders).start(places, &mut self.media, &frame.styles, &frame.layout, nodes);
                    // Rows added to a scroll container or taken out of it, and children added to or taken out of
                    // other boxes, are spliced into the list, with where they went, and what moved patched after.
                    if !patchable && !viewing {
                        watch.lap(Stage::Layout);
                        reshaped = crate::paint::splice(
                            &mut frame.display_list,
                            paint_index,
                            &old,
                            nodes,
                            texts,
                            &self.tree,
                            &self.atoms,
                            &frame.styles,
                            &frame.layout,
                            &mut self.engine,
                            size,
                            &self.media,
                        );
                        patchable = reshaped;
                        if reshaped {
                            reshape = paint_index.take_splice(Vec::new());
                            unspliced = paint_index.take_unspliced();
                        } else {
                            why = paint_index.take_fallback();
                        }
                        watch.lap(Stage::Paint);
                    }
                    // Those faded by other boxes than they were, though drawn where they were.
                    nodes.extend(
                        old.faded_otherwise(&frame.layout)
                            .filter(|&n| self.tree.get(n).is_some()),
                    );
                    self.layouter.recycle(old);
                }
                // Boxes or texts laid out again in place: how far what they're in scrolls may have changed.
                None if (nodes.len() > boxes || !texts.is_empty())
                    && (self.extents_stale || !self.extents.is_empty() || self.anchoring.any()) =>
                {
                    let (input, page) = (&mut self.input, &mut self.page_scroll);
                    let held = self
                        .anchoring
                        .hold(&frame.layout, &mut self.media, input, page, viewport.height);
                    clamp_scrolls(
                        &self.tree,
                        &frame.styles,
                        &frame.layout,
                        &mut self.media,
                        nodes,
                        &mut self.scroll_ranges,
                        &mut self.extents,
                        self.extents_stale,
                        Some((boxes, texts.as_slice())),
                    );
                    nodes.extend(held);
                    self.extents_stale = false;
                    (self.gliders).start(places, &mut self.media, &frame.styles, &frame.layout, nodes);
                }
                None => (self.gliders).start(places, &mut self.media, &frame.styles, &frame.layout, nodes),
            }
            watch.lap(Stage::Layout);
            // Transform animations of percentages of boxes that changed size are worked out again, and
            // scroll-driven ones follow their timelines as this layout has them.
            let cx = animate::Ctx {
                styles: &frame.styles,
                sheets: &self.sheets,
                index: self.index.as_ref().expect("the rule index"),
                tree: &self.tree,
                #[cfg(feature = "event-trace")]
                atoms: &self.atoms,
                #[cfg(feature = "event-trace")]
                frame: self.events.frame,
                viewport: (viewport.width, viewport.height),
                layout: &frame.layout,
            };
            self.animating.resize(&mut self.media, &cx, nodes);
            self.animating.follow(&mut self.media, &cx, None, nodes);
            // Anchored boxes are placed again: where they follow their anchors to, and whether they show.
            self.movers.read(&self.layouter);
            if !self.movers.is_empty() || !self.media.follow.is_empty() || !self.media.hidden.is_empty() {
                anchored::follow(
                    &self.movers,
                    self.page_scroll,
                    &self.looks.placed,
                    &frame.layout,
                    &mut self.media,
                    nodes,
                    only_moved,
                );
            }
            watch.lap(Stage::Animate);
        } else if !restyled && !followed && !self.selections.stale && (patchable || scrolled.is_empty()) {
            if scrolled.is_empty() {
                self.history.path(PaintPath::None, None);
                return Damage::None;
            }
            watch.lap(Stage::Layout);
            // Scrolling alone rewrites each scroll container's transform.
            if let Some(ranges) = crate::paint::scroll(
                &mut frame.display_list,
                paint_index,
                &frame.layout,
                &frame.styles,
                &self.media,
                scrolled,
            ) {
                self.history.path(PaintPath::Scroll, None);
                return if ranges.is_empty() {
                    Damage::None
                } else {
                    Damage::Paint(ranges)
                };
            }
            let scroll_why = paint_index.take_fallback();
            // Into a chunk that draws other children: those that left go and those that came are drawn, and then
            // the content moves; a list that took other children is new whatever finishes it.
            reshaped = crate::paint::slide(
                &mut frame.display_list,
                paint_index,
                scrolled,
                &self.tree,
                &self.atoms,
                &frame.styles,
                &frame.layout,
                &mut self.engine,
                size,
                &self.media,
            );
            if reshaped
                && let Some(ranges) = crate::paint::scroll(
                    &mut frame.display_list,
                    paint_index,
                    &frame.layout,
                    &frame.styles,
                    &self.media,
                    scrolled,
                )
            {
                return match paint_index.take_splice(ranges) {
                    Some(edit) => {
                        self.history.path(PaintPath::Splice, scroll_why);
                        Damage::Splice(edit)
                    }
                    None => {
                        let at = paint_index.take_unspliced();
                        self.history
                            .path_for(PaintPath::Reshape, Some(Fallback::LayerSpliced), at);
                        Damage::Full
                    }
                };
            }
            why = paint_index.take_fallback().or(scroll_why);
        }
        // Highlighted text is where it's laid out now: the texts whose highlights changed are drawn
        // again, and every text when the layout was made again (their indices may have moved).
        // Restyled, they may be drawn another way.
        let lit = self.selections.any()
            || !self.fields.lit.is_empty()
            || !self.marks.is_empty()
            || !self.media.highlights.is_empty();
        if self.selections.stale || (lit && (relayout || restyled)) {
            self.selections.stale = false;
            let now = highlight::highlights(
                &self.selections,
                &self.fields.lit,
                &self.marks,
                &self.tree,
                &frame.layout,
                &frame.styles,
            );
            let changed = highlight::replace(now, &mut self.media.highlights, texts);
            if replaced && (changed || !self.media.highlights.is_empty()) {
                patchable = false;
                why = Some(Fallback::HighlightsMoved);
            }
        }
        nodes.extend_from_slice(scrolled);
        if patchable {
            nodes.sort_unstable();
            // A translated box nothing else changed only moved: just its transform is rewritten.
            only_moved.retain(|n| {
                let at = nodes.partition_point(|x| x < n);
                nodes.get(at + 1) != Some(n)
            });
            nodes.dedup();
            // Boxes that only draw something else in their content box (an animation's next frame, an svg's
            // drawing), unless they're repainted whole anyway. One that only moved has just its transform
            // rewritten, so its content is drawn again too (a `lottie` in a box a transform animation moves).
            svgs_changed.sort_unstable();
            svgs_changed.dedup();
            svgs_changed.retain(|n| nodes.binary_search(n).is_err() || only_moved.binary_search(n).is_ok());
            let canvas = frame.display_list.canvas;
            if let Some(ranges) = crate::paint::patch(
                &mut frame.display_list,
                paint_index,
                nodes,
                recolored,
                only_moved,
                svgs_changed,
                texts,
                &self.tree,
                &self.atoms,
                &frame.styles,
                &frame.layout,
                &mut self.engine,
                size,
                &self.media,
            ) {
                if reshaped {
                    // The splice, then what the patch changed in place or spliced after it: one splice to a
                    // renderer, unless either can't be spliced in (a layer came or went) or the canvas changed.
                    let mut edit = match reshape {
                        Some(edit) if frame.display_list.canvas == canvas => edit,
                        edit => {
                            let why = match edit {
                                Some(_) => Fallback::CanvasColorChanged,
                                None => Fallback::LayerSpliced,
                            };
                            if let Some(edit) = edit {
                                paint_index.give_back_splice(edit);
                            }
                            if let Some(edit) = paint_index.take_splice(ranges) {
                                paint_index.give_back_splice(edit);
                            }
                            let at = unspliced.or(paint_index.take_unspliced());
                            let at = at.filter(|_| why == Fallback::LayerSpliced);
                            self.history.path_for(PaintPath::Reshape, Some(why), at);
                            return Damage::Full;
                        }
                    };
                    if !paint_index.spliced() {
                        edit.change(&ranges);
                        paint_index.give_back(ranges);
                        self.history.path(PaintPath::Splice, None);
                        return Damage::Splice(edit);
                    }
                    return match paint_index.take_splice(ranges) {
                        Some(next) => {
                            edit.then(&next, frame.display_list.cmds.len());
                            paint_index.give_back_splice(next);
                            self.history.path(PaintPath::Splice, None);
                            Damage::Splice(edit)
                        }
                        None => {
                            paint_index.give_back_splice(edit);
                            let at = paint_index.take_unspliced();
                            self.history
                                .path_for(PaintPath::Reshape, Some(Fallback::LayerSpliced), at);
                            Damage::Full
                        }
                    };
                }
                // A box's decor that took more commands or fewer (a background that shows on hover) was spliced.
                if paint_index.spliced() {
                    return match paint_index.take_splice(ranges) {
                        Some(edit) => {
                            self.history.path(PaintPath::Splice, None);
                            Damage::Splice(edit)
                        }
                        None => {
                            let at = paint_index.take_unspliced();
                            self.history
                                .path_for(PaintPath::Reshape, Some(Fallback::LayerSpliced), at);
                            Damage::Full
                        }
                    };
                }
                // A canvas color that changed alone is a patch of no commands.
                return if ranges.is_empty() && frame.display_list.canvas == canvas {
                    self.history.path(PaintPath::None, None);
                    Damage::None
                } else {
                    self.history.path(PaintPath::Patch, None);
                    Damage::Paint(ranges)
                };
            }
            why = paint_index.take_fallback().or(why);
        }
        crate::paint::rebuild(
            &mut frame.display_list,
            paint_index,
            &self.tree,
            &self.atoms,
            &frame.styles,
            &frame.layout,
            &mut self.engine,
            size,
            &self.media,
        );
        self.history.path(PaintPath::Rebuild, why);
        Damage::Full
    }

    /// The live frame, as of the last [`Document::update`].
    pub fn current(&self) -> Option<&Frame> {
        self.current.as_ref().map(|c| &c.0)
    }

    /// The live frame with the text engine, for a renderer to draw the frame's display list (rasterizing new
    /// glyphs with the engine) without copying it.
    pub fn current_with_engine(&mut self) -> Option<(&Frame, &mut TextEngine)> {
        Some((&self.current.as_ref()?.0, &mut self.engine))
    }
}

impl Document {
    /// Records that `node` must be restyled at the next update, with its whole subtree when selectors test any
    /// of `features` from an ancestor's position.
    pub(crate) fn restyle_from(&mut self, node: NodeId, features: &[Feature]) {
        // A scroll button, a marker or their group is styled with the element it's of, by that element's rules.
        if let Some(owner) = self.tree.scroll_part_of(node) {
            self.queue_restyle(owner, false);
            return;
        }
        if let Some(&f) = features.first() {
            self.history.cause(node, f.into());
        }
        let deep = self
            .index
            .as_ref()
            .is_some_and(|i| features.iter().any(|&f| i.affects_descendants(f)));
        let mut siblings = crate::style::cascade::SiblingRestyle::default();
        if let Some(index) = &self.index {
            for &feature in features {
                siblings.include(index.affects_siblings(feature));
            }
        }
        self.queue_restyle(node, deep);
        // What a `:has()` above (or before) it finds can change too.
        if let Some(index) = &self.index {
            let mut anchors = Vec::new();
            index.restyle_has(&self.tree, node, features, |n, deep| anchors.push((n, deep)));
            for (n, deep) in anchors {
                self.queue_restyle(n, deep);
            }
        }
        for (forward, mut left) in [(true, siblings.following), (false, siblings.preceding)] {
            let next = |tree: &Tree, node| {
                if forward {
                    tree.node(node).next_sibling()
                } else {
                    tree.node(node).prev_sibling()
                }
            };
            let mut cur = next(&self.tree, node);
            while left > 0 {
                let Some(n) = cur else { break };
                cur = next(&self.tree, n);
                if self.tree.element(n).is_some() {
                    self.queue_restyle(n, siblings.deep);
                    left -= 1;
                }
            }
        }
    }

    /// Whether the next update has styles to compute: something restyled, added or moved since the last.
    pub(crate) fn style_pending(&self) -> bool {
        !self.restyle.is_empty() || !self.splices.is_empty() || self.restructured || self.index.is_none()
    }

    pub(crate) fn queue_restyle(&mut self, node: NodeId, deep: bool) {
        match self.restyle_at.get(&node) {
            Some(&at) => self.restyle[at as usize].deep |= deep,
            None => {
                self.restyle_at.insert(node, self.restyle.len() as u32);
                self.restyle.push(RestyleRoot { node, deep });
            }
        }
    }

    /// Computes styles, lays out and paints, from scratch.
    /// Runs the whole pipeline. `live` keeps its layout tree for updates; otherwise it's built aside.
    pub(crate) fn run(&mut self, viewport: Viewport, live: bool, watch: &mut Stopwatch) -> (Frame, PaintIndex) {
        profiling::scope!("ruin full update");
        if live {
            self.restructured = false;
            self.splices.clear();
        }
        self.restyle.clear();
        self.restyle_at.clear();
        self.texts_changed.clear();
        self.svgs_changed.clear();
        let skipped = self.skip_anew(viewport);
        let environment = self.media_environment(viewport);
        let sheets = &self.sheets;
        // A fresh frame at another viewport must not replace the live frame's rule index.
        let mut aside_index;
        let index = if live {
            let index = self.index.get_or_insert_with(|| RuleIndex::new(sheets, environment));
            index.update_media(sheets, environment);
            index
        } else {
            aside_index = RuleIndex::new(sheets, environment);
            &mut aside_index
        };
        index.set_registered(sheets, self.registered.clone());
        let mut aside = layouter(&self.shape_images);
        aside.set_scrollbar_width(self.layouter.scrollbar_width());
        aside.set_layouts(self.layouter.layouts().clone());
        // Custom properties' transitions and animations at the clock's time, live or fresh.
        let samples = property::samples(&self.media, &self.animating, &self.input.touch);
        // `@container` queries answer from the last layout: until a layout leaves every container answering as the
        // styles it was made with assumed, what's in a container whose answers changed is styled and laid out again.
        let mut passes = 0;
        let (mut styles, mut layout, mut diagnostics) = loop {
            passes += 1;
            let mut diagnostics = Vec::new();
            let mut styles = {
                profiling::scope!("ruin style");
                crate::style::compute_sampled(
                    CascadeInput {
                        tree: &self.tree,
                        atoms: &mut self.atoms,
                        sheets,
                        index,
                        source: self.page,
                        viewport: (viewport.width, viewport.height),
                        fonts: Some(&mut |s| self.engine.font_units(s)),
                    },
                    samples.clone(),
                    &mut diagnostics,
                )
            };
            let owners: Vec<NodeId> = (self.tree.generated_owners())
                .chain(self.tree.beside_owners())
                .chain(self.tree.scroll_markers().map(|(n, _)| n))
                .collect();
            let mut quotes = generated::ContextState::default();
            generated::sync(
                &mut self.tree,
                &mut self.atoms,
                &mut styles,
                &owners,
                None,
                &mut quotes,
                true,
                &self.media,
            );
            if live {
                self.generated_context = quotes;
            }
            watch.lap(Stage::Style);
            if live {
                self.animating.retain(
                    &self.media,
                    &self.tree,
                    #[cfg(feature = "event-trace")]
                    (&self.atoms, self.events.frame),
                );
                self.media.tracks.retain(|t| self.tree.get(t.node).is_some());
                self.media.ramps.retain(|r| self.tree.get(r.node).is_some());
            }
            let sizes: Vec<_> = (self.media.images.iter())
                .map(|(&n, image)| (n, natural_size(&styles, n, image)))
                .collect();
            styles.natural_sizes.extend(sizes);
            if live {
                self.scrolled.clear();
                self.translated.clear();
                self.repainted.clear();
                self.scroll_ranges.clear();
            }
            // Running layout transitions and animations are laid out at the clock's time, live or fresh.
            styles
                .layout_samples
                .resample(&self.media.tracks, self.media.time, &mut Vec::new());
            let layouter = if live { &mut self.layouter } else { &mut aside };
            watch.lap(Stage::Animate);
            styles.skips = skipped.skips.clone();
            let mut layout = layouter.layout(&self.tree, &self.atoms, &styles, &mut self.engine, viewport, None);
            // What it left out that's near the view, where it put it, is shown too.
            for _ in 1..containers::PASSES {
                if !skipped.show_more(&self.tree, &mut styles, &layout, &self.media, viewport) {
                    break;
                }
                layout = layouter.layout(&self.tree, &self.atoms, &styles, &mut self.engine, viewport, None);
            }
            let units = styles.container_units;
            if !(index.container_queries() || units) || passes >= containers::PASSES {
                break (styles, layout, diagnostics);
            }
            let next = containers::of(&styles, &layout);
            if !index.set_containers(sheets, next, units, &mut Vec::new()) {
                break (styles, layout, diagnostics);
            }
        };
        watch.lap(Stage::Layout);
        // Every element's animations, those already running going on as they were (a transform's percentages of
        // the boxes just laid out).
        if live {
            let tree = &self.tree;
            let mut nodes: Vec<NodeId> = tree
                .descendants(tree.root())
                .chain(
                    tree.generated_owners()
                        .flat_map(|n| tree.generated(n).into_iter().flatten()),
                )
                .chain(tree.scroll_parts())
                .filter(|&n| styles.get(n).is_some())
                .collect();
            nodes.extend(
                self.media
                    .tracks
                    .iter()
                    .filter(|t| t.animation.is_some())
                    .map(|t| t.node),
            );
            nodes.sort_unstable();
            nodes.dedup();
            let registry = self.index.as_ref().expect("the rule index").registry().clone();
            let cx = animate::Ctx {
                styles: &styles,
                sheets: &self.sheets,
                index: self.index.as_ref().expect("the rule index"),
                tree,
                #[cfg(feature = "event-trace")]
                atoms: &self.atoms,
                #[cfg(feature = "event-trace")]
                frame: self.events.frame,
                viewport: (viewport.width, viewport.height),
                layout: &layout,
            };
            self.animating
                .sync(&mut self.media, &cx, nodes.into_iter(), &mut Vec::new());
            // Full restyles must reconcile the same transition state as incremental edits.
            // Initial/newly rendered elements have no before-change style to transition from.
            let mut from: Vec<_> = match &self.current {
                Some((before, _)) => tree
                    .descendants(tree.root())
                    .chain(
                        tree.generated_owners()
                            .flat_map(|n| tree.generated(n).into_iter().flatten()),
                    )
                    .chain(tree.scroll_parts())
                    .filter_map(|n| {
                        let old = before.styles.get(n)?;
                        let new = styles.get(n)?;
                        ((old.transitions.is_some() || new.transitions.is_some()) && rendered(tree, &before.styles, n))
                            .then(|| (n, AnimatedValues::of(old)))
                    })
                    .collect(),
                None => Vec::new(),
            };
            // But for what `@starting-style` has them start from: what was drawn has its style before instead.
            let before = self.current.as_ref().map(|(before, _)| &before.styles);
            from.extend(
                styles
                    .transition_from
                    .drain(..)
                    .filter(|(n, _)| before.is_none_or(|b| b.get(*n).is_none() || !rendered(tree, b, *n))),
            );
            from.sort_unstable_by_key(|(node, _)| *node);
            from.dedup_by_key(|(node, _)| *node);
            // The custom properties this restyle started transitions or animations of: their elements are restyled
            // with their values now, and laid out again.
            property::transition(
                &mut self.media,
                &registry,
                tree,
                &styles,
                (viewport.width, viewport.height),
                &from,
            );
            let mut animated = Vec::new();
            let resampled = property::samples(&self.media, &self.animating, &self.input.touch);
            let roots = property::changed(&styles.custom_samples, &resampled, &self.tree);
            styles.custom_samples = resampled;
            if !roots.is_empty() {
                let mut changes = Vec::new();
                property::Restyle {
                    tree: &mut self.tree,
                    atoms: &mut self.atoms,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    page: self.page,
                    viewport: (viewport.width, viewport.height),
                    context: &mut self.generated_context,
                    media: &self.media,
                    engine: &mut self.engine,
                }
                .run(&mut styles, &roots, &mut diagnostics, &mut changes, None);
                self.animating.sync(
                    &mut self.media,
                    &animate::Ctx {
                        styles: &styles,
                        sheets: &self.sheets,
                        index: self.index.as_ref().expect("the rule index"),
                        tree: &self.tree,
                        #[cfg(feature = "event-trace")]
                        atoms: &self.atoms,
                        #[cfg(feature = "event-trace")]
                        frame: self.events.frame,
                        viewport: (viewport.width, viewport.height),
                        layout: &layout,
                    },
                    changes.iter().map(|c| c.node),
                    &mut Vec::new(),
                );
                animated.extend(changes.iter().filter(|c| c.layout).map(|c| c.node));
            }
            let tree = &self.tree;
            let mut entering = Vec::new();
            transition(
                &mut self.media,
                TransitionCtx {
                    tree,
                    styles: &styles,
                    layout: self.current.as_ref().map_or(&layout, |(before, _)| &before.layout),
                    viewport: (viewport.width, viewport.height),
                    registry: &registry,
                },
                &mut from,
                true,
                &mut Vec::new(),
                &mut entering,
            );
            let tree = &self.tree;
            // Layout tracks this restyle started, turned or stopped: their boxes are laid out again at the values
            // they have now, as a fresh frame lays them out.
            styles
                .layout_samples
                .resample(&self.media.tracks, self.media.time, &mut animated);
            animated.retain(|&n| tree.get(n).is_some() && styles.get(n).is_some());
            if !animated.is_empty() {
                watch.lap(Stage::Animate);
                if let Some(new) = self.layouter.update(
                    &self.tree,
                    &self.atoms,
                    &styles,
                    &mut self.engine,
                    viewport,
                    &animated,
                    &mut layout,
                    &mut Vec::new(),
                    &mut Vec::new(),
                ) {
                    let old = std::mem::replace(&mut layout, new);
                    self.layouter.recycle(old);
                }
                watch.lap(Stage::Layout);
                // Transform animations of percentages of boxes that changed size are worked out again.
                self.animating.resize(
                    &mut self.media,
                    &animate::Ctx {
                        styles: &styles,
                        sheets: &self.sheets,
                        index: self.index.as_ref().expect("the rule index"),
                        tree: &self.tree,
                        #[cfg(feature = "event-trace")]
                        atoms: &self.atoms,
                        #[cfg(feature = "event-trace")]
                        frame: self.events.frame,
                        viewport: (viewport.width, viewport.height),
                        layout: &layout,
                    },
                    &mut Vec::new(),
                );
            }
            enter(
                &mut self.media,
                &styles,
                &layout,
                (viewport.width, viewport.height),
                &mut entering,
            );
        }
        styles.transition_from.clear();
        watch.lap(Stage::Animate);
        if live {
            clamp_scrolls(
                &self.tree,
                &styles,
                &layout,
                &mut self.media,
                &mut Vec::new(),
                &mut self.scroll_ranges,
                &mut self.extents,
                true,
                None,
            );
            self.extents_stale = false;
            // Scroll-driven animations follow their timelines as this layout has them.
            self.animating.follow(
                &mut self.media,
                &animate::Ctx {
                    styles: &styles,
                    sheets: &self.sheets,
                    index: self.index.as_ref().expect("the rule index"),
                    tree: &self.tree,
                    #[cfg(feature = "event-trace")]
                    atoms: &self.atoms,
                    #[cfg(feature = "event-trace")]
                    frame: self.events.frame,
                    viewport: (viewport.width, viewport.height),
                    layout: &layout,
                },
                None,
                &mut Vec::new(),
            );
        }
        if live {
            self.gliders.find(&self.tree, &styles, &layout);
            // Another viewport puts boxes elsewhere, and they're there.
            let before = self.current.as_ref().filter(|(before, _)| before.viewport == viewport);
            let places = before.map(|(before, _)| self.gliders.places(&before.layout, &self.media));
            self.gliders
                .start(places, &mut self.media, &styles, &layout, &mut Vec::new());
        }
        // Selected text is highlighted; aside, afresh, the live highlights kept.
        let lit = highlight::highlights(
            &self.selections,
            &self.fields.lit,
            &self.marks,
            &self.tree,
            &layout,
            &styles,
        );
        let kept_lit = if live {
            self.selections.stale = false;
            self.media.highlights = lit;
            None
        } else {
            Some(std::mem::replace(&mut self.media.highlights, lit))
        };
        // Aside, the scrollbars show ranges measured afresh, the live ones kept.
        let kept = (!live).then(|| {
            let fresh = layout
                .boxes
                .iter()
                .filter(|b| styles.get(b.node).is_some_and(crate::paint::scrolls))
                .filter_map(|b| {
                    let r = scroll_range_in(&styles, &layout, b.node)?;
                    (r.0 > 0.0 || r.1 > 0.0).then_some((b.node, r))
                })
                .collect();
            std::mem::replace(&mut self.media.scroll_range, fresh)
        });
        // Anchored boxes follow their anchors and show as this layout has them; aside, the live ones are kept.
        let mut movers = anchored::Movers::default();
        movers.read(&self.layouter);
        let kept_follow = (!live).then(|| {
            (
                std::mem::take(&mut self.media.follow),
                std::mem::take(&mut self.media.hidden),
            )
        });
        let (mut nodes, mut moved) = (Vec::new(), Vec::new());
        anchored::follow(
            &movers,
            self.page_scroll,
            &self.looks.placed,
            &layout,
            &mut self.media,
            &mut nodes,
            &mut moved,
        );
        if live {
            self.movers = movers;
        }
        watch.lap(Stage::Layout);
        let (display_list, paint_index) = crate::paint::build_indexed(
            &self.tree,
            &self.atoms,
            &styles,
            &layout,
            &mut self.engine,
            (viewport.width, viewport.height),
            &self.media,
        );
        if let Some(kept) = kept {
            self.media.scroll_range = kept;
        }
        if let Some(kept) = kept_lit {
            self.media.highlights = kept;
        }
        if let Some((follow, hidden)) = kept_follow {
            (self.media.follow, self.media.hidden) = (follow, hidden);
        }
        self.layout_diagnostics(if live { &self.layouter } else { &aside }, &styles, &mut diagnostics);
        let looks = looks::Looks::find(&self.tree, &styles);
        self.look_diagnostics(&looks, &styles, &mut diagnostics);
        self.skip_diagnostics(&styles, &mut diagnostics);
        if live {
            self.carousels
                .styled(&self.tree, &styles, self.tree.descendants(self.tree.root()));
            self.looks.set_nodes(looks);
        }
        let frame = Frame {
            viewport,
            styles,
            layout,
            display_list,
            diagnostics,
        };
        (frame, paint_index)
    }
}
