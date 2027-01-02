//! Bevy's input messages into pages, in an app without a window system or a renderer.

use bevy::asset::AssetPlugin;
use bevy::camera::{Camera, ComputedCameraValues, RenderTarget, RenderTargetInfo};
use bevy::input::InputPlugin;
use bevy::input::gamepad::{Gamepad, GamepadButton};
use bevy::input::keyboard::NativeKey;
use bevy::prelude::*;
use bevy::window::{CursorMoved, PrimaryWindow, WindowPlugin, WindowResolution};

use super::*;
use crate::{EventKind, RuinEvent, RuinPanel, RuinPlugin};

const PAGE: &str = "<style>body { margin: 0 } button, input { display: block; box-sizing: border-box; margin: 0; \
     width: 100px; height: 40px; cursor: pointer }</style><button id='go'>Go</button><input id='name'>";

pub(crate) struct Game {
    pub app: App,
    window: Entity,
    pub page: Entity,
}

/// An 800 by 600 window, at `scale` pixels to a logical one, with a camera and `page` on it.
pub(crate) fn game(scale: f32, plugin: RuinPlugin, page: RuinPage) -> Game {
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

/// A panel in the world has the mouse where the camera sees it, under what's over the view, and as it moves too.
#[test]
fn the_mouse_finds_a_panel_in_the_world() {
    let mut g = game(
        1.5,
        RuinPlugin::default(),
        RuinPage::from_html(
            "over",
            "<button style='position: absolute; left: 700px; top: 0'>Menu</button>",
        ),
    );
    let world = g.app.world_mut();
    let camera = world
        .query_filtered::<Entity, With<Camera>>()
        .single(world)
        .expect("a camera");
    let mut entity = world.entity_mut(camera);
    entity.insert((Camera3d::default(), GlobalTransform::from_xyz(0.0, 0.0, 3.0)));
    entity.get_mut::<Camera>().expect("a camera").computed.clip_from_view =
        bevy::math::proj::perspective_infinite_reverse(2.0 * 0.5_f32.atan(), 800.0 / 600.0, 0.1);
    let panel = RuinPanel {
        size: Vec2::new(200.0, 80.0),
        width: 1.0,
        ..default()
    };
    // Bevy fills these in from its transforms, which this app doesn't have.
    let seen = |at: Vec3| (GlobalTransform::from_translation(at), InheritedVisibility::VISIBLE);
    let there = (RuinPage::from_html("panel", PAGE), panel, seen(Vec3::ZERO));
    let page = world.spawn(there).id();
    g.app.update();
    g.app.update();

    // The camera sees 3 units of height there, 200 logical pixels each, which is as many as the page has: the button's middle
    // is 50 of them left of the view's middle, and 20 up.
    g.click(350.0, 280.0);
    g.app.update();
    assert_eq!(g.activated(), 1);
    assert!(g.ui().pointer);
    // Beside the panel, and on it but on nothing: there's still the one, till Bevy forgets it.
    for (x, y) in [(290.0, 280.0), (450.0, 280.0)] {
        g.click(x, y);
        g.app.update();
        assert!(g.activated() <= 1, "{x}, {y}");
        assert!(!g.ui().pointer);
    }

    // It moves under the mouse, which is still.
    let to = seen(Vec3::X * 0.5);
    g.app.world_mut().entity_mut(page).insert(to);
    g.app.update();
    g.app.update();
    assert!(g.ui().pointer, "the button is under the mouse now");
    g.app.world_mut().entity_mut(page).insert(InheritedVisibility::HIDDEN);
    g.app.update();
    g.app.update();
    assert!(!g.ui().pointer);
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
fn a_page_shows_the_buttons_of_the_gamepad_in_use() {
    // A HUD: the game has the gamepad, and the page still shows its buttons.
    let page = RuinPage::from_html("page", PAGE).with_input(PageInput::POINTER);
    let mut g = game(1.0, RuinPlugin::default(), page);
    let with = |g: &mut Game| {
        g.app.update();
        let mut page = g.app.world_mut().get_mut::<RuinPage>(g.page).expect("the page");
        page.doc_mut().expect("it's open").playing_with(User::FIRST)
    };
    assert_eq!(with(&mut g), None);
    let pad = (g.app.world_mut())
        .spawn((Gamepad::default(), Name::new("Xbox Wireless Controller")))
        .id();
    assert_eq!(with(&mut g), Some(PadKind::Xbox));
    g.move_to(50.0, 20.0);
    g.button(ButtonState::Pressed);
    assert_eq!(with(&mut g), None, "the mouse was clicked");
    let event = GamepadButtonStateChangedEvent::new(pad, GamepadButton::South, ButtonState::Pressed);
    g.app.world_mut().write_message(event);
    assert_eq!(with(&mut g), Some(PadKind::Xbox));
    g.app.world_mut().entity_mut(pad).remove::<Gamepad>();
    assert_eq!(with(&mut g), None, "it was unplugged");
}

#[test]
fn touch_controls_are_a_gamepad_the_game_reads() {
    const HUD: &str =
        "<style>body { margin: 0 } div { position: absolute; left: 0; top: 0; width: 100px; height: 100px }
        #jump { left: 200px }</style><div id='move' touch-control='left-stick' touch-dead-zone='0'></div>
        <div id='jump' touch-control='south'></div>";
    let page = RuinPage::from_html("hud", HUD).with_input(PageInput::POINTER);
    let mut g = game(1.0, RuinPlugin::default(), page);
    let touch = |g: &mut Game, id: u64, phase: TouchPhase, x: f32, y: f32| {
        let window = g.window;
        g.send(TouchInput {
            phase,
            position: Vec2::new(x, y),
            window,
            force: None,
            id,
        });
    };
    // What a game's own system would read, frame by frame.
    let read = |g: &mut Game| {
        g.app.update();
        let world = g.app.world_mut();
        let pads: Vec<(Vec2, bool, bool)> = (world.query::<&Gamepad>().iter(world))
            .map(|p| {
                let jump = GamepadButton::South;
                (p.left_stick(), p.pressed(jump), p.just_pressed(jump))
            })
            .collect();
        assert!(pads.len() <= 1, "one gamepad for the player");
        pads.first().copied()
    };
    assert_eq!(read(&mut g), None, "no gamepad until a control is touched");
    touch(&mut g, 1, TouchPhase::Started, 50.0, 50.0);
    touch(&mut g, 1, TouchPhase::Moved, 50.0, 25.0);
    touch(&mut g, 2, TouchPhase::Started, 250.0, 50.0);
    let up = Vec2::new(0.0, 0.5);
    assert_eq!(
        read(&mut g),
        Some((up, true, true)),
        "in the frame of the touch, up positive"
    );
    assert_eq!(read(&mut g), Some((up, true, false)));
    // Since it was last asked: Bevy keeps messages for more than a frame.
    let said = |g: &mut Game| -> Vec<ButtonState> {
        let mut messages = (g.app.world_mut()).resource_mut::<Messages<GamepadButtonStateChangedEvent>>();
        messages.drain().map(|e| e.state).collect()
    };
    assert_eq!(said(&mut g), [ButtonState::Pressed]);
    touch(&mut g, 2, TouchPhase::Ended, 250.0, 50.0);
    assert_eq!(read(&mut g), Some((up, false, false)));
    assert_eq!(said(&mut g), [ButtonState::Released]);
    touch(&mut g, 1, TouchPhase::Ended, 50.0, 25.0);
    assert_eq!(read(&mut g), Some((Vec2::ZERO, false, false)));

    // It's nobody's gamepad to the page, which shows its controls until there's a real one.
    let away = |g: &mut Game| {
        let mut page = g.app.world_mut().get_mut::<RuinPage>(g.page).expect("the page");
        let doc = page.doc_mut().expect("it's open");
        (doc.playing_with(User::FIRST).is_some(), doc.touch_away())
    };
    assert_eq!(away(&mut g), (false, false));
    let pad = g.app.world_mut().spawn(Gamepad::default()).id();
    let event = GamepadButtonStateChangedEvent::new(pad, GamepadButton::East, ButtonState::Pressed);
    g.app.world_mut().write_message(event);
    g.app.update();
    assert_eq!(away(&mut g), (true, true));
    touch(&mut g, 1, TouchPhase::Started, 50.0, 50.0);
    g.app.update();
    g.app.update();
    assert!(!away(&mut g).1, "a finger brings them back");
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

#[cfg(feature = "inspector")]
mod inspector {
    use super::*;
    use crate::inspect::Inspectors;

    impl Game {
        fn press_key(&mut self, key: Key, code: KeyCode, text: Option<&str>) {
            self.key(key.clone(), code, text, ButtonState::Pressed);
            self.key(key, code, None, ButtonState::Released);
        }

        /// Ctrl+Shift+W.
        fn shortcut(&mut self) {
            let mods = [(Key::Control, KeyCode::ControlLeft), (Key::Shift, KeyCode::ShiftLeft)];
            for (key, code) in mods.clone() {
                self.key(key, code, None, ButtonState::Pressed);
            }
            self.press_key(Key::Character("W".into()), KeyCode::KeyW, None);
            for (key, code) in mods {
                self.key(key, code, None, ButtonState::Released);
            }
            self.app.update();
            self.app.update();
        }

        fn shown(&mut self, page: Entity) -> bool {
            let mut page = self.app.world_mut().get_mut::<RuinPage>(page).expect("the page");
            page.inspector_shown()
        }

        fn panel<R>(&mut self, f: impl FnOnce(&mut ruin::reflector::PageInspector) -> R) -> R {
            let page = self.page;
            f(self.app.world_mut().non_send_mut::<Inspectors>().of(page))
        }

        /// Clicks the panel's button that says `label`.
        fn click_panel(&mut self, label: &str) {
            let at = self.panel(|i| {
                let doc = i.document().expect("it's open");
                let tree = doc.tree();
                let named = |n: &ruin::NodeId| {
                    let text = tree.descendants(*n).filter_map(|t| tree.get(t)?.text());
                    doc.selector(*n).starts_with("button") && text.collect::<String>().trim() == label
                };
                let button = tree.descendants(tree.root()).find(named).expect("the button");
                doc.element_rect(button).expect("it's laid out")
            });
            self.click(at.x + at.w / 2.0, at.y + at.h / 2.0);
            self.app.update();
            self.app.update();
        }
    }

    #[test]
    fn it_opens_over_the_page_takes_its_input_and_closes() {
        let hud = RuinPage::from_html("page", PAGE).with_input(PageInput::NONE);
        let mut g = game(1.0, RuinPlugin::default(), hud);
        g.move_to(50.0, 20.0);
        g.shortcut();
        let page = g.page;
        assert!(g.shown(page), "a page that takes no input has one all the same");
        assert!(g.ui().keyboard, "keys go to the panel");

        // It opens picking.
        g.click(50.0, 20.0);
        g.app.update();
        assert!(g.ui().pointer);
        assert_eq!(g.activated(), 0, "a pick isn't a click");
        let picked = g.panel(|i| i.panel().expect("open").selected()).expect("the button");
        let mut live = g.app.world_mut().get_mut::<RuinPage>(page).expect("the page");
        assert_eq!(live.doc_mut().expect("a document").element_by_id("go"), Some(picked));

        // With nothing left to pick, the page and the game have what's not over the panel.
        g.move_to(300.0, 500.0);
        g.app.update();
        g.app.update();
        assert!(!g.ui().pointer);

        g.click_panel("Close");
        assert!(!g.shown(page));
        g.press_key(Key::Character("w".into()), KeyCode::KeyW, Some("w"));
        g.app.update();
        g.app.update();
        assert_eq!(g.ui(), UiInput::default(), "all of it is the game's again");
    }

    #[test]
    fn it_records_frames_and_captures_one() {
        let mut g = game(1.0, RuinPlugin::default(), RuinPage::from_html("page", PAGE));
        let page = g.page;
        let mut shown = g.app.world_mut().get_mut::<RuinPage>(page).expect("the page");
        shown.show_inspector(true);
        g.app.update();
        assert!(g.shown(page), "a debug menu opens it");
        g.panel(|i| i.panel_mut().expect("open").show_section("Cost"));
        g.app.update();
        g.click_panel("Record");
        for i in 0..5 {
            let mut page = g.app.world_mut().get_mut::<RuinPage>(page).expect("the page");
            page.set_text("go", &format!("Go {i}"));
            g.app.update();
        }
        g.click_panel("Stop");
        assert!(g.panel(|i| i.panel().expect("open").recorder().frames().len()) >= 5);
        g.panel(|i| i.panel_mut().expect("open").show_section("Draw"));
        g.app.update();
        g.click_panel("Capture frame");
        g.app.update();
        // It has a captured frame to step through.
        g.click_panel("Whole frame");
    }

    #[test]
    fn it_opens_on_the_page_under_the_mouse_and_is_over_every_page() {
        let mut g = game(1.0, RuinPlugin::default(), RuinPage::from_html("page", PAGE));
        let top = RuinPage::from_html("top", PAGE).with_order(5);
        let top = g.app.world_mut().spawn(top).id();
        g.app.update();
        g.move_to(50.0, 20.0);
        g.shortcut();
        let below = g.page;
        assert!(g.shown(top) && !g.shown(below));
        g.press_key(Key::Escape, KeyCode::Escape, None);
        g.press_key(Key::Escape, KeyCode::Escape, None);
        g.app.update();
        assert!(!g.shown(top), "the first stops picking, the second closes it");

        // A lower page's panel takes a click that the page on top would.
        let mut page = g.app.world_mut().get_mut::<RuinPage>(below).expect("the page");
        page.show_inspector(true);
        g.app.update();
        g.app.update();
        g.click(50.0, 20.0);
        g.app.update();
        assert_eq!(g.activated(), 0);
        assert!(g.panel(|i| i.panel().expect("open").selected()).is_some());
    }

    #[test]
    fn what_is_typed_in_its_filter_stays_there() {
        let mut g = game(1.0, RuinPlugin::default(), RuinPage::from_html("page", PAGE));
        g.click(50.0, 60.0);
        g.app.update();
        g.shortcut();
        let field = g.panel(|i| {
            let doc = i.document().expect("open");
            let tree = doc.tree();
            let field = tree.descendants(tree.root()).find(|&n| {
                doc.selector(n).starts_with("input") && doc.element_rect(n).is_some_and(|r| r.w > 0.0 && r.h > 0.0)
            });
            doc.element_rect(field.expect("the outline's filter")).expect("shown")
        });
        g.click(field.x + 5.0, field.y + field.h / 2.0);
        g.app.update();
        g.press_key(Key::Character("b".into()), KeyCode::KeyB, Some("b"));
        g.app.update();
        assert_eq!(g.value(), "", "the page's field had the focus before");
        assert!(g.panel(|i| i.document().expect("open").text_input(User::FIRST).is_some()));
        assert!(g.ui().keyboard);
    }
}

/// A HUD of three pages, each a corner of the screen, over the game: `front` is on top.
fn hud(front: RuinPage) -> (Game, [Entity; 3]) {
    let corner = |x: u32, id: &str, keys: &str| {
        let html = format!(
            "<style>body {{ margin: 0 }} button {{ position: absolute; left: {x}px; top: 0; width: 100px; height: 40px }}\
             </style><button id='{id}' accesskey='{keys}'>Go</button>"
        );
        RuinPage::from_html(id, &html).with_input(PageInput::POINTER)
    };
    let mut g = game(1.0, RuinPlugin::default(), front);
    let mut map = corner(200, "map", "m pad:select");
    let mut bag = corner(400, "bag", "i pad:north");
    (map.order, bag.order) = (-1, -2);
    let world = g.app.world_mut();
    let pages = [g.page, world.spawn(map).id(), world.spawn(bag).id()];
    g.app.update();
    g.app.update();
    (g, pages)
}

fn activated(g: &Game, page: Entity) -> usize {
    let messages = g.app.world().resource::<Messages<RuinEvent>>();
    let mut cursor = messages.get_cursor();
    (cursor.read(messages))
        .filter(|e| e.kind == EventKind::Activated && e.page == page)
        .count()
}

#[test]
fn a_hud_of_several_pages_hears_its_keys_as_one() {
    let (mut g, [_, map, bag]) = hud(RuinPage::from_html("page", PAGE));
    g.key(
        Key::Character("m".into()),
        KeyCode::KeyM,
        Some("m"),
        ButtonState::Pressed,
    );
    g.key(
        Key::Character("i".into()),
        KeyCode::KeyI,
        Some("i"),
        ButtonState::Pressed,
    );
    g.app.update();
    assert_eq!((activated(&g, map), activated(&g, bag)), (1, 1));
    assert!(g.ui().keyboard);
    g.key(Key::Character("m".into()), KeyCode::KeyM, None, ButtonState::Released);
    g.key(Key::Character("i".into()), KeyCode::KeyI, None, ButtonState::Released);
    g.app.update();
    g.key(
        Key::Character("x".into()),
        KeyCode::KeyX,
        Some("x"),
        ButtonState::Pressed,
    );
    g.app.update();
    assert!(!g.ui().keyboard, "what no page has is the game's");
}

#[test]
fn what_is_typed_in_a_field_is_no_ones_key() {
    let (mut g, [_, map, _]) = hud(RuinPage::from_html("page", PAGE));
    g.click(50.0, 60.0);
    g.key(
        Key::Character("m".into()),
        KeyCode::KeyM,
        Some("m"),
        ButtonState::Pressed,
    );
    g.app.update();
    assert_eq!((g.value().as_str(), activated(&g, map)), ("m", 0));
}

#[test]
fn a_page_that_is_a_window_keeps_everything_from_the_pages_behind() {
    let (mut g, [front, map, _]) = hud(RuinPage::from_html("page", PAGE).with_takes(Takes::Everywhere));
    g.click(250.0, 20.0);
    g.key(
        Key::Character("m".into()),
        KeyCode::KeyM,
        Some("m"),
        ButtonState::Pressed,
    );
    g.app.update();
    assert_eq!(activated(&g, map), 0);
    assert!(g.ui().pointer, "the game doesn't have the click either");
    g.app.world_mut().get_mut::<RuinPage>(front).expect("the page").takes = Takes::Nothing;
    g.app.update();
    g.app.update();
    g.click(250.0, 20.0);
    g.click(50.0, 20.0);
    g.app.update();
    assert_eq!((activated(&g, map), g.activated()), (1, 1), "each saw its own");
    g.click(50.0, 20.0);
    g.app.update();
    assert!(!g.ui().pointer, "and a page that watches leaves its click to the game");
}
