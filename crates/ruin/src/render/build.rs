//! A build: turning display list commands into instances, clips and passes.

use super::*;

/// How many texels of path masks a full build draws before it covers the rest of its paths from their edges, the
/// same whatever the atlas, so a frame is drawn the same way on any: over a third of a 4096 atlas, more than any
/// example draws at twice its size (5.1 million for heroes.html), less than a world map's countries (7.7
/// million), which would crowd out everything else and be rasterized again each build.
pub(crate) const PATH_TEXELS: f32 = 6.0e6;

/// How far a build goes to fit an atlas that has no room for its masks at its limit, a step at a time: a quarter of
/// [`PATH_TEXELS`], then none, then clips' masks at a half, a quarter and an eighth of their resolution too. What's
/// left is text.
pub(crate) const SQUEEZES: u8 = 5;

/// Turns a display list into instances, clips, stops and passes.
pub(crate) struct Build {
    /// The instances, in parts (see [`Instance`]); cold record 0 is all zeros.
    pub(crate) hot: Vec<Hot>,
    pub(crate) colors: Vec<u32>,
    pub(crate) colds: Vec<Cold>,
    /// When patching: the cold records rewritten.
    pub(crate) colds_written: Vec<Range<u32>>,
    pub(crate) clips: Vec<ClipRecord>,
    pub(crate) stops: Vec<StopRecord>,
    /// When patching: the stops written over their old ones (a recolored gradient's, and its strip).
    pub(crate) stops_written: Vec<Range<usize>>,
    /// When patching: the instances whose stops were written over (their instance records may be unchanged), for
    /// what they hide to be worked out again.
    pub(crate) restopped: Vec<u32>,
    /// Transform records, the identity first, and what each came from.
    pub(crate) xforms: Vec<XformRecord>,
    pub(crate) xf_info: Vec<XfInfo>,
    pub(crate) passes: Vec<Pass>,
    pub(crate) hosts: Vec<HostSlot>,
    /// The open passes, innermost last, with each one's opacity, the union of what it drew, and the command
    /// that opened it.
    pub(crate) open: Vec<(usize, f32, Bounds, usize)>,
    /// The masks open, innermost last.
    pub(crate) masks: Vec<MaskOpen>,
    /// The paths' programs, kept from one full build to the next.
    pub(crate) programs: Programs,
    /// Emptied item lists for the passes it opens.
    pub(crate) item_pool: Vec<Vec<PassItem>>,
    pub(crate) clip: u32,
    /// The transform open.
    pub(crate) xform: u32,
    pub(crate) full: bool,
    /// Whether an icon or a glyph's field found no room in the image atlas (see [`ImageAtlas`]).
    pub(crate) images_full: bool,
    /// The instances drawn with a texture of their own ([`Textures`]), in no order when patching.
    pub(crate) textured: Vec<u32>,
    /// Parallel to the display list's commands.
    pub(crate) records: Vec<CmdRecord>,
    /// When patching: where the command's instances go, and nothing else is recorded.
    pub(crate) patch: Option<Patch>,
    /// Whether the command being built has changed before (see `RenderCore::changing`).
    pub(crate) roomy: bool,
    /// What was uploaded before, for glyph runs that only moved, and how far its records are from this list's:
    /// commands taken out of a list or put into it (a scroll container's rows, sliding) move those after.
    pub(crate) prev: Prev,
    pub(crate) prev_shift: isize,
    /// The command being built, and when it's a glyph run built afresh, its key and whether it was placed whole
    /// (see [`CmdRecord`]).
    pub(crate) index: usize,
    pub(crate) run_key: u64,
    pub(crate) run_whole: u32,
    /// Whether the command being built is a transform a transition moves (see [`XfInfo::moving`]), and whether
    /// one was built yet (until then, nothing is inside one).
    pub(crate) moving: bool,
    /// How little and how much that transition scales it ([`XfInfo::motion`]).
    pub(crate) motion_scales: [f32; 2],
    pub(crate) motion_reshapes: bool,
    /// The current canvas has animated corner radii and must retain a masked pass even at radius zero.
    pub(crate) rounding: bool,
    pub(crate) any_moving: bool,
    /// The texels the layers may have, those the layers and masks closed so far have, and whether each open
    /// `PushLayer` was built as a fade for want of them (see [`RenderCore::set_layer_budget`]).
    pub(crate) layer_budget: u64,
    pub(crate) layer_texels: u64,
    /// The texels of the path masks drawn so far, and how many a full build may draw ([`PATH_TEXELS`]; a patch or
    /// a splice goes on as the last full build did): past that (a world map's countries at a high pixel ratio,
    /// which would fill the atlas and be rasterized again each build), the paths of the
    /// commands from `edges_from` on are covered from their edges, which need no room (see [`Build::edge_path`]).
    pub(crate) path_texels: f32,
    pub(crate) path_budget: f32,
    /// How far the build goes to fit the atlas (see [`SQUEEZES`]).
    pub(crate) squeeze: u8,
    pub(crate) edges_from: usize,
    pub(crate) faded: Vec<bool>,
    /// The blend mode of each open `PushLayer` built as a layer, innermost last.
    pub(crate) blends: Vec<BlendMode>,
    /// The filters open, innermost last.
    pub(crate) filters: Vec<FilterOpen>,
    pub(crate) projections: Vec<projection::ProjectionOpen>,
    /// Whether each projection of the list is drawn into a pass of its own ([`ruin::paint::projection_layers`]),
    /// and which is next: only a full build opens projections.
    pub(crate) projection_plan: Vec<bool>,
    pub(crate) projection_next: usize,
    pub(crate) animated_filters: Vec<AnimatedFilter>,
    /// The filters built into passes, by their `PushFilter`, for a patch to rewrite ([`FilterLog`]).
    pub(crate) filter_logs: Vec<FilterLog>,
    /// The backdrops drawn, for [`PassItem::Backdrop`].
    pub(crate) backdrops: Vec<BackdropPasses>,
    /// The clips opened inside a transform, in order, each with whether its bounds were worked out through that
    /// transform (a clip's) or are those around it (a fade's, or a clip's in a transform that moves): a patch that
    /// moves a transform works them out again ([`RenderCore::move_clips`]) instead of building everything again.
    pub(crate) clips_through: Vec<(u32, bool)>,
    /// The masks opened inside a transform, in order: a patch that moves the transform moves their passes
    /// ([`RenderCore::move_masks`]).
    pub(crate) masks_through: Vec<MaskPlace>,
    /// The backdrops drawn inside a transform that's flat, in order: a patch that moves the transform moves their
    /// passes ([`RenderCore::move_backdrops`]).
    pub(crate) backdrops_through: Vec<BackdropPlace>,
    /// Whether the page is drawn into a 3D scene, by a full build, and the sheet open then ([`Build::open_sheet`]).
    pub(crate) in_world: bool,
    pub(crate) sheet: Option<sheet::Sheet>,
}

/// The instances and records last uploaded, and the atlas epoch their glyphs are from, if all are: a full build
/// moves a glyph run's instances from there when the run only moved by whole pixels.
#[derive(Default)]
pub(crate) struct Prev {
    pub(crate) hot: Vec<Hot>,
    pub(crate) records: Vec<CmdRecord>,
    pub(crate) epoch: Option<u32>,
    /// By transform, in the order they're opened, how a patch changed it ([`MOVED`], [`ZOOMED`];
    /// `RenderCore::xf_moved`), and by the commands that opened them, which a list of another length goes by.
    pub(crate) moved: Vec<u8>,
    pub(crate) moved_by: Option<MarksByCmd>,
    /// By transform, likewise, the scale its programs were cut for, or are to be ([`XfInfo::cut`];
    /// `RenderCore::xf_cut`).
    pub(crate) cuts: Vec<f32>,
    /// The transforms a patch had changed the scale of, by the commands that opened them, in order: their
    /// [`XfInfo::trail`] and the scale they were at; and how many more commands the last list had.
    pub(crate) trails: Vec<(u32, [f32; 3])>,
    pub(crate) shift: isize,
}

