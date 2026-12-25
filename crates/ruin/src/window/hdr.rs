//! A window that shows colors brighter than white ([`Options::hdr`](crate::window::Options::hdr)): what its surface
//! is, and what the page is made for it to take.

use crate::gpu::{Display, Encoding, HdrOutput, wgpu};

/// The luminance of scRGB's 1 on Windows, in cd/m².
const SCRGB_WHITE: f32 = 80.0;

/// The page's output into the window, and what it was made for.
pub(crate) struct HdrWindow {
    pub(crate) output: HdrOutput,
    /// Whether the surface takes light past white.
    bright: bool,
}

/// What the display `info` tells of takes in extended linear sRGB: `None` when it shows nothing past white, or can't
/// be asked.
fn display(info: &wgpu::DisplayHdrInfo) -> Option<Display> {
    // macOS gives a window more than white once it asks for it, and tells how much it may get.
    let apple = info.headroom.and_then(|h| h.potential.or(h.current));
    let headroom = apple.or_else(|| info.tone_map_headroom()).filter(|h| *h > 1.0)?;
    let white = match info.luminance {
        // Windows: a number is so many cd/m², and white is where the user put it.
        Some(l) => l.sdr_white_nits.map_or(1.0, |w| w / SCRGB_WHITE),
        None => 1.0,
    };
    Some(Display {
        encoding: Encoding::Linear(white),
        headroom,
    })
}

impl HdrWindow {
    /// Makes `config` a surface past white, where `surface` and the display have one; on another it stays as it is, and
    /// what's past white only glows.
    pub(crate) fn new(
        surface: &wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        config: &mut wgpu::SurfaceConfiguration,
    ) -> HdrWindow {
        let float = surface.get_capabilities(adapter).color_spaces(HdrOutput::PAGE_FORMAT);
        let display = display(&surface.display_hdr_info(adapter))
            .filter(|_| float.contains(wgpu::SurfaceColorSpaces::EXTENDED_SRGB_LINEAR));
        if display.is_some() {
            config.format = HdrOutput::PAGE_FORMAT;
            config.color_space = wgpu::SurfaceColorSpace::ExtendedSrgbLinear;
            config.view_formats = Vec::new();
        }
        let mut output = HdrOutput::new(device, config.format.remove_srgb_suffix());
        output.set_display(display.unwrap_or(Display::SDR));
        HdrWindow {
            output,
            bright: display.is_some(),
        }
    }

    /// What the display shows, in words.
    pub(crate) fn described(&self) -> String {
        match (self.bright, self.output.display()) {
            (true, Display { encoding, headroom }) => {
                format!("hdr: the display goes to {headroom:.1} times white ({encoding:?})")
            }
            _ => "hdr: this display shows nothing past white, or doesn't say: what's brighter only glows".into(),
        }
    }

    /// Asks the display again, as the window may be on another or its brightness changed.
    pub(crate) fn follow(&mut self, surface: &wgpu::Surface<'static>, adapter: &wgpu::Adapter) {
        if self.bright
            && let Some(display) = display(&surface.display_hdr_info(adapter))
        {
            self.output.set_display(display);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_display_says_where_white_is_and_what_is_past_it() {
        let windows = |high, max, white| wgpu::DisplayHdrInfo {
            luminance: Some(wgpu::DisplayLuminance {
                max_nits: Some(max),
                sdr_white_nits: white,
                ..Default::default()
            }),
            coarse: Some(wgpu::DisplayCoarseRange {
                high_dynamic_range: Some(high),
                ..Default::default()
            }),
            ..Default::default()
        };
        let mac = |current, potential| wgpu::DisplayHdrInfo {
            headroom: Some(wgpu::DisplayHeadroom {
                current: Some(current),
                potential: Some(potential),
                ..Default::default()
            }),
            ..Default::default()
        };
        let linear = |white, headroom| {
            Some(Display {
                encoding: Encoding::Linear(white),
                headroom,
            })
        };
        assert_eq!(display(&windows(true, 1000.0, Some(200.0))), linear(2.5, 5.0));
        // One whose HDR is off is bright, but not past white; and one that can't say where white is, isn't told.
        assert_eq!(display(&windows(false, 400.0, Some(80.0))), None);
        assert_eq!(display(&windows(true, 1000.0, None)), None);
        assert_eq!(display(&mac(1.0, 16.0)), linear(1.0, 16.0));
        assert_eq!(display(&mac(1.0, 1.0)), None);
        assert_eq!(display(&wgpu::DisplayHdrInfo::default()), None);
    }
}
