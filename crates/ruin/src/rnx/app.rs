use std::path::{Path, PathBuf};
use std::rc::Rc;
#[cfg(feature = "window")]
use std::sync::Arc;

use ruin::{Document, NodeId};
use rune::{ContextError, Module, ToValue, Value};

use super::files::Files;
use super::program::MakeModule;
use super::ui::Ui;
use super::value::value;

/// What a page in `.rnx` files is made of, before it's [mounted](App::mount): see the [module](super).
#[derive(Clone)]
#[must_use = "it's in a page once it's mounted"]
pub struct App {
    pub(super) files: Files,
    pub(super) modules: Vec<MakeModule>,
    pub(super) props: Vec<(String, Value)>,
    pub(super) page: Option<PathBuf>,
    pub(super) overlay: bool,
}

impl App {
    /// The app whose main file is `files`: a path to it, [`files!`](super::files!) in the program, or [`Files`]. The page is
    /// what its component `App` shows.
    pub fn new(files: impl Into<Files>) -> App {
        App {
            files: files.into(),
            modules: vec![],
            props: vec![],
            page: None,
            overlay: cfg!(debug_assertions),
        }
    }

    /// Types and functions of the app's own for its files to use, as a [`rune::Module`]. It's made anew for each version of
    /// the files.
    ///
    /// ```
    /// use ruin::rune::{ContextError, Module};
    ///
    /// fn types() -> Result<Module, ContextError> {
    ///     let mut m = Module::with_crate("game")?;
    ///     m.function("double", |n: i64| n * 2).build()?;
    ///     Ok(m)
    /// }
    ///
    /// let app = ruin::rnx::App::new("ui/main.rnx").module(types);
    /// ```
    pub fn module(mut self, make: impl Fn() -> Result<Module, ContextError> + 'static) -> App {
        self.modules.push(Rc::new(make));
        self
    }

    /// Gives `App` its prop `name`. A type of the app's own is shared: what the page does to it, the app sees, and the other
    /// way around after a [`Ui::refresh`].
    ///
    /// # Panics
    ///
    /// When Rune has no memory for it.
    pub fn prop(mut self, name: &str, given: impl ToValue) -> App {
        self.props.retain(|(n, _)| n != name);
        self.props.push((name.to_owned(), value(given)));
        self
    }

    /// The HTML file that [`App::open`] opens: its stylesheets, and components of its own. The app goes in its element with
    /// the id `app`, or the `<body>` without one.
    pub fn page(mut self, path: impl AsRef<Path>) -> App {
        self.page = Some(path.as_ref().to_owned());
        self
    }

    /// Whether what's wrong is shown over the page too, and not only told by [`Ui::problems`]. Without this, it is in a
    /// debug build.
    pub fn overlay(mut self, shown: bool) -> App {
        self.overlay = shown;
        self
    }

    /// Puts the app in `node` of a page, which should have nothing else in it.
    pub fn mount(self, doc: &mut Document, node: NodeId) -> Ui {
        Ui::new(self, doc, node)
    }

    /// Opens the app's [page](App::page), or an empty one, with the app in it. This page is read again too when one of its
    /// files is saved.
    pub fn open(self) -> std::io::Result<(Document, Ui)> {
        let (doc, ui) = self.open_boxed()?;
        Ok((*doc, ui))
    }

    #[inline(never)]
    fn open_boxed(self) -> std::io::Result<(Box<Document>, Ui)> {
        let mut doc = open_page(self.page.as_deref())?;
        let node = Ui::place(&doc);
        let ui = self.mount(&mut doc, node);
        Ok((doc, ui))
    }

    /// Opens the app in a window of its own, until that's closed. An app that does something itself each frame has
    /// [`window::run_app`](crate::window::run_app) and [`App::mount`] for it.
    #[cfg(feature = "window")]
    pub fn run(make: impl FnOnce() -> App + Send + 'static, mut options: crate::window::Options) -> Result<(), String> {
        let waker = Arc::new(WakesWindow(options.repaint.get_or_insert_default().clone())).into();
        let title = options.title.clone().unwrap_or_else(|| "Ruin".to_owned());
        let app = move |doc: &mut Document, _: &mut crate::window::AppFrame<'_>| -> crate::window::FrameFn {
            let ui = make().open_boxed();
            let mut said = String::new();
            let mut ui = match ui {
                Ok((page, mut ui)) => {
                    doc.replace_page(*page);
                    ui.wake_with(waker);
                    ui
                }
                Err(e) => {
                    eprintln!("the page can't be read: {e}");
                    return Box::new(|_, _| {});
                }
            };
            Box::new(move |doc, _| {
                ui.frame(doc);
                if ui.problems() != said {
                    said = ui.problems().to_owned();
                    eprint!("{said}");
                }
            })
        };
        crate::window::run_app(&title, Document::new(), options, Box::new(app))
    }
}

/// Has the window draw a frame, and so update the page.
#[cfg(feature = "window")]
struct WakesWindow(crate::window::RepaintHandle);

#[cfg(feature = "window")]
impl std::task::Wake for WakesWindow {
    fn wake(self: Arc<Self>) {
        self.0.request();
    }
}

/// The page in file `path`, or an empty one. It isn't part of its callers, as an unoptimized build keeps room on the stack for
/// every copy of a page a function makes, for as long as the function runs: Windows gives a program's main thread 1 MB, and
/// the files are compiled and run with what's left.
#[inline(never)]
pub(super) fn open_page(path: Option<&Path>) -> std::io::Result<Box<Document>> {
    Ok(Box::new(match path {
        Some(path) => Document::open(path)?,
        None => Document::new(),
    }))
}
