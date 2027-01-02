//! A page: what it shows, what it calls, its input and its drawing.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use ruin::bind::{Bindings, Data, Model, Origins, Part, Var};
use ruin::document::{
    Button, Damage, Document, EventCursor, Input, KeyEvent, Modifiers, NodeId, PadAxis, PadButton, Pointer, Swipe,
    User, Viewport, WHEEL_LINE,
};

use crate::{PageError, Value};

/// A drawn page: `width` by `height` pixels, four bytes each (red, green, blue and alpha, not premultiplied), rows from
/// the top.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Where an element is, in the target's pixels.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A handler that the page's markup calls: `on:activated="{{buy(i)}}"`.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Call {
    pub name: String,
    pub arguments: Vec<Argument>,
}

/// What a function or a handler is given.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Argument {
    pub value: Value,
    /// Which of the page's values it is, when it's one as it stands and not worked out from some.
    pub origin: Option<Origin>,
}

/// Where an argument is from, so that a language can give the app's own object rather than a copy of what it shows.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum Origin {
    /// The value `name`, or its field: `gold`, `hero.weapon`.
    Value { name: String, field: Option<String> },
    /// An item of a list, or its field: `item`, `item.maker` or `item.maker.name`. The row is the one it was drawn in, and
    /// [`find_row`](crate::find_row) says where it is now. The key is for a list with one: the fields of an item that
    /// it reads, `["id"]` for `{{for item in shop key item.id}}`, and an empty one for the item itself.
    Item {
        list: String,
        row: u32,
        field: Option<String>,
        key: Vec<String>,
    },
    /// The number of a row, as it was drawn: `i` in `item, i in shop`. The key is as an item's.
    Row { list: String, row: u32, key: Vec<String> },
    /// In a list that's in something else, `i` in `{{for h in heroes}}{{for i in h.bag}}`: where it was drawn in the value
    /// `name`, `1.bag.2` for the second hero's third item and `1.bag.2.count` for its field. Each list on the way may have
    /// changed since, and `keys` has each one's, as an item's. `number` is for the number of the row that the path ends
    /// with.
    Inner {
        name: String,
        path: String,
        keys: Vec<Vec<String>>,
        number: bool,
    },
}

impl From<&ruin::bind::Origin> for Origin {
    fn from(o: &ruin::bind::Origin) -> Origin {
        let (name, row) = (o.name.to_string(), o.row as u32);
        let fields = |key: &Vec<Rc<str>>| key.iter().map(|k| k.to_string()).collect();
        let key = fields(&o.key);
        match &o.part {
            Part::Row => Origin::Row { list: name, row, key },
            Part::Item => Origin::Item {
                list: name,
                row,
                field: None,
                key,
            },
            Part::Field(f) => Origin::Item {
                list: name,
                row,
                field: Some(f.to_string()),
                key,
            },
            Part::Value(f) => Origin::Value {
                name,
                field: (!f.is_empty()).then(|| f.to_string()),
            },
            Part::Inner(i) => Origin::Inner {
                name,
                path: i.path.to_string(),
                keys: i.keys.iter().map(fields).collect(),
                number: i.number,
            },
        }
    }
}

/// The arguments of the call that's being made.
fn arguments(values: &[Data], origins: &Origins) -> Vec<Argument> {
    let origins = origins.borrow();
    let argument = |(i, value): (usize, &Data)| Argument {
        value: value.into(),
        origin: origins.get(i).and_then(Option::as_ref).map(Origin::from),
    };
    values.iter().enumerate().map(argument).collect()
}

/// What the user made of an item of a list, or of a field of one or of a record, with `value="{{item.count}}"`, say.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct Edit {
    /// Where it is: a value with a field, or an item of a list.
    pub origin: Origin,
    pub value: Value,
}

/// What the input since the last time asks of the app.
#[derive(Clone, Debug, Default, PartialEq, uniffi::Record)]
pub struct Taken {
    /// The values that the user changed, by typing into a field with `value="{{name}}"`, say. One that was changed in a part
    /// is here as it is by now, all of it.
    pub changed: HashMap<String, Value>,
    /// The parts of those that were changed, oldest first, for an app that keeps objects of its own: it sets them there and
    /// leaves what `changed` has of that name.
    pub edits: Vec<Edit>,
    /// The handlers to call, oldest first.
    pub calls: Vec<Call>,
}

