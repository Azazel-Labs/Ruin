//! What runs Ruin takes messages through, wherever it runs: the page, the pane it's laid out in, and the
//! settings a new page is loaded with ([`Session`]), and the edits gameplay makes to the page
//! ([`Page::apply_edit`]). The playground's worker and the playground's page without one both hand their
//! messages here, so the two run the same way.

use ruin::dom::NodeKind;
use ruin::text::FallbackFont;
use ruin::{Gesture, Input, KeyEvent, NodeId, PadAxis, PadButton, PadKind, ScreenDensity, User};

use crate::files::SessionFiles;
use crate::inspector::{Inspector, Routed};
use crate::protocol::{DragPhase, Edit, Message, PointerEvent, PointerPhase, Target};
use crate::{Page, drag_data, drag_json, modifiers, pointer, screen_density};

/// The most templates a page keeps parsed for inserts: past it they're parsed afresh.
const TEMPLATES: usize = 64;

/// The pane a page is laid out in: CSS pixels, and device pixels per CSS pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pane {
    pub width: f32,
    pub height: f32,
    pub scale: f32,
}

/// A page and what it's shown in, kept between messages.
pub struct Session {
    pub page: Option<Page>,
    pub pane: Pane,
    /// Where the pane is scrolled to, in CSS pixels, once it has scrolled by the shifts it was told of.
    pub scroll: (f32, f32),
    /// How much further down it was told to scroll (see [`Page::shift`]) and hasn't said that it did.
    pub(crate) shifting: f32,
    /// The inspector over the page, kept open when the page is loaded afresh.
    pub inspector: Inspector,
    on_screen_keyboard: bool,
    density: ScreenDensity,
    /// Fonts for characters the built-in lacks, given every page loaded (see [`Session::add_fallback_font`]).
    fallbacks: Vec<FallbackFont>,
    files: SessionFiles,
    /// The page's mirror for screen readers, while it's on, and when it was last brought up to date.
    access: Option<(ruin::AccessMirror, f64)>,
}

/// The least time between two updates of the screen readers' mirror, in seconds, while the page changes: a reader takes
/// longer than that to say a word.
const ACCESS_EVERY: f64 = 0.1;

impl Default for Session {
    fn default() -> Session {
        Session::new()
    }
}

impl Session {
    pub fn new() -> Session {
        Session {
            page: None,
            pane: Pane {
                width: 1.0,
                height: 1.0,
                scale: 1.0,
            },
            scroll: (0.0, 0.0),
            shifting: 0.0,
            inspector: Inspector::default(),
            on_screen_keyboard: false,
            density: ScreenDensity::UNKNOWN,
            fallbacks: Vec::new(),
            files: SessionFiles::default(),
            access: None,
        }
    }

    /// The files the page names (style sheets, animations, images, fonts) that it didn't when this was last asked, by
    /// the addresses it calls them, each once: for the browser to fetch, and hand to [`Session::file_fetched`]. Asked
    /// after a page loads and after each frame, as an edit or the page's app may name more. It costs nothing while
    /// nothing changed.
    pub fn files_to_fetch(&mut self) -> Vec<String> {
        match &mut self.page {
            Some(page) => self.files.files_to_fetch(page),
            None => Vec::new(),
        }
    }

    /// Gives the page the file it calls `src`, or why it couldn't be had, which is an error where the page names it.
    /// The next page loaded has it from its start, if it names it too.
    pub fn file_fetched(&mut self, src: &str, bytes: Result<Vec<u8>, String>) {
        if let Some(page) = &mut self.page {
            self.files.fetched(page, src, bytes);
        }
    }

    /// What changed of the page's accessibility tree for the browser's mirror of it, as
    /// [`ruin::AccessMirror::update`] says it, `now` seconds on any clock that goes on: `None` while the mirror is off
    /// or nothing changed. Asked after each frame. A page that changes all the time is told a few times a second, but
    /// a focus that moved at once.
    pub fn access_changes(&mut self, now: f64) -> Option<String> {
        let ((mirror, last), page) = (self.access.as_mut()?, self.page.as_ref()?);
        page.doc.current()?;
        if !mirror.is_stale(&page.doc) || (now - *last < ACCESS_EVERY && !mirror.focus_moved(&page.doc, User::FIRST)) {
            return None;
        }
        *last = now;
        mirror.update(&page.doc, User::FIRST)
    }

