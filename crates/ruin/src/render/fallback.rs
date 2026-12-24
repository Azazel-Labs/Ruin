//! What the render core did with the last display list it was given, and, when it built its draw data again
//! whole rather than patching or splicing it, why.

use super::*;
use crate::document::RenderNote;

/// How the render core took in the last change: see [`RenderCore::last_update`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RenderPath {
    /// Nothing yet.
    #[default]
    None,
    /// Built whole by [`RenderCore::prepare`].
    Prepare,
    /// Patched in place.
    Patch,
    /// Spliced: what was cut stopped drawing and only what was added was built.
    Splice,
    /// A patch or a splice that couldn't be taken, built whole instead ([`RenderUpdate::fallback`] says why).
    Rebuilt,
    /// Only the clock moved ([`RenderCore::set_time`]).
    Time,
}

impl RenderPath {
    /// Every path, in order.
    pub const ALL: [RenderPath; 6] = [
        RenderPath::None,
        RenderPath::Prepare,
        RenderPath::Patch,
        RenderPath::Splice,
        RenderPath::Rebuilt,
        RenderPath::Time,
    ];

    /// A short name, for a log line.
    pub fn name(self) -> &'static str {
        match self {
            RenderPath::None => "none",
            RenderPath::Prepare => "prepare",
            RenderPath::Patch => "patch",
            RenderPath::Splice => "splice",
            RenderPath::Rebuilt => "rebuilt",
            RenderPath::Time => "time",
        }
    }
}

/// Why the render core built its draw data again whole rather than patching or splicing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RenderFallback {
    /// Nothing was prepared before.
    NotPrepared,
    /// The page changed size.
    PageResized,
    /// The list's length doesn't match what was drawn (with what a splice cut and added).
    CommandCountChanged,
    /// Splices left too many dead items, clips or transforms behind; a build compacts them.
    TooManyLeftovers,
    /// An image drawn from a host texture changed or was spliced, which changes its texture binding.
    ExternalImage,
    /// A canvas or an effect was cut, which leaves its slot behind.
    HostCut,
    /// A 3D-transformed group came to hold a canvas, a filter or a clip path, or stopped holding one, so it changes
    /// between drawn directly and drawn as a pass; or a splice cut or added one drawn as a pass.
    ProjectionPlanChanged,
    /// Splices and patches left more dead instances than live ones.
    DeadInstances,
    /// What a splice added opens a layer, mask, filter or clip path, or is a canvas.
    NotInGroups,
    /// What a splice added has no drawn neighbor to go beside.
    NoAnchor,
    /// A transform was added inside one a transition moves.
    TransformInMotion,
    /// The atlas or the image atlas ran out of room while building what changed.
    AtlasFull,
    /// The canvas color came or went (it's the first instance).
    CanvasChanged,
    /// A rounded canvas's radius transition started or ended.
    HostRadius,
    /// A filter transition started or ended, which can change the passes.
    FilterTrack,
    /// The transitions need more room than the buffer has.
    TrackRoom,
    /// A clip path changed what it holds, or opens something new.
    ClipPathChanged,
    /// A clip or fade changed in a way that can't be rewritten in place.
    ClipChanged,
    /// A transform started or stopped following a transition, or a 3D one turned into or out of view.
    TransformChanged,
    /// A transform changed with a layer, filter or canvas inside it whose bounds were worked out through it.
    TransformHoldsPass,
    /// A transform scaled past the sizes what's inside it was drawn for (once each time a zoom doubles or halves).
    TransformZoomed,
    /// A mask inside a transform that changed would change size, or come into or out of view.
    MaskResized,
    /// A backdrop inside a transform that changed, or whose box was resized, would grow past its passes, come into
    /// or out of view, or reach past the pass it's drawn in.
    BackdropResized,
    /// A layer, mask, filter, projection or backdrop changed (passes are only made by a build).
    PassChanged,
    /// A canvas or an effect changed in a way its slot can't follow.
    HostChanged,
    /// A command that opens something outgrew the instances it was given.
    Outgrown,
    /// Patched gradients appended more stops than a full upload holds.
    StopsGrown,
}