impl Prev {
    /// How a patch changed the transform command `cmd` opens, the `k`th this build opens, before it was built.
    pub(crate) fn moved(&self, cmd: usize, k: usize) -> u8 {
        match &self.moved_by {
            Some(by) if by.shift != 0 => by.get(cmd as u32),
            _ => self.moved.get(k).copied().unwrap_or(0),
        }
    }

    /// The scale the transform command `cmd` opens, the `k`th this build opens, was cut for, or is to be (0 for
    /// none): a build keeps it while it holds.
    pub(crate) fn cut(&self, cmd: usize, k: usize) -> f32 {
        match &self.moved_by {
            Some(by) if by.shift != 0 => by.cut(cmd as u32),
            _ => self.cuts.get(k).copied().unwrap_or(0.0),
        }
    }

    /// The [`XfInfo::trail`] of the transform command `cmd` opens at `scale`: the one it had last (that of the same
    /// command's, or failing one, of the command as far from the list's end), moved on by the scale it had then where
    /// it scales otherwise now.
    pub(crate) fn trail(&self, cmd: usize, scale: f32) -> [f32; 2] {
        if self.trails.is_empty() {
            return [0.0; 2];
        }
        let find = |c: isize| {
            u32::try_from(c)
                .ok()
                .and_then(|c| self.trails.binary_search_by_key(&c, |t| t.0).ok())
        };
        let Some(i) = find(cmd as isize).or_else(|| find(cmd as isize + self.shift)) else {
            return [0.0; 2];
        };
        let [was, then, at] = self.trails[i].1;
        if (scale - at).abs() > at * 1e-5 {
            [then, at]
        } else {
            [was, then]
        }
    }
}

/// Marks by transform (`RenderCore::xf_moved`, `xf_seen`) for a list of another length than the one they were made
/// for: each transform's are those of the last list's opened by the same command, or by the command as far from
/// the list's end (what a list changed in one place keeps). One that's either (what changed was just before it)
/// has the marks of both.
#[derive(Debug)]
pub(crate) struct MarksByCmd {
    /// The commands of the last list that opened a marked transform, in order, its marks, and its cut
    /// ([`Prev::cut`]).
    at: Vec<(u32, u8, f32)>,
    /// How many more commands the last list had.
    pub(crate) shift: isize,
}

impl MarksByCmd {
    pub(crate) fn new(xf_info: &[XfInfo], marks: &[u8], cuts: &[f32], shift: isize) -> MarksByCmd {
        let mut at: Vec<(u32, u8, f32)> = xf_info
            .iter()
            .zip(marks)
            .enumerate()
            .filter(|(_, (x, m))| **m != 0 && x.cmd != NO_PUSH)
            .map(|(k, (x, &m))| (x.cmd, m, cuts.get(k).copied().unwrap_or(0.0)))
            .collect();
        at.sort_unstable_by_key(|&(cmd, ..)| cmd);
        MarksByCmd { at, shift }
    }

    /// The marks and the cut of the transform command `c` opened in the last list (none for one that didn't).
    fn find(&self, c: isize) -> Option<(u8, f32)> {
        u32::try_from(c)
            .ok()
            .and_then(|c| self.at.binary_search_by_key(&c, |&(cmd, ..)| cmd).ok())
            .map(|i| (self.at[i].1, self.at[i].2))
    }

    /// The marks of the transform command `cmd` opens.
    pub(crate) fn get(&self, cmd: u32) -> u8 {
        if cmd == NO_PUSH {
            return 0;
        }
        let marks = |c: isize| self.find(c).map_or(0, |(m, _)| m);
        marks(cmd as isize) | marks(cmd as isize + self.shift)
    }

    /// The cut of the transform command `cmd` opens ([`Prev::cut`]): that of the same command's, or failing one, of
    /// the command as far from the list's end.
    pub(crate) fn cut(&self, cmd: u32) -> f32 {
        if cmd == NO_PUSH {
            return 0.0;
        }
        let cut = |c: isize| self.find(c).map_or(0.0, |(_, cut)| cut);
        let same = cut(cmd as isize);
        if same > 0.0 {
            same
        } else {
            cut(cmd as isize + self.shift)
        }
    }
}

/// Empties `v` with room for `want` items. When it has to grow, it grows by an eighth more than that, which
/// [`fit`] keeps: a list that grows a little each frame (a feed's) grows its room now and then, not every frame
/// (by doubling it, which `fit` would give back).
pub(crate) fn room<T>(v: &mut Vec<T>, want: usize) {
    v.clear();
    if v.capacity() < want {
        v.reserve_exact(want + want / 8);
    }
}

/// A build's vectors, emptied, for the next build to fill without growing them again, and what it can reuse.
#[derive(Default)]
pub(crate) struct Spare {
    pub(crate) prev: Prev,
    pub(crate) hot: Vec<Hot>,
    pub(crate) colors: Vec<u32>,
    pub(crate) colds: Vec<Cold>,
    pub(crate) clips: Vec<ClipRecord>,
    pub(crate) stops: Vec<StopRecord>,
    pub(crate) xforms: Vec<XformRecord>,
    pub(crate) xf_info: Vec<XfInfo>,
    pub(crate) passes: Vec<Pass>,
    pub(crate) hosts: Vec<HostSlot>,
    pub(crate) records: Vec<CmdRecord>,
    pub(crate) clips_through: Vec<(u32, bool)>,
    pub(crate) scratch: Scratch,
    pub(crate) layer_budget: u64,
    pub(crate) squeeze: u8,
}

/// A build's working lists: the cold records a patch wrote, the open passes, and the open masks.
#[derive(Default)]
pub(crate) struct Scratch {
    pub(crate) colds_written: Vec<Range<u32>>,
    pub(crate) open: Vec<(usize, f32, Bounds, usize)>,
    pub(crate) masks: Vec<MaskOpen>,
    /// The item lists of the passes before, emptied.
    pub(crate) items: Vec<Vec<PassItem>>,
    /// Whether each open `PushLayer` was built as a fade, innermost last.
    pub(crate) faded: Vec<bool>,
    /// The paths' programs the last full build drew.
    pub(crate) programs: Programs,
}

/// The instances a patched command is drawn into, in place: `at` up to `end`, which it doesn't `fit` when it
/// draws more, or (in a pass with a texture of its own) outside `within`, that texture's bounds. Whether one of
/// them `changed` from what it was, and whether one's color did (`recolored`): each is written only if it did. And
/// whether one's color was opaque and isn't now, or the other way (`opacity`).
#[derive(Clone, Copy, Default)]
pub(crate) struct Patch {
    pub(crate) at: usize,
    pub(crate) end: usize,
    pub(crate) within: Option<[f32; 4]>,
    pub(crate) fits: bool,
    pub(crate) changed: bool,
    pub(crate) recolored: bool,
    pub(crate) opacity: bool,
    /// A glyph run's origin, rounded (see [`run_at`]).
    pub(crate) run_at: [f32; 2],
}