    /// Adds a font for characters no font a page chose nor the built-in has, to the page loaded and every page
    /// loaded after it: the web has no installed fonts to fall back to (see [`ruin::Document::add_fallback_font`]).
    /// False if it isn't a font.
    pub fn add_fallback_font(&mut self, data: Vec<u8>) -> bool {
        let font = FallbackFont::new(data);
        let added = match &mut self.page {
            Some(page) => page.doc.add_fallback_font(&font),
            None => ruin::text::TextEngine::new().add_fallback_face(&font),
        };
        if added {
            self.fallbacks.push(font);
        }
        added
    }

    /// Takes message `m` at `time` seconds on the page's clock, and answers it as JSON on one line, or `None`
    /// when there's nothing to say. Input answers as [`reply_json`] does, an edit as [`edit_json`] does, and
    /// input with no page loaded with `{"error":...}` (an edit with an error that says so).
    pub fn message(&mut self, m: &Message, time: f64) -> Option<String> {
        match m {
            Message::Load { name, html } => {
                let mut page = Page::new(name, html);
                // The page that shifted is gone, and so is what it would have been drawn for.
                self.scroll.1 -= std::mem::take(&mut self.shifting);
                for font in &self.fallbacks {
                    page.doc.add_fallback_font(font);
                }
                page.set_on_screen_keyboard(self.on_screen_keyboard);
                page.doc.set_screen_density(self.density);
                page.doc.set_page_scroll(self.scroll.0, self.scroll.1);
                self.files.page_loaded(&mut page);
                self.inspector.reload(self.page.as_ref().map(|p| &p.doc), &mut page.doc);
                self.page = Some(page);
                return None;
            }
            &Message::Size { width, height, scale } => {
                // A pane of nothing still lays out, a pixel across; a scale must be a number above zero.
                self.pane = Pane {
                    width: width.max(1.0),
                    height: height.max(1.0),
                    scale: if scale.is_finite() && scale > 0.0 { scale } else { 1.0 },
                };
                return None;
            }
            &Message::ActAs { user, player } => {
                if let Some(page) = &mut self.page
                    && let (Some(user), Some(player)) = (User::new(user), User::new(player))
                {
                    page.doc.set_acting_as(user, player);
                }
                return None;
            }
            &Message::Access(on) => {
                self.access = on.then(|| (ruin::AccessMirror::default(), f64::NEG_INFINITY));
                return None;
            }
            &Message::OnScreenKeyboard(on) => {
                self.on_screen_keyboard = on;
                if let Some(page) = &mut self.page {
                    page.set_on_screen_keyboard(on);
                }
                return None;
            }
            Message::Density {
                css_px_per_inch,
                source,
            } => {
                self.density = screen_density(*css_px_per_inch, source);
                if let Some(page) = &mut self.page {
                    page.doc.set_screen_density(self.density);
                }
                return None;
            }
            &Message::Scroll { x, y, shifted } => {
                // A pane that scrolled before it heard of a shift isn't taken to undo it.
                let left = self.shifting - shifted;
                self.shifting = if left * self.shifting > 0.0 && left.abs() > 0.01 {
                    left
                } else {
                    0.0
                };
                self.scroll_to(x, y + self.shifting);
                return None;
            }
            &Message::Stopped { x, y } => {
                if let Some(page) = &mut self.page {
                    page.doc.page_stopped((x, y));
                }
                return None;
            }
            _ => {}
        }
        let Some(page) = &mut self.page else {
            // An edit says so as its own answer, so whoever waits on it hears.
            if let Message::Edit { seq, .. } = m {
                return Some(edit_json(*seq, &Err("no page loaded".into())));
            }
            return Some(error_json("no page loaded"));
        };
        if let &Message::PerfOverlay(on) = m {
            self.inspector.set_perf(on);
            return None;
        }
        if let &Message::Inspector(on) = m {
            self.inspector.set_open(&mut page.doc, on);
            return None;
        }
        if let Message::Edit { seq, edit } = m {
            let result = page.apply_edit(edit);
            page.files.page_changed();
            return (*seq != 0 || result.is_err()).then(|| edit_json(*seq, &result));
        }
        // What input starts (a glide, a type-ahead) runs from now, not from the last frame, which a page at rest
        // drew a while ago: the clock is brought up to now first.
        page.doc.set_time(time);
        Some(page.take(m, &mut self.inspector))
    }

