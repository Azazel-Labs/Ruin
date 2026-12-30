//! Pages over a camera's picture, on a real GPU: the colors that come out. No window is opened. Without a GPU (or a
//! software one) Bevy can't start, so CI leaves these to machines that have one.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bevy::app::PluginsState;
use bevy::camera::{CameraOutputMode, CompositingSpace, Hdr, RenderTarget, Viewport};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::camera::ExtractedCamera;
use bevy::render::error_handler::{ErrorType, RenderErrorHandler, RenderErrorPolicy};
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::renderer::RenderDevice;
use bevy::render::sync_world::RenderEntity;
use bevy::window::ExitCondition;
use bevy::winit::WinitPlugin;
use bevy_ruin::{Blend, HOLD_SHADERS, PageImage, RuinPage, RuinPlugin};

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
    camera: Entity,
    page: Entity,
    target: RenderTarget,
    picture: Picture,
    /// What reads the picture back, every frame.
    reads: Entity,
}

fn html(body: &str) -> String {
    format!("{STYLE}{body}")
}

fn scene(body: &str) -> Scene {
    scene_in(TextureFormat::Rgba8UnormSrgb, body)
}

/// A page over a camera that draws into a texture of `format`.
fn scene_in(format: TextureFormat, body: &str) -> Scene {
    scene_blended(format, Blend::Srgb, body)
}

fn scene_blended(format: TextureFormat, blend: Blend, body: &str) -> Scene {
    let mut app = App::new();
    app.add_plugins((
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                ..default()
            })
            .disable::<WinitPlugin>()
            // The render world stays in the app, for a test to look into.
            .disable::<PipelinedRenderingPlugin>(),
        RuinPlugin { blend, ..default() },
    ));
    while app.plugins_state() == PluginsState::Adding {
        bevy::tasks::tick_global_task_pools_on_main_thread();
    }
    app.finish();
    app.cleanup();

    let mut image = Image::new_target_texture(SIZE, SIZE, format, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let image = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    let target = RenderTarget::Image(image.clone().into());
    let world = app.world_mut();
    let camera = world.spawn((
        Camera2d,
        Camera {
            clear_color: Color::srgb_u8(SCENE[0], SCENE[1], SCENE[2]).into(),
            ..default()
        },
        Tonemapping::None,
        target.clone(),
    ));
    let camera = camera.id();
    let page = RuinPage::from_html("page", &html(body)).on_camera(camera);
    let page = world.spawn(page).id();
    let picture = Picture::default();
    let out = picture.clone();
    let reads = world
        .spawn(Readback::texture(image))
        .observe(move |e: On<ReadbackComplete>| *out.lock().expect("the picture") = e.data.clone())
        .id();
    Scene {
        app,
        camera,
        page,
        target,
        picture,
        reads,
    }
}

/// The half float in `bytes`, for the numbers here: none are tiny, infinite or below zero.
fn half(bytes: [u8; 2]) -> f32 {
    let bits = u32::from(u16::from_le_bytes(bytes));
    match bits {
        0 => 0.0,
        _ => f32::from_bits((bits << 13) + (112 << 23)),
    }
}

impl Scene {
    /// Whether `camera`'s last frame went to its target with a page, and not in Bevy's own pass.
    fn wrote_with_a_page(&mut self, camera: Entity) -> bool {
        let id = self.app.world().get::<RenderEntity>(camera).expect("the camera").id();
        let camera = self.app.sub_app(RenderApp).world().get::<ExtractedCamera>(id);
        matches!(camera.expect("its render camera").output_mode, CameraOutputMode::Skip)
    }

    /// Red at a pixel of an `Rgba16Float` picture.
    fn red(&self, x: u32, y: u32) -> f32 {
        let picture = self.picture.lock().expect("the picture");
        let i = ((y * SIZE + x) * 8) as usize;
        picture.get(i..i + 2).map_or(0.0, |c| half([c[0], c[1]]))
    }

    /// Spawns a camera drawn after the first, on its target, and a page on it.
    fn another(&mut self, camera: Camera, body: &str) -> Entity {
        let world = self.app.world_mut();
        let camera = world
            .spawn((Camera2d, camera, Tonemapping::None, self.target.clone()))
            .id();
        world.spawn(RuinPage::from_html("another", &html(body)).on_camera(camera));
        camera
    }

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
    let camera = scene.camera;
    assert!(scene.wrote_with_a_page(camera), "the page takes a pass of its own");

