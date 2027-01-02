//! The document's clock: animations, transitions and the effects they draw with.

use super::*;
use crate::Change;
use crate::paint::lottie::{Playback, Repeat};
use crate::paint::{DECOR_IMAGES, MASK};

impl Document {
    /// Sets the clock animations play by, in seconds from when they start. The next [`Document::update`]
    /// repaints the ones whose frame moved.
    pub fn set_time(&mut self, seconds: f64) -> Change {
        let before = std::mem::replace(&mut self.media.time, seconds);
        if seconds >= self.wake {
            self.wake = f64::INFINITY;
        }
        // Copies of an animation playing alike (a list of spinners) find whether its frame moved once.
        let mut last: Option<(*const Animation, Repeat, Playback, bool)> = None;
        let moved = self.media.playing.iter().filter_map(|(&n, p)| {
            let a = Arc::as_ptr(&p.animation);
            let moved = match last {
                Some((b, repeat, playback, moved)) if b == a && repeat == p.repeat && playback == p.playback => moved,
                _ => {
                    let at = |t| p.playback.frame(&p.animation, t, p.repeat);
                    let moved = at(before) != at(seconds);
                    last = Some((a, p.repeat, p.playback, moved));
                    moved
                }
            };
            moved.then_some(n)
        });
        self.svgs_changed.extend(moved);
        // Renderer tracks normally need no repaint, except transforms with untied content. Discrete text
        // widths are sampled below because their glyph geometry changes at the switch.
        if let Some((frame, _)) = &mut self.current {
            frame.display_list.time = seconds;
            if seconds != before && self.media.tracks.iter().any(|t| t.property == Animatable::Transform) {
                // Marked once, not searched for each track: a page of thousands of turning boxes has as many
                // tracks and painted commands.
                let tied = &mut self.work.tied;
                tied.clear();
                tied.resize(self.media.tracks.len(), false);
                for &(_, k) in &frame.display_list.animated {
                    if let Some(t) = tied.get_mut(k as usize) {
                        *t = true;
                    }
                }
                let pinned = self
                    .media
                    .tracks
                    .iter()
                    .zip(tied.iter())
                    .filter(|(t, tied)| t.property == Animatable::Transform && !**tied);
                // (An svg element's transform has no box to move: its svg is painted again, below.)
                let layout = &frame.layout;
                self.translated
                    .extend(pinned.map(|(t, _)| t.node).filter(|&n| layout.box_index(n).is_some()));
            }
            // Svg elements draw their tracks' values themselves (renderers play only boxes'): an svg is painted
            // again when the value of one of its elements' tracks moved.
            if seconds != before && self.has_svg {
                for t in &self.media.tracks {
                    if frame.layout.box_index(t.node).is_none()
                        && t.at(before) != t.at(seconds)
                        && let Some(root) = svg_root(&self.tree, &self.atoms, t.node)
                    {
                        self.svgs_changed.push(root);
                    }
                }
            }
        }
        if seconds != before {
            // Boxes on their way to where they're laid out are moved, and drawn again while their size runs.
            for t in self.media.tracks.iter().filter(|t| t.property == Animatable::Place) {
                let (was, now) = (t.at(before), t.at(seconds));
                if was != now {
                    self.translated.push(t.node);
                    let size =
                        |v: &AnimatedValue| matches!(*v, AnimatedValue::Place([_, _, w, h]) if (w, h) != (0.0, 0.0));
                    if size(&was) || size(&now) {
                        self.repainted.push(t.node);
                    }
                }
            }
            // Paint samples these and rewrites the box: a text stroke's width, where on its motion path a box is,
            // its clip path, its mask and its background's and border's images (an svg element's is painted again above).
            let layout = self.current.as_ref().map(|(frame, _)| &frame.layout);
            let boxed = |t: &Track| layout.is_some_and(|l| l.box_index(t.node).is_some());
            let shapes = crate::paint::Shapes::of(&self.media);
            let shaped = |n: NodeId, p: Animatable| {
                let style = || self.current.as_ref().and_then(|(frame, _)| frame.styles.get(n));
                crate::paint::samples_corners(style, &self.media, shapes, n, p)
            };
            let sampled = self.media.tracks.iter().filter(|t| match t.property {
                Animatable::TextStrokeWidth => true,
                p if DECOR_IMAGES.contains(&p) => true,
                Animatable::OffsetDistance | Animatable::OffsetRotate | Animatable::ClipPath => boxed(t),
                p if MASK.contains(&p) => boxed(t),
                // What a box with shaped corners draws, and the shapes.
                p => shaped(t.node, p),
            });
            for t in sampled.filter(|t| t.at(before) != t.at(seconds)) {
                // An inline element's background is drawn with its text, which is drawn again whole.
                if DECOR_IMAGES.contains(&t.property) && !boxed(t) || shaped(t.node, t.property) {
                    self.repainted.push(t.node);
                } else {
                    self.translated.push(t.node);
                }
            }
        }
        self.advance_input(seconds, seconds - before);
        Change::when(seconds != before)
    }