/// A button of a mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

impl From<MouseButton> for Button {
    fn from(b: MouseButton) -> Button {
        match b {
            MouseButton::Left => Button::Primary,
            MouseButton::Right => Button::Secondary,
            MouseButton::Middle => Button::Middle,
        }
    }
}

/// A function that works out what a page shows: `{{money(gold)}}`. It changes nothing, and doesn't use the page.
#[uniffi::export(with_foreign)]
pub trait Function: Send + Sync {
    fn call(&self, arguments: Vec<Argument>) -> Result<Value, PageError>;
}

/// Whether the program is about to end: [`ending`].
static ENDING: AtomicBool = AtomicBool::new(false);

/// The program is about to end: from now on the pages keep the app's functions rather than give them back, as the
/// language they're written in may be gone before the pages are. Pages work as before.
///
/// A language's own layer calls this where it still can at its end, as Python's does from `atexit`.
#[uniffi::export]
pub fn ending() {
    ENDING.store(true, Ordering::Relaxed);
}

/// A function of the app's, given back to its language when it's dropped, unless the program is [`ending`].
struct Held(Option<Arc<dyn Function>>);

impl Held {
    fn call(&self, arguments: Vec<Argument>) -> Result<Value, PageError> {
        match &self.0 {
            Some(function) => function.call(arguments),
            None => Ok(Value::Nothing),
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if ENDING.load(Ordering::Relaxed) {
            std::mem::forget(self.0.take());
        }
    }
}

/// A value the app named, and its version when the app last had it.
struct Named {
    var: Var<Data>,
    seen: u64,
}

/// What a page has while it's in use. Its values are shared by `Rc`, so it can't be in [`Page`] itself, which each
/// language may hand to any thread.
pub(crate) struct Live {
    /// The document. While a window has it, it's here only as the app is called.
    pub(crate) doc: Document,
    pub(crate) binds: Bindings,
    model: Model,
    values: BTreeMap<String, Named>,
    calls: Rc<RefCell<Vec<Call>>>,
    edits: Vec<Edit>,
    /// Up to which of the document's events the app has heard.
    heard: EventCursor,
    /// Whether the markup has been read.
    bound: bool,
    /// Whether a window has the document, and updates it.
    pub(crate) running: bool,
    /// Whether the document went with the window it was in.
    pub(crate) over: bool,
    scale: f32,
}

impl Named {
    fn value(&self) -> Value {
        self.var.with(|data| Value::from(data))
    }
}

impl Live {
    /// Reads the markup, once every name has been given.
    pub(crate) fn bind(&mut self) -> Result<(), PageError> {
        if self.bound {
            return Ok(());
        }
        self.bound = true;
        self.doc.set_event_log(true);
        let root = self.doc.tree().root();
        // From here on the model keeps them.
        self.model.read_edits();
        let errors = self.model.bind(&mut self.binds, &mut self.doc, root).errors;
        if errors.is_empty() {
            return Ok(());
        }
        let reasons: Vec<_> = errors.into_iter().map(|e| e.to_string()).collect();
        Err(PageError::Markup {
            reason: reasons.join("\n"),
        })
    }

    /// Takes what the user has done since the last time: what they changed is in the values then, and what they pressed in
    /// the calls.
    fn hear(&mut self) {
        self.binds.take_events(&self.doc, self.heard.read(&self.doc));
        // Read now: the app may set another list before it takes these.
        for edit in self.model.read_edits() {
            let (Some(path), Some(named)) = (&edit.path, self.values.get(&edit.name)) else {
                continue;
            };
            self.edits.extend(named.var.with(|data| {
                Some(Edit {
                    origin: Origin::from(&edit.origin()),
                    value: data.at(path)?.into(),
                })
            }));
        }
    }

    fn element(&self, id: &str) -> Result<NodeId, PageError> {
        self.doc
            .element_by_id(id)
            .ok_or_else(|| PageError::NoElement { id: id.to_owned() })
    }

    /// Where an element was in the last update, in the target's pixels. `name` is it in an error.
    pub(crate) fn rect(&self, node: NodeId, name: &str) -> Result<Rect, PageError> {
        let r = self.doc.element_rect(node).ok_or_else(|| PageError::NotNow {
            reason: format!("{name:?} isn't on the page as it was last updated"),
        })?;
        Ok(Rect {
            x: r.x * self.scale,
            y: r.y * self.scale,
            width: r.w * self.scale,
            height: r.h * self.scale,
        })
    }