    let mut page = scene.app.world_mut().get_mut::<RuinPage>(scene.page).expect("the page");
    page.set_class("solid", "other", true);
    scene.expect(&[((14, 14), [0, 200, 100]), ((46, 14), half), ((46, 46), SCENE)]);

    scene.app.world_mut().despawn(scene.page);
    scene.expect(&[((14, 14), SCENE), ((46, 14), SCENE)]);
    assert!(!scene.wrote_with_a_page(camera));
}

/// A game that asks for linear light gets it, whichever space the camera composites in, and glass sees the scene's
/// colors as they are.
#[test]
fn a_page_blends_in_linear_light_when_asked() {
    let body = "<div id=\"solid\"></div><div id=\"half\"></div><div id=\"glass\"></div>";
    let mut scene = scene_blended(TextureFormat::Rgba8UnormSrgb, Blend::Linear, body);
    let points = [
        ((14, 46), [204, 153, 51]),
        ((14, 14), [255, 128, 0]),
        // Half white over the scene, by light: in sRGB it's 153, 179, 230.
        ((46, 14), [190, 198, 231]),
        ((46, 46), SCENE),
    ];
    scene.expect(&points);
    let camera = scene.camera;
    assert!(scene.wrote_with_a_page(camera));
    scene.app.world_mut().despawn(scene.page);
    scene.expect(&[((14, 14), SCENE)]);

    // The same, on a camera that composites in sRGB.
    scene.app.world_mut().entity_mut(camera).insert(CompositingSpace::Srgb);
    let page = RuinPage::from_html("page", &html(body)).on_camera(camera);
    scene.app.world_mut().spawn(page);
    scene.expect(&points);
}

/// A game that has Bevy make a new device when it loses the one it had: its page comes back as it was, and changes.
#[test]
fn a_page_comes_back_after_the_gpu_is_lost() {
    let mut scene = scene("<div id=\"solid\"></div><div id=\"half\"></div><div id=\"glass\"></div>");
    scene
        .app
        .insert_resource(RenderErrorHandler(|error, _, _| match error.ty {
            ErrorType::DeviceLost => RenderErrorPolicy::Recover(default()),
            _ => panic!("{error:?}"),
        }));
    let points = [
        ((14, 46), [204, 153, 51]),
        ((14, 14), [255, 128, 0]),
        ((46, 14), [153, 179, 230]),
        ((46, 46), SCENE),
    ];
    scene.expect(&points);
    for other in [true, false] {
        let lost = scene.app.world().resource::<RenderDevice>().clone();
        let idle = || _ = lost.wgpu_device().poll(wgpu::PollType::wait_indefinitely());
        // Bevy panics when a picture it reads back is lost on its way, and reads the next into a buffer of the lost
        // device when it used one in its last ten frames.
        let reads = scene.reads;
        let read = scene.app.world_mut().entity_mut(reads).take::<Readback>();
        for _ in 0..20 {
            scene.app.update();
            idle();
        }
        lost.wgpu_device().destroy();
        // It hears of the loss.
        idle();
        scene.app.update();
        scene.picture.lock().expect("the picture").clear();
        scene.app.world_mut().entity_mut(reads).insert(read.expect("it reads"));
        let page = scene.page;
        let mut page = scene.app.world_mut().get_mut::<RuinPage>(page).expect("the page");
        page.set_class("solid", "other", other);
        let solid = if other { [0, 200, 100] } else { points[1].1 };
        scene.expect(&[points[0], (points[1].0, solid), points[2], points[3]]);
    }
}

#[test]
fn a_camera_that_composites_in_srgb_shows_the_same() {
    let mut scene = scene("<div id=\"solid\"></div><div id=\"half\"></div><div id=\"glass\"></div>");
    let camera = scene.camera;
    scene.app.world_mut().entity_mut(camera).insert(CompositingSpace::Srgb);
    scene.expect(&[
        ((14, 46), [204, 153, 51]),
        ((14, 14), [255, 128, 0]),
        ((46, 14), [153, 179, 230]),
        ((46, 46), SCENE),
    ]);
    assert!(scene.wrote_with_a_page(camera));
}

