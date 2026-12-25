//! Who has the keyboard. It's the host's, so Space plays and stops the song with the editor open, except while a
//! value is typed: a window with the focus gets every key, whether it wants it or not.

use baseview::WindowContext;

/// Whether the editor's window has the keyboard, and who had it before.
#[derive(Default)]
pub(crate) struct Keyboard {
    typing: bool,
    before: Option<Holder>,
}

impl Keyboard {
    /// Takes the keyboard as typing starts, and gives it back once it's over.
    pub fn typing(&mut self, typing: bool, window: &WindowContext) {
        if typing == self.typing {
            return;
        }
        self.typing = typing;
        if typing {
            if !window.has_focus() {
                self.before = Holder::now();
                let _ = window.focus();
            }
        } else if let Some(before) = self.before.take()
            // It may have ended because another window was clicked, which has it now.
            && window.has_focus()
        {
            before.give();
        }
    }
}

#[cfg(windows)]
struct Holder(Option<winsafe::HWND>);

#[cfg(windows)]
impl Holder {
    fn now() -> Option<Holder> {
        Some(Holder(winsafe::HWND::GetFocus()))
    }

    /// To who had it, if that's in the host's window the editor is in; or else to that window, as another would come to
    /// the front with it.
    fn give(self) {
        let root = |window: &winsafe::HWND| window.GetAncestor(winsafe::co::GA::ROOT);
        let Some(editor) = winsafe::HWND::GetFocus() else {
            return;
        };
        let host = root(&editor);
        if let Some(to) = self.0.filter(|before| root(before) == host).or(host) {
            to.SetFocus();
        }
    }
}

#[cfg(target_os = "macos")]
struct Holder {
    window: objc2::rc::Retained<objc2_app_kit::NSWindow>,
    responder: objc2::rc::Retained<objc2_app_kit::NSResponder>,
}

#[cfg(target_os = "macos")]
impl Holder {
    fn now() -> Option<Holder> {
        let main = objc2::MainThreadMarker::new()?;
        let window = objc2_app_kit::NSApplication::sharedApplication(main).keyWindow()?;
        let responder = window.firstResponder()?;
        Some(Holder { window, responder })
    }

    fn give(self) {
        self.window.makeFirstResponder(Some(&self.responder));
    }
}

/// On Linux the host has it again once its own window is clicked.
#[cfg(not(any(windows, target_os = "macos")))]
struct Holder;

#[cfg(not(any(windows, target_os = "macos")))]
impl Holder {
    fn now() -> Option<Holder> {
        None
    }

    fn give(self) {}
}