    fn send(&mut self, input: Input<'_>) -> bool {
        self.doc.input(User::FIRST, input).taken
    }

    /// The mouse at a point of the target's.
    fn mouse(&self, x: f32, y: f32) -> Pointer {
        Pointer::mouse(x / self.scale, y / self.scale)
    }

    /// Whether a function or a handler can be named `name` now.
    fn nameable(&self, name: &str) -> Result<(), PageError> {
        if self.bound {
            return Err(too_late(name));
        }
        if !Model::is_function_name(name) {
            return Err(PageError::Unusable {
                reason: format!("{name:?} can't be a function's name in markup"),
            });
        }
        Ok(())
    }
}

fn too_late(name: &str) -> PageError {
    PageError::NotNow {
        reason: format!("name `{name}` before the page is first shown"),
    }
}

thread_local! {
    static PAGES: RefCell<HashMap<u64, Live>> = RefCell::default();
}

/// Pages let go of on another thread than their own, as a garbage collector does: their thread drops them when it next
/// uses a page.
static LET_GO: Mutex<Vec<u64>> = Mutex::new(Vec::new());

/// Calls `f` with page `id`, on the page's own thread.
pub(crate) fn with<R>(id: u64, f: impl FnOnce(&mut Live) -> Result<R, PageError>) -> Result<R, PageError> {
    let dropped: Vec<Live> = PAGES.with(|pages| {
        let mut pages = pages.try_borrow_mut().map_err(|_| PageError::NotNow {
            reason: "a function that works out what a page shows can't use a page".to_owned(),
        })?;
        let mut gone = LET_GO.lock().unwrap_or_else(PoisonError::into_inner);
        let mut dropped = Vec::new();
        gone.retain(|id| pages.remove(id).map(|page| dropped.push(page)).is_none());
        Ok::<_, PageError>(dropped)
    })?;
    // After the borrow: dropping a page lets go of the app's own functions, which may let go of another page.
    drop(dropped);
    PAGES.with_borrow_mut(|pages| {
        let page = pages.get_mut(&id).ok_or_else(|| PageError::NotNow {
            reason: "a page stays on the thread that made it".to_owned(),
        })?;
        if page.over {
            return Err(PageError::NotNow {
                reason: "the page went with its window: make another".to_owned(),
            });
        }
        f(page)
    })
}

/// A page of HTML and CSS: the values it shows, the handlers it calls, and a window or an image of it.
///
/// Name every value and function its markup uses, then run it in a window, or each frame pass it the input,
/// [`take`](Page::take) what that asks for, [`set`](Page::set) the values, and [`update`](Page::update) it.
#[derive(Debug, uniffi::Object)]
pub struct Page {
    pub(crate) id: u64,
    /// Asks its window for a frame, from any thread. A new one for each window.
    #[cfg(feature = "window")]
    pub(crate) repaint: Mutex<ruin::window::RepaintHandle>,
}

impl Page {
    fn made(doc: Document) -> Arc<Page> {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let binds = Bindings::new();
        let model = Model::new(&binds);
        _ = model.set_function_origins(true);
        let live = Live {
            doc,
            model,
            binds,
            values: BTreeMap::new(),
            calls: Rc::default(),
            edits: Vec::new(),
            heard: EventCursor::default(),
            bound: false,
            running: false,
            over: false,
            scale: 1.0,
        };
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        PAGES.with_borrow_mut(|pages| pages.insert(id, live));
        Arc::new(Page {
            id,
            #[cfg(feature = "window")]
            repaint: Mutex::default(),
        })
    }

    pub(crate) fn with<R>(&self, f: impl FnOnce(&mut Live) -> Result<R, PageError>) -> Result<R, PageError> {
        with(self.id, f)
    }

    /// Presses and releases the left button in the middle of `r`.
    pub(crate) fn click_in(&self, r: Rect) -> Result<bool, PageError> {
        let (x, y) = (r.x + r.width / 2.0, r.y + r.height / 2.0);
        self.mouse_moved(x, y)?;
        let taken = self.mouse_button(x, y, MouseButton::Left, true)?;
        self.mouse_button(x, y, MouseButton::Left, false)?;
        Ok(taken)
    }