/// Whether two records are the same, word for word.
pub(crate) fn same_words<const N: usize>(a: &[u32; N], b: &[u32; N]) -> bool {
    let mut diff = 0;
    for k in 0..N {
        diff |= a[k] ^ b[k];
    }
    diff == 0
}

/// Whether an instance recolored from `was` to `now` was opaque and isn't, or the other way.
pub(crate) fn opacity_changes(was: u32, now: u32) -> bool {
    (was >> 24 == 255) != (now >> 24 == 255)
}

/// How many unchanged colors a patch writes rather than start another copy.
pub(crate) const COLOR_GAP: u32 = 64;
/// As [`COLOR_GAP`], for instances: 2 KiB.
pub(crate) const HOT_GAP: u32 = 64;
/// As [`COLOR_GAP`], for cold records: 2 KiB.
pub(crate) const COLD_GAP: u32 = 32;

/// Takes instances `cut` out of the ranges `items` draws.
pub(crate) fn carve(items: &mut Vec<PassItem>, cut: Range<u32>) {
    let mut k = 0;
    while k < items.len() {
        let PassItem::Instances(r) = items[k].clone() else {
            k += 1;
            continue;
        };
        if r.start >= cut.end || cut.start >= r.end {
            k += 1;
            continue;
        }
        let (left, right) = (r.start..cut.start.max(r.start), cut.end.min(r.end)..r.end);
        match (left.is_empty(), right.is_empty()) {
            (true, true) => {
                items.remove(k);
            }
            (false, true) => {
                items[k] = PassItem::Instances(left);
                k += 1;
            }
            (true, false) => {
                items[k] = PassItem::Instances(right);
                k += 1;
            }
            (false, false) => {
                items[k] = PassItem::Instances(left);
                items.insert(k + 1, PassItem::Instances(right));
                k += 2;
            }
        }
    }
}

/// Sorts ranges and merges those that overlap or are at most `gap` apart, in place.
pub(crate) fn merge_ranges(ranges: &mut Vec<Range<u32>>, gap: u32) {
    // A patch writes in order: most come sorted.
    if !ranges.is_sorted_by_key(|r| r.start) {
        ranges.sort_unstable_by_key(|r| r.start);
    }
    let mut n = 0;
    for k in 0..ranges.len() {
        let w = ranges[k].clone();
        if n > 0 && ranges[n - 1].end + gap >= w.start {
            ranges[n - 1].end = ranges[n - 1].end.max(w.end);
        } else {
            ranges[n] = w;
            n += 1;
        }
    }
    ranges.truncate(n);
}

impl Build {
    /// What a display list draws; `full` says some glyphs were left out because the atlas filled up.
    /// `changing` tells the commands that have changed before, and `spare` lends its vectors' room.
    pub(crate) fn run(
        list: &DisplayList,
        atlas: &mut Atlas,
        engine: &mut dyn GlyphSource,
        changing: &[bool],
        spare: Spare,
    ) -> Build {
        profiling::scope!("ruin build records");
        let page = [0, 0, list.size.0.ceil() as i32, list.size.1.ceil() as i32];
        let Spare {
            layer_budget,
            squeeze,
            prev,
            mut hot,
            mut colors,
            mut colds,
            mut clips,
            mut stops,
            mut xforms,
            mut xf_info,
            mut passes,
            mut hosts,
            mut records,
            mut clips_through,
            scratch:
                Scratch {
                    mut colds_written,
                    mut open,
                    mut masks,
                    items: mut item_pool,
                    mut faded,
                    mut programs,
                },
        } = spare;
        programs.begin();
        for pass in passes.drain(..) {
            let mut items = pass.items;
            items.clear();
            item_pool.push(items);
        }
        colds_written.clear();
        open.clear();
        open.push((0, 1.0, [0.0; 4], 0));
        masks.clear();
        faded.clear();
        clips_through.clear();
        // Room for about as many instances as the last build drew, or for a first, an instance or two per command
        // and one per glyph with a quarter more to grow into: made once, not grown into by copying, and what a first
        // build leaves unused given back after (see [`fit`]). Cold records likewise; spaced tiles carry one extra gap record.
        let instances = match prev.hot.len() {
            0 => 2 * list.cmds.len() + list.glyphs.len() + list.glyphs.len().div_ceil(4),
            drawn => drawn + drawn / 8,
        };
        room(&mut hot, instances);
        room(&mut colors, instances);
        let cold = match colds.len() {
            0 => list.cmds.len() + 1,
            made => (made + made / 8).min(list.cmds.len() + 1),
        };
        room(&mut colds, cold);
        colds.push(Cold::default());
        clips.clear();
        clips.push(ClipRecord {
            rect: [0.0; 4],
            radii: [0.0; 4],
            bounds: EVERYWHERE,
            parent: 0,
            xform: 0,
            alpha: 0,
            flags: 0,
        });
        stops.clear();
        xforms.clear();
        xforms.push(XformRecord::of(&Xf::IDENTITY));
        xf_info.clear();
        // A page in a 3D scene is seen from anywhere, all of it in perspective: text is drawn from fields, paths from their
        // edges, and nothing is thought to hide what's behind it.
        let page_xf = match list.in_world {
            true => Xf::projective(&vector::projective_of(&vector::IDENTITY)),
            false => Xf::IDENTITY,
        };
        xf_info.push(XfInfo {
            simple: false,
            ..XfInfo::new(0, vector::IDENTITY, None, page_xf)
        });
        passes.push(Pass {
            bounds: page,
            items: item_pool.pop().unwrap_or_default(),
            composited: true,
            target: 0,
            offset: [0; 2],
            late: false,
            kind: PassKind::Root,
        });
        hosts.clear();
        records.clear();
        records.reserve(list.cmds.len());
        let mut b = Build {
            hot,
            colors,
            colds,
            colds_written,
            clips,
            stops,
            stops_written: Vec::new(),
            restopped: Vec::new(),
            xforms,
            xf_info,
            passes,
            hosts,
            open,
            masks,
            item_pool,
            programs,
            clip: 0,
            xform: 0,
            full: false,
            images_full: false,
            textured: Vec::new(),
            records,
            patch: None,
            roomy: false,
            prev,
            prev_shift: 0,
            index: 0,
            run_key: 0,
            run_whole: NOT_WHOLE,
            moving: false,
            motion_scales: [1.0; 2],
            motion_reshapes: false,
            rounding: false,
            any_moving: false,
            layer_budget,
            layer_texels: 0,
            path_texels: 0.0,
            path_budget: match squeeze {
                0 => PATH_TEXELS,
                1 => PATH_TEXELS / 4.0,
                _ => 0.0,
            },
            squeeze,
            // With no room for masks, not even the first path's, which past a budget is the last to have one.
            edges_from: if squeeze > 1 { 0 } else { usize::MAX },
            faded,
            blends: Vec::new(),
            filters: Vec::new(),
            projections: Vec::new(),
            projection_plan: crate::paint::projection_layers(&list.cmds, DrawnIn::when(list.in_world)),
            projection_next: 0,
            animated_filters: Vec::new(),
            filter_logs: Vec::new(),
            backdrops: Vec::new(),
            clips_through,
            masks_through: Vec::new(),
            backdrops_through: Vec::new(),
            in_world: list.in_world,
            sheet: None,
        };
        if b.prev.epoch != Some(atlas.epoch) {
            b.prev.records.clear();
        }
        // A canvas color is the root pass's first instance, drawn over what the host drew under the page: a page
        // without one is see-through. It reaches far past any page, the same whatever the page's size, so a view
        // scrolled past an edge shows it and a page that grows needn't move it. In a 3D scene, it's the panel.
        if !list.canvas.is_transparent() {
            let (w, h) = (page[2] as f32, page[3] as f32);
            let hot = Hot {
                rect: match list.in_world {
                    true => [0.0, 0.0, list.size.0, list.size.1],
                    false => [-CANVAS_REACH, -CANVAS_REACH, 2.0 * CANVAS_REACH, 2.0 * CANVAS_REACH],
                },
                kind: FILL,
                clip: 0,
                transform: 0,
                more: 0,
            };
            b.place(hot, None, None, pack(list.canvas), [0.0, 0.0, w, h]);
        }
        atlas.set_text_fields(list.text_fields);
        atlas.letters.start();
        let pop_fade = Cmd::PopOpacity;
        for (i, cmd) in list.cmds.iter().enumerate() {
            // Past the budget, a layer is built as a fade: its contents draw in the pass it's in.
            let fade;
            let cmd = match cmd {
                // A blended layer isn't left out: as a fade, it wouldn't be blended.
                Cmd::PushLayer { opacity, blend } => {
                    let over = *blend == BlendMode::Normal && b.layer_texels >= b.layer_budget;
                    b.faded.push(over);
                    if over {
                        fade = Cmd::PushOpacity { opacity: *opacity };
                        &fade
                    } else {
                        cmd
                    }
                }
                Cmd::PopLayer if b.faded.pop() == Some(true) => &pop_fade,
                _ => cmd,
            };
            b.roomy = changing.get(i).copied().unwrap_or(false);
            let record = b.step(list, i, cmd, atlas, engine);
            b.records.push(record);
            if atlas.looks_ahead(i) && b.xform == 0 {
                atlas.letters_after(engine, list, i + 1);
            }
        }
        while b.open.len() > 1 {
            b.pop_layer();
        }
        // Closed innermost first.
        b.filter_logs.sort_unstable_by_key(|l| l.cmd);
        b
    }

