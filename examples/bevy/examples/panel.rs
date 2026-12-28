//! A page in the world: `cargo run --example panel`.
//!
//! A ticket board curves around whoever reads it, with a lamp post in front of it. Click a trip to buy it, and drag
//! anywhere else to walk around the board. Edit `assets/panel.html` or `assets/panel.css` while it runs, and the board
//! changes.
//!
//! `RUIN_SCREENSHOT=picture.png` saves the window after `RUIN_SCREENSHOT_AFTER` seconds (30 unless said, as the shaders
//! have to compile first) and quits, without showing the window or taking the focus.

use std::f32::consts::PI;

use bevy::camera::Hdr;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy_ruin::{RuinEvent, RuinPage, RuinPanel, RuinPlugin, pointer_free};

const BOARD: Vec3 = Vec3::new(0.0, 1.5, 0.0);

#[derive(Resource)]
struct Coins(u32);

fn main() {
    let shown = std::env::var_os("RUIN_SCREENSHOT").is_none();
    let window = Window {
        title: "A Ruin page in Bevy's world".into(),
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
        .insert_resource(ClearColor(Color::srgb(0.02, 0.015, 0.04)))
        .insert_resource(Coins(20))
        .add_systems(Startup, setup)
        .add_systems(Update, (buy, walk_around.run_if(pointer_free), screenshot))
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
        Hdr,
        Bloom::NATURAL,
        Transform::from_xyz(1.3, 1.7, 2.3).looking_at(BOARD, Vec3::Y),
    ));
    commands.spawn((
        RuinPage::load(assets.load("panel.html")),
        RuinPanel {
            size: Vec2::new(1000.0, 760.0),
            width: 2.0,
            // The text's ghost shows through the lamp post.
            ghost: 0.35,
            ..default()
        },
        Transform::from_translation(BOARD),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(30.0, 30.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.12, 0.09, 0.16))),
    ));
    let lamp = Vec3::new(0.75, 0.0, 1.1);
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.03, 2.2))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.2, 0.3))),
        Transform::from_translation(lamp + Vec3::Y * 1.1),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.09))),
        MeshMaterial3d(materials.add(StandardMaterial {
            emissive: LinearRgba::rgb(9.0, 5.0, 2.0),
            ..default()
        })),
        Transform::from_translation(lamp + Vec3::Y * 2.25),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(1.0, 0.75, 0.45),
            intensity: 120_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_translation(lamp + Vec3::new(0.0, 2.25, 0.2)),
    ));
}

fn buy(mut events: MessageReader<RuinEvent>, mut page: Single<&mut RuinPage>, mut coins: ResMut<Coins>) {
    for event in events.read() {
        let (price, says) = match event.activated() {
            Some("lantern") => (3, "Mind the step"),
            Some("mill") => (6, "Bring a coat"),
            Some("moon") => (11, "Don't look down"),
            _ => continue,
        };
        let says = match coins.0.checked_sub(price) {
            Some(left) => {
                coins.0 = left;
                says
            }
            None => "Not enough coins",
        };
        page.set_text("coins", &coins.0.to_string());
        page.set_text("said", says);
    }
}

/// Only runs while no page has the mouse, so a click on the board leaves the camera alone.
fn walk_around(
    mut camera: Single<&mut Transform, With<Camera3d>>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
) {
    if buttons.pressed(MouseButton::Left) {
        let turn = Quat::from_rotation_y(-motion.delta.x * PI / 800.0);
        camera.rotate_around(BOARD, turn);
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
