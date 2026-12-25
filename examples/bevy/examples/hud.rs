//! A 3D scene with a page over it: `cargo run --example hud`.
//!
//! The page's buttons hit and spin the cube, its field names it, and a drag anywhere else turns the camera. Edit
//! `assets/hud.html` or `assets/hud.css` while it runs, and the page changes.
//!
//! `RUIN_SCREENSHOT=picture.png` saves the window after `RUIN_SCREENSHOT_AFTER` seconds (30 unless said, as the shaders
//! have to compile first) and quits, without showing the window or taking the focus.

use std::f32::consts::PI;

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy_ruin::{EventKind, RuinEvent, RuinPage, RuinPlugin, pointer_free};

#[derive(Component)]
struct Cube {
    hits: u32,
    spinning: bool,
}

fn main() {
    let shown = std::env::var_os("RUIN_SCREENSHOT").is_none();
    let window = Window {
        title: "Ruin in Bevy".into(),
        visible: shown,
        focused: shown,
        skip_taskbar: !shown,
        ..default()
    };
    let windows = WindowPlugin {
        primary_window: Some(window),
        ..default()
    };
    App::new()
        .add_plugins((DefaultPlugins.set(windows), RuinPlugin::default()))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (page_events, spin, turn_camera.run_if(pointer_free), screenshot),
        )
        .run();
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 2.4, 6.0).looking_at(Vec3::Y * 0.6, Vec3::Y),
    ));
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(3.0, 6.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(30.0, 30.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.2, 0.26, 0.4))),
    ));
    commands.spawn((
        Cube {
            hits: 0,
            spinning: true,
        },
        Mesh3d(meshes.add(Cuboid::from_length(1.6))),
        MeshMaterial3d(materials.add(Color::srgb(0.95, 0.45, 0.2))),
        Transform::from_xyz(0.0, 1.0, 0.0),
    ));
    commands.spawn(RuinPage::load(assets.load("hud.html")));
}

fn page_events(
    mut events: MessageReader<RuinEvent>,
    mut page: Single<&mut RuinPage>,
    mut cube: Single<(&mut Cube, &mut Transform)>,
) {
    let (cube, at) = &mut *cube;
    for event in events.read() {
        match event.activated() {
            Some("hit") => {
                cube.hits += 1;
                at.scale = Vec3::splat(0.8);
                let health = 100 - cube.hits % 11 * 10;
                page.set_text("count", &format!("Hit {} times", cube.hits));
                page.set_attr("health", "style", Some(&format!("width: {health}%")));
            }
            Some("spin") => {
                cube.spinning = !cube.spinning;
                page.set_class("spin", "on", cube.spinning);
            }
            _ => {}
        }
        if event.is("name") && event.kind == EventKind::Edited {
            let name = page.doc_mut().and_then(|doc| doc.value(event.node));
            let name = name.unwrap_or_default().to_owned();
            page.set_text("title", if name.is_empty() { "A cube" } else { &name });
        }
    }
}

fn spin(mut cube: Single<(&Cube, &mut Transform)>, time: Res<Time>) {
    let (cube, at) = &mut *cube;
    if cube.spinning {
        at.rotate_y(time.delta_secs() * 0.7);
    }
    at.scale = at.scale.lerp(Vec3::ONE, (time.delta_secs() * 8.0).min(1.0));
}

/// Only runs while no page has the mouse, so dragging on the panel leaves the camera alone.
fn turn_camera(
    mut camera: Single<&mut Transform, With<Camera3d>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
) {
    if buttons.pressed(MouseButton::Left) {
        let turn = Quat::from_rotation_y(-motion.delta.x * PI / 800.0);
        camera.rotate_around(Vec3::Y * 0.6, turn);
    }
}

fn screenshot(mut commands: Commands, time: Res<Time<Real>>, mut taken: Local<bool>) {
    let Some(path) = std::env::var_os("RUIN_SCREENSHOT") else {
        return;
    };
    let after = std::env::var("RUIN_SCREENSHOT_AFTER").ok().and_then(|s| s.parse().ok());
    if time.elapsed_secs() > after.unwrap_or(30.0) && !std::mem::replace(&mut *taken, true) {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(std::path::PathBuf::from(path)))
            .observe(|_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            });
    }
}
