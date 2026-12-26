//! What pages ask of their window: the mouse cursor, and an input method for the field being typed in.

use bevy::ecs::entity::EntityHashMap;
use bevy::ecs::system::NonSendMarker;
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::{CursorIcon, CursorOptions, SystemCursorIcon};
use ruin::User;
use ruin::document::InputMode;

use crate::page::{Place, RuinPage};

/// Whether the input method is what shows the system's keyboard, so passwords are typed on it too.
const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// What pages changed of a window, to put back.
#[derive(Default)]
pub(crate) struct Changed {
    /// The game's cursor, while the mouse is on a page.
    cursor: Option<Option<CursorIcon>>,
    hidden: bool,
    ime: bool,
}

/// Whether it's an inspector's panel, which is over every page, then its camera's order, its camera, and its own.
type Rank = (bool, isize, Entity, i32);

/// What a window's top pages want of it.
#[derive(Default)]
struct Wanted {
    cursor: Option<(Rank, String)>,
    ime: Option<Ime>,
}

struct Ime {
    rank: Rank,
    /// Below the caret, in the window.
    at: Vec2,
    /// A finger tapped the field.
    tapped: bool,
}

pub(crate) fn sync_windows(
    mut pages: Query<(Entity, &mut RuinPage)>,
    mut windows: Query<(Entity, &mut Window, Option<&mut CursorOptions>, Option<&CursorIcon>)>,
    mut changed: Local<EntityHashMap<Changed>>,
    mut touches: MessageReader<TouchInput>,
    mut commands: Commands,
    #[cfg(feature = "inspector")] inspectors: NonSend<crate::inspect::Inspectors>,
    // Phones' windows are only reached from the main thread.
    _main: NonSendMarker,
) {
    let lifted: Vec<_> = touches.read().filter(|t| t.phase == TouchPhase::Ended).collect();
    let mut wanted: EntityHashMap<Wanted> = EntityHashMap::default();
    #[cfg_attr(not(feature = "inspector"), allow(unused_variables))]
    for (page_entity, mut page) in &mut pages {
        let order = page.order;
        let Some(live) = page.live_mut() else { continue };
        let Some(
            place @ Place {
                window: Some(window), ..
            },
        ) = live.place
        else {
            continue;
        };
        let mut rank = (false, place.camera_order, place.camera, order);
        let want = wanted.entry(window).or_default();
        #[cfg_attr(not(feature = "inspector"), allow(unused_mut))]
        let mut cursor = live.over.then(|| live.doc.cursor(User::FIRST));
        #[cfg_attr(not(feature = "inspector"), allow(unused_mut))]
        let mut typed_in = &live.doc;
        #[cfg(feature = "inspector")]
        {
            if let Some(over_panel) = inspectors.cursor(page_entity) {
                cursor = Some(over_panel);
                rank.0 = true;
            }
            if inspectors.has_keyboard(page_entity)
                && let Some(panel) = inspectors.document(page_entity)
            {
                typed_in = panel;
            }
        }
        if let Some(css) = cursor
            && want.cursor.as_ref().is_none_or(|c| c.0 < rank)
        {
            want.cursor = Some((rank, css.to_owned()));
        }
        rank.0 = !std::ptr::eq(typed_in, &live.doc);
        let typing = typed_in.text_input(User::FIRST).filter(|i| {
            if PHONE {
                // The page's own keys, say, are what types in a field with `inputmode="none"`.
                i.hints.mode != InputMode::None
            } else {
                !i.hints.secret
            }
        });
        if let Some(input) = typing
            && want.ime.as_ref().is_none_or(|i| i.rank < rank)
        {
            let below = Vec2::new(input.caret.x, input.caret.y + input.caret.h);
            let field = input.rect;
            want.ime = Some(Ime {
                rank,
                at: place.in_window(below),
                tapped: lifted.iter().any(|t| {
                    let at = place.on_page(t.position);
                    t.window == window && field.contains(at.x, at.y)
                }),
            });
        }
    }
    changed.retain(|window, _| windows.contains(*window));

    for (entity, mut window, options, icon) in &mut windows {
        let want = wanted.remove(&entity).unwrap_or_default();
        let ours = changed.entry(entity).or_default();

        let css = want.cursor.map(|c| c.1);
        match &css {
            Some(css) => {
                if ours.cursor.is_none() {
                    ours.cursor = Some(icon.cloned());
                }
                let shape = CursorIcon::System(cursor(css));
                if icon != Some(&shape) {
                    commands.entity(entity).insert(shape);
                }
            }
            None => {
                if let Some(before) = ours.cursor.take() {
                    commands.entity(entity).insert(before.unwrap_or_default());
                }
            }
        }
        // `cursor: none`. A cursor the game hid itself stays hidden.
        let hide = css.as_deref() == Some("none");
        if let Some(mut options) = options
            && hide != ours.hidden
            && options.visible == hide
        {
            options.visible = !hide;
            ours.hidden = hide;
        }

        match want.ime {
            Some(ime) => {
                if !window.ime_enabled {
                    window.ime_enabled = true;
                    ours.ime = true;
                } else if ime.tapped {
                    show_keyboard(entity);
                }
                if window.ime_position != ime.at {
                    window.ime_position = ime.at;
                }
            }
            None if ours.ime => {
                window.ime_enabled = false;
                ours.ime = false;
            }
            None => {}
        }
    }
}

/// Opens the system's keyboard again, which the user may have put away since: Bevy only passes changes on.
#[cfg(any(target_os = "android", target_os = "ios"))]
fn show_keyboard(window: Entity) {
    bevy::winit::WINIT_WINDOWS.with_borrow(|windows| {
        if let Some(window) = windows.get_window(window) {
            window.set_ime_allowed(true);
        }
    });
}

#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn show_keyboard(_window: Entity) {}

/// Bevy's cursor for a CSS `cursor` value.
fn cursor(css: &str) -> SystemCursorIcon {
    use SystemCursorIcon as Icon;
    match css {
        "context-menu" => Icon::ContextMenu,
        "help" => Icon::Help,
        "pointer" => Icon::Pointer,
        "progress" => Icon::Progress,
        "wait" => Icon::Wait,
        "cell" => Icon::Cell,
        "crosshair" => Icon::Crosshair,
        "text" => Icon::Text,
        "vertical-text" => Icon::VerticalText,
        "alias" => Icon::Alias,
        "copy" => Icon::Copy,
        "move" => Icon::Move,
        "no-drop" => Icon::NoDrop,
        "not-allowed" => Icon::NotAllowed,
        "grab" => Icon::Grab,
        "grabbing" => Icon::Grabbing,
        "e-resize" => Icon::EResize,
        "n-resize" => Icon::NResize,
        "ne-resize" => Icon::NeResize,
        "nw-resize" => Icon::NwResize,
        "s-resize" => Icon::SResize,
        "se-resize" => Icon::SeResize,
        "sw-resize" => Icon::SwResize,
        "w-resize" => Icon::WResize,
        "ew-resize" => Icon::EwResize,
        "ns-resize" => Icon::NsResize,
        "nesw-resize" => Icon::NeswResize,
        "nwse-resize" => Icon::NwseResize,
        "col-resize" => Icon::ColResize,
        "row-resize" => Icon::RowResize,
        "all-scroll" => Icon::AllScroll,
        "zoom-in" => Icon::ZoomIn,
        "zoom-out" => Icon::ZoomOut,
        _ => Icon::Default,
    }
}
