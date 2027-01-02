//! Runs the Unreal plugin's own self-test without Unreal: `ruin-unreal-offline folder-of-shaders [folder-for-pictures]`,
//! as run.py does, once `ruin-unreal-offline --shaders` has told it which shaders there are. The plugin's Rust gives its
//! frames to the plugin's C++, which draws them with a render graph that stands in for Unreal's (standin/UnrealStandIn.h),
//! whose commands [`gpu`] carries out. Then [`world`] draws a page in a scene.

mod gpu;
// As the Unity package's check reads its shaders.
#[path = "../../../unity/offline/player/src/shader.rs"]
mod shader;
mod world;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;

use ruin_unreal::ViewBase;

unsafe extern "C" {
    #[allow(clippy::too_many_arguments)]
    fn host_begin_frame(
        slot: i32,
        width: i32,
        height: i32,
        capacities: *const u32,
        atlas_size: u32,
        atlas_layers: u32,
        image_atlas_size: u32,
        targets: *const u32,
        count: i32,
    );
    fn host_write_buffer(buffer: u32, offset: u32, data: *const u8, size: i32);
    fn host_write_texels(image: bool, layer: u32, x: u32, y: u32, w: u32, h: u32, data: *const u8, size: i32);
    fn host_write_picture(id: u32, w: i32, h: i32, format: i32, key: u64, data: *const u8, size: i32);
    fn host_drop_pictures(ids: *const u32, count: i32);
    fn host_write_view_buffer(buffer: u32, size: u32, index: bool, offset: u32, data: *const u8, count: i32);
    fn host_set_views(
        drops: *const u32,
        drop_count: i32,
        uniforms: *const f32,
        uniform_count: i32,
        views: *const u32,
        view_count: i32,
    );
    fn host_views_drawn(slot: i32) -> u32;
    fn host_set_passes(passes: *const u32, count: i32);
    fn host_submit_frame();
    fn host_read_pixels(slot: i32, into: *mut u8, room: i32) -> i32;
    fn host_check_surface(slot: i32) -> bool;
    fn host_release_slot(slot: i32);
    fn host_test_texture(slot: i32, width: i32, height: i32, pixels: *const u8) -> u64;
    fn host_end();
    fn host_shaders() -> *const std::ffi::c_char;
}

/// The plugin's view, as far as its self-test uses it.
#[derive(Default)]
struct Host {
    /// What the page is told next of the texture the self-test gives it.
    told: RefCell<String>,
    /// Where the pictures it reads go, if they're wanted, and how many there are.
    pictures: Option<PathBuf>,
    read: Cell<u32>,
    sizes: RefCell<HashMap<i32, (u32, u32)>>,
}

impl Host {
    fn save(&self, slot: i32, pixels: &[u8]) {
        let Some(&(w, h)) = self.sizes.borrow().get(&slot) else {
            return;
        };
        let count = self.read.get() + 1;
        self.read.set(count);
        self.save_sized(&format!("{count:03}-slot{slot}"), (w, h), pixels);
    }

    fn save_sized(&self, name: &str, (w, h): (u32, u32), pixels: &[u8]) {
        let Some(folder) = &self.pictures else {
            return;
        };
        std::fs::create_dir_all(folder).expect("a folder for the pictures");
        let file = std::fs::File::create(folder.join(format!("{name}.png"))).expect("a picture");
        let mut png = png::Encoder::new(file, w, h);
        png.set_color(png::ColorType::Rgba);
        (png.write_header().and_then(|mut to| to.write_image_data(pixels))).expect("the picture is written");
    }
}

fn len<T>(data: &[T]) -> i32 {
    data.len() as i32
}