#[test]
fn pages_of_one_camera_stack() {
    let mut scene = scene("<div id=\"solid\"></div><div id=\"half\"></div>");
    let camera = scene.camera;
    let mut top = RuinPage::from_html(
        "top",
        &html("<div style=\"left: 4px; top: 4px; background: rgba(0, 0, 0, 0.5)\"></div>"),
    )
    .on_camera(camera);
    top.order = 1;
    scene.app.world_mut().spawn(top);
    scene.expect(&[((14, 14), [128, 64, 0]), ((46, 14), [153, 179, 230]), ((46, 46), SCENE)]);
    assert!(scene.wrote_with_a_page(camera));
}

/// Pages of one camera share a texture: a change to one, a page that hides and one that moves up show, and the others
/// stay as they were.
#[test]
fn a_change_to_one_page_leaves_the_others() {
    let mut scene = scene("<div id=\"solid\"></div>");
    let camera = scene.camera;
    let page = |id: &str, order: i32| {
        let body = format!("<div id=\"{id}\"></div>");
        RuinPage::from_html(id, &html(&body))
            .on_camera(camera)
            .with_order(order)
    };
    let half = scene.app.world_mut().spawn(page("half", 1)).id();
    let mut other = page("solid", -1);
    other.set_class("solid", "other", true);
    let other = scene.app.world_mut().spawn(other).id();
    scene.expect(&[
        ((14, 14), [255, 128, 0]),
        ((46, 14), [153, 179, 230]),
        ((46, 46), SCENE),
    ]);

    let mut pages = scene.app.world_mut().query::<&mut RuinPage>();
    pages.get_mut(scene.app.world_mut(), other).expect("the page").order = 2;
    scene.expect(&[((14, 14), [0, 200, 100]), ((46, 14), [153, 179, 230])]);

    pages.get_mut(scene.app.world_mut(), half).expect("the page").visible = false;
    scene.expect(&[((14, 14), [0, 200, 100]), ((46, 14), SCENE)]);

    let mut top = pages.get_mut(scene.app.world_mut(), other).expect("the page");
    top.set_class("solid", "other", false);
    scene.expect(&[((14, 14), [255, 128, 0]), ((46, 14), SCENE), ((46, 46), SCENE)]);
    assert!(scene.wrote_with_a_page(camera));
}

const CURVED: &str = "<style>.curved { clip-path: path('M 0 0 H 20 V 20 Q 0 20 0 0') } .gone { display: none }</style>
    <div id=\"solid\"></div>";

impl Scene {
    fn page(&mut self, page: Entity) -> Mut<'_, RuinPage> {
        self.app.world_mut().get_mut::<RuinPage>(page).expect("the page")
    }

    /// The camera clears to a gray from here on, and each of `points` is its color within a few frames of that: well
    /// before a shader that's held up is there.
    fn goes_on(&mut self, gray: u8, points: &[((u32, u32), [u8; 3])]) {
        let mut camera = self.app.world_mut().get_mut::<Camera>(self.camera).expect("the camera");
        camera.clear_color = Color::srgb_u8(gray, gray, gray).into();
        let close = |a: [u8; 3], b: [u8; 3]| a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 2);
        for _ in 0..100 {
            self.app.update();
            if points.iter().all(|((x, y), color)| close(self.at(*x, *y), *color)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let seen: Vec<[u8; 3]> = points.iter().map(|((x, y), _)| self.at(*x, *y)).collect();
        panic!("expected {points:?}, and the picture still has {seen:?}");
    }
}