    fn send(&self, input: impl FnOnce(&Live) -> Input<'static>) -> Result<bool, PageError> {
        self.with(|p| {
            let input = input(p);
            Ok(p.send(input))
        })
    }
}

impl Drop for Page {
    fn drop(&mut self) {
        let mine = PAGES.try_with(|pages| pages.try_borrow_mut().ok().and_then(|mut p| p.remove(&self.id)));
        if !matches!(mine, Ok(Some(_))) {
            LET_GO.lock().unwrap_or_else(PoisonError::into_inner).push(self.id);
        }
    }
}

#[uniffi::export]
impl Page {
    /// Makes a page from HTML, with its `<style>` elements.
    #[uniffi::constructor]
    pub fn from_html(html: &str) -> Arc<Page> {
        Page::made(Document::from_html("page", html))
    }

    /// Opens an HTML file, with the style sheets and pictures it links.
    #[uniffi::constructor]
    pub fn open(path: &str) -> Result<Arc<Page>, PageError> {
        let doc = Document::open(Path::new(path)).map_err(|e| PageError::Unreadable {
            reason: format!("can't read {path}: {e}"),
        })?;
        Ok(Page::made(doc))
    }

    /// What's wrong with the page's HTML and CSS, with lines and fixes: empty when nothing is.
    pub fn diagnostics(&self) -> Result<String, PageError> {
        self.with(|p| {
            let mut all = p.doc.diagnostics();
            if let Some(frame) = p.doc.current() {
                all.extend(frame.diagnostics.iter().cloned());
            }
            Ok(p.doc.render_diagnostics(&all))
        })
    }

    /// Names a value for the page's markup, `{{name}}`, or changes it.
    pub fn set(&self, name: &str, value: Value) -> Result<(), PageError> {
        self.with(|p| {
            let value = Data::from(value);
            let is_list = |n: &Named| n.var.with(|d| matches!(d, Data::List(_)));
            if p.bound && p.values.get(name).is_some_and(is_list) {
                // What was pressed since the last time is of the list that's shown, which is there until now.
                p.hear();
            }
            if let Some(named) = p.values.get_mut(name) {
                if named.var.version() != named.seen {
                    // The user has changed it, and the app hears of that in the next `take`.
                    return Ok(());
                }
                named.var.set(value);
                named.seen = named.var.version();
                return Ok(());
            }
            if p.bound {
                return Err(too_late(name));
            }
            if !Model::is_name(name) {
                return Err(PageError::Unusable {
                    reason: format!("{name:?} can't be a name in markup: use letters, digits and _"),
                });
            }
            let var = p.binds.var(value);
            p.model.data(name, &var);
            let seen = var.version();
            p.values.insert(name.to_owned(), Named { var, seen });
            Ok(())
        })
    }

    /// The value a name has now, or none.
    pub fn get(&self, name: &str) -> Result<Option<Value>, PageError> {
        self.with(|p| Ok(p.values.get(name).map(|n| n.value())))
    }

    /// Names a function that works out what the page shows, `{{name(gold)}}`, from this many arguments, or
    /// from any number of them.
    pub fn set_function(
        &self,
        name: &str,
        arguments: Option<u32>,
        function: Arc<dyn Function>,
    ) -> Result<(), PageError> {
        self.with(|p| {
            p.nameable(name)?;
            let (function, origins) = (Held(Some(function)), p.model.origins());
            p.model.function_with(name, arguments.map(|n| n as usize), move |args| {
                match function.call(self::arguments(args, &origins)) {
                    Ok(Value::Bool { value }) => Ok(value.into()),
                    Ok(Value::Number { value }) => Ok(value.into()),
                    Ok(Value::Text { value }) => Ok(value.as_str().into()),
                    Ok(Value::Nothing) => Ok("".into()),
                    Ok(Value::List { .. } | Value::Record { .. }) => Err("it returned a list or a record".to_owned()),
                    Err(e) => Err(e.to_string()),
                }
            });
            Ok(())
        })
    }