    /// Brings the page up to date at `time` seconds in the pane, as [`Page::update`] does, and moves the view as much
    /// further as it says to ([`Page::shift`]): what it's drawn at, from this frame on. `None` with no page loaded.
    pub fn update(&mut self, time: f64) -> Option<ruin::Damage> {
        let page = self.page.as_mut()?;
        let damage = page.update(self.pane.width, self.pane.height, time);
        let shift = page.shift;
        if shift != 0.0 {
            self.shifting += shift;
            self.scroll_to(self.scroll.0, self.scroll.1 + shift);
        }
        Some(damage)
    }

    fn scroll_to(&mut self, x: f32, y: f32) {
        self.scroll = (x, y);
        self.inspector.set_scroll(x, y);
        if let Some(page) = &mut self.page {
            page.doc.set_page_scroll(x, y);
        }
    }
}

impl Page {
    /// Hands the page the input message `m`, or the inspector what's its, and answers as [`reply_json`] does.
    fn take(&mut self, m: &Message, inspector: &mut Inspector) -> String {
        let one = |page: &mut Page, inspector: &mut Inspector, user: u8, input: Input<'_>| {
            let user = User::new(user).unwrap_or(User::FIRST);
            // User 1's input goes through the inspector's routing, open or not: its shortcut opens it.
            if user == User::FIRST
                && let Routed::Inspector = inspector.route(&mut page.doc, input)
            {
                return inspector_reply(page, inspector);
            }
            let r = page.doc.input(user, input);
            let mut json = reply_json(page, user, &r);
            if page.doc.take_touch_tick() {
                // `tick`: a finger pressed a touch control, for the phone's motor.
                json.pop();
                json.push_str(",\"tick\":true}");
            }
            json
        };
        match m {
            Message::Pointer { user, event } => one(self, inspector, *user, pointer_input(event)),
            &Message::Wheel { user, dx, dy } => one(self, inspector, user, Input::Wheel { dx, dy }),
            &Message::Gesture {
                user,
                x,
                y,
                dx,
                dy,
                scale,
            } => one(
                self,
                inspector,
                user,
                Input::Gesture(Gesture::at(x, y).with_pan(dx, dy).with_scale(scale)),
            ),
            Message::Key {
                user,
                key,
                code,
                down,
                mods,
                repeat,
                types,
            } => {
                let event = if *down {
                    KeyEvent::down(key, code)
                } else {
                    KeyEvent::up(key, code)
                };
                let event = event.with_mods(modifiers(*mods)).repeated(*repeat);
                let u = User::new(*user).unwrap_or(User::FIRST);
                if u == User::FIRST
                    && let Routed::Inspector = inspector.route(&mut self.doc, Input::Key(event))
                {
                    // What the key types goes where the key went: the panel's field, or nowhere.
                    if *types && *down {
                        inspector.route(&mut self.doc, Input::Text(key));
                    }
                    return inspector_reply(self, inspector);
                }
                let r = self.doc.input(u, Input::Key(event));
                // A key the page took types its character, where no text box types it.
                if *types && r.taken {
                    return one(self, inspector, *user, Input::Text(key));
                }
                reply_json(self, u, &r)
            }
            Message::Text { user, text } | Message::Paste { user, text } => {
                one(self, inspector, *user, Input::Text(text))
            }
            Message::Compose { user, text, cursor } => {
                one(self, inspector, *user, Input::Compose { text, cursor: *cursor })
            }
            &Message::PadButton { user, index, down } => match PadButton::standard(index as usize) {
                Some(button) => one(self, inspector, user, Input::Pad { button, down }),
                None => ignored_json(user),
            },
            &Message::PadAxis { user, index, value } => match PadAxis::standard(index as usize) {
                Some(axis) => one(self, inspector, user, Input::Axis { axis, value }),
                None => ignored_json(user),
            },
            Message::PadId { user, id } => {
                let pad = (!id.is_empty()).then(|| PadKind::identify(0, 0, id));
                if let Some(u) = User::new(*user) {
                    self.doc.set_pad(u, pad);
                }
                ignored_json(*user)
            }
            Message::Drag {
                user,
                phase,
                x,
                y,
                items,
            } => {
                let data = drag_data(items);
                let (x, y) = (*x, *y);
                let input = match phase {
                    DragPhase::Enter => Input::DragEnter { data: &data, x, y },
                    DragPhase::Leave => Input::DragLeave,
                    DragPhase::Drop => Input::Drop {
                        data: (!items.is_empty()).then_some(&data),
                        x,
                        y,
                    },
                    DragPhase::Over => Input::DragOver { x, y },
                };
                one(self, inspector, *user, input)
            }
            Message::AccessAction {
                user,
                node,
                action,
                value,
            } => {
                use ruin::AccessAction as A;
                let user = User::new(*user).unwrap_or(User::FIRST);
                let action = match action.as_str() {
                    "focus" => Some(A::Focus),
                    "click" => Some(A::Click),
                    "increment" => Some(A::Increment),
                    "decrement" => Some(A::Decrement),
                    "set" => Some(A::SetValue(value)),
                    _ => None,
                };
                // The reader may be a frame behind the page.
                let node = NodeId::from_bits(*node).filter(|&n| self.doc.tree().get(n).is_some());
                let did = match action.zip(node) {
                    Some((action, node)) => self.doc.access_action(user, node, action),
                    None => ruin::KeyOutcome::Ignored,
                };
                reply_json(self, user, &did.into())
            }
            // The field keeps the focus, but the browser's keyboard has gone elsewhere: no text box over it till
            // it's back (see `Focus`).
            &Message::Blur { user } => {
                let user = User::new(user).unwrap_or(User::FIRST);
                if user == User::FIRST {
                    // The panel lets go of its presses and keys too; the page still hears of it.
                    inspector.route(&mut self.doc, Input::Blur);
                }
                let r = self.doc.input(user, Input::Blur);
                reply_json_typing(self, user, &r, "null")
            }
            // Nothing for the page to do, which kept its focus: the answer is where it stands.
            &Message::Focus { user } => {
                let user = User::new(user).unwrap_or(User::FIRST);
                let doc = &self.doc;
                format!(
                    "{{\"taken\":false,\"outcome\":\"ignored\",\"target\":null,\"value\":null,\"unscrolled\":[0,0],\
                     \"gesture\":null,\"cursor\":\"{}\",\"typing\":{},\"user\":{}}}",
                    doc.cursor(doc.acting_as(user)),
                    crate::typing_json(doc, user),
                    user.number()
                )
            }
            // The rest aren't input, and never get here.
            _ => ignored_json(1),
        }
    }

    /// Makes `edit` to the page. Answers with the handle of what an insert made.
    pub fn apply_edit(&mut self, edit: &Edit) -> Result<Option<NodeId>, String> {
        let doc = &mut self.doc;
        let node = |doc: &ruin::Document, target: &Target| -> Result<NodeId, String> {
            let node = match target {
                Target::Id(id) => doc.element_by_id(id),
                Target::Handle(bits) => NodeId::from_bits(*bits).filter(|&n| doc.tree().get(n).is_some()),
            };
            node.ok_or_else(|| format!("no node {target} in the page"))
        };
        match edit {
            Edit::SetText { target, text } => {
                let n = node(doc, target)?;
                let tree = doc.tree();
                let has_text = matches!(tree.get(n).map(|x| &x.kind), Some(NodeKind::Text(_)))
                    || tree
                        .children(n)
                        .any(|c| matches!(tree.get(c).map(|x| &x.kind), Some(NodeKind::Text(_))));
                if has_text {
                    doc.set_text(n, text);
                } else if !text.is_empty() {
                    doc.create_text(n, None, text).map_err(|e| e.to_string())?;
                }
            }
            Edit::SetClass { target, class, on } => {
                let n = node(doc, target)?;
                let id = doc.class(class).map_err(|e| format!("{e}: `{class}`"))?;
                let on = match on {
                    Some(on) => *on,
                    None => !doc.has_class_id(n, id).map_err(|e| e.to_string())?,
                };
                doc.set_class_id(n, id, on).map_err(|e| e.to_string())?;
            }
            Edit::SetStyle {
                target,
                property,
                value,
            } => {
                let n = node(doc, target)?;
                let style_name = doc.atoms().get("style");
                let element = doc
                    .tree()
                    .element(n)
                    .ok_or_else(|| format!("{target} isn't an element"))?;
                let style = style_name
                    .and_then(|a| element.attr(a))
                    .map_or("", |a| a.value.as_str());
                let style = set_declaration(style, property, value);
                doc.set_attr(n, "style", (!style.is_empty()).then_some(style.as_str()));
            }
            Edit::Insert { parent, html } => {
                let parent = node(doc, parent)?;
                let template = match self.templates.iter().find(|(h, _)| h == html) {
                    Some((_, t)) => Some(*t),
                    None => match doc.template(html) {
                        Ok(t) => {
                            if self.templates.len() >= TEMPLATES {
                                for (_, t) in self.templates.drain(..) {
                                    doc.drop_template(t);
                                }
                            }
                            self.templates.push((html.clone(), t));
                            Some(t)
                        }
                        Err(_) => None,
                    },
                };
                let made = match template {
                    Some(t) => doc.insert_template(parent, None, &t).map_err(|e| e.to_string())?,
                    None => {
                        let made = doc.insert_html(parent, None, html).map_err(|e| e.to_string())?;
                        let tree = doc.tree();
                        let element = made.iter().copied().find(|&n| tree.element(n).is_some());
                        match element.or(made.first().copied()) {
                            Some(n) => n,
                            None => return Ok(None),
                        }
                    }
                };
                return Ok(Some(made));
            }
            Edit::Remove { target } => {
                let n = node(doc, target)?;
                doc.remove(n).map_err(|e| e.to_string())?;
            }
        }
        Ok(None)
    }
}

