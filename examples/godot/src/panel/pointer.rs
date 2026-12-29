//! The mouse and fingers on panels: Godot's input events that nothing on the screen took go to the panel the viewport's camera
//! sees there, as if it were on the screen.
//!
//! The keyboard and gamepads need nothing here: the page's control has Godot's focus once it's clicked, or when the game
//! gives it, as on the screen.

use std::cell::RefCell;
use std::collections::BTreeMap;

use godot::classes::control::CursorShape as ControlCursor;
use godot::classes::input::CursorShape;
use godot::classes::notify::NodeNotification;
use godot::classes::{
    Camera3D, INode, Input, InputEvent, InputEventMouse, InputEventMouseMotion, InputEventScreenDrag,
    InputEventScreenTouch, Node, Viewport,
};
use godot::global::MouseButtonMask;
use godot::obj::EngineEnum;
use godot::prelude::*;

use super::{RuinPanel3D, panels};
use crate::input::is_emulated;

/// Hears a viewport's input for its panels: a node of its own on each, as a script on the panel has Godot's callbacks to
/// itself. The first panel's does it for them all.
#[derive(GodotClass)]
#[class(init, base = Node, internal)]
pub struct RuinPanelInput {
    panel: Option<Gd<RuinPanel3D>>,
    base: Base<Node>,
}

/// The mouse, among the numbers of fingers.
const MOUSE: i32 = -1;

/// What points at the panels of a viewport.
#[derive(Default)]
struct Pointers {
    /// Where the mouse is, unless it's out of the window.
    mouse: Option<Vector2>,
    /// Its last event hasn't come past what's on the screen: something there has it.
    taken: bool,
    /// The panel under the mouse, and the point it was told.
    over: Option<(Gd<RuinPanel3D>, Vector2)>,
    /// Those that were pressed, by what pressed them: they have all of its events till it's let go of.
    holds: BTreeMap<i32, Gd<RuinPanel3D>>,
}

thread_local! {
    static POINTERS: RefCell<BTreeMap<InstanceId, Pointers>> = const { RefCell::new(BTreeMap::new()) };
}

/// Runs `f` on the pointers of the viewport `id`: it must not call the game.
fn with<R>(id: InstanceId, f: impl FnOnce(&mut Pointers) -> R) -> R {
    POINTERS.with(|pointers| f(pointers.borrow_mut().entry(id).or_default()))
}

/// Forgets a panel that leaves its world.
pub fn forget(panel: &Gd<RuinPanel3D>) {
    let was_over = POINTERS.with(|pointers| {
        let mut pointers = pointers.borrow_mut();
        let mut was_over = false;
        for p in pointers.values_mut() {
            p.holds.retain(|_, held| held != panel);
            was_over |= p.over.take_if(|(over, _)| over == panel).is_some();
        }
        if panels().is_empty() {
            pointers.clear();
        }
        was_over
    });
    if was_over {
        set_cursor(ControlCursor::ARROW);
    }
}

/// Shows `cursor`, which the page on `panel` has now, while the mouse is over it.
pub fn show_cursor(panel: &Gd<RuinPanel3D>, cursor: ControlCursor) {
    let over = POINTERS.with(|pointers| {
        let pointers = pointers.borrow();
        pointers
            .values()
            .any(|p| p.over.as_ref().is_some_and(|(over, _)| over == panel))
    });
    if over {
        set_cursor(cursor);
    }
}

/// Shows `cursor` where no control on the screen is. (The two enums have the same numbers.)
fn set_cursor(cursor: ControlCursor) {
    if let Some(shape) = CursorShape::try_from_ord(cursor.ord()) {
        Input::singleton().set_default_cursor_shape_ex().shape(shape).done();
    }
}

#[godot_api]
impl INode for RuinPanelInput {
    fn on_notification(&mut self, what: NodeNotification) {
        match what {
            NodeNotification::ENTER_TREE => {
                let mut base = self.base_mut();
                base.set_process_input(true);
                base.set_process_unhandled_input(true);
                base.set_process(true);
            }
            NodeNotification::WM_MOUSE_EXIT => {
                if let Some(viewport) = self.viewport() {
                    with(viewport.instance_id(), |p| p.mouse = None);
                }
            }
            _ => {}
        }
    }

    fn input(&mut self, event: Gd<InputEvent>) {
        if let Some(viewport) = self.viewport()
            && !is_emulated(&event)
            && let Ok(motion) = event.try_cast::<InputEventMouseMotion>()
        {
            with(viewport.instance_id(), |p| {
                p.mouse = Some(motion.get_position());
                p.taken = true;
            });
        }
    }

    fn unhandled_input(&mut self, event: Gd<InputEvent>) {
        if let Some(viewport) = self.viewport() {
            take(&viewport, &event);
        }
    }

    fn process(&mut self, _delta: f64) {
        if let Some(viewport) = self.viewport() {
            aim_again(&viewport);
        }
    }
}

impl RuinPanelInput {
    pub fn of(panel: &Gd<RuinPanel3D>) -> Gd<RuinPanelInput> {
        let mut made = RuinPanelInput::new_alloc();
        made.bind_mut().panel = Some(panel.clone());
        made
    }

    /// The viewport it hears for, when that's this one's to do.
    fn viewport(&self) -> Option<Gd<Viewport>> {
        let viewport = self.base().get_viewport()?;
        let first = panels_in(&viewport).next();
        (first.is_some() && first == self.panel).then_some(viewport)
    }
}

fn panels_in(viewport: &Gd<Viewport>) -> impl Iterator<Item = Gd<RuinPanel3D>> {
    panels()
        .into_iter()
        .filter(move |p| p.get_viewport().as_ref() == Some(viewport))
}

