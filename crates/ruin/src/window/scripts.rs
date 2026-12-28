//! A window's script blocks: run each frame and reloaded live, with the runtimes [`Options::scripts`] registers.

use std::fmt;
use std::sync::Arc;

#[cfg(doc)]
use super::Options;
use super::Page;
use crate::document::Document;
use crate::script::Scripts;

/// Registers the script runtimes a window's pages run, on the page's thread (runtimes needn't be `Send`): see
/// [`Options::scripts`].
///
/// ```no_run
/// use ruin::script::{Block, Cx, Runtime, ScriptError};
/// use ruin::window::{Options, ScriptSetup};
///
/// /// The game's own scripting language, wrapped as a runtime.
/// struct MyLang;
///
/// impl Runtime for MyLang {
///     fn load(&mut self, cx: &mut Cx<'_>, block: &Block) -> Result<(), ScriptError> {
///         Ok(()) // compile `block.text` and run its top level
///     }
/// }
///
/// let options = Options {
///     scripts: Some(ScriptSetup::new(|scripts| scripts.register(&["text/x-mylang"], MyLang))),
///     ..Options::default()
/// };
/// ruin::window::run("hud.html".as_ref(), options).unwrap();
/// ```
#[derive(Clone)]
pub struct ScriptSetup(Arc<dyn Fn(&mut Scripts) + Send + Sync>);

impl ScriptSetup {
    pub fn new(register: impl Fn(&mut Scripts) + Send + Sync + 'static) -> ScriptSetup {
        ScriptSetup(Arc::new(register))
    }
}

impl fmt::Debug for ScriptSetup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScriptSetup")
    }
}

/// The page's scripts, once they've started, and the clock's time at their last tick.
#[derive(Default)]
pub(super) struct PageScripts {
    scripts: Option<Scripts>,
    ticked: f64,
}

impl PageScripts {
    /// The `src` files to watch.
    pub(super) fn watching(&self) -> bool {
        self.scripts.as_ref().is_some_and(|s| !s.files().is_empty())
    }
}

impl Page {
    fn script_dir(&self) -> std::path::PathBuf {
        self.path.parent().map(|p| p.to_path_buf()).unwrap_or_default()
    }

    /// Starts the page's scripts on the first frame, then gives them the last frame's events and the time since
    /// their last tick: before the page's update, so what they change goes in this frame.
    pub(super) fn run_scripts(&mut self, now: f64) {
        if self.scripts.scripts.is_none() {
            let Some(setup) = self.options.scripts.clone() else {
                return;
            };
            let mut scripts = Scripts::new();
            (setup.0)(&mut scripts);
            let dir = self.script_dir();
            scripts.start(&mut self.doc, &dir);
            self.scripts = PageScripts {
                scripts: Some(scripts),
                ticked: now,
            };
        }
        let Some(scripts) = &mut self.scripts.scripts else {
            return;
        };
        scripts.dispatch(&mut self.doc);
        scripts.tick(&mut self.doc, (now - self.scripts.ticked).max(0.0));
        self.scripts.ticked = now;
        report(scripts);
    }

    /// Reloads the blocks whose `src` files changed.
    pub(super) fn poll_scripts(&mut self) {
        let Some(scripts) = &mut self.scripts.scripts else {
            return;
        };
        if scripts.poll_files(&mut self.doc) > 0 {
            self.redraw = true;
        }
        report(scripts);
    }

    /// Moves the scripts to the page read again, keeping each block's state, before it replaces the old.
    pub(super) fn reopen_scripts(&mut self, new: &mut Document) {
        let dir = self.script_dir();
        if let Some(scripts) = &mut self.scripts.scripts {
            scripts.reopen(&mut self.doc, new, &dir);
            report(scripts);
        }
    }
}

fn report(scripts: &mut Scripts) {
    for problem in scripts.take_problems() {
        eprintln!("{problem}");
    }
}
