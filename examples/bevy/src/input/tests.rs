//! Bevy's input messages into pages, in an app without a window system or a renderer.

use bevy::asset::AssetPlugin;
use bevy::camera::{Camera, ComputedCameraValues, RenderTarget, RenderTargetInfo};
use bevy::input::InputPlugin;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::input::keyboard::NativeKey;
use bevy::prelude::*;
use bevy::window::{CursorMoved, PrimaryWindow, WindowPlugin, WindowResolution};

use super::*;
use crate::{EventKind, RuinEvent, RuinPlugin};

const PAGE: &str = "<style>body { margin: 0 } button, input { display: block; box-sizing: border-box; margin: 0; \
     width: 100px; height: 40px; cursor: pointer }</style><button id='go'>Go</button><input id='name'>";

struct Game {
    app: App,
    window: Entity,
    page: Entity,
}

/// An 800 by 600 window, at `scale` pixels to a logical one, with a camera and `page` on it.
fn game(scale: f32, plugin: RuinPlugin, page: RuinPage) -> Game {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        WindowPlugin {
            primary_window: Some(Window {
                resolution: WindowResolution::new((800.0 * scale) as u32, (600.0 * scale) as u32)
                    .with_scale_factor_override(scale),
                ..default()
            }),
            ..default()
        },
        InputPlugin,
        plugin,
    ));
    // Bevy's renderer fills this in from the window.
    let computed = ComputedCameraValues {
        target_info: Some(RenderTargetInfo {
            physical_size: UVec2::new((800.0 * scale) as u32, (600.0 * scale) as u32),
            scale_factor: scale,
        }),
        ..default()
    };
    let camera = Camera { computed, ..default() };
    app.world_mut().spawn((camera, RenderTarget::default()));
    let page = app.world_mut().spawn(page).id();
    let world = app.world_mut();
    let window = world.query_filtered::<Entity, With<PrimaryWindow>>().single(world);
    let window = window.expect("a primary window");
    let mut game = Game { app, window, page };
    // One frame to place the page, and one for what's sent next to find it.
    game.app.update();
    game.app.update();
    game
}

impl Game {
    fn send(&mut self, event: impl Into<WindowEvent>) {
        self.app.world_mut().write_message(event.into());
    }

    fn move_to(&mut self, x: f32, y: f32) {
        self.send(CursorMoved {
            window: self.window,
            position: Vec2::new(x, y),
            delta: None,
        });
    }

    fn button(&mut self, state: ButtonState) {
        let event = bevy::input::mouse::MouseButtonInput {
            button: MouseButton::Left,
            state,
            window: self.window,
        };
        // Winit's runner sends each event both ways.
        self.app.world_mut().write_message(event);
        self.send(event);
    }

    fn click(&mut self, x: f32, y: f32) {
        self.move_to(x, y);
        self.button(ButtonState::Pressed);
        self.button(ButtonState::Released);
    }

    fn key(&mut self, logical_key: Key, key_code: KeyCode, text: Option<&str>, state: ButtonState) {
        self.send(KeyboardInput {
            key_code,
            logical_key,
            state,
            text: text.map(Into::into),
            repeat: false,
            window: self.window,
        });
    }

    fn ui(&self) -> UiInput {
        *self.app.world().resource::<UiInput>()
    }

    fn activated(&self) -> usize {
        let messages = self.app.world().resource::<Messages<RuinEvent>>();
        let mut cursor = messages.get_cursor();
        cursor
            .read(messages)
            .filter(|e| e.kind == EventKind::Activated && e.is("go"))
            .count()
    }

    fn value(&mut self) -> String {
        let mut page = self.app.world_mut().get_mut::<RuinPage>(self.page).expect("the page");
        let doc = page.doc_mut().expect("a document");
        let name = doc.element_by_id("name").expect("the field");
        doc.value(name).unwrap_or_default().to_owned()
    }
}

#[test]
fn a_click_on_a_page_is_the_pages() {
    let mut g = game(1.0, RuinPlugin::default(), RuinPage::from_html("page", PAGE));
    g.click(50.0, 20.0);
    g.app.update();
    assert_eq!(g.activated(), 1);
    assert!(g.ui().pointer, "the mouse is on a button");

    g.move_to(400.0, 300.0);
    g.app.update();
    assert!(!g.ui().pointer, "nothing of the page is there");
}