/// The ray that a camera sees at a point of its viewport.
fn ray(camera: &Gd<Camera3D>, at: Vector2) -> (Vector3, Vector3) {
    (camera.project_ray_origin(at), camera.project_ray_normal(at))
}

/// The nearest panel at a point of the viewport, and the point of its page there.
fn find(viewport: &Gd<Viewport>, camera: &Gd<Camera3D>, at: Vector2) -> Option<(Gd<RuinPanel3D>, Vector2)> {
    let (from, along) = ray(camera, at);
    let mut found: Option<(Gd<RuinPanel3D>, Vector2, f32)> = None;
    for mut panel in panels_in(viewport) {
        let hit = {
            let mut it = panel.bind_mut();
            let shows = it.interactive && it.view.is_some() && it.base().is_visible_in_tree();
            shows.then(|| it.trace(from, along)).flatten()
        };
        if let Some((point, far)) = hit
            && found.as_ref().is_none_or(|f| far < f.2)
        {
            found = Some((panel, point, far));
        }
    }
    found.map(|(panel, point, _)| (panel, point))
}

/// The panel that the pointer `id` is on at a point of the viewport: the one it holds, wherever it goes, or else what's there.
fn target(viewport: &Gd<Viewport>, id: i32, at: Vector2) -> Option<(Gd<RuinPanel3D>, Vector2)> {
    let camera = viewport.get_camera_3d()?;
    if let Some(mut held) = with(viewport.instance_id(), |p| p.holds.get(&id).cloned()) {
        let (from, along) = ray(&camera, at);
        let point = held.bind_mut().follow(from, along);
        return Some((held, point));
    }
    find(viewport, &camera, at)
}

/// Gives the page on `panel` an event that's at `point` of it.
fn send(panel: &Gd<RuinPanel3D>, event: &Gd<InputEvent>, point: Vector2) {
    let Some(mut view) = panel.bind().view.clone() else {
        return;
    };
    let there = event.duplicate_resource();
    if let Ok(mut mouse) = there.clone().try_cast::<InputEventMouse>() {
        mouse.set_position(point);
    } else if let Ok(mut touch) = there.clone().try_cast::<InputEventScreenTouch>() {
        touch.set_position(point);
    } else if let Ok(mut drag) = there.clone().try_cast::<InputEventScreenDrag>() {
        drag.set_position(point);
    }
    // It marks the event as handled when the page takes it.
    view.bind_mut().host_input(there);
}

/// Takes in an event that nothing on the screen took.
fn take(viewport: &Gd<Viewport>, event: &Gd<InputEvent>) {
    // A game that captures the mouse aims by itself, with `point_at`.
    if Input::singleton().get_mouse_mode() == godot::classes::input::MouseMode::CAPTURED {
        return;
    }
    let id = viewport.instance_id();
    let (pointer, at, pressed) = if let Ok(mouse) = event.clone().try_cast::<InputEventMouse>() {
        let none = MouseButtonMask::default();
        (MOUSE, mouse.get_position(), mouse.get_button_mask() != none)
    } else if let Ok(touch) = event.clone().try_cast::<InputEventScreenTouch>() {
        (touch.get_index(), touch.get_position(), touch.is_pressed())
    } else if let Ok(drag) = event.clone().try_cast::<InputEventScreenDrag>() {
        (drag.get_index(), drag.get_position(), true)
    } else {
        return;
    };
    let target = target(viewport, pointer, at);
    if is_emulated(event) {
        // The other half of a touch, which is the page's where that was.
        if let Some((panel, point)) = &target {
            send(panel, event, *point);
        }
        return;
    }
    if pointer == MOUSE {
        with(id, |p| (p.mouse, p.taken) = (Some(at), false));
        move_over(id, target.clone());
    }
    let begins = event.clone().try_cast::<InputEventScreenDrag>().is_err() && event.is_pressed();
    if let Some((panel, point)) = target {
        if begins {
            with(id, |p| {
                p.holds.entry(pointer).or_insert_with(|| panel.clone());
            });
        }
        send(&panel, event, point);
    }
    if !pressed {
        with(id, |p| p.holds.remove(&pointer));
    }
}

/// The mouse is over `to` now: tells the page it left, and shows the shape the other one gives it.
fn move_over(id: InstanceId, to: Option<(Gd<RuinPanel3D>, Vector2)>) {
    let panel = to.as_ref().map(|(panel, _)| panel.clone());
    let from = with(id, |p| std::mem::replace(&mut p.over, to)).map(|(panel, _)| panel);
    if from == panel {
        return;
    }
    let left = from.and_then(|panel| panel.bind().view.clone());
    if let Some(mut view) = left {
        view.bind_mut().host_left();
    }
    let entered = panel.and_then(|panel| panel.bind().view.clone());
    set_cursor(entered.map_or(ControlCursor::ARROW, |view| view.bind().cursor()));
}

/// Moves the mouse on the page it's over when the camera or the panel moved under it, and off it once something on the screen
/// has the mouse.
fn aim_again(viewport: &Gd<Viewport>) {
    let id = viewport.instance_id();
    let captured = Input::singleton().get_mouse_mode() == godot::classes::input::MouseMode::CAPTURED;
    let (mouse, was) = with(id, |p| (p.mouse.filter(|_| !p.taken && !captured), p.over.clone()));
    let to = mouse.and_then(|at| target(viewport, MOUSE, at));
    if to == was {
        return;
    }
    move_over(id, to.clone());
    if let Some((panel, point)) = to {
        let motion = InputEventMouseMotion::new_gd();
        send(&panel, &motion.upcast(), point);
    }
}
