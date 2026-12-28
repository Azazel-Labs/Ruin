//! The keyboard: what each key means on the user's layout, as a browser names it, and what it types, with dead keys
//! and Compose joined into the letters they make.

use winit::keyboard::{ModifiersState, PhysicalKey, SmolStr};
use winit::platform::scancode::PhysicalKeyExtScancode;
use xkbcommon::xkb::{self, Keysym, compose};

use super::KeyboardNames;
use crate::window::input::Input;
use crate::winit::code_name;

pub(super) struct Keyboard {
    keymap: xkb::Keymap,
    state: xkb::State,
    compose: Option<compose::State>,
}

/// A key that went down or up.
pub(super) struct Key {
    pub(super) input: Input,
    /// It types again while it's held.
    pub(super) repeats: bool,
    /// It asks for another console: Ctrl+Alt+F1 to F12.
    pub(super) console: Option<i32>,
}

/// The lights on a keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Lights {
    pub(super) num: bool,
    pub(super) caps: bool,
    pub(super) scroll: bool,
}

impl Keyboard {
    pub(super) fn new(names: &KeyboardNames) -> Result<Keyboard, String> {
        let all = [&names.layout, &names.variant, &names.model, &names.options];
        let context = xkb::Context::new(xkb::CONTEXT_NO_FLAGS);
        // XKB takes a name with a NUL in it as one that ends there, or panics.
        let clean = !all.iter().any(|n| n.contains('\0'));
        let keymap = clean
            .then(|| {
                xkb::Keymap::new_from_names(
                    &context,
                    "",
                    names.model.as_str(),
                    names.layout.as_str(),
                    names.variant.as_str(),
                    (!names.options.is_empty()).then(|| names.options.clone()),
                    xkb::KEYMAP_COMPILE_NO_FLAGS,
                )
            })
            .flatten()
            .ok_or_else(|| {
                format!(
                    "there's no keyboard with layout {:?}, variant {:?}, model {:?} and options {:?} (or XKB's data, \
                     Debian's xkb-data, isn't installed)",
                    names.layout, names.variant, names.model, names.options
                )
            })?;
        Ok(Keyboard {
            state: xkb::State::new(&keymap),
            keymap,
            compose: compose_table(&context).map(|t| compose::State::new(&t, compose::STATE_NO_FLAGS)),
        })
    }

    /// Changes to another layout. Caps Lock and Num Lock stay as they are.
    pub(super) fn change(&mut self, names: &KeyboardNames) -> Result<(), String> {
        let locked = self.state.serialize_mods(xkb::STATE_MODS_LOCKED);
        *self = Keyboard::new(names)?;
        self.state.update_mask(0, 0, locked, 0, 0, 0);
        Ok(())
    }

    /// The kernel's key `evdev` went `down`, or up.
    pub(super) fn key(&mut self, evdev: u32, down: bool) -> Key {
        let code = xkb::Keycode::new(evdev + 8);
        let sym = self.state.key_get_one_sym(code);
        let mut name = key_name(sym);
        let typed = self.state.key_get_utf8(code);
        let mut text = printable(typed).filter(|_| down);
        let mut dead = false;
        if down && let Some(compose) = &mut self.compose {
            compose.feed(sym);
            match compose.status() {
                compose::Status::Composing => {
                    dead = true;
                    text = None;
                }
                compose::Status::Composed => {
                    text = compose.utf8().and_then(printable);
                    compose.reset();
                }
                // Two that don't go together type nothing, as elsewhere.
                compose::Status::Cancelled => {
                    text = None;
                    compose.reset();
                }
                compose::Status::Nothing => {}
            }
        }
        // What the page hears a key as: the letter it made, on a layout with dead keys.
        if dead {
            name = "Dead".to_owned();
        } else if name.chars().count() == 1
            && let Some(text) = &text
        {
            name.clone_from(text);
        }
        let console = down
            .then_some(sym.raw())
            .and_then(|raw| raw.checked_sub(Keysym::XF86_Switch_VT_1.raw()))
            .filter(|n| *n < 12)
            .map(|n| n as i32 + 1);
        let direction = if down {
            xkb::KeyDirection::Down
        } else {
            xkb::KeyDirection::Up
        };
        self.state.update_key(code, direction);
        Key {
            input: Input::Key {
                key: name,
                code: code_name(PhysicalKey::from_scancode(evdev)),
                text: text.map(SmolStr::from),
                down,
                repeat: false,
            },
            repeats: down && !dead && self.keymap.key_repeats(code),
            console,
        }
    }

    pub(super) fn modifiers(&self) -> ModifiersState {
        let held = |name: &str| self.state.mod_name_is_active(name, xkb::STATE_MODS_EFFECTIVE);
        let mut now = ModifiersState::empty();
        now.set(ModifiersState::SHIFT, held(xkb::MOD_NAME_SHIFT));
        now.set(ModifiersState::CONTROL, held(xkb::MOD_NAME_CTRL));
        now.set(ModifiersState::ALT, held(xkb::MOD_NAME_ALT));
        now.set(ModifiersState::SUPER, held(xkb::MOD_NAME_LOGO));
        now
    }

