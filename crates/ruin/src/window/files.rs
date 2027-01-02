//! The page's files, read again as they change, and the files the system drags over the window or drops on it.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use crate::document::{Document, DragData, DragItem, Input as PageInput, KeyOutcome, Severity, User};

use super::input::FileDrag;
use super::{Page, configure};

/// Prints a document's diagnostics, and returns how many are errors.
pub(super) fn report(doc: &Document, page: &Path, what: &str) -> usize {
    let diagnostics = doc.diagnostics();
    let errors = diagnostics.iter().filter(|d| d.severity == Severity::Error).count();
    eprint!("{}", doc.render_diagnostics(&diagnostics));
    let warnings = diagnostics.len() - errors;
    eprintln!(
        "{what} {}: {errors} error{}, {warnings} warning{}",
        page.display(),
        if errors == 1 { "" } else { "s" },
        if warnings == 1 { "" } else { "s" },
    );
    errors
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

pub(super) fn watch_list(page: &Path, doc: &Document) -> Vec<(PathBuf, Option<SystemTime>)> {
    std::iter::once(page.to_path_buf())
        .chain(doc.linked_files().iter().cloned())
        .map(|p| {
            let t = modified(&p);
            (p, t)
        })
        .collect()
}

impl Page {
    /// Reads the page again if any of its files changed.
    pub(crate) fn poll_files(&mut self) {
        profiling::scope!("ruin check files");
        #[cfg(feature = "script")]
        self.poll_scripts();
        #[cfg(feature = "remote")]
        self.poll_remote();
        #[cfg(feature = "cast")]
        self.poll_cast();
        if self.watched.is_empty() {
            return;
        }
        let changed = self.watched.iter().any(|(p, t)| modified(p) != *t);
        if !changed {
            return;
        }
        match Document::open(&self.path) {
            Ok(mut doc) => {
                configure(&mut doc, &self.options);
                let errors = report(&doc, &self.path, "reloaded");
                // Watch what the new version links to, so fixing an error is noticed too.
                self.watched = watch_list(&self.path, &doc);
                if errors == 0 {
                    // Scrolled places, focus, and what's been typed, checked and picked carry over.
                    doc.keep_state_from(&self.doc);
                    doc.set_clipboard(Some(Box::new(self.clipboard.clone())));
                    doc.set_screen_density(self.doc.screen_density());
                    #[cfg(feature = "script")]
                    self.reopen_scripts(&mut doc);
                    #[cfg(feature = "inspector")]
                    if let Some(inspector) = &mut self.inspector {
                        inspector.replace_page(Some(&self.doc), &mut doc);
                    }
                    self.doc = doc;
                    self.printed = 0;
                    self.started = Instant::now();
                    self.reloaded = true;
                    self.app.reloaded = true;
                    self.redraw = true;
                } else {
                    eprintln!("still showing the last version without errors");
                }
            }
            Err(e) => {
                // Editors often replace a file by deleting and renaming; the next poll sees the new one.
                eprintln!("can't read {}: {e}", self.path.display());
                for (p, t) in &mut self.watched {
                    *t = modified(p);
                }
            }
        }
    }

    /// Tells the page of the files the system drags over the window, or dropped on it, as they're known: the
    /// system tells them one by one, so they're told together, before the next frame. A drop waits for the
    /// first move of the pointer after it (where it is), or a tenth of a second, unless it's `now`.
    pub(crate) fn tell_file_drag(&mut self, now: bool) {
        let files =
            |paths: &[PathBuf]| DragData::new(paths.iter().map(|p| DragItem::file(p.to_string_lossy())).collect());
        let (x, y) = self.on_page(self.cursor.unwrap_or(self.last_cursor));
        if !self.files.told && !self.files.hovered.is_empty() {
            let data = files(&self.files.hovered);
            let r = self.doc.input(User::FIRST, PageInput::DragEnter { data: &data, x, y });
            self.files.told = true;
            self.respond(r);
        }
        let waited = self
            .files
            .dropped_at
            .is_some_and(|t| t.elapsed() >= Duration::from_millis(100));
        if !self.files.dropped.is_empty() && (now || waited) {
            let data = files(&self.files.dropped);
            let r = self.doc.input(
                User::FIRST,
                PageInput::Drop {
                    data: Some(&data),
                    x,
                    y,
                },
            );
            if let KeyOutcome::Dropped(n) = r.outcome
                && self.options.log_events
            {
                println!("dropped {} file(s) on {}", data.items.len(), self.doc.selector(n));
            }
            self.respond(r);
            self.files = FileDrag::default();
        }
    }
}
