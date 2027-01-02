//! The reMarkable 1 and 2. The first one's screen is the kernel's, and libremarkable makes its calls. The second one's
//! is driven by its maker's own program alone, so there it takes rm2fb, which stands in for the first one's screen
//! where it's loaded into a program (`LD_PRELOAD`).

use libremarkable::framebuffer::common::{display_temp, dither_mode, mxcfb_rect, waveform_mode};
use libremarkable::framebuffer::core::Framebuffer;
use libremarkable::framebuffer::{FramebufferIO, FramebufferRefresh, PartialRefreshMode};
use ruin::epaper::{Area, Sheet};

use super::Panel;
use crate::ink::{Refresh, Screen, dot};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Model {
    One,
    Two,
}

/// Which reMarkable this is, if it's one.
pub fn model() -> Option<Model> {
    let machine = std::fs::read_to_string("/sys/devices/soc0/machine").ok()?;
    match machine.trim() {
        "reMarkable 1.0" | "reMarkable Prototype 1" => Some(Model::One),
        "reMarkable 2.0" => Some(Model::Two),
        _ => None,
    }
}

pub fn open(model: Model) -> Result<(Box<dyn Screen>, Panel), String> {
    let loaded = std::env::var("LD_PRELOAD").unwrap_or_default();
    if model == Model::Two && !loaded.contains("rm2fb") {
        return Err("a reMarkable 2 shows other programs through rm2fb: start this with rm2fb-client".to_owned());
    }
    let panel = Panel {
        turned: false,
        from_right: model == Model::One,
        from_bottom: true,
    };
    Ok((Box::new(Paper(Framebuffer::device("/dev/fb0"))), panel))
}

struct Paper(Framebuffer);

impl Screen for Paper {
    fn size(&self) -> (u32, u32) {
        (self.0.var_screen_info.xres, self.0.var_screen_info.yres)
    }

    fn show(&mut self, sheet: &Sheet, area: Area, refresh: Refresh) -> Result<(), String> {
        let rect = mxcfb_rect {
            top: area.y,
            left: area.x,
            width: area.width,
            height: area.height,
        };
        // Five bits of red, six of green, five of blue.
        let mut dots = Vec::with_capacity((area.width * area.height * 2) as usize);
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                let light = u16::from(dot(sheet, x, y, refresh));
                dots.extend(((light >> 3) << 11 | (light >> 2) << 5 | light >> 3).to_le_bytes());
            }
        }
        self.0.restore_region(rect, &dots)?;
        let (temperature, dither) = (
            display_temp::TEMP_USE_REMARKABLE_DRAW,
            dither_mode::EPDC_FLAG_USE_DITHERING_PASSTHROUGH,
        );
        let wave = match refresh {
            Refresh::Quick => waveform_mode::WAVEFORM_MODE_DU,
            Refresh::Gray => waveform_mode::WAVEFORM_MODE_GC16_FAST,
            Refresh::Flash => {
                self.0
                    .full_refresh(waveform_mode::WAVEFORM_MODE_GC16, temperature, dither, 0, true);
                return Ok(());
            }
        };
        // The next thing that's drawn waits for this one, but the fingers don't.
        self.0
            .partial_refresh(&rect, PartialRefreshMode::Wait, wave, temperature, dither, 0, false);
        Ok(())
    }
}