/// A pointer message as the page's input.
fn pointer_input(e: &PointerEvent) -> Input<'static> {
    let kind = match e.kind {
        ruin::PointerKind::Mouse => "mouse",
        ruin::PointerKind::Touch => "touch",
        ruin::PointerKind::Pen | ruin::PointerKind::Eraser => "pen",
        _ => "other",
    };
    let p = pointer(
        kind,
        e.kind == ruin::PointerKind::Eraser,
        // Only told apart from the others' by it: one below zero is a number of its own as well.
        e.id.cast_unsigned(),
        (e.x, e.y),
        e.pressure,
        e.tilt,
        e.twist,
        e.size,
        e.seconds,
    );
    let button = e.button;
    match e.phase {
        PointerPhase::Down => Input::PointerDown { pointer: p, button },
        PointerPhase::Up => Input::PointerUp { pointer: p, button },
        PointerPhase::Leave => Input::PointerLeave(p),
        PointerPhase::Cancel => Input::PointerCancel(p),
        PointerPhase::Move => Input::PointerMove(p),
    }
}

/// What an input did, as [`crate::response_json`] says it, with the user it was for (`user`), the field a finger that's
/// down would type into if it lifted now (`tap`, as `typing` says the one being typed into), what lifting it would do
/// with the clipboard (`clip`: `{"copy": text}` or `{"paste": true}`), and what the browser does for the input: the text
/// to put on the clipboard after a copy or a cut (`copied`), and what a drop left (`dropped`, as [`drag_json`] writes
/// it).
pub fn reply_json(page: &Page, user: User, r: &ruin::Response) -> String {
    reply_json_typing(page, user, r, &crate::typing_json(&page.doc, user))
}

