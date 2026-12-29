//! Pages in the world, on a real GPU: what a camera sees of them. No window is opened. As with `draws.rs`, CI leaves these to
//! machines that have a GPU.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::app::PluginsState;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{Hdr, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use bevy_ruin::{Bend, Blend, RuinPage, RuinPanel, RuinPlugin};

/// A side of the picture: its rows are 256 bytes, which a readback doesn't pad.
const SIZE: u32 = 64;
const SCENE: [u8; 3] = [51, 102, 204];

const PAGE: &str = "<style>
    body { margin: 0; height: 100vh; perspective: 500px }
    main { position: absolute; inset: 0; transform-style: preserve-3d }
    div { position: absolute; width: 20px; height: 20px }
    #a { left: 0; top: 0; background: rgb(255, 0, 0) }
    #b { right: 0; top: 0; background: rgb(0, 255, 0) }
    #c { left: 0; bottom: 0; background: rgb(0, 0, 255) }
    #glass { right: 0; bottom: 0; backdrop-filter: invert(1) }
    #up { left: 22px; top: 22px; background: rgb(255, 255, 0); transform: translateZ(32px) }
</style><body><main><div id='a'></div><div id='b'></div><div id='c'></div><div id='glass'></div><div id='up'></div></main></body>";

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

struct Scene {
    app: App,
    camera: Entity,
    page: Entity,
    picture: Arc<Mutex<Vec<u8>>>,
}

/// A page 64 pixels big that fills the view of a camera 2 away from it.
fn scene(blend: Blend, msaa: Msaa) -> Scene {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>(),
        RuinPlugin { blend, ..default() },
    ));
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();
    let mut image = Image::new_target_texture(SIZE, SIZE, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let world = app.world_mut();
    // Far from the world's middle, where a matrix that has the camera's place in it would lose its digits.
    let middle = Vec3::new(5000.0, 3.0, -4000.0);
    let camera = world.spawn((
        Camera3d::default(),
        Camera {
            clear_color: Color::srgb_u8(SCENE[0], SCENE[1], SCENE[2]).into(),
            ..default()
        },
        Projection::from(PerspectiveProjection {
            fov: 2.0 * 0.25_f32.atan(),
            ..default()
        }),
        Tonemapping::None,
        msaa,
        RenderTarget::Image(image.clone().into()),
        Transform::from_translation(middle + Vec3::Z * 2.0),
    ));
    let camera = camera.id();
    let panel = RuinPanel {
        size: Vec2::splat(64.0),
        width: 1.0,
        resolution: 1.0,
        ..default()
    };
    let page = world.spawn((
        RuinPage::from_html("panel", PAGE),
        panel,
        Transform::from_translation(middle),
    ));
    let page = page.id();
    let picture = Arc::new(Mutex::new(Vec::new()));
    let out = picture.clone();
    world
        .spawn(Readback::texture(image))
        .observe(move |e: On<ReadbackComplete>| *out.lock().expect("the picture") = e.data.clone());
    Scene {
        app,
        camera,
        page,
        picture,
    }
}

impl Scene {
    fn at(&self, x: u32, y: u32) -> [u8; 3] {
        let picture = self.picture.lock().expect("the picture");
        let i = ((y * SIZE + x) * 4) as usize;
        picture.get(i..i + 3).map_or([0; 3], |c| [c[0], c[1], c[2]])
    }