    /// Where the clock was moved past the start or end of one of several animations of a property and there has been
    /// no update since, puts the tracks drawn now in place, and returns the live ones, which the next update still
    /// has to change.
    pub(crate) fn catch_up_animations(&mut self) -> Option<(Vec<Track>, animate::Animating)> {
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

    /// The clock's time.
    pub fn time(&self) -> f64 {
        self.media.time
    }

    /// Whether an animation is still playing at the current time: one that loops, or hasn't reached its end, or a
    /// transition that hasn't; or an animated picture is in view; or a toast has a time to go at; or input moves on by itself (a held direction
    /// repeating, a fling, a gamepad's stick scrolling). A host keeps advancing the clock and drawing frames while it is,
    /// or sleeps until [`Document::next_frame_at`].
    pub fn is_animating(&self) -> bool {
        self.films.next().is_finite() || self.wake.is_finite() || self.moves()
    }

    /// When the page next changes by itself, on the clock's own time ([`Document::set_time`]): the current time while
    /// something moves with every frame, the time of its next frame when only animated pictures (GIF, WebP or PNG files)
    /// play or a toast waits for its time to be up, and `None` when nothing does. A host that sleeps until then, unless
    /// there's input, draws no more often than the page changes. It holds from an update to the next change of the page.
    ///
    /// ```
    /// # use ruin::document::{Document, Viewport};
    /// let mut doc = Document::from_html("page.html", "<p>Nothing moves here.</p>");
    /// doc.update(Viewport { width: 320.0, height: 200.0, auto_height: false });
    /// assert_eq!(doc.next_frame_at(), None);
    /// ```
    pub fn next_frame_at(&self) -> Option<f64> {
        if self.moves() {
            return Some(self.media.time);
        }
        Some(self.films.next().min(self.wake)).filter(|t| t.is_finite())
    }

    /// Has the host draw a frame at `time`, though nothing on the page moves before it: a toast's time is up then, or a
    /// timer of a front end's. The soonest one asked for counts, until the clock comes to it, and
    /// [`Document::next_frame_at`] says it.
    ///
    /// ```
    /// # use ruin::document::{Document, Viewport};
    /// let mut doc = Document::from_html("page.html", "<p>Nothing moves here.</p>");
    /// doc.wake_at(2.5);
    /// assert_eq!(doc.next_frame_at(), Some(2.5));
    /// ```
    pub fn wake_at(&mut self, time: f64) {
        self.wake = self.wake.min(time);
    }

    /// Whether anything changes with every frame, as an animation does and a picture doesn't: a renderer that draws those by the
    /// clock has a new frame to draw, though an update changed nothing.
    #[doc(hidden)]
    pub fn moves(&self) -> bool {
        let time = self.media.time;
        self.media
            .playing
            .values()
            .any(|p| p.playback.moving(&p.animation, time, p.repeat))
            || self.animating.needs_clock()
            || self
                .media
                .tracks
                .iter()
                .any(|t| t.moving(time) && !self.animating.scroll_driven(t))
            || !self.media.ramps.is_empty()
            || !self.media.properties.is_empty()
            || self.animating.custom_moving(time)
            || self.animating.overlap_pending(time)
            || self.input.moving()
            || self.in_view_transition()
            || !self.leaving.is_empty()
            || self.bars.moving()
            || self.draws_effects()
    }

    /// Whether the page draws a registered effect, whose frames change with the time.
    pub(crate) fn draws_effects(&self) -> bool {
        !self.media.effects.is_empty()
            && self
                .current
                .as_ref()
                .is_some_and(|(frame, _)| frame.display_list.cmds.iter().any(|c| matches!(c, Cmd::Effect { .. })))
    }

    /// Registers `effect` as `name`, for `effect: <name>` in a page's styles, replacing one registered as that
    /// before. Its parameters are custom properties, `--<name>-<param>`: set in style sheets, inherited, and set
    /// live like any style (an inline style, a class), or overridden by [`Document::set_effect_input`].
    /// Replacing a registration clears its host input overrides. The next update draws the page anew.
    ///
    /// ```
    /// # use ruin::document::Document;
    /// let mut doc = Document::from_html(
    ///     "page",
    ///     r#"<div style="width: 80px; height: 40px; effect: lightning; --lightning-color: gold"></div>"#,
    /// );
    /// doc.register_effect("lightning", ruin::fx::lightning::Lightning::default());
    /// assert!(doc.effects().get("lightning").is_some());
    /// ```
    pub fn register_effect(&mut self, name: &str, effect: impl crate::fx::effect::Effect) {
        self.forget_effect_inputs(name);
        self.media.effects.register(name, effect);
        self.current = None;
    }

    /// Takes away the effect registered as `name`; returns whether there was one. The next update draws the page
    /// anew, without it.
    pub fn unregister_effect(&mut self, name: &str) -> bool {
        let had = self.media.effects.unregister(name);
        if had {
            self.forget_effect_inputs(name);
            self.current = None;
        }
        had
    }

    /// Registers every effect in `effects` in place of those registered before: a host's set, given to each
    /// document it opens. Changing registries clears host input overrides. The next update draws the page anew.
    pub fn set_effects(&mut self, effects: crate::fx::effect::Effects) -> Change {
        if crate::fx::effect::Effects::same(&self.media.effects, &effects) {
            return Change::Unchanged;
        }
        self.media.effects = effects;
        self.media.effect_inputs.clear();
        self.current = None;
        Change::Changed
    }

    /// The effects registered (see [`Document::register_effect`]).
    pub fn effects(&self) -> &crate::fx::effect::Effects {
        &self.media.effects
    }

    /// The running transitions, in order of element and property.
    pub fn transitions(&self) -> &[Track] {
        &self.media.tracks
    }
}

impl Document {
    /// Finds again what each `lottie` element plays, for paint and the clock (see [`Media::playing`]).
    pub(crate) fn find_playing(&mut self) {
        let [src, looping] = self.lottie_attrs;
        // How each element plays lasts while it plays an animation.
        let was = std::mem::take(&mut self.media.playing);
        let playing = &mut self.media.playing;
        for &n in &self.lotties {
            let Some(e) = self.tree.element(n) else { continue };
            let Some(animation) = e.attr(src).and_then(|s| self.media.animations.get(s.value.as_str())) else {
                continue;
            };
            playing.insert(
                n,
                Playing {
                    animation: Arc::clone(animation),
                    repeat: Repeat::when(e.attr(looping).is_some_and(|a| a.value != "false")),
                    playback: was.get(&n).map_or_else(Playback::default, |p| p.playback),
                },
            );
        }
    }