/// [`reply_json`] with `typing` (JSON) for where the field being typed into is.
fn reply_json_typing(page: &Page, user: User, r: &ruin::Response, typing: &str) -> String {
    let doc = &page.doc;
    let mut json = crate::response_json_typing(doc, user, r, typing);
    json.pop();
    json.push_str(&format!(
        ",\"user\":{},\"player\":{},\"tap\":{},\"focus\":{}",
        user.number(),
        doc.acting_as(user).number(),
        crate::tap_json(doc, user),
        // Ahead of the mirror's next update, so that the browser's focus goes straight there.
        doc.focused(User::FIRST)
            .map_or_else(|| "null".to_string(), |n| format!("\"{}\"", n.to_bits()))
    ));
    match doc.clipboard_under_tap(doc.acting_as(user)) {
        Some(ruin::ClipboardTap::Copy(text)) => {
            json.push_str(&format!(
                ",\"clip\":{{\"copy\":{}}}",
                crate::samples::json_string(&text)
            ));
        }
        Some(_) => json.push_str(",\"clip\":{\"paste\":true}"),
        None => {}
    }
    if matches!(r.outcome, ruin::KeyOutcome::Copied(_) | ruin::KeyOutcome::Cut(_)) {
        json.push_str(&format!(",\"copied\":{}", crate::samples::json_string(doc.copied())));
    }
    if matches!(r.outcome, ruin::KeyOutcome::Dropped(_))
        && let Some((_, data)) = doc.dropped(doc.acting_as(user))
    {
        json.push_str(&format!(",\"dropped\":{}", drag_json(data)));
    }
    json.push('}');
    json
}