    /// Runs frames until each of `points` is its color, within rounding: shaders compile on other threads.
    fn expect(&mut self, points: &[((u32, u32), [u8; 3])]) {
        let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 3);
        let start = Instant::now();
        loop {
            self.app.update();
            let seen: Vec<_> = points.iter().map(|((x, y), _)| self.at(*x, *y)).collect();
            if seen.iter().zip(points).all(|(s, p)| close(*s, p.1)) {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(180),
                "expected {points:?}, and the picture has {seen:?}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn panel(&mut self, change: impl FnOnce(&mut RuinPanel)) {
        change(&mut self.app.world_mut().get_mut::<RuinPanel>(self.page).expect("the panel"));
    }

    fn look_from(&mut self, away: Vec3) {
        let middle = self
            .app
            .world()
            .get::<Transform>(self.page)
            .expect("a place")
            .translation;
        let mut camera = self
            .app
            .world_mut()
            .get_mut::<Transform>(self.camera)
            .expect("the camera");
        *camera = Transform::from_translation(middle + away).looking_at(middle, Vec3::Y);
    }
}

/// The page where it stands: the right way up and round, a layer that's lifted nearer and so bigger, glass that sees the scene, and
/// nothing between or from behind.
fn stands(scene: &mut Scene) {
    let inverted = SCENE.map(|c| 255 - c);
    let front = [
        ((5, 5), RED),
        ((58, 5), GREEN),
        ((5, 58), BLUE),
        ((58, 58), inverted),
        ((32, 5), SCENE),
        ((32, 32), [255, 255, 0]),
        // 32 pixels off the page is a quarter of the way to the camera, so 10 pixels from the middle are 13.
        ((20, 32), [255, 255, 0]),
        ((17, 32), SCENE),
    ];
    scene.expect(&front);
    scene.look_from(Vec3::NEG_Z * 2.0);
    scene.expect(&[((58, 5), SCENE), ((5, 5), SCENE)]);
    scene.panel(|p| p.behind = 1.0);
    // The other way around, from there.
    scene.expect(&[((58, 5), RED), ((5, 5), GREEN)]);
    scene.look_from(Vec3::Z * 2.0);
    scene.expect(&front);
}

#[test]
fn a_page_stands_in_the_world() {
    stands(&mut scene(Blend::Srgb, Msaa::Off));
}

/// The depth it's compared with has four samples then, and the plugin's own blending has nothing to do with the world's.
#[test]
fn it_stands_there_with_msaa_and_whatever_pages_over_the_view_blend_in() {
    let mut scene = scene(Blend::Linear, Msaa::Sample4);
    // One over the view, blended the other way.
    let over = "<style>body { margin: 0 } div { position: absolute; left: 28px; top: 0; width: 8px; height: 8px; \
                background: rgb(255, 0, 255) }</style><div></div>";
    let over = RuinPage::from_html("over", over).on_camera(scene.camera);
    let over = scene.app.world_mut().spawn(over).id();
    scene.expect(&[((32, 4), [255, 0, 255]), ((5, 5), RED), ((58, 5), GREEN)]);
    scene.app.world_mut().despawn(over);
    stands(&mut scene);
}

#[test]
fn what_is_in_front_hides_it_and_hidden_things_dont_show() {
    let mut scene = scene(Blend::Srgb, Msaa::Off);
    scene.expect(&[((5, 5), RED), ((58, 5), GREEN)]);
    let page = scene.page;
    let middle = scene.app.world().get::<Transform>(page).expect("a place").translation;
    let world = scene.app.world_mut();
    let mesh = world.resource_mut::<Assets<Mesh>>().add(Rectangle::new(0.3, 0.3));
    let look = StandardMaterial {
        base_color: Color::WHITE,
        unlit: true,
        ..default()
    };
    let look = world.resource_mut::<Assets<StandardMaterial>>().add(look);
    let corner = middle + Vec3::new(-0.4, 0.4, 0.1);
    let card = world
        .spawn((Mesh3d(mesh), MeshMaterial3d(look), Transform::from_translation(corner)))
        .id();
    scene.expect(&[((5, 5), [255; 3]), ((58, 5), GREEN)]);
    // Behind the page, it's covered.
    scene
        .app
        .world_mut()
        .get_mut::<Transform>(card)
        .expect("the card")
        .translation
        .z -= 0.3;
    scene.expect(&[((5, 5), RED), ((58, 5), GREEN)]);

    // Cameras that don't see its layer don't see it, as with a mesh.
    scene.app.world_mut().entity_mut(page).insert(RenderLayers::layer(3));
    scene.expect(&[((58, 5), SCENE)]);
    scene.app.world_mut().entity_mut(page).remove::<RenderLayers>();
    scene.expect(&[((58, 5), GREEN)]);
    scene.app.world_mut().entity_mut(page).insert(Visibility::Hidden);
    scene.expect(&[((58, 5), SCENE)]);
    scene.app.world_mut().entity_mut(page).insert(Visibility::Inherited);
    scene.expect(&[((58, 5), GREEN)]);
}

/// What the math finds at a place of a curved panel is what's drawn there, on an HDR camera too.
#[test]
fn a_curved_page_is_where_its_points_are() {
    let mut scene = scene(Blend::Srgb, Msaa::Off);
    scene.app.world_mut().entity_mut(scene.camera).insert(Hdr);
    for bend in [
        Bend::Y(60.0),
        Bend::Y(-60.0),
        Bend::X(60.0),
        Bend::X(-60.0),
        Bend::Dome(60.0),
        Bend::Dome(-60.0),
    ] {
        scene.panel(|p| p.bend = bend);
        let world = scene.app.world_mut();
        let panel = *world.get::<RuinPanel>(scene.page).expect("the panel");
        let at = GlobalTransform::from(*world.get::<Transform>(scene.page).expect("a place"));
        let eye = GlobalTransform::from(*world.get::<Transform>(scene.camera).expect("a place"));
        let mut page = world.get_mut::<RuinPage>(scene.page).expect("the page");
        let points = [
            (Vec2::splat(10.0), RED),
            (Vec2::new(54.0, 10.0), GREEN),
            (Vec2::new(10.0, 54.0), BLUE),
        ];
        let points = points.map(|(point, color)| {
            let there = page.point_in_world(&panel, &at, point);
            let ray = Ray3d::new(
                eye.translation(),
                Dir3::new(there - eye.translation()).expect("it's away"),
            );
            let (found, _) = page.trace(&panel, &at, ray).expect("it's in front");
            assert!(found.distance(point) < 0.1, "{found} for {point}");
            // The view's 1 across at the page's distance.
            let from = there - eye.translation();
            let seen = Vec2::new(0.5 + from.x / -from.z * 2.0, 0.5 - from.y / -from.z * 2.0) * SIZE as f32;
            ((seen.x as u32, seen.y as u32), color)
        });
        scene.expect(&points);
    }
}