// SAFETY, for every call here: Host.cpp reads what's passed only during the call, up to the length given with it.
impl ViewBase for Host {
    fn begin_frame(
        &self,
        slot: i32,
        width: i32,
        height: i32,
        capacities: &[u32],
        atlas_size: i32,
        atlas_layers: i32,
        image_atlas_size: i32,
        targets: &[u32],
    ) {
        assert_eq!(capacities.len(), 9, "Ruin's buffers");
        self.sizes.borrow_mut().insert(slot, (width as u32, height as u32));
        unsafe {
            host_begin_frame(
                slot,
                width,
                height,
                capacities.as_ptr(),
                atlas_size as u32,
                atlas_layers as u32,
                image_atlas_size as u32,
                targets.as_ptr(),
                len(targets),
            );
        }
    }
    fn write_buffer(&self, buffer: i32, offset: u32, data: &[u8]) {
        unsafe { host_write_buffer(buffer as u32, offset, data.as_ptr(), len(data)) }
    }
    fn write_texels(&self, image: bool, layer: i32, x: i32, y: i32, width: i32, height: i32, pixels: &[u8]) {
        let [layer, x, y, w, h] = [layer, x, y, width, height].map(|v| v as u32);
        unsafe { host_write_texels(image, layer, x, y, w, h, pixels.as_ptr(), len(pixels)) }
    }
    fn write_picture(&self, id: u32, width: i32, height: i32, format: i32, key: u64, pixels: &[u8]) {
        unsafe { host_write_picture(id, width, height, format, key, pixels.as_ptr(), len(pixels)) }
    }
    fn drop_pictures(&self, ids: &[u32]) {
        unsafe { host_drop_pictures(ids.as_ptr(), len(ids)) }
    }
    fn write_view_buffer(&self, buffer: u32, size: u32, index: bool, offset: u32, data: &[u8]) {
        unsafe { host_write_view_buffer(buffer, size, index, offset, data.as_ptr(), len(data)) }
    }
    fn set_views(&self, drops: &[u32], uniforms: &[f32], views: &[u32]) {
        unsafe {
            host_set_views(
                drops.as_ptr(),
                len(drops),
                uniforms.as_ptr(),
                len(uniforms),
                views.as_ptr(),
                len(views),
            );
        }
    }
    fn views_drawn(&self, slot: i32) -> u32 {
        unsafe { host_views_drawn(slot) }
    }
    fn reads_blocks(&self) -> bool {
        gpu::reads_blocks()
    }
    fn in_world(&self) -> bool {
        false
    }
    fn follows_user_settings(&self) -> bool {
        false
    }
    // As RuinViewBase.h has them when a game sets none.
    fn text_fields_from(&self) -> f32 {
        48.0
    }
    fn text_fields_zoomed_from(&self) -> f32 {
        20.0
    }
    fn text_fields_em(&self) -> f32 {
        64.0
    }
    fn reads_aloud(&self) -> bool {
        false
    }
    fn said(&self, _text: &str, _interrupts: bool, _language: &str) {}
    fn image_textures(&self, _all: bool) -> String {
        self.told.take()
    }
    fn test_texture(&self, src: &str, slot: i32, width: i32, height: i32, pixels: &[u8]) {
        let data = if pixels.is_empty() {
            std::ptr::null()
        } else {
            pixels.as_ptr()
        };
        let key = unsafe { host_test_texture(slot, width, height, data) };
        // As RuinViewBase.cpp's ImageTextures tells it: levels, and linear (1), straight alpha (2) and opaque (4) texels.
        *self.told.borrow_mut() = match (key, pixels.is_empty()) {
            (0, _) => format!("0 0 0 0 0 {src}\n"),
            (key, false) => format!("{key} {width} {height} 3 3 {src}\n"),
            (key, true) => format!("{key} 128 128 1 0 {src}\n"),
        };
    }
    fn set_passes(&self, passes: &[u32]) {
        unsafe { host_set_passes(passes.as_ptr(), len(passes)) }
    }
    fn submit_frame(&self) {
        unsafe { host_submit_frame() }
    }
    fn read_pixels(&self, slot: i32) -> Vec<u8> {
        let size = unsafe { host_read_pixels(slot, std::ptr::null_mut(), 0) };
        let mut pixels = vec![0; size as usize];
        unsafe { host_read_pixels(slot, pixels.as_mut_ptr(), size) };
        self.save(slot, &pixels);
        pixels
    }
    fn check_surface(&self, slot: i32) -> bool {
        unsafe { host_check_surface(slot) }
    }
    fn release_slot(&self, slot: i32) {
        unsafe { host_release_slot(slot) }
    }
    fn set_cursor(&self, _cursor: i32) {}
    fn handler_called(&self, _name: &str, _args: &str) {}
    fn read_file(&self, _path: &str) -> Vec<u8> {
        Vec::new()
    }
    fn file_time(&self, _path: &str) -> u64 {
        0
    }
    fn watches_files(&self) -> bool {
        false
    }
    fn page_reloaded(&self) {}
    fn text_revision(&self) -> u32 {
        0
    }
    fn language(&self) -> String {
        String::new()
    }
    fn word(&self, word: &str) -> String {
        word.to_owned()
    }
}

fn main() {
    let mut args = std::env::args_os().skip(1).map(PathBuf::from);
    let shaders = args.next().expect("a folder of shaders");
    if shaders.as_os_str() == "--shaders" {
        // SAFETY: it's a string that lasts as long as the program.
        print!(
            "{}",
            unsafe { std::ffi::CStr::from_ptr(host_shaders()) }.to_string_lossy()
        );
        return;
    }
    let Some(name) = gpu::start(&shaders) else {
        println!("no GPU: nothing is checked");
        return;
    };
    println!("drawing on {name}");
    let host = Host {
        pictures: args.next(),
        ..Default::default()
    };
    let result = ruin_unreal::selftest::run(&host, None);
    // A frame to a line.
    println!("{}", result.replace("; ", "\n  ").replace(" in all: ", " in all:\n  "));
    let world = world::check(&host);
    match &world {
        Ok(what) => println!("a page in the world: {what}"),
        Err(what) => println!("FAIL a page in the world: {what}"),
    }
    unsafe { host_end() };
    let kept = gpu::end();
    assert_eq!(kept, (0, 0), "textures and buffers the plugin never let go of");
    if !result.starts_with("PASS") || world.is_err() {
        std::process::exit(1);
    }
}