    /// Names a handler for the page's events, `on:activated="{{name(i)}}"`, of this many arguments, or of
    /// any number of them. [`Page::take`] says when to call it.
    pub fn set_handler(&self, name: &str, arguments: Option<u32>) -> Result<(), PageError> {
        self.with(|p| {
            p.nameable(name)?;
            let (called, calls, origins) = (name.to_owned(), p.calls.clone(), p.model.origins());
            p.model.handler_with(name, arguments.map(|n| n as usize), move |args| {
                calls.borrow_mut().push(Call {
                    name: called.clone(),
                    arguments: self::arguments(args, &origins),
                });
                Ok(())
            });
            Ok(())
        })
    }

    /// What the input since the last time asks of the app: what the user changed, and the handlers to call. Once a
    /// frame, after its input and before [`Page::update`].
    pub fn take(&self) -> Result<Taken, PageError> {
        self.with(|p| {
            p.bind()?;
            p.hear();
            let mut changed = HashMap::new();
            for (name, n) in &mut p.values {
                if n.var.version() != n.seen {
                    n.seen = n.var.version();
                    changed.insert(name.clone(), n.value());
                }
            }
            let calls = std::mem::take(&mut *p.calls.borrow_mut());
            let edits = std::mem::take(&mut p.edits);
            Ok(Taken { changed, edits, calls })
        })
    }

    /// Works out again what reads a value that has changed. [`Page::update`] and a window do it themselves: this is to
    /// hear what went wrong ([`Page::problems`]) before the page is next shown.
    pub fn flush(&self) -> Result<(), PageError> {
        self.with(|p| {
            p.bind()?;
            p.binds.flush(&mut p.doc);
            Ok(())
        })
    }

    /// What went wrong in the page's functions since this was last asked, a line for each.
    pub fn problems(&self) -> Result<String, PageError> {
        self.with(|p| {
            let problems: Vec<_> = p.model.take_problems().into_iter().map(|e| e.to_string()).collect();
            Ok(problems.join("\n"))
        })
    }

    /// Sets the page's clock, in seconds: what its animations and transitions run on. Before each [`Page::update`].
    pub fn set_time(&self, seconds: f64) -> Result<(), PageError> {
        self.with(|p| {
            p.doc.set_time(seconds);
            Ok(())
        })
    }

    /// Brings the page up to date for a target this many pixels big, at `scale` pixels for each CSS pixel. Returns
    /// whether it looks different, and needs drawing again.
    pub fn update(&self, width: u32, height: u32, scale: f32) -> Result<bool, PageError> {
        if !(scale.is_finite() && scale > 0.0) {
            return Err(PageError::Unusable {
                reason: format!("a scale of {scale} isn't above 0"),
            });
        }
        self.with(|p| {
            if p.running {
                return Err(PageError::NotNow {
                    reason: "the page is in a window, which updates it".to_owned(),
                });
            }
            p.bind()?;
            p.binds.flush(&mut p.doc);
            p.scale = scale;
            if let Some(resolution) = ruin::MediaResolution::dppx(scale) {
                p.doc.set_media_resolution(resolution);
            }
            let damage = p.doc.update(Viewport {
                width: width.max(1) as f32 / scale,
                height: height.max(1) as f32 / scale,
                auto_height: false,
            });
            let changed = !matches!(damage, Damage::None);
            p.doc.give_back_damage(damage);
            Ok(changed)
        })
    }

    /// Whether an animation or a transition is running, so that the page needs another update as time goes on.
    pub fn is_animating(&self) -> Result<bool, PageError> {
        self.with(|p| Ok(p.doc.is_animating()))
    }

    /// When the page next changes by itself, in seconds on its own clock: the current time while something moves with every
    /// frame, the time of its next frame when only animated pictures play, and nothing when nothing does.
    pub fn next_frame_at(&self) -> Result<Option<f64>, PageError> {
        self.with(|p| Ok(p.doc.next_frame_at()))
    }

    /// Draws the page as it was last updated, on the CPU.
    pub fn draw(&self) -> Result<Image, PageError> {
        self.with(|p| {
            let scale = p.scale;
            let (frame, engine) = p.doc.current_with_engine().ok_or_else(|| PageError::NotNow {
                reason: "update the page before drawing it".to_owned(),
            })?;
            let image = ruin::paint::cpu::render(&frame.display_list.scaled(scale), engine);
            Ok(Image {
                width: image.width,
                height: image.height,
                pixels: image.pixels,
            })
        })
    }

    /// The text inside the element whose `id` is `id`.
    pub fn text(&self, id: &str) -> Result<String, PageError> {
        self.with(|p| Ok(p.doc.text_content(p.element(id)?)))
    }