impl RenderFallback {
    /// Every reason, in order.
    pub const ALL: [RenderFallback; 27] = [
        RenderFallback::NotPrepared,
        RenderFallback::PageResized,
        RenderFallback::CommandCountChanged,
        RenderFallback::TooManyLeftovers,
        RenderFallback::ExternalImage,
        RenderFallback::HostCut,
        RenderFallback::ProjectionPlanChanged,
        RenderFallback::DeadInstances,
        RenderFallback::NotInGroups,
        RenderFallback::NoAnchor,
        RenderFallback::TransformInMotion,
        RenderFallback::AtlasFull,
        RenderFallback::CanvasChanged,
        RenderFallback::HostRadius,
        RenderFallback::FilterTrack,
        RenderFallback::TrackRoom,
        RenderFallback::ClipPathChanged,
        RenderFallback::ClipChanged,
        RenderFallback::TransformChanged,
        RenderFallback::TransformHoldsPass,
        RenderFallback::TransformZoomed,
        RenderFallback::MaskResized,
        RenderFallback::BackdropResized,
        RenderFallback::PassChanged,
        RenderFallback::HostChanged,
        RenderFallback::Outgrown,
        RenderFallback::StopsGrown,
    ];

    /// The reason [`RenderFallback::name`] names.
    pub fn from_name(name: &str) -> Option<RenderFallback> {
        RenderFallback::ALL.into_iter().find(|f| f.name() == name)
    }

    /// A short name, kebab case.
    pub fn name(self) -> &'static str {
        self.text().0
    }

    /// What happened, as a sentence.
    pub fn why(self) -> &'static str {
        self.text().1
    }

    fn text(self) -> (&'static str, &'static str) {
        match self {
            RenderFallback::NotPrepared => ("not-prepared", "nothing was drawn before"),
            RenderFallback::PageResized => ("page-resized", "the page changed size"),
            RenderFallback::CommandCountChanged => ("command-count-changed", "the list changed length"),
            RenderFallback::TooManyLeftovers => (
                "too-many-leftovers",
                "splices left too many dead items, clips or transforms behind",
            ),
            RenderFallback::ExternalImage => (
                "external-image",
                "an image drawn from a host texture changed or was spliced",
            ),
            RenderFallback::HostCut => ("host-cut", "a canvas or an effect was cut from the list"),
            RenderFallback::ProjectionPlanChanged => (
                "projection-plan-changed",
                "a 3D-transformed group came to hold a canvas, filter or clip path, or stopped holding one, or one drawn as a pass was spliced",
            ),
            RenderFallback::DeadInstances => (
                "dead-instances",
                "splices and patches left more dead instances than live ones",
            ),
            RenderFallback::NotInGroups => (
                "not-in-groups",
                "what was spliced in opens a layer, mask, filter or clip path",
            ),
            RenderFallback::NoAnchor => ("no-anchor", "what was spliced in has no drawn neighbor to go beside"),
            RenderFallback::TransformInMotion => (
                "transform-in-motion",
                "a transform was added inside one a transition moves",
            ),
            RenderFallback::AtlasFull => ("atlas-full", "an atlas ran out of room"),
            RenderFallback::CanvasChanged => ("canvas-changed", "the canvas color came or went"),
            RenderFallback::HostRadius => ("host-radius", "a rounded canvas's radius transition started or ended"),
            RenderFallback::FilterTrack => ("filter-track", "a filter transition started or ended"),
            RenderFallback::TrackRoom => ("track-room", "the transitions outgrew their buffer"),
            RenderFallback::ClipPathChanged => ("clip-path-changed", "a clip path changed what it holds"),
            RenderFallback::ClipChanged => ("clip-changed", "a clip or a fade changed shape"),
            RenderFallback::TransformChanged => (
                "transform-changed",
                "a transform started or stopped following a transition, or a 3D one turned into or out of view",
            ),
            RenderFallback::TransformHoldsPass => (
                "transform-holds-pass",
                "a transform changed with a layer, filter or canvas inside bounded where it was",
            ),
            RenderFallback::TransformZoomed => (
                "transform-zoomed",
                "a transform scaled past the sizes what's inside was drawn for",
            ),
            RenderFallback::MaskResized => (
                "mask-resized",
                "a mask inside a transform that changed would change size, or come into or out of view",
            ),
            RenderFallback::BackdropResized => (
                "backdrop-resized",
                "a backdrop inside a transform that changed, or whose box was resized, would grow past its passes, \
                 come into or out of view, or reach past its pass",
            ),
            RenderFallback::PassChanged => ("pass-changed", "a layer, mask, filter, projection or backdrop changed"),
            RenderFallback::HostChanged => ("host-changed", "a canvas or an effect changed shape"),
            RenderFallback::Outgrown => ("outgrown", "a command that opens something outgrew its instances"),
            RenderFallback::StopsGrown => ("stops-grown", "patched gradients appended too many stops"),
        }
    }
}