/// A page shows before all of Ruin's shaders have compiled. One that comes to need another, as a curved clip path does,
/// stays as it was until that's done, while the scene and the camera's other pages go on.
#[test]
fn a_page_stays_while_another_shader_compiles() {
    let hold = HOLD_SHADERS.lock().unwrap_or_else(|e| e.into_inner());
    let mut scene = scene(CURVED);
    let beside = RuinPage::from_html("beside", &html("<div id=\"half\"></div>")).on_camera(scene.camera);
    let beside = scene.app.world_mut().spawn(beside).id();
    let (solid, corner) = (((18, 10), [255, 128, 0]), ((5, 22), [255, 128, 0]));
    scene.expect(&[solid, corner, ((46, 14), [153, 179, 230]), ((46, 46), SCENE)]);
    let page = scene.page;
    scene.page(page).set_class("solid", "curved", true);
    scene.goes_on(0, &[solid, corner, ((46, 14), [128; 3]), ((46, 46), [0; 3])]);
    // One beside it can hide, or go.
    scene.page(beside).visible = false;
    scene.goes_on(100, &[solid, corner, ((46, 14), [100; 3]), ((46, 46), [100; 3])]);
    scene.page(beside).visible = true;
    scene.goes_on(0, &[solid, corner, ((46, 14), [128; 3])]);
    scene.app.world_mut().despawn(beside);
    scene.goes_on(100, &[solid, corner, ((46, 14), [100; 3])]);
    drop(hold);
    scene.expect(&[solid, (corner.0, [100; 3]), ((46, 46), [100; 3])]);
}

/// The scene goes on behind a page that loses its glass as it comes to need a shader that's still compiling. The scene is
/// in the texture that glass is drawn in, which mustn't stay on the picture.
#[test]
fn the_scene_goes_on_when_glass_goes_while_a_shader_compiles() {
    let hold = HOLD_SHADERS.lock().unwrap_or_else(|e| e.into_inner());
    let mut scene = scene(&format!("{CURVED}<div id=\"glass\"></div>"));
    let solid = ((18, 10), [255, 128, 0]);
    scene.expect(&[solid, ((14, 46), [204, 153, 51]), ((46, 46), SCENE)]);
    let page = scene.page;
    let mut changed = scene.page(page);
    changed.set_class("glass", "gone", true);
    changed.set_class("solid", "curved", true);
    // The page is as it was, glass and all.
    scene.goes_on(0, &[solid, ((14, 46), [255; 3]), ((46, 46), [0; 3])]);
    scene.goes_on(100, &[solid, ((14, 46), [155; 3]), ((46, 46), [100; 3])]);
    drop(hold);
    scene.expect(&[solid, ((5, 22), [100; 3]), ((14, 46), [100; 3]), ((46, 46), [100; 3])]);
}

/// The same with the glass on a page of its own, a dialog that closes over a page that waits for the shader.
#[test]
fn the_scene_goes_on_when_a_glass_dialog_closes_while_a_shader_compiles() {
    let hold = HOLD_SHADERS.lock().unwrap_or_else(|e| e.into_inner());
    let mut scene = scene(CURVED);
    let dialog = RuinPage::from_html("dialog", &html("<div id=\"glass\"></div>"));
    let dialog = dialog.on_camera(scene.camera).with_order(1);
    let dialog = scene.app.world_mut().spawn(dialog).id();
    let solid = ((18, 10), [255, 128, 0]);
    scene.expect(&[solid, ((14, 46), [204, 153, 51]), ((46, 46), SCENE)]);
    let page = scene.page;
    scene.page(page).set_class("solid", "curved", true);
    scene.goes_on(0, &[solid, ((14, 46), [255; 3]), ((46, 46), [0; 3])]);
    scene.app.world_mut().despawn(dialog);
    scene.goes_on(100, &[solid, ((14, 46), [100; 3]), ((46, 46), [100; 3])]);
    drop(hold);
    scene.expect(&[solid, ((5, 22), [100; 3]), ((14, 46), [100; 3])]);
}

/// Glass sees the pages under it and the scene, and a page over it is as it would be alone.
#[test]
fn glass_sees_the_pages_under_it() {
    let mut scene = scene("<div id=\"solid\"></div>");
    let camera = scene.camera;
    let page = |body: &str, order: i32| {
        RuinPage::from_html("over", &html(body))
            .on_camera(camera)
            .with_order(order)
    };
    let glass = "<div style=\"left: 4px; top: 4px; height: 56px; backdrop-filter: invert(1)\"></div>";
    let glass = scene.app.world_mut().spawn(page(glass, 1)).id();
    scene.app.world_mut().spawn(page("<div id=\"half\"></div>", 2));
    let beside = [((46, 14), [153, 179, 230]), ((46, 46), SCENE)];
    scene.expect(&[
        ((14, 14), [0, 127, 255]),
        ((14, 46), [204, 153, 51]),
        beside[0],
        beside[1],
    ]);

    // Without it, the page under it is as it was, and the scene isn't left in their texture.
    scene.app.world_mut().despawn(glass);
    scene.expect(&[((14, 14), [255, 128, 0]), ((14, 46), SCENE), beside[0], beside[1]]);
    let mut moved = scene.app.world_mut().get_mut::<Camera>(camera).expect("the camera");
    moved.clear_color = Color::srgb_u8(0, 0, 0).into();
    scene.expect(&[((14, 46), [0, 0, 0]), ((46, 46), [0, 0, 0]), ((14, 14), [255, 128, 0])]);
}

