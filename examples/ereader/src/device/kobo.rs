//! Kobo's e-readers with a MediaTek chip: the Clara BW and Colour, the Libra Colour and the Elipsa 2E. mezzotint makes the
//! kernel's calls. Older ones have other screens, which it doesn't know yet.

use mezzotint::devices::{Device, Display, by_id, parse_version_tag};
use mezzotint::hwtcon::HwtconPanel;
use mezzotint::{PanelDriver, PanelRect, RefreshPolicy, Source, UpdateClass};
use ruin::epaper::{Area, Sheet};

use super::Panel;
use crate::ink::{Refresh, Screen, dot};

/// Which Kobo this is, if it's one.
fn model() -> Option<&'static Device> {
    let version = std::fs::read_to_string("/mnt/onboard/.kobo/version").ok()?;
    by_id(parse_version_tag(&version)?)
}

/// How each one's touch panel lies, by its maker's name for it. As kobo-core (MIT) has them.
fn panel(device: &Device) -> Panel {
    let from_right = device.codename != "monza";
    Panel {
        turned: true,
        from_right,
        from_bottom: !from_right,
    }
}

pub fn open() -> Result<(Box<dyn Screen>, Panel), String> {
    let device = model().ok_or("this is no reMarkable 1 or 2, and no Kobo that's known here")?;
    if !matches!(device.display, Display::MtkHwtcon) {
        return Err(format!("the {}'s screen isn't one that's known here", device.model));
    }
    let screen = HwtconPanel::open().map_err(|e| format!("can't open the screen: {e}"))?;
    let paper = Paper {
        // The app itself says when to flash.
        driver: PanelDriver::with_policy(screen, RefreshPolicy::never()),
        pixels: Vec::new(),
    };
    Ok((Box::new(paper), panel(device)))
}

struct Paper {
    driver: PanelDriver<HwtconPanel>,
    pixels: Vec<u8>,
}

impl Screen for Paper {
    fn size(&self) -> (u32, u32) {
        let info = self.driver.info();
        (info.width, info.height)
    }

    fn show(&mut self, sheet: &Sheet, area: Area, refresh: Refresh) -> Result<(), String> {
        self.pixels.clear();
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                let light = dot(sheet, x, y, refresh);
                self.pixels.extend([light, light, light, 255]);
            }
        }
        let rect = PanelRect::new(area.x, area.y, area.width, area.height);
        let class = match refresh {
            Refresh::Quick => UpdateClass::Monochrome,
            Refresh::Gray => UpdateClass::Quality,
            Refresh::Flash => UpdateClass::Flash,
        };
        let shown = Source::at(&self.pixels, rect).and_then(|source| self.driver.present(source, Some(rect), class));
        shown.map(drop).map_err(|e| format!("can't draw on the screen: {e}"))
    }
}