    /// The `lottie` elements.
    pub(crate) fn lotties(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.lotties.iter().copied()
    }

    /// An element's attribute, as [`Document::set_attr`] last set it or the markup has it: `None` when it has
    /// none of that name, or isn't an element.
    pub fn attr(&self, node: NodeId, name: &str) -> Option<&str> {
        let a = self.atoms.get(name)?;
        self.tree.element(node)?.attr(a).map(|a| a.value.as_str())
    }

    /// An element's `id`: `None` when it has none, or isn't an element.
    pub fn id(&self, node: NodeId) -> Option<&str> {
        let id = self.tree.element(node)?.id?;
        Some(self.atoms.name(id)).filter(|id| !id.is_empty())
    }

    /// The `id` of `node` or, when it has none, of the nearest element around it that has one. An event's or a
    /// response's node is the deepest element there, such as the icon in a button, so this is how a program
    /// tells which of its buttons that was.
    ///
    /// ```
    /// use ruin::Document;
    /// let doc = Document::from_html("shop.html", "<body><button id=buy><b>Buy</b> now</button></body>");
    /// let buy = doc.element_by_id("buy").unwrap();
    /// let icon = doc.tree().children(buy).next().unwrap();
    /// assert_eq!((doc.id(icon), doc.closest_id(icon)), (None, Some("buy")));
    /// ```
    pub fn closest_id(&self, node: NodeId) -> Option<&str> {
        self.tree.get(node)?;
        self.id(node)
            .or_else(|| self.tree.ancestors(node).find_map(|n| self.id(n)))
    }
}
