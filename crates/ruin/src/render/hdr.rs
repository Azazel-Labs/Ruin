//! What an HDR page becomes on a display: its light past white bloomed, brought within what the display shows, and
//! encoded the way it's taken. Like the rest of the core it calls no GPU: a backend makes the textures and pipelines
//! and draws the passes ([`passes`]) with [`SHADER`].
//!
//! The page is drawn first, by a renderer that keeps light past white ([`RenderCore::set_keeps_light`]), into a float
//! texture of its own, sRGB-encoded as an 8-bit page is, on past 1. What's past white there is what's seen past white,
//! so it's what blooms: light that's covered, clipped away or faded below white doesn't leak.
//!
//! [`RenderCore::set_keeps_light`]: crate::render::RenderCore::set_keeps_light

/// The passes' shader: a triangle over the target (`vs`), and a fragment stage for each [`Stage`].
pub const SHADER: &str = include_str!("hdr.wgsl");

/// The bytes between one pass's uniforms and the next's, and those bound.
pub const UNIFORM_STRIDE: u64 = 256;
pub const UNIFORM_SIZE: u64 = size_of::<Uniforms>() as u64;

/// The most times a bloom's texture is halved.
const MOST_LEVELS: u32 = 9;

/// How a display takes its colors.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Encoding {
    /// sRGB-encoded, clipped at white: an 8-bit target's (`Rgba8Unorm`), as any page is drawn.
    #[default]
    Srgb,
    /// sRGB-encoded, on past 1 along its curve, 1 being SDR's white: an HDR canvas on the web, and macOS's extended
    /// sRGB (wgpu's `ExtendedSrgb`).
    ExtendedSrgb,
    /// Linear light in sRGB's primaries, with SDR's white at this value (wgpu's `ExtendedSrgbLinear`): 1 on macOS, and
    /// on Windows, whose scRGB has 1 for 80 cd/m², SDR white's cd/m² over 80. A target of an sRGB format takes this too,
    /// white at 1: the GPU encodes it, and clips it.
    Linear(f32),
    /// HDR10: PQ in BT.2020's primaries, with SDR's white at this many cd/m² (wgpu's `Bt2100Pq`).
    Pq(f32),
}

/// What a display shows, and how it's told to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Display {
    pub encoding: Encoding,
    /// How many times as bright as SDR's white it gets, at least 1. An SDR display has 1: nothing past white, and all
    /// of the bloom.
    pub headroom: f32,
}

impl Display {
    /// A display with nothing past white, which takes 8-bit sRGB.
    pub const SDR: Display = Display {
        encoding: Encoding::Srgb,
        headroom: 1.0,
    };
}

impl Default for Display {
    fn default() -> Display {
        Display::SDR
    }
}

/// The glow around what's brighter than white: a camera's, or an eye's, which an SDR display needs drawn to look bright
/// at all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bloom {
    /// How much of the light past white spreads out on an SDR display: 0 for no bloom, and no passes for it. A display
    /// with headroom gets less ([`Bloom::on`]), as it shows the light itself.
    pub strength: f32,
    /// About how far it spreads, in pixels of the target.
    pub radius: f32,
}

impl Default for Bloom {
    fn default() -> Bloom {
        Bloom {
            strength: 1.0,
            radius: 64.0,
        }
    }
}

impl Bloom {
    /// None at all.
    pub const NONE: Bloom = Bloom {
        strength: 0.0,
        radius: 0.0,
    };

    /// How strong it is on a display with `headroom`: as much less as that's brighter than SDR's white, so four times
    /// brighter gets a quarter.
    pub fn on(self, headroom: f32) -> f32 {
        self.strength.max(0.0) / headroom.max(1.0)
    }

    /// How many times its texture is halved for a target of `size`: once for a glow a couple of pixels wide, and once
    /// more each time that doubles, while there's something to halve. 0 without a bloom.
    fn levels(self, size: (u32, u32)) -> u32 {
        // NaN too.
        if !(self.strength > 0.0 && self.radius > 0.0) {
            return 0;
        }
        let wanted = self.radius.max(2.0).log2().round() as u32;
        let has = size.0.min(size.1).max(1).ilog2();
        wanted.min(has).clamp(1, MOST_LEVELS)
    }
}

/// Whether a page may have anything brighter than white, and so anything to bloom.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Light {
    PastWhite,
    UpToWhite,
}

ruin_css::when!(Light: PastWhite else UpToWhite);

/// What a pass draws: its fragment stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    /// The page's light past white, at half the size (`fs_bright`).
    Bright,
    /// A level of the bloom at half its size (`fs_down`).
    Down,
    /// A level of the bloom added to the one twice its size, whose own is dimmed for it (`fs_up`, blended
    /// `One, SrcAlpha`).
    Up,
    /// The page and its bloom, as the display takes them (`fs_out`).
    Out,
}

impl Stage {
    /// Its entry point in [`SHADER`].
    pub fn entry(self) -> &'static str {
        match self {
            Stage::Bright => "fs_bright",
            Stage::Down => "fs_down",
            Stage::Up => "fs_up",
            Stage::Out => "fs_out",
        }
    }
}

/// A texture the passes read or draw into.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Surface {
    /// The float texture the page is drawn into.
    Page,
    /// The bloom at this level: 0 is half the page's size, and each after it half the last ([`level_size`]).
    Level(u32),
    /// The display's.
    Target,
}

