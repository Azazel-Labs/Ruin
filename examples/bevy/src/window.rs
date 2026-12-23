//! What pages ask of their window: the mouse cursor, and an input method for the field being typed in.

use bevy::ecs::entity::EntityHashMap;
use bevy::prelude::*;
use bevy::window::{CursorIcon, CursorOptions, SystemCursorIcon};
use ruin::User;

use crate::page::{Place, RuinPage};

/// What pages changed of a window, to put back.
#[derive(Default)]
pub(crate) struct Changed {
    /// The game's cursor, while the mouse is on a page.
    cursor: Option<Option<CursorIcon>>,
    hidden: bool,
    ime: bool,
}

/// What a window's top pages want of it.
#[derive(Default)]
struct Wanted {
    cursor: Option<(Rank, String)>,
    ime: Option<(Rank, Vec2)>,
}

type Rank = (isize, Entity, i32);

pub(crate) fn sync_windows(
    mut pages: Query<&mut RuinPage>,
    mut windows: Query<(Entity, &mut Window, Option<&mut CursorOptions>, Option<&CursorIcon>)>,
    mut changed: Local<EntityHashMap<Changed>>,
    mut commands: Commands,
) {
    let mut wanted: EntityHashMap<Wanted> = EntityHashMap::default();
    for mut page in &mut pages {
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
        let rank = (place.camera_order, place.camera, order);
        let want = wanted.entry(window).or_default();
        if live.over && want.cursor.as_ref().is_none_or(|c| c.0 < rank) {
            want.cursor = Some((rank, live.doc.cursor(User::FIRST).to_owned()));
        }
        if let Some(input) = live.doc.text_input(User::FIRST).filter(|i| !i.hints.secret)
            && want.ime.as_ref().is_none_or(|i| i.0 < rank)
        {
            let below = Vec2::new(input.caret.x, input.caret.y + input.caret.h);
            want.ime = Some((rank, place.in_window(below)));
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
            Some((_, at)) => {
                if !window.ime_enabled {
                    window.ime_enabled = true;
                    ours.ime = true;
                }
                if window.ime_position != at {
                    window.ime_position = at;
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