#[test]
fn positions_are_the_pages_at_any_scale_and_zoom() {
    // The button is 100 by 40 CSS pixels: 200 by 80 logical ones at zoom 2, whatever the display's scale.
    let mut g = game(
        1.5,
        RuinPlugin::default(),
        RuinPage::from_html("page", PAGE).with_zoom(2.0),
    );
    g.click(190.0, 70.0);
    g.app.update();
    assert_eq!(g.activated(), 1);
    g.click(210.0, 70.0);
    g.app.update();
    assert_eq!(g.activated(), 1, "that's beside the button");
}

#[test]
fn a_drag_from_the_game_stays_the_games() {
    let mut g = game(1.0, RuinPlugin::default(), RuinPage::from_html("page", PAGE));
    g.move_to(400.0, 300.0);
    g.button(ButtonState::Pressed);
    g.move_to(50.0, 20.0);
    g.app.update();
    assert!(!g.ui().pointer);
    g.button(ButtonState::Released);
    g.app.update();
    assert_eq!(g.activated(), 0);
    assert!(g.ui().pointer, "let go, the mouse is on the button");
}

#[test]
fn the_page_on_top_takes_the_click() {
    let mut g = game(1.0, RuinPlugin::default(), RuinPage::from_html("page", PAGE));
    let top = RuinPage::from_html("top", PAGE).with_order(1);
    let top = g.app.world_mut().spawn(top).id();
    g.app.update();
    g.click(50.0, 20.0);
    g.app.update();
    let messages = g.app.world().resource::<Messages<RuinEvent>>();
    let clicked: Vec<Entity> = messages
        .get_cursor()
        .read(messages)
        .filter(|e| e.kind == EventKind::Activated)
        .map(|e| e.page)
        .collect();
    assert_eq!(clicked, [top]);
}

#[test]
fn typing_goes_to_the_field_and_not_to_the_game() {
    let hud = RuinPage::from_html("page", PAGE).with_input(PageInput::POINTER);
    let mut g = game(1.0, RuinPlugin::default(), hud);
    g.key(
        Key::Character("w".into()),
        KeyCode::KeyW,
        Some("w"),
        ButtonState::Pressed,
    );
    g.key(Key::Character("w".into()), KeyCode::KeyW, None, ButtonState::Released);
    g.app.update();
    assert!(!g.ui().keyboard, "a HUD leaves keys to the game");

    g.click(50.0, 60.0);
    g.app.update();
    assert!(g.ui().keyboard, "the field has the focus");
    g.key(
        Key::Character("w".into()),
        KeyCode::KeyW,
        Some("w"),
        ButtonState::Pressed,
    );
    g.app.update();
    assert_eq!(g.value(), "w");
}

#[test]
fn absorbed_presses_are_not_in_bevys_input() {
    for absorb_input in [false, true] {
        let mut g = game(
            1.0,
            RuinPlugin {
                absorb_input,
                ..default()
            },
            RuinPage::from_html("page", PAGE),
        );
        g.move_to(50.0, 20.0);
        g.button(ButtonState::Pressed);
        g.app.update();
        let buttons = g.app.world().resource::<ButtonInput<MouseButton>>();
        assert_eq!(buttons.pressed(MouseButton::Left), !absorb_input);
    }
}

#[test]
fn a_gamepad_moves_the_focus_and_presses() {
    let mut g = game(1.0, RuinPlugin::default(), RuinPage::from_html("page", PAGE));
    let pad = g.app.world_mut().spawn(Gamepad::default()).id();
    let press = |g: &mut Game, button| {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            let event = GamepadButtonStateChangedEvent::new(pad, button, state);
            g.app.world_mut().write_message(event);
        }
        g.app.update();
    };
    // Directions go from what's focused; a bumper is Tab.
    press(&mut g, GamepadButton::DPadDown);
    assert!(!g.ui().gamepad, "nothing is focused yet");
    press(&mut g, GamepadButton::RightTrigger);
    press(&mut g, GamepadButton::DPadDown);
    assert!(g.ui().gamepad);
    press(&mut g, GamepadButton::DPadUp);
    press(&mut g, GamepadButton::South);
    assert_eq!(g.activated(), 1);
}

#[test]
fn keys_have_the_webs_names() {
    assert_eq!(names::key(&Key::Space), " ");
    assert_eq!(names::key(&Key::Super), "Meta");
    assert_eq!(names::key(&Key::ArrowDown), "ArrowDown");
    assert_eq!(names::key(&Key::Unidentified(NativeKey::Unidentified)), "Unidentified");
    assert_eq!(names::code(KeyCode::SuperLeft), "MetaLeft");
    assert_eq!(names::code(KeyCode::KeyA), "KeyA");
}
