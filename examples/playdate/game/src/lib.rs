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

struct Menu {
    app: App,
    inverted: bool,
}

impl Menu {
    fn new(_: &mut Playdate) -> Result<Box<Menu>, Error> {
        Display::get().set_refresh_rate(50.0)?;
        Ok(Box::new(Menu {
            app: App::new(),
            inverted: false,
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
        if let Some((top, bottom)) = self.app.draw(graphics.get_frame()?.try_into()?) {
            // The last of them included.
            graphics.mark_updated_rows(top..=bottom - 1)?;
            self.app.took(system.get_elapsed_time()?);
        }
        Ok(())
    }

    fn draw_and_update_sprites(&self) -> bool {
        false
    }
}

crankstart_game!(Menu);
