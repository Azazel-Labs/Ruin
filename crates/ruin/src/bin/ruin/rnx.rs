//! Pages in `.rnx` files: `ruin view ui/main.rnx`, and the commands that draw or check a page.

use std::path::{Path, PathBuf};

use ruin::rnx::{App, Ui};
use ruin::rune::{ToValue, Value};
use ruin::{Diagnostic, Document, Severity, Sources, Viewport};

/// What the command line gives such a page.
#[derive(Clone, Debug, Default)]
pub(crate) struct Given {
    /// `--prop name=value`
    pub props: Vec<(String, String)>,
    /// `--in page.html`
    pub page: Option<PathBuf>,
}

impl Given {
    /// Reads what's after `--prop`.
    pub fn prop(&mut self, text: &str) -> Result<(), String> {
        let (name, value) = text
            .split_once('=')
            .filter(|(name, _)| !name.trim().is_empty())
            .ok_or_else(|| format!("bad --prop `{text}`: expected name=value"))?;
        self.props.push((name.trim().to_owned(), value.to_owned()));
        Ok(())
    }

    /// The app whose main file is `file`.
    pub fn app(&self, file: &Path) -> App {
        let mut app = App::new(file);
        for (name, text) in &self.props {
            app = app.prop(name, value(text));
        }
        match &self.page {
            Some(page) => app.page(page),
            None => app,
        }
    }

    /// Opens it, for a command that draws it itself.
    pub fn open(&self, file: &Path) -> Result<(Document, Page), String> {
        // Without this, it would be a page that says so.
        std::fs::metadata(file).map_err(|e| format!("can't read {}: {e}", file.display()))?;
        let opened = self.app(file).overlay(false).open();
        let (doc, ui) = opened.map_err(|e| {
            let page = self.page.as_deref().unwrap_or(file);
            format!("can't read {}: {e}", page.display())
        })?;
        Ok((
            doc,
            Page {
                ui,
                said: String::new(),
            },
        ))
    }
}

/// A prop as the command line has it: a number or a `bool` where it reads as one, and a text otherwise.
fn value(text: &str) -> Value {
    let value = if let Ok(yes) = text.parse::<bool>() {
        yes.to_value()
    } else if let Ok(whole) = text.parse::<i64>() {
        whole.to_value()
    } else if let Ok(number) = text.parse::<f64>() {
        number.to_value()
    } else {
        text.to_value()
    };
    value.expect("memory for a prop")
}

pub(crate) fn is_one(page: &Path) -> bool {
    page.extension().is_some_and(|e| e.eq_ignore_ascii_case("rnx"))
}

/// Runs `command` with the stack that Linux gives a program. An unoptimized build takes most of the 1 MB it has on Windows to
/// open and run such a page. (`ruin view` has a thread for the page already.)
pub(crate) fn with_room<T: Send>(command: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|threads| {
        let thread = std::thread::Builder::new().name("main".into()).stack_size(8 << 20);
        let ran = thread.spawn_scoped(threads, command).expect("a thread for the page");
        ran.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// Such a page, with what's wrong with it told as it comes up.
pub(crate) struct Page {
    ui: Ui,
    said: String,
}

impl crate::samples::App for Page {
    fn frame(&mut self, doc: &mut Document, _: f64) {
        self.ui.frame(doc);
        if self.ui.problems() != self.said {
            self.ui.problems().clone_into(&mut self.said);
            eprint!("{}", self.said);
        }
    }
}

impl Page {
    /// Runs it for a few frames, and gives everything that's wrong with it and where. That `App` isn't given something is no
    /// mistake in the files, as the program they're for does, and all of their code was checked before it's told.
    pub fn mistakes(&mut self, doc: &mut Document, viewport: Viewport) -> (Vec<Diagnostic>, Sources) {
        doc.set_viewport(viewport);
        for _ in 0..4 {
            self.ui.frame(doc);
            doc.update(viewport);
        }
        let mut all = self.ui.diagnostics().to_vec();
        for d in all.iter_mut().filter(|d| d.code == "missing-prop") {
            d.severity = Severity::Warning;
            let help = "the code was checked, and not run: give it with --prop, or check the page in a test of your app, where \
                        `Ui::problems` is empty";
            d.help = Some(help.into());
        }
        (all, self.ui.sources().clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `check` says of `files`, whose first is the main one, with `props`.
    fn check(files: &[(&str, &str)], props: &[&str]) -> Vec<(Severity, &'static str, String)> {
        let test = std::thread::current().name().unwrap_or_default().replace(':', "-");
        let dir = std::env::temp_dir().join(format!("ruin-rnx-{}-{test}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, text) in files {
            std::fs::write(dir.join(name), text).unwrap();
        }
        let mut given = Given::default();
        props.iter().for_each(|p| given.prop(p).unwrap());
        let found = with_room(|| {
            let (mut doc, mut page) = given.open(&dir.join(files[0].0)).unwrap();
            let viewport = Viewport {
                width: 400.0,
                height: 300.0,
                auto_height: false,
            };
            let all = page.mistakes(&mut doc, viewport).0;
            all.into_iter().map(|d| (d.severity, d.code, d.message)).collect()
        });
        std::fs::remove_dir_all(&dir).unwrap();
        found
    }

    #[test]
    fn a_page_is_checked_with_the_files_it_is_in() {
        let main = ("main.rnx", "mod bits; pub fn App({ n = 1 }) { <bits::Tally n={n} /> }");
        let good = ("bits.rnx", "pub fn Tally({ n: i64 }) { <p>{n + 1}</p> }");
        assert_eq!(check(&[main, good], &[]), []);
        assert_eq!(check(&[main, good], &["n=41"]), []);
        let bad = (
            "bits.rnx",
            "pub fn Tally({ n: i64 }) { <p>{n.up()}</p> } <style>p { colr: red }</style>",
        );
        let all = check(&[main, bad], &[]);
        let codes: Vec<_> = all.iter().map(|(severity, code, _)| (*severity, *code)).collect();
        assert_eq!(
            codes,
            [(Severity::Error, "rune"), (Severity::Error, "unknown-property")]
        );
    }

    #[test]
    fn what_the_app_would_give_is_no_error() {
        let all = check(&[("main.rnx", "pub fn App({ game }) { <p>{game}</p> }")], &[]);
        assert_eq!(
            all,
            [(Severity::Warning, "missing-prop", "`<App>` needs `game`".to_owned())]
        );
    }

    #[test]
    fn props_read_as_what_they_look_like() {
        let shown = |text: &str| {
            let app = "pub fn App({ x }) { if x is bool { \"yes\" } else if x is i64 { x + 1 } else if x is f64 { x + 0.25 } else { x } }";
            let app = App::new(ruin::rnx::Files::new("main.rnx", app)).prop("x", value(text));
            let (doc, ui) = app.open().unwrap();
            assert_eq!(ui.problems(), "");
            doc.text_content(ui.root())
        };
        with_room(|| {
            assert_eq!(["true", "3", "2.5", "3rd"].map(shown), ["yes", "4", "2.75", "3rd"]);
        });
        assert!(Given::default().prop("name").is_err());
    }
}
