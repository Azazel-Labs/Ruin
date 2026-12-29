//! The mouse, fingers and keys on the page: [`Page`] passes them to the document, and acts on what's the window's of
//! what it answers.

use winit::event::TouchPhase;

use super::{LINE, PAGE, Page, app};
use crate::document::{Button, Input as PageInput, KeyEvent, KeyOutcome, NodeId, Pointer, PointerKind, Response, User};

impl Page {
    /// A point on the window, in window pixels, on the page in CSS pixels, scrolled.
    pub(super) fn on_page(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x / self.scale, y / self.scale + self.scroll)
    }

    /// The mouse on the page, now, if it's over the window.
    pub(super) fn mouse(&self) -> Option<Pointer> {
        let (x, y) = self.on_page(self.cursor?);
        Some(Pointer::mouse(x, y).at_time(self.now()))
    }

    /// Whether the mouse, told of at `at`, only lies there. A phone's window system has a pointer with no mouse
    /// plugged in, which enters whatever window opens under it: it's the page's once it moves.
    pub(super) fn rests(&mut self, at: Option<(f32, f32)>) -> bool {
        let unmoved = cfg!(target_os = "linux") && self.by_finger && self.cursor.is_none();
        let rests = unmoved && at.is_some() && self.resting.is_none_or(|was| Some(was) == at);
        self.resting = at.filter(|_| rests);
        rests
    }

    /// Tells the page where the mouse is on it; it moves `:hover` (and `:active`, with a button down, or a text
    /// selection being dragged) to what's under it.
    pub(super) fn hover(&mut self) {
        let r = match self.mouse() {
            Some(p) => self.doc.input(User::FIRST, PageInput::PointerMove(p)),
            None => self
                .doc
                .input(User::FIRST, PageInput::PointerLeave(Pointer::mouse(0.0, 0.0))),
        };
        self.respond(r);
    }

    /// A finger: it presses and taps, drags to scroll (the page too, with what no scroll container under it
    /// takes) and flings, and two of them pinch.
    pub(super) fn touch(&mut self, id: u64, phase: TouchPhase, at: (f32, f32), force: Option<f32>) {
        // While fingers are down they're on the page as it was scrolled when the first came down: the page
        // scrolling under a finger mustn't read as the finger moving.
        let scroll = *self.touch_scroll.get_or_insert(self.scroll);
        let (x, y) = (at.0 / self.scale, at.1 / self.scale + scroll);
        let mut pointer = Pointer::touch(id, x, y).at_time(self.now());
        if let Some(f) = force {
            pointer = pointer.with_pressure(f);
        }
        self.by_finger = true;
        if cfg!(target_os = "linux") && self.cursor.is_some() {
            // Nothing's under the mouse until it's moved again.
            self.resting = self.cursor.take();
            self.app.push(app::AppInput::PointerLeft);
            self.hover();
        }
        let button = Button::Primary;
        let app_phase = match phase {
            TouchPhase::Started => app::TouchPhase::Started,
            TouchPhase::Moved => app::TouchPhase::Moved,
            TouchPhase::Ended => app::TouchPhase::Ended,
            TouchPhase::Cancelled => app::TouchPhase::Cancelled,
        };
        let ui = self.ui_at(x, y).1;
        self.app.touch(id, app_phase, (x, y), ui);
        if phase == TouchPhase::Ended {
            self.tapped_field = self.doc.text_input_under_tap(User::FIRST).is_some();
        }
        let r = match phase {
            TouchPhase::Started => self.doc.input(User::FIRST, PageInput::PointerDown { pointer, button }),
            TouchPhase::Moved => self.doc.input(User::FIRST, PageInput::PointerMove(pointer)),
            TouchPhase::Ended => self.doc.input(User::FIRST, PageInput::PointerUp { pointer, button }),
            TouchPhase::Cancelled => self.doc.input(User::FIRST, PageInput::PointerCancel(pointer)),
        };
        if self
            .doc
            .pointers(User::FIRST)
            .all(|(p, _)| p.kind != PointerKind::Touch)
        {
            self.touch_scroll = None;
        }
        self.respond(r);
    }

    /// A key going down or up: the page takes what moves the focus, acts on it or edits a field, and then what
    /// it types goes in; the window scrolls the page with what's left, and Escape closes it if the options say
    /// so. The app hears whether any of that happened.
    pub(super) fn key(&mut self, key: &str, code: &str, text: Option<&str>, down: bool, repeat: bool) {
        let scroll = self.scroll;
        let taken = self.key_on_page(key, code, text, down, repeat);
        let taken = taken || self.scroll != scroll || self.exit;
        self.app.key(key, code, down, repeat, taken);
    }

    /// [`Page::key`] on the page, saying whether the page took it.
    fn key_on_page(&mut self, key: &str, code: &str, text: Option<&str>, down: bool, repeat: bool) -> bool {
        let mods = crate::winit::modifiers(self.modifiers);
        let event = if down {
            KeyEvent::down(key, code)
        } else {
            KeyEvent::up(key, code)
        };
        let r = self
            .doc
            .input(User::FIRST, PageInput::Key(event.with_mods(mods).repeated(repeat)));
        // Text comes after its key, unless the key was a shortcut or is part of an input method's composition
        // (which commits its own).
        let typed = crate::winit::typed(text, key, down, mods, self.composing);
        let mut taken = r.taken || r.outcome != KeyOutcome::Ignored;
        if let Some(text) = typed {
            let typed = self.doc.input(User::FIRST, PageInput::Text(text));
            taken |= typed.taken || typed.outcome != KeyOutcome::Ignored;
            self.respond(typed);
        }
        if down && !r.taken && typed.is_none() {
            let h = self.height();
            let page = (self.page_height - h).max(0.0);
            let shift = mods.shift;
            self.scroll = match key {
                "Escape" if self.options.escape_closes => {
                    self.exit = true;
                    return true;
                }
                "ArrowUp" => self.scroll - LINE,
                "ArrowDown" => self.scroll + LINE,
                "PageUp" => self.scroll - PAGE * h,
                "PageDown" => self.scroll + PAGE * h,
                " " if shift => self.scroll - PAGE * h,
                " " => self.scroll + PAGE * h,
                "Home" => 0.0,
                "End" => page,
                _ => self.scroll,
            };
            self.scrolled();
        }
        self.respond(r);
        taken
    }

    /// Takes in what an input did: prints what's the window's to act on, scrolls to
    /// what was focused and scrolls the page by what nothing on it took.
    pub(super) fn respond(&mut self, r: Response) {
        self.app.touch_controls(&self.doc);
        if self.doc.take_touch_tick() && self.options.touch_haptics {
            #[cfg(target_os = "ios")]
            self.hover.tick();
            #[cfg(target_os = "android")]
            super::android::tick();
        }
        let doc = &self.doc;
        let log = self.options.log_events;
        match r.outcome {
            KeyOutcome::Activated(n) if log => println!("activated {}", doc.selector(n)),
            KeyOutcome::Edited(n) if log => println!("edited {}: {:?}", doc.selector(n), doc.value(n).unwrap_or("")),
            KeyOutcome::Submitted(n) if log => {
                println!("submitted {}: {:?}", doc.selector(n), doc.value(n).unwrap_or(""))
            }
            KeyOutcome::Focused(n) => self.scroll_to(n),
            _ => {}
        }
        if r.unscrolled.1 != 0.0 {
            self.scroll += r.unscrolled.1;
            self.scrolled();
        }
        if r.taken || r.outcome != KeyOutcome::Ignored {
            self.redraw = true;
        }
    }

    /// Tells the document the time. A direction that's held and a scan for one switch move the focus by the clock, so the page
    /// scrolls after it here, as it does after a key.
    pub(super) fn pass_time(&mut self) {
        let was = User::ALL.map(|u| self.doc.focused(u));
        self.doc.set_time(self.now());
        for (user, was) in User::ALL.into_iter().zip(was) {
            if let Some(n) = self.doc.focused(user).filter(|&n| was != Some(n)) {
                self.scroll_to(n);
            }
        }
    }

    /// Scrolls the page as little as shows `node`.
    fn scroll_to(&mut self, node: NodeId) {
        let h = self.height();
        if let Some(r) = self.doc.element_rect(node) {
            if r.y < self.scroll {
                self.scroll = r.y;
            } else if r.bottom() > self.scroll + h {
                self.scroll = (r.bottom() - h).min(r.y);
            }
        }
        self.scrolled();
    }
}

/// Whether the desktop the program runs on is a phone's: Phosh and Plasma Mobile tell every program so, in the variable
/// Qt's have for it.
pub(super) fn phone_shell() -> bool {
    std::env::var("QT_QUICK_CONTROLS_MOBILE").is_ok_and(|v| v == "true" || v == "1")
}