    /// Where the element whose `id` is `id` is.
    pub fn rect(&self, id: &str) -> Result<Rect, PageError> {
        self.with(|p| p.rect(p.element(id)?, id))
    }

    /// Presses and releases the left button in the middle of an element.
    pub fn click(&self, id: &str) -> Result<bool, PageError> {
        self.click_in(self.rect(id)?)
    }

    /// The mouse is at this point of the target. Like the rest of the input, it returns whether the page took it.
    pub fn mouse_moved(&self, x: f32, y: f32) -> Result<bool, PageError> {
        self.send(|p| Input::PointerMove(p.mouse(x, y)))
    }

    /// The mouse left the window.
    pub fn mouse_left(&self) -> Result<bool, PageError> {
        self.send(|p| Input::PointerLeave(p.mouse(0.0, 0.0)))
    }

    /// A mouse button went down or up.
    pub fn mouse_button(&self, x: f32, y: f32, button: MouseButton, down: bool) -> Result<bool, PageError> {
        self.send(|p| {
            let (pointer, button) = (p.mouse(x, y), button.into());
            if down {
                Input::PointerDown { pointer, button }
            } else {
                Input::PointerUp { pointer, button }
            }
        })
    }

    /// The wheel turned this many notches: a positive `dy` scrolls down.
    pub fn wheel(&self, dx: f32, dy: f32) -> Result<bool, PageError> {
        self.send(|_| Input::Wheel {
            dx: dx * WHEEL_LINE,
            dy: dy * WHEEL_LINE,
        })
    }

    /// A key went down or up. `key` is what it means, as a browser names it (`"a"`, `"Enter"`, `"ArrowLeft"`), and
    /// `code` is where it is on the keyboard (`"KeyA"`). Send what it types after it, with [`Page::type_text`].
    #[uniffi::method(default(code = "", repeating = false, shift = false, ctrl = false, alt = false, meta = false))]
    #[expect(
        clippy::too_many_arguments,
        reason = "each has a name and a default in the languages this is for"
    )]
    pub fn key(
        &self,
        key: &str,
        down: bool,
        code: &str,
        repeating: bool,
        shift: bool,
        ctrl: bool,
        alt: bool,
        meta: bool,
    ) -> Result<bool, PageError> {
        self.with(|p| {
            let event = if down {
                KeyEvent::down(key, code)
            } else {
                KeyEvent::up(key, code)
            };
            let mods = Modifiers::NONE
                .with_shift(shift)
                .with_ctrl(ctrl)
                .with_alt(alt)
                .with_meta(meta);
            Ok(p.send(Input::Key(event.with_mods(mods).repeated(repeating))))
        })
    }

    /// Text typed into the field that has the focus.
    pub fn type_text(&self, text: &str) -> Result<bool, PageError> {
        self.with(|p| Ok(p.send(Input::Text(text))))
    }

    /// A gamepad's button went down or up, by its number on the standard layout: 0 is the bottom face button.
    pub fn pad_button(&self, index: u32, down: bool) -> Result<bool, PageError> {
        let button = PadButton::standard(index as usize).ok_or_else(|| PageError::Unusable {
            reason: format!("{index} isn't a standard gamepad button"),
        })?;
        self.send(|_| Input::Pad { button, down })
    }

    /// A gamepad's stick moved, from -1 to 1: axes 0 and 1 are the left stick's.
    pub fn pad_axis(&self, index: u32, value: f32) -> Result<bool, PageError> {
        let axis = PadAxis::standard(index as usize).ok_or_else(|| PageError::Unusable {
            reason: format!("{index} isn't a standard gamepad axis"),
        })?;
        self.send(|_| Input::Axis { axis, value })
    }

    /// A finger is at this place on a touch surface that isn't the screen, such as an Apple TV's remote: from its middle,
    /// right and down positive, 1 at half its shorter side. Tell each move, and then `swipe_end`.
    pub fn swipe(&self, x: f32, y: f32) -> Result<bool, PageError> {
        self.send(|_| Input::Swipe(Swipe::at(x, y)))
    }

    /// The finger is off the touch surface: a flick goes on by itself.
    pub fn swipe_end(&self) -> Result<bool, PageError> {
        self.send(|_| Input::Swipe(Swipe::lifted()))
    }
}