#[test]
fn a_camera_over_another_keeps_its_pages() {
    let mut scene = scene("<div id=\"solid\"></div>");
    let over = Camera {
        order: 1,
        clear_color: ClearColorConfig::None,
        ..default()
    };
    let over = scene.another(over, "<div id=\"half\"></div>");
    scene.expect(&[
        ((14, 14), [255, 128, 0]),
        ((46, 14), [153, 179, 230]),
        ((46, 46), SCENE),
    ]);
    // The second camera draws over the first one's picture, so its page has to be in there.
    let first = scene.camera;
    assert!(!scene.wrote_with_a_page(first));
    assert!(scene.wrote_with_a_page(over));
}

#[test]
fn split_screen_shows_each_half_with_its_page() {
    let side = |x: u32| {
        Some(Viewport {
            physical_position: UVec2::new(x, 0),
            physical_size: UVec2::new(SIZE / 2, SIZE),
            ..default()
        })
    };
    let mut scene = scene("<div id=\"solid\"></div>");
    let first = scene.camera;
    let mut camera = scene.app.world_mut().get_mut::<Camera>(first).expect("the camera");
    camera.viewport = side(0);
    let right = Camera {
        order: 1,
        viewport: side(SIZE / 2),
        clear_color: Color::srgb_u8(0, 0, 0).into(),
        ..default()
    };
    let right = scene.another(right, "<div id=\"solid\" class=\"other\"></div>");
    scene.expect(&[
        ((14, 14), [255, 128, 0]),
        ((14, 46), SCENE),
        ((46, 14), [0, 200, 100]),
        ((46, 46), [0, 0, 0]),
    ]);
    assert!(scene.wrote_with_a_page(first));
    assert!(scene.wrote_with_a_page(right));
}