    /// Builds command `i` of `list`, `cmd` (itself, or what a layer past the budget is built as), and returns its
    /// record: what a full build and a splice do for each command they draw.
    pub(crate) fn step(
        &mut self,
        list: &DisplayList,
        i: usize,
        cmd: &Cmd,
        atlas: &mut Atlas,
        engine: &mut dyn GlyphSource,
    ) -> CmdRecord {
        self.index = i;
        self.run_whole = NOT_WHOLE;
        let first = self.hot.len() as u32;
        let (clip, xform) = (self.clip, self.xform);
        let pass = self.open.last().expect("the root pass is open").0 as u32;
        // A layer's composite is drawn when it closes, and follows its `PushLayer`'s transition.
        let owner = match cmd {
            Cmd::PopLayer => self.open.last().map_or(i, |o| o.3),
            _ => i,
        };
        // A transform a transition moves is drawn through its value now (`set_time` moves it from there).
        let motion = motion_of(list, i);
        self.moving = motion.is_some();
        self.motion_scales = motion.map_or([1.0; 2], |k| list.tracks[k].scales());
        self.motion_reshapes = motion.is_some_and(|k| list.tracks[k].reshapes());
        self.rounding = matches!(cmd, Cmd::Host { .. }) && radius_of(list, i).is_some();
        self.any_moving |= self.moving;
        // What's drawn in a texture first, of a page in a 3D scene, is on a flat page of its own.
        if matches!(
            cmd,
            Cmd::PushLayer { .. }
                | Cmd::PushFilter(_)
                | Cmd::PushMask { .. }
                | Cmd::Backdrop { .. }
                | Cmd::Host { .. }
                | Cmd::Effect { .. }
        ) {
            self.open_sheet();
        }
        let filter = filter_of(list, i);
        match (motion, filter) {
            (_, Some(k)) => match cmd {
                Cmd::Backdrop { steps, .. } => {
                    self.backdrop(steps, Some(FilterAnimationOpen::new(k, &list.tracks[k], list.time)))
                }
                _ => self.push_animated_filter(k, &list.tracks[k], list.time),
            },
            (Some(k), _) => self.cmd(
                &crate::paint::animated(cmd, &list.tracks[k], list.time),
                &list.glyphs,
                atlas,
                engine,
            ),
            (None, _) => self.cmd(cmd, &list.glyphs, atlas, engine),
        }
        self.moving = false;
        self.close_sheet();
        let track = if filter.is_some() { 0 } else { track_of(list, owner) };
        if track != 0 {
            let end = self.hot.len();
            tag(&mut self.hot[first as usize..end], track);
        }
        // A `PushOpacity` fades by the transition tied to it.
        if let (Cmd::PushOpacity { .. }, true) = (cmd, track != 0) {
            let c = &mut self.clips[self.clip as usize];
            c.flags = FADES | track << 16;
        }
        if matches!(cmd, Cmd::PushClip(_)) && track != 0 {
            self.clips[self.clip as usize].flags = RADIUS_CLIP | track << 16;
        }
        // A `PopLayer`'s composite belongs to its `PushLayer` (see `pop_layer`); a `PushOpacity`'s record is
        // its clip record.
        let (first, count) = match cmd {
            Cmd::PushLayer { .. } => (NO_COMPOSITE, 0),
            Cmd::PopLayer | Cmd::PopOpacity => (first, 0),
            Cmd::PushOpacity { .. } => (self.clip, 0),
            Cmd::PushTransform(_) => (self.xform, 0),
            // One drawn directly has its transform record, as a `PushTransform`.
            Cmd::PushProjection(_) if self.xform != xform => (self.xform, 0),
            Cmd::PushProjection(_) => (LAYERED, 0),
            _ => (first, self.hot.len() as u32 - first),
        };
        let (key, at) = match cmd {
            Cmd::Glyphs { origin, .. } => (self.run_key, run_at(*origin)),
            _ => (0, [0.0; 2]),
        };
        CmdRecord {
            first,
            count,
            clip,
            pass,
            xform,
            key,
            at,
            whole: self.run_whole,
        }
    }

    /// This build's vectors, for the next.
    pub(crate) fn spare(self) -> Spare {
        Spare {
            prev: self.prev,
            hot: self.hot,
            colors: self.colors,
            colds: self.colds,
            clips: self.clips,
            stops: self.stops,
            xforms: self.xforms,
            xf_info: self.xf_info,
            passes: self.passes,
            hosts: self.hosts,
            records: self.records,
            clips_through: self.clips_through,
            scratch: Scratch {
                colds_written: self.colds_written,
                open: self.open,
                masks: self.masks,
                items: self.item_pool,
                faded: self.faded,
                programs: self.programs,
            },
            layer_budget: self.layer_budget,
            squeeze: self.squeeze,
        }
    }

    pub(crate) fn clip_bounds(&self) -> Bounds {
        self.clips[self.clip as usize].bounds
    }