impl std::fmt::Display for RenderFallback {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.why())
    }
}

/// What the render core did with the last change it was given: how it took it in, why it built whole if it fell
/// back, and how much it wrote for the GPU.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderUpdate {
    pub path: RenderPath,
    pub fallback: Option<RenderFallback>,
    /// The command whose change it couldn't take in, an index into the list it was given, when the fallback was
    /// one command's (a transform it couldn't move in place, a clip or layer that changed, a canvas that moved);
    /// `None` for one of the whole list's (its length or its page size changed).
    pub cmd: Option<u32>,
    /// Bytes of draw data written for the GPU ([`RenderCore::uploaded`]).
    pub uploaded: u64,
    /// Instances it draws.
    pub instances: u32,
}

impl RenderUpdate {
    /// It, as a document's frame history keeps it ([`Document::note_render`](ruin::document::Document::note_render)).
    pub fn note(&self) -> RenderNote {
        RenderNote {
            path: self.path.name(),
            fallback: self.fallback.map(RenderFallback::name),
            cmd: self.cmd,
            element: None,
            uploaded: self.uploaded,
            instances: u64::from(self.instances),
        }
    }
}

/// The `&'static` name a [`RenderNote`] read from a file holds: a render path's or a reason's.
pub fn render_name(name: &str) -> Option<&'static str> {
    RenderPath::ALL
        .into_iter()
        .map(RenderPath::name)
        .chain(RenderFallback::ALL.into_iter().map(RenderFallback::name))
        .find(|n| *n == name)
}

impl RenderCore {
    /// Builds as `other` would: told which commands changed before (which it gives room to grow) and which
    /// transforms patches moved or zoomed (drawn loose, see [`RenderCore::patch`]), and the scales the zoomed ones'
    /// programs were cut for. For tests that compare a core that patched with a fresh one.
    #[doc(hidden)]
    pub fn follow(&mut self, other: &RenderCore) {
        self.changing.clone_from(&other.changing);
        self.xf_cut.clone_from(&other.xf_cut);
        // As its last build made them.
        self.xf_moved = other
            .xf_info
            .iter()
            .map(|info| {
                if info.zoomed {
                    MOVED | ZOOMED
                } else {
                    u8::from(info.loose) * MOVED
                }
            })
            .collect();
    }

    /// What the last [`RenderCore::prepare`], [`RenderCore::patch`], [`RenderCore::splice`] or
    /// [`RenderCore::set_time`] did: whether it patched, spliced or built whole, and why it built whole when it was
    /// asked to patch or splice.
    pub fn last_update(&self) -> RenderUpdate {
        RenderUpdate {
            path: self.path,
            fallback: self.fallback,
            cmd: self.fallback.and(self.fallback_cmd),
            uploaded: self.update_bytes,
            instances: self.cpu_hot.len() as u32,
        }
    }
}
