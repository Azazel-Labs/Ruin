//! A page for an app, small: what a friendly API would be, written once and given to each language by UniFFI.

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use ruin::bind::{Bindings, Model, Record as _, Var};
use ruin::{Button, Document, Input, Pointer, User};

uniffi::setup_scaffolding!();

/// A value a page shows.
#[derive(Clone, Debug, PartialEq, uniffi::Enum)]
pub enum Value {
    Bool { value: bool },
    Number { value: f64 },
    Text { value: String },
}

/// What went wrong with a page.
#[derive(Debug, uniffi::Error)]
pub enum PageError {
    /// It was used from another thread than the one that made it.
    WrongThread,
    /// No element has this id.
    NoElement { id: String },
    /// Its markup says something it can't mean.
    Markup { problems: String },
    /// A name was given to the page after it was first shown.
    TooLate { name: String },
}

impl std::fmt::Display for PageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PageError::WrongThread => f.write_str("a page stays on the thread that made it"),
            PageError::NoElement { id } => write!(f, "no element has the id {id:?}"),
            PageError::Markup { problems } => f.write_str(problems),
            PageError::TooLate { name } => write!(f, "{name:?} must be given before the page is first shown"),
        }
    }
}

impl std::error::Error for PageError {}

/// A drawn page: `width * height` pixels, 4 bytes each.
#[derive(uniffi::Record)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// What a page calls for `data-on-activated="add(1)"` and the other events.
#[uniffi::export(with_foreign)]
pub trait Handler: Send + Sync {
    fn call(&self, args: Vec<Value>);
}

type Calls = Rc<RefCell<VecDeque<(String, Vec<Value>)>>>;

struct Live {
    doc: Document,
    binds: Bindings,
    model: Model,
    values: HashMap<String, Var<ruin::bind::Value>>,
    handlers: HashMap<String, Arc<dyn Handler>>,
    calls: Calls,
    bound: bool,
}

thread_local! {
    // A page's values are shared by `Rc`, so it can't be in the object itself, which must be `Send + Sync`.
    static PAGES: RefCell<HashMap<u64, Live>> = RefCell::default();
}

/// A page: HTML and CSS, the values it shows, and what it calls.
#[derive(uniffi::Object)]
pub struct Page {
    id: u64,
}

impl Page {
    fn with<R>(&self, f: impl FnOnce(&mut Live) -> Result<R, PageError>) -> Result<R, PageError> {
        PAGES.with_borrow_mut(|pages| f(pages.get_mut(&self.id).ok_or(PageError::WrongThread)?))
    }
}

#[uniffi::export]
impl Page {
    /// Reads a page.
    #[uniffi::constructor]
    pub fn new(html: &str) -> Arc<Page> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let binds = Bindings::new();
        let live = Live {
            doc: Document::from_html("page", html),
            model: Model::new(&binds),
            binds,
            values: HashMap::new(),
            handlers: HashMap::new(),
            calls: Calls::default(),
            bound: false,
        };
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        PAGES.with_borrow_mut(|pages| pages.insert(id, live));
        Arc::new(Page { id })
    }

    /// Gives `name` in the page's markup a value.
    pub fn set(&self, name: &str, value: Value) -> Result<(), PageError> {
        self.with(|p| {
            let value = match value {
                Value::Bool { value } => ruin::bind::Value::Bool(value),
                Value::Number { value } => ruin::bind::Value::Num(value),
                Value::Text { value } => ruin::bind::Value::Str(value.into()),
            };
            if let Some(var) = p.values.get(name) {
                var.set(value);
                return Ok(());
            }
            if p.bound {
                return Err(PageError::TooLate { name: name.into() });
            }
            let var = p.binds.var(value);
            p.model.value(name, &var);
            p.values.insert(name.into(), var);
            Ok(())
        })
    }

    /// The value `name` has, or none.
    pub fn get(&self, name: &str) -> Result<Option<Value>, PageError> {
        self.with(|p| Ok(p.values.get(name).map(|v| value(&v.get()))))
    }

    /// Calls `handler` for `name(...)` in the page's `data-on-*` attributes.
    pub fn on(&self, name: &str, handler: Arc<dyn Handler>) -> Result<(), PageError> {
        self.with(|p| {
            if p.bound {
                return Err(PageError::TooLate { name: name.into() });
            }
            let (called, calls) = (name.to_owned(), p.calls.clone());
            p.model.handler_with(name, None, move |args| {
                let args = args.iter().map(|a| value(&a.value())).collect();
                calls.borrow_mut().push_back((called.clone(), args));
                Ok(())
            });
            p.handlers.insert(name.into(), handler);
            Ok(())
        })
    }

    /// Brings the page up to date in a window this big.
    pub fn update(&self, width: f32, height: f32) -> Result<(), PageError> {
        self.with(|p| {
            if !p.bound {
                p.bound = true;
                let root = p.doc.tree().root();
                let errors = p.model.bind(&mut p.binds, &mut p.doc, root).errors;
                if !errors.is_empty() {
                    let problems: Vec<String> = errors.into_iter().map(|e| e.message).collect();
                    return Err(PageError::Markup {
                        problems: problems.join("\n"),
                    });
                }
            }
            p.binds.flush(&mut p.doc);
            p.doc.update(ruin::layout::Viewport {
                width,
                height,
                auto_height: false,
            });
            Ok(())
        })
    }

    /// Clicks the element whose id is `id`, and calls the handlers it names.
    pub fn click(&self, id: &str) -> Result<(), PageError> {
        let calls = self.with(|p| {
            let missing = || PageError::NoElement { id: id.into() };
            let node = p.doc.element_by_id(id).ok_or_else(missing)?;
            let r = p.doc.element_rect(node).ok_or_else(missing)?;
            let pointer = Pointer::mouse(r.x + r.w / 2.0, r.y + r.h / 2.0);
            let (user, button) = (User::FIRST, Button::Primary);
            p.doc.input(user, Input::PointerMove(pointer));
            p.doc.input(user, Input::PointerDown { pointer, button });
            p.doc.input(user, Input::PointerUp { pointer, button });
            p.binds.take_events(&p.doc, p.doc.events());
            let calls: Vec<_> = p.calls.borrow_mut().drain(..).collect();
            Ok(calls
                .into_iter()
                .filter_map(|(name, args)| Some((p.handlers.get(&name)?.clone(), args)))
                .collect::<Vec<_>>())
        })?;
        // The page isn't borrowed here, so a handler can change it.
        for (handler, args) in calls {
            handler.call(args);
        }
        Ok(())
    }

    /// Draws the page as it was last updated.
    pub fn draw(&self) -> Result<Image, PageError> {
        self.with(|p| {
            let list = p.doc.current().map(|f| f.display_list.clone()).unwrap_or_default();
            let image = ruin::paint::cpu::render(&list, p.doc.engine_mut());
            Ok(Image {
                width: image.width,
                height: image.height,
                pixels: image.pixels,
            })
        })
    }

    /// How many events the page has.
    pub fn event_count(&self) -> Result<u64, PageError> {
        self.with(|p| Ok(p.doc.events().len() as u64))
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        // On another thread, such as a garbage collector's, the page stays where it was made.
        let _ = PAGES.try_with(|pages| pages.borrow_mut().remove(&self.id));
    }
}

fn value(v: &ruin::bind::Value) -> Value {
    match v {
        ruin::bind::Value::Bool(b) => Value::Bool { value: *b },
        ruin::bind::Value::Num(n) => Value::Number { value: *n },
        ruin::bind::Value::Str(s) => Value::Text { value: s.to_string() },
    }
}
