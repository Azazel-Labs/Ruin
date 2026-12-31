//! A reading app for e-readers. On a computer it opens in a window.

#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

mod books;
#[cfg(target_os = "linux")]
mod device;
#[cfg(any(test, target_os = "linux"))]
mod ink;
mod reader;
#[cfg(any(test, target_os = "linux"))]
mod show;
#[cfg(feature = "window")]
mod window;

use std::path::PathBuf;
use std::process::ExitCode;

use reader::Reader;

/// Where the app keeps what was read: beside the program.
fn kept() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_extension("kept")
}

fn keep(what: &str) {
    if let Err(e) = std::fs::write(kept(), what) {
        eprintln!("can't keep what was read: {e}");
    }
}

fn main() -> ExitCode {
    let mut doc = reader::page();
    let reader = Reader::new(&mut doc, &std::fs::read_to_string(kept()).unwrap_or_default());
    match run(doc, reader) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn run(doc: ruin::Document, reader: Reader) -> Result<(), String> {
    #[cfg(feature = "window")]
    {
        let set = |name| std::env::var_os(name).is_some_and(|v| !v.is_empty());
        if !cfg!(target_os = "linux") || set("WAYLAND_DISPLAY") || set("DISPLAY") {
            return window::run(doc, reader);
        }
    }
    #[cfg(target_os = "linux")]
    {
        let (screen, heard) = device::open()?;
        return show::Shown::new(doc, reader, screen).run(&heard, keep);
    }
    #[cfg(not(target_os = "linux"))]
    {
        _ = (doc, reader);
        Err("this is for e-readers: build it with the feature `window` to see it here".to_owned())
    }
}