    /// The record of a mask clip inside the current clip and transform: its rect is where the mask lies in its
    /// transform's coordinates, radii.xy its atlas corner, radii.z how many pixels a side each texel covers when
    /// the mask was too big to keep whole (0 when it's whole), and radii.w [`MASK_CLIP`] to mark it (`clip_mask` in
    /// paint.wgsl). One that covers nothing is an empty rectangle; one the atlas has no room for sets `full`.
    pub(crate) fn mask_clip(&mut self, c: &ClipPath, atlas: &mut Atlas) -> ClipRecord {
        let (ox, oy, sub) = snap_path(&c.transform);
        let (rect, radii) = match self.room(atlas, |a| a.clip(c, sub)) {
            Ok(Some((s, k))) => {
                let (size, k) = ([s.w * k as f32, s.h * k as f32], if k > 1 { k as f32 } else { 0.0 });
                (
                    [ox + s.x, oy + s.y, size[0], size[1]],
                    [s.u() as f32, s.v() as f32, k, MASK_CLIP],
                )
            }
            Ok(None) => ([0.0; 4], [0.0; 4]),
            Err(()) => {
                self.full = true;
                ([0.0; 4], [0.0; 4])
            }
        };
        let device = self
            .xf()
            .device_bounds([rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]]);
        ClipRecord {
            rect,
            radii,
            bounds: self.path_clip_bounds(device),
            parent: self.clip,
            xform: self.xform,
            alpha: self.clips[self.clip as usize].alpha,
            flags: 0,
        }
    }

    /// Makes room in the atlas when a full build finds none, keeping the masks of everything drawn so far (see
    /// [`Atlas::evict`]). Returns whether to try again: once nothing can go, the rest of the build doesn't ask.
    pub(crate) fn evict(&mut self, atlas: &mut Atlas) -> bool {
        if !atlas.may_evict {
            return false;
        }
        if !atlas.evict(self.masks_drawn()) {
            atlas.may_evict = false;
            return false;
        }
        // The last list's glyph runs may draw from what went.
        self.prev.records.clear();
        true
    }

    /// The corners, in the atlas, of the masks drawn so far.
    pub(crate) fn masks_drawn(&self) -> impl Iterator<Item = u32> {
        let colds = &self.colds;
        let corner = |u: f32, v: f32| u as u32 | (v as u32) << 16;
        let instances = self.hot.iter().filter_map(move |h| match h.kind & KIND {
            BARE_GLYPH => Some(h.more),
            GLYPH => colds.get(h.more as usize).map(|c| corner(c.aux0[0], c.aux0[1])),
            _ => None,
        });
        let clips = self
            .clips
            .iter()
            .filter(|c| c.flags & FADES == 0 && c.radii[3] == MASK_CLIP)
            .map(move |c| corner(c.radii[0], c.radii[1]));
        instances.chain(clips)
    }

    /// What `put` gives, making room in the atlas and asking again while it finds none: letting go of what this build
    /// doesn't draw, then (a full build's) adding a layer.
    pub(crate) fn room<T>(
        &mut self,
        atlas: &mut Atlas,
        mut put: impl FnMut(&mut Atlas) -> Result<T, ()>,
    ) -> Result<T, ()> {
        let mut got = put(atlas);
        while got.is_err() && (self.evict(atlas) || (atlas.may_grow && atlas.add_layer())) {
            got = put(atlas);
        }
        got
    }

    /// The open transform.
    pub(crate) fn xf(&self) -> Xf {
        xf_at(&self.xf_info, self.xform as usize)
    }

    /// The scale of [`Build::xf`], and whether it's seen in perspective, without composing one that only moves from its
    /// parent's.
    #[inline]
    pub(crate) fn xf_scale(&self) -> (f32, bool) {
        let i = &self.xf_info[self.xform as usize];
        let xf = if i.relative {
            &self.xf_info[i.parent as usize].xf
        } else {
            &i.xf
        };
        if i.relative && (xf.persp.is_some() || !vector::is_translation(&i.local)) {
            let xf = self.xf();
            return (xf.scale, xf.persp.is_some());
        }
        (xf.scale, xf.persp.is_some())
    }

    /// Whether a transition moves an open transform, or one is [`XfInfo::loose`].
    pub(crate) fn in_motion(&self) -> bool {
        let mut x = self.xform as usize;
        while x != 0 {
            if (self.any_moving && self.xf_info[x].moving) || self.xf_info[x].loose {
                return true;
            }
            x = self.xf_info[x].parent as usize;
        }
        false
    }

    /// Whether a transition moves an open transform.
    pub(crate) fn moving_here(&self) -> bool {
        let mut x = self.xform as usize;
        while x != 0 && self.any_moving {
            if self.xf_info[x].moving {
                return true;
            }
            x = self.xf_info[x].parent as usize;
        }
        false
    }

    /// Pins the open transforms a transition moves where they are now: something inside them can't be moved by
    /// rewriting their records (paint repaints it each frame instead).
    pub(crate) fn pin_motions(&mut self) {
        if !self.any_moving {
            return;
        }
        let mut x = self.xform as usize;
        while x != 0 {
            self.xf_info[x].moving = false;
            x = self.xf_info[x].parent as usize;
        }
    }

    /// A clip path's bounds, where it is in device pixels (`device`) inside the current clip: inside a
    /// [`XfInfo::loose`] transform, those around it, as a plain clip's are when its transform moves, so they hold
    /// wherever a patch puts it (the shader covers its shape).
    pub(crate) fn path_clip_bounds(&self, device: [f32; 4]) -> [f32; 4] {
        if self.loose() {
            self.clip_bounds()
        } else {
            intersect(self.clip_bounds(), device)
        }
    }

    /// Whether no open transform is a projection, or seen in perspective.
    pub(crate) fn flat(&self) -> bool {
        let mut x = self.xform as usize;
        while x != 0 {
            if self.xf_info[x].h.is_some() || self.xf_info[x].xf.persp.is_some() {
                return false;
            }
            x = self.xf_info[x].parent as usize;
        }
        true
    }

    /// Whether an open transform is [`XfInfo::loose`].
    pub(crate) fn loose(&self) -> bool {
        let mut x = self.xform as usize;
        while x != 0 {
            if self.xf_info[x].loose {
                return true;
            }
            x = self.xf_info[x].parent as usize;
        }
        false
    }

    /// Limits how much a patch may scale the open transforms, `lo` to `hi` times what they scale by now, for what's
    /// being drawn to stay as a build would draw it: each scales what's inside it by as much. Inside one a
    /// transition moves, a patch scales what's drawn as it was built until the transition ends, which builds it
    /// again.
    pub(crate) fn keep_scales(&mut self, lo: f32, hi: f32) {
        if self.patch.is_some() || self.xform == 0 {
            return;
        }
        if self.moving_here() {
            return;
        }
        let mut x = self.xform as usize;
        while x != 0 {
            let s = &mut self.xf_info[x].scales;
            *s = [s[0].max(lo), s[1].min(hi)];
            x = self.xf_info[x].parent as usize;
        }
    }

    /// Whether the paths and clip paths inside the open transform are covered from their edges at any scale, by
    /// programs made for a range of scales ([`Build::units`]): inside a [`XfInfo::zoomed`] one, so zooming a map
    /// makes them again only once it's zoomed past that range, and rasterizes no masks of them that it can cover so.
    pub(crate) fn snaps_units(&self) -> bool {
        !matches!(self.units(), crate::paint::edges::Units::Drawn)
    }

    /// What the programs of the paths and clip paths inside the open transform are made for: inside a
    /// [`XfInfo::zoomed`] one that scales evenly, the scale it was cut for ([`XfInfo::cut`]), so they're the same
    /// at any scale a patch zooms it to, until it's zoomed past what they're good for; inside another zoomed one,
    /// a power of two of their scale, at or below it ([`crate::paint::edges::snap_unit`]); inside one a transition
    /// moves that magnifies them at any time, a scale for all of them ([`crate::paint::edges::motion_cut`]), as
    /// only its record is rewritten as it runs; elsewhere, their scale.
    pub(crate) fn units(&self) -> crate::paint::edges::Units {
        use crate::paint::edges::{MASK_SCALE, Units, motion_cut};
        let mut x = self.xform as usize;
        let mut moving = false;
        while x != 0 {
            let info = &self.xf_info[x];
            moving |= info.moving;
            if info.zoomed {
                if self.xf().persp.is_some() {
                    return Units::Drawn;
                }
                let open = &self.xf_info[self.xform as usize];
                return if info.cut > 0.0 && open.cut_at as usize == x {
                    Units::Cut(info.cut, open.cut_rel)
                } else {
                    Units::PowerOfTwo
                };
            }
            x = info.parent as usize;
        }
        // In perspective, everything's covered from its edges as it is.
        if !moving || self.xf().persp.is_some() {
            return Units::Drawn;
        }
        match self.motion_range() {
            range @ [_, most] if most > MASK_SCALE && most.is_finite() => Units::Motion(motion_cut(range)),
            _ => Units::Drawn,
        }
    }

    /// How little and how much the open transforms scale what's inside them, whatever the time: each as it is, or
    /// one a transition moves over all of it, multiplied together (as far as they could go at once).
    pub(crate) fn motion_range(&self) -> [f32; 2] {
        let mut x = self.xform as usize;
        let [mut least, mut most] = [1.0f32; 2];
        while x != 0 {
            let info = &self.xf_info[x];
            let [lo, hi] = match info.moving {
                true => info.motion,
                false => crate::style::transition::plane_scales(&info.local),
            };
            (least, most) = (least * lo, most * hi);
            x = info.parent as usize;
        }
        [least, most]
    }

    /// Marks the open transforms transitions move as ones a path or picture is drawn inside ([`XfInfo::motion_paths`]).
    pub(crate) fn mark_motion_paths(&mut self) {
        let mut x = self.xform as usize;
        while x != 0 {
            let info = &mut self.xf_info[x];
            info.motion_paths |= info.moving;
            x = info.parent as usize;
        }
    }

    /// Gives `info`, the `k`th transform, opened by `local`, its [`XfInfo::cut`] when it's zoomed and scales
    /// evenly: the scale it was cut for before (or that a patch picked for it, `RenderCore::xf_cut`) while its
    /// programs still hold at the scale it's at, or one for that scale (`edges::cut_for`); or, for one inside a
    /// cut transform, its way from that one.
    pub(crate) fn cut_transform(&self, info: &mut XfInfo, k: usize, local: &vector::Transform) {
        use crate::paint::edges::{cut_for, even_scale, keeps_cut};
        if info.xf.persp.is_some() {
            return;
        }
        if info.zoomed
            && let Some(scale) = even_scale(&info.xf.fwd)
        {
            let cut = self.prev.cut(self.index, k);
            info.cut = if cut > 0.0 && keeps_cut(scale, cut) {
                cut
            } else {
                cut_for(scale)
            };
            info.cut_at = k as u32;
            return;
        }
        let parent = &self.xf_info[info.parent as usize];
        if parent.cut_at != 0 {
            info.cut_at = parent.cut_at;
            info.cut_rel = vector::concat(&parent.cut_rel, local);
        }
    }

    /// The scales a patch may give the open transforms for a program made `coarser` (as [`Build::units`] says) to
    /// cover what's inside: inside a [`XfInfo::zoomed`] one, those a build makes the same program for, those its
    /// cut holds for or from the power of two it was made for up to twice that; elsewhere the scale it was made for
    /// alone.
    pub(crate) fn keep_edge_scales(&mut self, units: &crate::paint::edges::Units, coarser: f32) {
        use crate::paint::edges::Units;
        match units {
            Units::Cut(..) => self.keep_cut_scales(),
            Units::PowerOfTwo => self.keep_scales(1.0 / coarser, 2.0 / coarser * (1.0 - 1e-6)),
            Units::Drawn => self.keep_same_scale(),
            // Made for every scale the transition gives it.
            Units::Motion(_) => {}
        }
    }

    /// The scales a patch may give the open transforms for programs made for the cut of the zoomed one they're
    /// drawn in ([`crate::paint::edges::Units::Cut`]): while [`crate::paint::edges::PROGRAM_SCALES`] holds them,
    /// from the scale it was cut for. (Each of those it's in, and those inside it, scale it as much as they scale
    /// themselves.)
    pub(crate) fn keep_cut_scales(&mut self) {
        let mut x = self.xform as usize;
        while x != 0 && !self.xf_info[x].zoomed {
            x = self.xf_info[x].parent as usize;
        }
        let info = &self.xf_info[x];
        if x == 0 || info.cut <= 0.0 || info.built[0] <= 0.0 {
            return self.keep_same_scale();
        }
        let [lo, hi] = crate::paint::edges::PROGRAM_SCALES;
        let k = info.cut / info.built[0];
        self.keep_scales(lo * k, hi * k * (1.0 - 1e-6));
    }

    /// Keeps a patch from scaling the open transforms: what's inside was made for the scale it's at.
    pub(crate) fn keep_same_scale(&mut self) {
        self.keep_scales(1.0 - 1e-6, 1.0 + 1e-6);
    }

    /// Marks the open transforms as ones a patch can't change alone: something inside them has bounds that were
    /// worked out through them.
    pub(crate) fn bounds_through_transforms(&mut self) {
        let mut x = self.xform as usize;
        while x != 0 {
            self.xf_info[x].simple = false;
            x = self.xf_info[x].parent as usize;
        }
    }

    /// Adds an instance to the current pass, drawn through the open transform, unless its bounds (in that
    /// transform's coordinates) are outside its clips. Layer and canvas composites are in page pixels. Under a
    /// transform, nothing is left out, so changing the transform alone can bring it into view.
    pub(crate) fn push(&mut self, inst: Instance, bounds: Bounds) {
        let composite = matches!(inst.kind, LAYER | HOST | MASKED | BLUR);
        if composite && let Some(s) = self.sheet_here() {
            // A sheet's: where it stands in the scene, in the clips and fades around it.
            let own = std::mem::replace(&mut self.clip, s.clip);
            let (hot, cold) = inst.split(s.clip, s.composite);
            if let Some(visible) = self.visible(s.composite, bounds) {
                self.place(hot, cold, None, inst.color, visible);
            }
            self.clip = own;
            return;
        }
        let xform = if composite { 0 } else { self.xform };
        let Some(visible) = self.visible(xform, bounds) else {
            return;
        };
        let (hot, cold) = inst.split(self.clip, xform);
        let extra = inst.tile_gap.map(|gap| Cold {
            radii: [gap[0], gap[1], 0.0, 0.0],
            ..Cold::default()
        });
        self.place(hot, cold, extra, inst.color, visible);
    }

    /// [`Build::push`] for a bare glyph, its atlas corner at `u`, `v`: what a page draws most of, so it goes
    /// straight to its record.
    pub(crate) fn push_glyph(&mut self, rect: [f32; 4], u: u32, v: u32, color: u32) {
        let xform = self.xform;
        let bounds = [rect[0], rect[1], rect[0] + rect[2], rect[1] + rect[3]];
        let Some(visible) = self.visible(xform, bounds) else {
            return;
        };
        // The atlas is at most the device's largest texture, which is narrower than 65536.
        let hot = Hot {
            rect,
            kind: BARE_GLYPH,
            clip: self.clip,
            transform: xform,
            more: u | v << 16,
        };
        self.place(hot, None, None, color, visible);
    }

    /// Where `bounds`, in transform `xform`'s coordinates, are visible in device pixels inside the clips, or
    /// `None` when that's nowhere and no transform could change it.
    #[inline]
    pub(crate) fn visible(&self, xform: u32, bounds: Bounds) -> Option<Bounds> {
        let device = if xform == 0 {
            bounds
        } else {
            device_bounds_at(&self.xf_info, xform as usize, bounds)
        };
        let visible = intersect(device, self.clip_bounds());
        (!is_empty(visible) || xform != 0).then_some(visible)
    }

    /// Writes an instance's parts, in place when patching, and adds it to the pass that draws what's `visible`.
    #[inline]
    pub(crate) fn place(&mut self, mut hot: Hot, cold: Option<Cold>, extra: Option<Cold>, color: u32, visible: Bounds) {
        let textured = hot.kind == IMAGE && cold.is_some_and(|c| c.tracks != 0);
        if let Some(p) = &mut self.patch {
            let v = visible;
            let inside = p
                .within
                .is_none_or(|[x0, y0, x1, y1]| is_empty(v) || (v[0] >= x0 && v[1] >= y0 && v[2] <= x1 && v[3] <= y1));
            if p.at < p.end && inside {
                let old = self.hot[p.at];
                if let Some(cold) = cold {
                    // The rest goes where the old instance's was; a bare glyph or a blank had none to reuse.
                    if old.kind & KIND == BARE_GLYPH || old.more == 0 {
                        p.fits = false;
                        return;
                    }
                    // A new extra record cannot overwrite the next instance. Rebuild when this
                    // instance's allocation grows; updates within its existing pair stay in place.
                    if let Some(extra) = extra {
                        if !has_tile_gaps(old.kind, &self.colds[old.more as usize]) {
                            p.fits = false;
                            return;
                        }
                        let slot = &mut self.colds[old.more as usize + 1];
                        if !same_words(cold_words(slot), cold_words(&extra)) {
                            *slot = extra;
                            p.changed = true;
                            self.colds_written.push(old.more + 1..old.more + 2);
                        }
                    }
                    hot.more = old.more;
                    let slot = &mut self.colds[old.more as usize];
                    if !same_words(cold_words(slot), cold_words(&cold)) {
                        *slot = cold;
                        p.changed = true;
                        self.colds_written.push(old.more..old.more + 1);
                    }
                }
                if !p.changed && !same_words(hot_words(&old), hot_words(&hot)) {
                    p.changed = true;
                }
                if self.colors[p.at] != color {
                    p.recolored = true;
                    p.opacity |= opacity_changes(self.colors[p.at], color);
                }
                self.hot[p.at] = hot;
                self.colors[p.at] = color;
                if textured {
                    self.textured.push(p.at as u32);
                }
                p.at += 1;
            } else {
                p.fits = false;
            }
            return;
        }
        if let Some(cold) = cold {
            hot.more = self.colds.len() as u32;
            self.colds.push(cold);
            if let Some(extra) = extra {
                self.colds.push(extra);
            }
        }
        let index = self.hot.len() as u32;
        self.hot.push(hot);
        self.colors.push(color);
        if textured {
            self.textured.push(index);
        }
        let pass = if is_empty(visible) {
            self.open.last().expect("the root pass is open").0
        } else {
            self.grow_drawn(visible)
        };
        let items = &mut self.passes[pass].items;
        match items.last_mut() {
            Some(PassItem::Instances(r)) if r.end == index => r.end += 1,
            _ => items.push(PassItem::Instances(index..index + 1)),
        }
    }

    /// Writes a glyph of a run placed all at once (see [`Build::place_run`]) at `origin`, snapped, to record `at`
    /// and the next, widening `bounds` to hold it.
    #[inline(always)]
    pub(crate) fn direct_glyph(&mut self, at: &mut usize, bounds: &mut Bounds, origin: (f32, f32), slot: AtlasSlot) {
        let hot = bare_glyph(origin, slot, (self.clip, self.xform), bounds);
        if self.patch.is_some() {
            self.hot[*at] = hot;
        } else {
            self.hot.push(hot);
        }
        *at += 1;
    }

    /// Places the bare glyphs a run wrote to records `start..end`, whose union is `bounds`, as
    /// [`Build::push_glyph`] would each: all at once when the clip holds them all with no transform, or else one by
    /// one, leaving out those outside the clip. Built afresh, they're the last records; patched, they're the
    /// command's own slots from where its patch is at, written over without comparing (its glyphs changed).
    /// Returns whether they were placed all at once.
    pub(crate) fn place_run(&mut self, start: usize, end: usize, bounds: Bounds, color: u32) -> bool {
        if start == end {
            return true;
        }
        let c = self.clip_bounds();
        // Through a transform that only moves, each glyph's device bounds are its own moved, so their union is
        // `bounds` moved: they're all inside the clip, as without one, when that is.
        let k = self.xform as usize;
        let bounds = if k == 0 || moves_only_at(&self.xf_info, k) {
            device_bounds_at(&self.xf_info, k, bounds)
        } else {
            [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY]
        };
        let whole =
            !is_empty(bounds) && bounds[0] >= c[0] && bounds[1] >= c[1] && bounds[2] <= c[2] && bounds[3] <= c[3];
        if let Some(p) = &mut self.patch {
            let inside =
                |[x0, y0, x1, y1]: [f32; 4]| bounds[0] >= x0 && bounds[1] >= y0 && bounds[2] <= x1 && bounds[3] <= y1;
            if whole && p.within.is_none_or(inside) {
                let colors = &mut self.colors[start..end];
                if colors.iter().any(|&c| c != color) {
                    colors.fill(color);
                    p.recolored = true;
                }
                p.at = end;
                return true;
            }
            // One by one, each written where the patch is at, which is never past where it was read.
            for k in start..end {
                let hot = self.hot[k];
                let [x, y, w, h] = hot.rect;
                if let Some(visible) = self.visible(hot.transform, [x, y, x + w, y + h]) {
                    self.place(hot, None, None, color, visible);
                }
            }
            return false;
        }
        if whole {
            // Each is visible whole, so together they draw `bounds`.
            self.colors.resize(end, color);
            let pass = self.grow_drawn(bounds);
            let items = &mut self.passes[pass].items;
            let (from, to) = (start as u32, end as u32);
            match items.last_mut() {
                Some(PassItem::Instances(r)) if r.end == from => r.end = to,
                _ => items.push(PassItem::Instances(from..to)),
            }
            return true;
        }
        // Kept in place, in order, without those `push` would leave out.
        let mut kept = start;
        for k in start..end {
            let hot = self.hot[k];
            let [x, y, w, h] = hot.rect;
            let Some(visible) = self.visible(hot.transform, [x, y, x + w, y + h]) else {
                continue;
            };
            self.hot[kept] = hot;
            self.colors.push(color);
            let pass = if is_empty(visible) {
                self.open.last().expect("the root pass is open").0
            } else {
                self.grow_drawn(visible)
            };
            let index = kept as u32;
            let items = &mut self.passes[pass].items;
            match items.last_mut() {
                Some(PassItem::Instances(r)) if r.end == index => r.end += 1,
                _ => items.push(PassItem::Instances(index..index + 1)),
            }
            kept += 1;
        }
        self.hot.truncate(kept);
        false
    }

    /// Grows what the innermost open pass drew by `visible`, and returns the pass.
    pub(crate) fn grow_drawn(&mut self, visible: Bounds) -> usize {
        let (pass, _, drawn, _) = self.open.last_mut().expect("the root pass is open");
        *drawn = if is_empty(*drawn) {
            visible
        } else {
            [
                drawn[0].min(visible[0]),
                drawn[1].min(visible[1]),
                drawn[2].max(visible[2]),
                drawn[3].max(visible[3]),
            ]
        };
        *pass
    }

    /// Whether the current clip, or one it's inside, has rounded corners or is turned or stretched.
    pub(crate) fn clip_rounded(&self) -> bool {
        let mut i = self.clip as usize;
        while i != 0 {
            let c = &self.clips[i];
            let clips = c.flags & FADES == 0;
            if clips
                && (c.flags & RADIUS_CLIP != 0
                    || c.radii != [0.0; 4]
                    || !moves_only_at(&self.xf_info, c.xform as usize))
            {
                return true;
            }
            i = self.clips[i].parent as usize;
        }
        false
    }

    /// Built afresh, the glyph run being built (its key in `run_key`, its origin `origin`) from the instances the
    /// last upload drew it with, moved, when it drew the same run from the same fraction of a pixel (text that
    /// moved by whole pixels, as a resize moves it), all placed at once with no transform, and this one has no
    /// transform either. Returns whether it did. The same glyphs snap to the same pixels, moved, so it's what
    /// looking up each glyph again would draw.
    pub(crate) fn moved_run(&mut self, origin: [f32; 2], color: u32) -> bool {
        // Where a glyph's record is doesn't depend on the transform it's drawn through. Any record with the run's
        // key will do: the one as far back as the last run found was, or else the nearest within a slide's reach,
        // which then tells where the next are.
        let (key, records) = (self.run_key, &self.prev.records);
        if records.is_empty() {
            return false;
        }
        let fits = |p: isize| {
            usize::try_from(p)
                .ok()
                .and_then(|p| records.get(p))
                .is_some_and(|r| r.whole != NOT_WHOLE && r.key == key)
        };
        let here = self.index as isize + self.prev_shift;
        let Some(p) = std::iter::once(here)
            .chain((1..=PREV_REACH).flat_map(|d| [here + d, here - d]))
            .find(|&p| fits(p))
        else {
            return false;
        };
        self.prev_shift = p - self.index as isize;
        let rec = self.prev.records[p as usize];
        let at = origin.map(round_px);
        let (dx, dy) = (at[0] - rec.at[0], at[1] - rec.at[1]);
        let start = self.hot.len();
        let mut bounds = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
        let from = rec.first as usize;
        for k in from..from + rec.whole as usize {
            let mut hot = self.prev.hot[k];
            let [x, y, w, h] = &mut hot.rect;
            (*x, *y) = (*x + dx, *y + dy);
            bounds = [
                bounds[0].min(*x),
                bounds[1].min(*y),
                bounds[2].max(*x + *w),
                bounds[3].max(*y + *h),
            ];
            hot.clip = self.clip;
            hot.transform = self.xform;
            // The transition it followed, if any, isn't necessarily this one's.
            hot.kind &= KIND;
            self.hot.push(hot);
        }
        let end = self.hot.len();
        if self.place_run(start, end, bounds, color) {
            self.run_whole = rec.whole;
        }
        true
    }

    /// How many empty instances a glyph run of `drawn` gets to grow into: a quarter more, or once it has changed
    /// before, half as many again and three at least (a number of up to six digits drawn with four takes any other).
    pub(crate) fn run_spare(&self, drawn: u32) -> u32 {
        if self.roomy {
            drawn.div_ceil(2).max(3)
        } else {
            drawn.div_ceil(4)
        }
    }

    /// Reserves `n` empty instances (a zero-sized rectangle draws nothing) after the last one, for the command
    /// being built to grow into when it's patched. Patching pads its own instances instead.
    pub(crate) fn push_spare(&mut self, n: u32) {
        if self.patch.is_some() {
            return;
        }
        if n == 0 {
            return;
        }
        let pass = self.open.last().expect("the root pass is open").0;
        let index = self.hot.len() as u32;
        let end = index as usize + n as usize;
        self.hot.resize(end, Hot::default());
        self.colors.resize(end, 0);
        let items = &mut self.passes[pass].items;
        match items.last_mut() {
            Some(PassItem::Instances(r)) if r.end == index => r.end += n,
            _ => items.push(PassItem::Instances(index..index + n)),
        }
    }

    /// A fill gradient's stops, followed by its ramp header and strip if it has them ([`strip`]): sets `inst`'s
    /// first stop, stop count and [`GRADIENT_RAMP`] flag.
    pub(crate) fn gradient(&mut self, inst: &mut Instance, stops: &[Stop]) {
        let (at, count, ramp) = self.ramp(stops);
        inst.stops = at;
        inst.flags = count;
        if ramp {
            inst.aux1[0] |= GRADIENT_RAMP;
        }
    }

    /// Where `stops` and their ramp go: their first stop, their count and whether a ramp header follows them. A
    /// patched gradient whose stops are the ones its instance has keeps them; one recolored, or whose stops moved,
    /// is written over its old ones when it fits in their room, its strip with them, so a patch uploads only those
    /// records.
    fn ramp(&mut self, stops: &[Stop]) -> (u32, u32, bool) {
        let count = stops.len();
        let start = self.stops.len();
        self.stops.extend(stops.iter().map(|s| StopRecord {
            offset: s.offset,
            color: pack(s.color),
        }));
        // What the patched instance had: its stops and header.
        let instance = self.patch.as_ref().filter(|p| p.at < p.end).map(|p| p.at);
        let old = instance
            .and_then(|i| self.hot.get(i))
            .filter(|old| matches!(old.kind & KIND, LINEAR | RADIAL | CONIC) && old.more != 0)
            .and_then(|old| self.colds.get(old.more as usize))
            .filter(|cold| cold.flags as usize == count && cold.stops as usize + count <= start)
            .map(|cold| (cold.stops as usize, cold.aux1[0] & GRADIENT_RAMP != 0));
        if let Some((at, had)) = old
            && same_stops(&self.stops[at..at + count], &self.stops[start..])
        {
            self.stops.truncate(start);
            return (at as u32, count as u32, had);
        }
        let has = strip::extend(&mut self.stops, start);
        let made = self.stops.len() - start;
        if let Some((at, had)) = old {
            let room = count + if had { strip::len_at(&self.stops, at + count) } else { 0 };
            if made <= room && at + room <= start {
                self.stops.copy_within(start.., at);
                self.stops.truncate(start);
                self.stops_written.push(at..at + made);
                self.restopped.extend(instance.map(|i| i as u32));
                return (at as u32, count as u32, has);
            }
        }
        (start as u32, count as u32, has)
    }

    pub(crate) fn stops(&mut self, stops: &[Stop]) -> (u32, u32) {
        // A patched gradient whose stops are the ones its instance has keeps them, rather than appending them
        // again: a bar that changes width each frame then writes no stops.
        if let Some(p) = &self.patch
            && p.at < p.end
            && let Some(old) = self.hot.get(p.at)
            && old.kind & KIND != BARE_GLYPH
            && old.more != 0
            && let Some(cold) = self.colds.get(old.more as usize)
            && let Some(kept) = self.stops.get(cold.stops as usize..).and_then(|s| s.get(..stops.len()))
            && cold.flags as usize == stops.len()
            && kept
                .iter()
                .zip(stops)
                .all(|(k, s)| k.offset.to_bits() == s.offset.to_bits() && k.color == pack(s.color))
        {
            return (cold.stops, cold.flags);
        }
        let start = self.stops.len() as u32;
        self.stops.extend(stops.iter().map(|s| StopRecord {
            offset: s.offset,
            color: pack(s.color),
        }));
        (start, stops.len() as u32)
    }
}

/// Whether two runs of stops are the same, bit for bit.
fn same_stops(a: &[StopRecord], b: &[StopRecord]) -> bool {
    bytemuck::cast_slice::<_, u32>(a) == bytemuck::cast_slice::<_, u32>(b)
}