/// What an input the inspector took did, for the browser, as [`reply_json`] says it: taken, with the pointer's
/// cursor over the panel (a crosshair while picking in the page), and no field typed into on the page while the
/// panel has the keyboard. Text copied in the panel goes on the clipboard (`copied`).
fn inspector_reply(page: &Page, inspector: &mut Inspector) -> String {
    let doc = &page.doc;
    let cursor = match inspector.cursor() {
        Some(c) => c.to_string(),
        None if inspector.picking() => "crosshair".to_string(),
        None => doc.cursor(User::FIRST).to_string(),
    };
    let typing = match inspector.captures_keyboard() {
        true => "null".to_string(),
        false => crate::typing_json(doc, User::FIRST),
    };
    let copied = inspector
        .take_copied()
        .map(|c| format!(",\"copied\":{}", crate::samples::json_string(&c)))
        .unwrap_or_default();
    format!(
        "{{\"taken\":true,\"outcome\":\"pressed\",\"target\":null,\"value\":null,\"unscrolled\":[0,0],\
         \"gesture\":null,\"cursor\":{},\"typing\":{typing},\"user\":1{copied}}}",
        crate::samples::json_string(&cursor)
    )
}

/// An input that did nothing, for user `user`.
fn ignored_json(user: u8) -> String {
    format!(
        "{{\"taken\":false,\"outcome\":\"ignored\",\"target\":null,\"value\":null,\"unscrolled\":[0,0],\
         \"gesture\":null,\"cursor\":\"default\",\"typing\":null,\"user\":{user}}}"
    )
}

/// What an edit did, as JSON: `{"edit":seq,"handle":"@…"}` (`null` but for an insert), or
/// `{"edit":seq,"error":"…"}`.
pub fn edit_json(seq: u32, result: &Result<Option<NodeId>, String>) -> String {
    match result {
        Ok(handle) => {
            let handle = handle.map_or_else(|| "null".to_string(), |n| format!("\"@{}\"", n.to_bits()));
            format!("{{\"edit\":{seq},\"handle\":{handle}}}")
        }
        Err(e) => format!("{{\"edit\":{seq},\"error\":{}}}", crate::samples::json_string(e)),
    }
}

fn error_json(message: &str) -> String {
    format!("{{\"error\":{}}}", crate::samples::json_string(message))
}

/// `style`, a `style` attribute's declarations, with `property` set to `value`, or taken out when `value` is
/// empty. The property's other declarations go; the rest stay as they are, in order.
pub fn set_declaration(style: &str, property: &str, value: &str) -> String {
    let property = property.trim();
    let same = |name: &str| {
        let name = name.trim();
        if property.starts_with("--") {
            name == property
        } else {
            name.eq_ignore_ascii_case(property)
        }
    };
    let mut out: Vec<String> = declarations(style)
        .into_iter()
        .map(str::trim)
        .filter(|d| !d.is_empty() && !d.split_once(':').is_some_and(|(name, _)| same(name)))
        .map(str::to_string)
        .collect();
    let value = value.trim();
    if !value.is_empty() {
        out.push(format!("{property}: {value}"));
    }
    out.join("; ")
}

/// A declaration list split at its semicolons, but those in strings, parentheses and brackets.
fn declarations(style: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut quote, mut escaped, mut start) = (0i32, None, false, 0);
    for (i, c) in style.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match (c, quote) {
            ('\\', _) => escaped = true,
            (q, Some(open)) if q == open => quote = None,
            (_, Some(_)) => {}
            ('"' | '\'', None) => quote = Some(c),
            ('(' | '[' | '{', None) => depth += 1,
            (')' | ']' | '}', None) => depth = (depth - 1).max(0),
            (';', None) if depth == 0 => {
                out.push(&style[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&style[start..]);
    out
}

#[cfg(all(test, feature = "samples"))]
mod tests;