    pub(super) fn lights(&self) -> Lights {
        let on = |name: &str| self.state.led_name_is_active(name);
        Lights {
            num: on(xkb::LED_NAME_NUM),
            caps: on(xkb::LED_NAME_CAPS),
            scroll: on(xkb::LED_NAME_SCROLL),
        }
    }
}

/// How accents and letters go together in the user's language, or in most, when it has none of its own.
fn compose_table(context: &xkb::Context) -> Option<compose::Table> {
    let locale = ["LC_ALL", "LC_CTYPE", "LANG"]
        .iter()
        .filter_map(|v| std::env::var(v).ok())
        .find(|v| !v.is_empty())
        .filter(|v| v != "C" && v != "POSIX");
    [locale.as_deref(), Some("C.UTF-8"), Some("en_US.UTF-8")]
        .into_iter()
        .flatten()
        .find_map(|l| compose::Table::new_from_locale(context, l.as_ref(), compose::COMPILE_NO_FLAGS).ok())
}

fn printable(text: String) -> Option<String> {
    Some(text).filter(|t| !t.is_empty() && !t.chars().any(char::is_control))
}

/// What a key means, as a browser's `KeyboardEvent.key` names it.
fn key_name(sym: Keysym) -> String {
    let raw = sym.raw();
    if let Some(name) = named(sym) {
        return name.to_owned();
    }
    let f1 = Keysym::F1.raw();
    if (f1..f1 + 35).contains(&raw) {
        return format!("F{}", raw - f1 + 1);
    }
    // XKB's accents that wait for a letter.
    if (Keysym::dead_grave.raw()..=0xfe93).contains(&raw) {
        return "Dead".to_owned();
    }
    printable(xkb::keysym_to_utf8(sym)).unwrap_or_else(|| "Unidentified".to_owned())
}

fn named(sym: Keysym) -> Option<&'static str> {
    Some(match sym {
        Keysym::Return | Keysym::KP_Enter | Keysym::ISO_Enter => "Enter",
        Keysym::Tab | Keysym::KP_Tab | Keysym::ISO_Left_Tab => "Tab",
        Keysym::BackSpace => "Backspace",
        Keysym::Delete | Keysym::KP_Delete => "Delete",
        Keysym::Insert | Keysym::KP_Insert => "Insert",
        Keysym::Escape => "Escape",
        Keysym::Left | Keysym::KP_Left => "ArrowLeft",
        Keysym::Right | Keysym::KP_Right => "ArrowRight",
        Keysym::Up | Keysym::KP_Up => "ArrowUp",
        Keysym::Down | Keysym::KP_Down => "ArrowDown",
        Keysym::Home | Keysym::KP_Home => "Home",
        Keysym::End | Keysym::KP_End => "End",
        Keysym::Page_Up | Keysym::KP_Page_Up => "PageUp",
        Keysym::Page_Down | Keysym::KP_Page_Down => "PageDown",
        Keysym::Clear | Keysym::KP_Begin => "Clear",
        Keysym::Shift_L | Keysym::Shift_R => "Shift",
        Keysym::Control_L | Keysym::Control_R => "Control",
        Keysym::Alt_L | Keysym::Alt_R => "Alt",
        Keysym::Super_L | Keysym::Super_R | Keysym::Meta_L | Keysym::Meta_R => "Meta",
        Keysym::ISO_Level3_Shift | Keysym::Mode_switch => "AltGraph",
        Keysym::Caps_Lock => "CapsLock",
        Keysym::Num_Lock => "NumLock",
        Keysym::Scroll_Lock => "ScrollLock",
        Keysym::Multi_key => "Compose",
        Keysym::Menu => "ContextMenu",
        Keysym::Print => "PrintScreen",
        Keysym::Pause => "Pause",
        Keysym::Help => "Help",
        Keysym::Undo => "Undo",
        Keysym::Redo => "Redo",
        Keysym::Find => "Find",
        Keysym::XF86_Copy => "Copy",
        Keysym::XF86_Cut => "Cut",
        Keysym::XF86_Paste => "Paste",
        Keysym::XF86_Back => "BrowserBack",
        Keysym::XF86_Forward => "BrowserForward",
        Keysym::XF86_HomePage => "BrowserHome",
        Keysym::XF86_Reload => "BrowserRefresh",
        Keysym::XF86_Search => "BrowserSearch",
        Keysym::XF86_AudioRaiseVolume => "AudioVolumeUp",
        Keysym::XF86_AudioLowerVolume => "AudioVolumeDown",
        Keysym::XF86_AudioMute => "AudioVolumeMute",
        Keysym::XF86_AudioPlay => "MediaPlayPause",
        Keysym::XF86_AudioStop => "MediaStop",
        Keysym::XF86_AudioNext => "MediaTrackNext",
        Keysym::XF86_AudioPrev => "MediaTrackPrevious",
        Keysym::XF86_MonBrightnessUp => "BrightnessUp",
        Keysym::XF86_MonBrightnessDown => "BrightnessDown",
        Keysym::XF86_PowerOff => "PowerOff",
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