/// A page's glass on an HDR camera leaves what's brighter than white as bright, under it and beside it.
#[test]
fn glass_keeps_an_hdr_scene_bright() {
    let glass = "<div style=\"left: 4px; top: 4px; backdrop-filter: blur(2px)\"></div>";
    let mut scene = scene_in(TextureFormat::Rgba16Float, glass);
    let camera = scene.camera;
    // A page beside it, in the same texture.
    let beside = RuinPage::from_html("beside", &html("<div id=\"half\"></div>"));
    scene.app.world_mut().spawn(beside.on_camera(camera));
    let mut entity = scene.app.world_mut().entity_mut(camera);
    entity.insert(Hdr);
    entity.get_mut::<Camera>().expect("the camera").clear_color = Color::linear_rgb(4.0, 1.0, 0.25).into();
    // Half white over it, mixed in sRGB: 4 is 1.825 there.
    let half = ((1.8248_f32 + 1.0) / 2.0 + 0.055) / 1.055;
    let expected = [((14, 14), 4.0), ((46, 46), 4.0), ((46, 14), half.powf(2.4))];
    let start = Instant::now();
    loop {
        scene.app.update();
        let seen = expected.map(|((x, y), _)| scene.red(x, y));
        // Drawn in 8 bits first, while the shaders compile for 16.
        if seen.iter().zip(expected).all(|(s, (_, e))| (s - e).abs() < 0.05) {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(180),
            "expected {expected:?}, and the picture has {seen:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(scene.wrote_with_a_page(camera));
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

/// The panel covers what's under it on the right, and closing it gives that back, whether the page changes or not.
#[cfg(feature = "inspector")]
#[test]
fn the_inspector_is_over_its_page() {
    let mut scene = scene("<div id=\"solid\"></div>");
    let corner = (60, 60);
    scene.expect(&[((14, 14), [255, 128, 0]), (corner, SCENE)]);
    let show = |scene: &mut Scene, open: bool| {
        let mut page = scene.app.world_mut().get_mut::<RuinPage>(scene.page).expect("the page");
        page.show_inspector(open);
    };
    show(&mut scene, true);
    let start = Instant::now();
    while scene.at(corner.0, corner.1) == SCENE {
        scene.app.update();
        assert!(start.elapsed() < Duration::from_secs(90), "no panel is drawn");
        std::thread::sleep(Duration::from_millis(5));
    }
    let page = scene.app.world_mut().get_mut::<RuinPage>(scene.page);
    assert!(page.expect("the page").inspector_shown());
    show(&mut scene, false);
    scene.expect(&[((14, 14), [255, 128, 0]), (corner, SCENE)]);
}

/// A camera's render target on a page, and an image with straight alpha and a mip level: what's in them now shows, with
/// nothing told to the page, and a target made anew at another size does too.
#[test]
fn the_games_images_are_pictures_on_a_page() {
    let mut scene = scene(
        "<img src=\"game\" style=\"position: absolute; left: 4px; top: 4px; width: 32px; height: 32px\">
         <div style=\"left: 40px; top: 40px; width: 16px; height: 16px; background: url(still) 0 0 / 16px 16px\"></div>",
    );
    let target = |size: u32| {
        let mut image = Image::new_target_texture(size, size, TextureFormat::Rgba8UnormSrgb, None);
        // Its alpha is the camera's clear color's, and doesn't count.
        image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
        image
    };
    let world = scene.app.world_mut();
    let game = world.resource_mut::<Assets<Image>>().add(target(48));
    let look = |color: [u8; 3]| Camera {
        order: -1,
        clear_color: Color::srgba_u8(color[0], color[1], color[2], 255).into(),
        ..default()
    };
    let eye = world
        .spawn((
            Camera2d,
            look([200, 40, 90]),
            Tonemapping::None,
            RenderTarget::Image(game.clone().into()),
        ))
        .id();
    // Half-clear green in its big level, blue in the one of half the size, which is drawn.
    let texels = |c: [u8; 4], n: usize| std::iter::repeat_n(c, n).flatten();
    let mut still = Image::new(
        wgpu::Extent3d {
            width: 32,
            height: 32,
            depth_or_array_layers: 1,
        },
        wgpu::TextureDimension::D2,
        texels([0, 255, 0, 128], 32 * 32).collect(),
        TextureFormat::Rgba8Unorm,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    still.texture_descriptor.mip_level_count = 2;
    still.data = Some(
        texels([0, 255, 0, 128], 32 * 32)
            .chain(texels([0, 0, 255, 128], 16 * 16))
            .collect(),
    );
    let still = world.resource_mut::<Assets<Image>>().add(still);
    let id = scene.page;
    let page = |scene: &mut Scene, src: &str, image: PageImage| {
        let mut page = scene.app.world_mut().get_mut::<RuinPage>(id).expect("the page");
        page.set_image(src, image);
    };
    page(&mut scene, "game", game.clone().into());
    page(&mut scene, "still", still.into());
    let half = [SCENE[0] / 2, SCENE[1] / 2, SCENE[2] / 2 + 128];
    scene.expect(&[((20, 20), [200, 40, 90]), ((48, 48), half), ((20, 48), SCENE)]);

    let paint = |scene: &mut Scene, color: [u8; 3]| {
        let mut camera = scene.app.world_mut().get_mut::<Camera>(eye).expect("the camera");
        camera.clear_color = look(color).clear_color;
    };
    // Only the picture's contents change.
    paint(&mut scene, [10, 220, 60]);
    scene.expect(&[((20, 20), [10, 220, 60]), ((48, 48), half)]);

    // The window was resized, say.
    let mut images = scene.app.world_mut().resource_mut::<Assets<Image>>();
    images.insert(&game, target(80)).expect("its place");
    paint(&mut scene, [90, 60, 250]);
    scene.expect(&[((20, 20), [90, 60, 250]), ((34, 34), [90, 60, 250]), ((48, 48), half)]);

    let mut page = scene.app.world_mut().get_mut::<RuinPage>(id).expect("the page");
    page.remove_image("game");
    scene.expect(&[((20, 20), SCENE), ((48, 48), half)]);
}