/// A pass: what it draws, from which texture, into which. Its uniforms are at its place in [`passes`]'s list times
/// [`UNIFORM_STRIDE`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pass {
    pub stage: Stage,
    pub from: Surface,
    pub to: Surface,
    pub uniforms: Uniforms,
}

/// A pass's uniforms, as the shader reads them.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Uniforms {
    /// One over the size of the texture it reads.
    texel: [f32; 2],
    /// [`Stage::Up`]: the share of the sum that comes from the wider level. [`Stage::Out`]: the bloom's strength.
    amount: f32,
    headroom: f32,
    /// [`Encoding`], as `hdr.wgsl` numbers it, and its white.
    encoding: u32,
    white: f32,
    pad: [u32; 2],
}

/// The size of the bloom's level `k` for a page of `size`.
pub fn level_size(size: (u32, u32), k: u32) -> (u32, u32) {
    let half = |v: u32| v.div_ceil(1 << (k + 1)).max(1);
    (half(size.0), half(size.1))
}

/// How much of the light each wider level takes from the ones before it. Less than an even share, so a glow is brightest
/// close by, and falls off smoothly.
const SPREAD: f32 = 0.55;

/// Sets `out` to the passes that show a page of `size` on `display`, in order: just [`Stage::Out`] when there's nothing
/// to bloom, as when no color drawn is past white (`light`; see [`RenderCore::has_light`]).
///
/// [`RenderCore::has_light`]: crate::render::RenderCore::has_light
pub fn passes(out: &mut Vec<Pass>, size: (u32, u32), display: Display, bloom: Bloom, light: Light) {
    out.clear();
    let levels = if light == Light::PastWhite {
        bloom.levels(size)
    } else {
        0
    };
    let from = |s: (u32, u32), amount| Uniforms {
        texel: [1.0 / s.0.max(1) as f32, 1.0 / s.1.max(1) as f32],
        amount,
        ..Uniforms::default()
    };
    if levels > 0 {
        out.push(Pass {
            stage: Stage::Bright,
            from: Surface::Page,
            to: Surface::Level(0),
            uniforms: from(size, 0.0),
        });
    }
    for k in 1..levels {
        out.push(Pass {
            stage: Stage::Down,
            from: Surface::Level(k - 1),
            to: Surface::Level(k),
            uniforms: from(level_size(size, k - 1), 0.0),
        });
    }
    for k in (1..levels).rev() {
        out.push(Pass {
            stage: Stage::Up,
            from: Surface::Level(k),
            to: Surface::Level(k - 1),
            uniforms: from(level_size(size, k), SPREAD),
        });
    }
    let headroom = if display.headroom.is_finite() {
        display.headroom.max(1.0)
    } else {
        1.0
    };
    let (encoding, white) = match display.encoding {
        Encoding::Srgb => (0, 1.0),
        Encoding::ExtendedSrgb => (1, 1.0),
        Encoding::Linear(white) => (2, white),
        Encoding::Pq(nits) => (3, nits),
    };
    out.push(Pass {
        stage: Stage::Out,
        from: Surface::Page,
        to: Surface::Target,
        uniforms: Uniforms {
            headroom,
            encoding,
            white,
            ..from(level_size(size, 0), if levels > 0 { bloom.on(headroom) } else { 0.0 })
        },
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn made(size: (u32, u32), display: Display, bloom: Bloom, light: Light) -> Vec<Pass> {
        let mut out = Vec::new();
        passes(&mut out, size, display, bloom, light);
        out
    }

    #[test]
    fn a_page_with_no_light_or_no_bloom_takes_one_pass() {
        for (bloom, light) in [(Bloom::default(), Light::UpToWhite), (Bloom::NONE, Light::PastWhite)] {
            let made = made((800, 600), Display::SDR, bloom, light);
            assert_eq!(made.len(), 1);
            assert_eq!((made[0].stage, made[0].uniforms.amount), (Stage::Out, 0.0));
        }
    }

    #[test]
    fn a_wider_bloom_takes_a_pass_down_and_one_up_more() {
        let count = |radius| {
            let bloom = Bloom { strength: 1.0, radius };
            made((800, 600), Display::SDR, bloom, Light::PastWhite).len()
        };
        assert_eq!((count(2.0), count(4.0), count(64.0)), (2, 4, 12));
        // However wide it's asked to be, or small the page is.
        assert!(count(1e9) <= 2 * MOST_LEVELS as usize);
        assert_eq!(made((1, 1), Display::SDR, Bloom::default(), Light::PastWhite).len(), 2);
        // Each pass reads what another drew, never the texture it draws into.
        for p in made((333, 77), Display::SDR, Bloom::default(), Light::PastWhite) {
            assert_ne!(p.from, p.to);
        }
    }

    #[test]
    fn a_brighter_display_gets_less_bloom() {
        let amount = |headroom| {
            let display = Display {
                headroom,
                ..Display::SDR
            };
            made((800, 600), display, Bloom::default(), Light::PastWhite)
                .last()
                .unwrap()
                .uniforms
                .amount
        };
        assert_eq!((amount(1.0), amount(2.0), amount(4.0)), (1.0, 0.5, 0.25));
        // Nonsense from a driver is an SDR display.
        assert_eq!((amount(0.0), amount(f32::NAN), amount(f32::INFINITY)), (1.0, 1.0, 1.0));
    }
}
