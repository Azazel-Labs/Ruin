//! The whole pipeline: styles, layout and paint from scratch.

use super::*;

impl Document {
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
        let mut aside_index = None;
        let index = if live {
            let index = self
                .index
                .get_or_insert_with(|| RuleIndex::new(sheets, environment).on_web(self.imports.web));
            index.update_media(sheets, environment);
            index
        } else {
            aside_index.insert(RuleIndex::new(sheets, environment).on_web(self.imports.web))
        };
        index.set_registered(sheets, self.registered.clone());
        let mut aside = fresh::layouter(&self.shape_images);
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
            leaving::style(&self.leaving, &mut styles, live);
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
            for (&n, image) in &self.media.images {
                set_natural_size(&mut styles, n, image);
            }
            size_content(&mut styles, &self.media);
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
            let scrolling = index.scroll_queries().then_some(scroll_state::Scrolling {
                tree: &self.tree,
                media: &self.media,
                snapping: &self.input.snapping,
                scrolled: &self.carousels.scrolled,
                viewport: (viewport.width, viewport.height),
            });
            let next = containers::of(&styles, &layout, scrolling);
            if !index.set_containers(sheets, next, units, &mut Vec::new()) {
                break (styles, layout, diagnostics);
            }
        };
        watch.lap(Stage::Layout);
        let mut starting = std::mem::take(&mut styles.transition_from);
        // Every element's animations, those already running going on as they were (a transform's percentages of
        // the boxes just laid out).
        if live {
            let tree = &self.tree;
            let mut nodes: Vec<NodeId> = if self.animating.still(&styles) {
                Vec::new()
            } else {
                tree.descendants(tree.root())
                    .chain(tree.generated_boxes())
                    .chain(tree.scroll_parts())
                    .filter(|&n| styles.get(n).is_some())
                    .collect()
            };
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
            let cx = animate::animation_ctx!(self, viewport, &styles, &layout);
            self.animating.awaiting_layout = true;
            self.animating
                .sync(&mut self.media, &cx, nodes.into_iter(), &mut Vec::new());
            // Full restyles must reconcile the same transition state as incremental edits.
            // Initial/newly rendered elements have no before-change style to transition from, but for what
            // `@starting-style` says.
            starting.retain(|&(n, _)| {
                self.current
                    .as_ref()
                    .is_none_or(|(before, _)| before.styles.get(n).is_none() || !rendered(tree, &before.styles, n))
            });
            let mut from: Vec<_> = match &self.current {
                Some((before, _)) => tree
                    .descendants(tree.root())
                    .chain(tree.generated_boxes())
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
            from.append(&mut starting);
            from.order_by_key(|(node, _)| *node);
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
                    &animate::animation_ctx!(self, viewport, &styles, &layout),
                    changes.iter().map(|c| c.node),
                    &mut Vec::new(),
                );
                animated.extend(changes.iter().filter(|c| c.layout).map(|c| c.node));
            }
            let tree = &self.tree;
            transition(
                &mut self.media,
                TransitionCtx {
                    tree,
                    styles: &styles,
                    layout: self.current.as_ref().map_or(&layout, |(before, _)| &before.layout),
                    fresh: Some(&layout),
                    late: false,
                    viewport: (viewport.width, viewport.height),
                    registry: &registry,
                },
                &mut from,
                true,
                &mut Vec::new(),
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
                    &animate::animation_ctx!(self, viewport, &styles, &layout),
                    &mut Vec::new(),
                );
            }
        }
        styles.transition_from.clear();
        if live {
            self.leaving.iter_mut().for_each(|l| l.from = None);
        }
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
            self.carousels.laid_out();
            // Scroll-driven animations follow their timelines as this layout has them.
            self.animating.follow(
                &mut self.media,
                &animate::animation_ctx!(self, viewport, &styles, &layout),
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
        // Selected and marked text is highlighted; aside, afresh, the live highlights kept.
        let mut lit = Vec::new();
        highlight::highlights(
            (&self.selections, &self.text_marks),
            CascadeInput {
                tree: &self.tree,
                atoms: &mut self.atoms,
                sheets: &self.sheets,
                index: aside_index.as_ref().or(self.index.as_ref()).expect("the rule index"),
                source: self.page,
                viewport: (viewport.width, viewport.height),
                fonts: None,
            },
            &layout,
            &mut styles,
            &mut diagnostics,
            &mut lit,
            &mut Vec::new(),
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
        self.line_diagnostics(&layout, &mut diagnostics);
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
