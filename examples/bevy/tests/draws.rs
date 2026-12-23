//! Pages over a camera's picture, on a real GPU: the colors that come out. No window is opened. Without a GPU (or a
//! software one) Bevy can't start, so CI leaves these to machines that have one.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::app::PluginsState;
use bevy::camera::RenderTarget;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use bevy_ruin::{RuinPage, RuinPlugin};

/// A side of the picture: its rows are 256 bytes, which a readback doesn't pad.
const SIZE: u32 = 64;
/// What the camera clears to, in sRGB.
const SCENE: [u8; 3] = [51, 102, 204];

const STYLE: &str = "<style>
    body { margin: 0 }
    div { position: absolute; width: 20px; height: 20px }
    #solid { left: 4px; top: 4px; background: rgb(255, 128, 0) }
    #solid.other { background: rgb(0, 200, 100) }
    #half { left: 36px; top: 4px; background: rgba(255, 255, 255, 0.5) }
    #glass { left: 4px; top: 36px; backdrop-filter: invert(1) }
</style>";

type Picture = Arc<Mutex<Vec<u8>>>;

struct Scene {
    app: App,
    page: Entity,
    picture: Picture,
}

fn scene(body: &str) -> Scene {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>(),
        RuinPlugin::default(),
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
    let camera = world.spawn((
        Camera2d,
        Camera {
            clear_color: Color::srgb_u8(SCENE[0], SCENE[1], SCENE[2]).into(),
            ..default()
        },
        Tonemapping::None,
        RenderTarget::Image(image.clone().into()),
    ));
    let camera = camera.id();
    let page = RuinPage::from_html("page", &format!("{STYLE}{body}")).on_camera(camera);
    let page = world.spawn(page).id();
    let picture = Picture::default();
    let out = picture.clone();
    world
        .spawn(Readback::texture(image))
        .observe(move |e: On<ReadbackComplete>| *out.lock().expect("the picture") = e.data.clone());
    Scene { app, page, picture }
}

impl Scene {
    fn at(&self, x: u32, y: u32) -> [u8; 3] {
        let picture = self.picture.lock().expect("the picture");
        let i = ((y * SIZE + x) * 4) as usize;
        picture.get(i..i + 3).map_or([0; 3], |c| [c[0], c[1], c[2]])
    }

    /// Runs frames until each of `points` is its color, within rounding: shaders compile on other threads.
    fn expect(&mut self, points: &[((u32, u32), [u8; 3])]) {
        let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2);
        let start = Instant::now();
        loop {
            self.app.update();
            let seen: Vec<[u8; 3]> = points.iter().map(|((x, y), _)| self.at(*x, *y)).collect();
            if seen.iter().zip(points).all(|(s, p)| close(*s, p.1)) {
                return;
            }
            assert!(
                start.elapsed() < Duration::from_secs(90),
                "expected {points:?}, and the picture has {seen:?}"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[test]
fn a_page_is_over_the_scene_and_blends_as_css_does() {
    let mut scene = scene("<div id=\"solid\"></div><div id=\"half\"></div>");
    // Half white over the scene, mixed in sRGB: in linear light it would be brighter.
    let half = [153, 179, 230];
    scene.expect(&[((14, 14), [255, 128, 0]), ((46, 14), half), ((46, 46), SCENE)]);

    let mut page = scene.app.world_mut().get_mut::<RuinPage>(scene.page).expect("the page");
    page.set_class("solid", "other", true);
    scene.expect(&[((14, 14), [0, 200, 100]), ((46, 14), half), ((46, 46), SCENE)]);

    scene.app.world_mut().despawn(scene.page);
    scene.expect(&[((14, 14), SCENE), ((46, 14), SCENE)]);
}

#[test]
fn a_backdrop_filter_sees_the_scene() {
    let mut scene = scene("<div id=\"solid\"></div><div id=\"half\"></div><div id=\"glass\"></div>");
    scene.expect(&[
        ((14, 46), [204, 153, 51]),
        ((14, 14), [255, 128, 0]),
        ((46, 14), [153, 179, 230]),
        ((46, 46), SCENE),
    ]);
}
