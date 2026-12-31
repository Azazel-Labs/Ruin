//! The menu on the Playdate: each frame it reads the buttons and the crank, and draws what changed.
#![cfg_attr(target_os = "none", no_std)]
extern crate alloc;

use alloc::boxed::Box;
use anyhow::Error;
use crankstart::display::Display;
use crankstart::graphics::Graphics;
use crankstart::system::System;
use crankstart::{Game, Playdate, crankstart_game};
use menu::app::App;

/// The most lines sent to `ruin-small-inspect` each frame, of some 140 letters.
#[cfg(feature = "inspect")]
const LINES: usize = 8;

struct Menu {
    app: App,
    inverted: bool,
    #[cfg(feature = "inspect")]
    inspect: menu::app::Inspect,
}

impl Menu {
    fn new(_: &mut Playdate) -> Result<Box<Menu>, Error> {
        Display::get().set_refresh_rate(50.0)?;
        Ok(Box::new(Menu {
            app: App::new(),
            inverted: false,
            #[cfg(feature = "inspect")]
            inspect: menu::app::inspect(),
        }))
    }
}

impl Game for Menu {
    // The buttons are bytes on the Playdate, and already u32 in the simulator.
    #[allow(clippy::useless_conversion)]
    fn update(&mut self, _: &mut Playdate) -> Result<(), Error> {
        let system = System::get();
        system.reset_elapsed_time()?;
        let (held, pushed, _) = system.get_button_state()?;
        self.app
            .input(held.0.into(), pushed.0.into(), system.get_crank_change()?);
        if self.app.inverted() != self.inverted {
            self.inverted ^= true;
            Display::get().set_inverted(self.inverted)?;
        }
        let graphics = Graphics::get();
        #[cfg(feature = "inspect")]
        let input = system.get_elapsed_time()?;
        if let Some((top, bottom)) = self.app.draw(graphics.get_frame()?.try_into()?) {
            // The last of them included.
            graphics.mark_updated_rows(top..=bottom - 1)?;
            self.app.took(system.get_elapsed_time()?);
        }
        #[cfg(feature = "inspect")]
        {
            let all = system.get_elapsed_time()?;
            let took = [input, all - input, all].map(|s| (s * 1e6) as u32);
            self.app
                .tell(&mut self.inspect, took, (&*graphics.get_frame()?).try_into()?);
            for _ in 0..LINES {
                let Some(line) = self.inspect.next_line() else { break };
                System::log_to_console(line);
            }
        }
        Ok(())
    }

    /// `msg state` on the USB cable's serial port.
    #[cfg(feature = "inspect")]
    fn serial_message_callback(&mut self, line: &core::ffi::CStr) -> Result<(), Error> {
        self.inspect.hear(line.to_str().unwrap_or(""));
        Ok(())
    }

    fn draw_and_update_sprites(&self) -> bool {
        false
    }
}

crankstart_game!(Menu);
