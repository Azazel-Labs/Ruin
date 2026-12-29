//! Which e-reader this is, and what's its own: the screen, and how the fingers on it are told.

mod kobo;
mod remarkable;
mod touch;

use std::sync::mpsc;

use crate::ink::Screen;
use crate::show::Heard;

/// How the touch panel lies behind the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Panel {
    /// Its rows are the screen's columns.
    pub turned: bool,
    /// It counts from the right, or from the bottom, once turned.
    pub from_right: bool,
    pub from_bottom: bool,
}

/// The screen, and what comes from the fingers on it.
pub fn open() -> Result<(Box<dyn Screen>, mpsc::Receiver<Heard>), String> {
    let (screen, panel) = match remarkable::model() {
        Some(model) => remarkable::open(model)?,
        None => kobo::open()?,
    };
    let (to, heard) = mpsc::channel();
    touch::start(panel, screen.size(), &to)?;
    Ok((screen, heard))
}
