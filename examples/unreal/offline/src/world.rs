//! A page drawn straight into a scene, as `URuinPanelComponent` has it: the plugin's self-test, which reads pages back from
//! textures of their own, doesn't look at these. The CPU draws the same page over the same ground, which says what it
//! should be.

use ruin::document::{Document, Viewport};
use ruin_unreal::frame::Surface;

use crate::Host;

/// Host.cpp uploads this slot's frames and draws them only when [`host_world`] asks.
const SLOT: i32 = 1000;
const PAGE: (u32, u32) = (800, 600);
/// The view is a part of the scene's texture.
const SCENE: (u32, u32) = (880, 700);
const LEFT: u32 = 40;
const TOP: u32 = 50;
/// As far from the camera as the page's own perspective, so that what's lifted off it looks the same, in cm.
const FAR: f32 = 1000.0;
const NEAR: f32 = 10.0;
/// A wall before the page, and one behind it, which hides nothing: each `x, y, width, height`, in the page's pixels.
const WALL: [u32; 4] = [100, 440, 200, 100];
const BEHIND: [u32; 4] = [500, 440, 200, 100];
const PRESSED: (u32, u32) = (200, 400);

/// What blends with the ground is left out: the scene's light does that, and the CPU the page's colors, as browsers do.
const PAGE_HTML: &str = "<style>div, p { position: absolute; margin: 0 }</style>
    <body style='margin:0;height:600px;font-family:inter;perspective:1000px;background:GROUND'>
    <div style='left:20px;top:20px;width:360px;height:180px;border-radius:24px;border:3px solid #fff;
        background:linear-gradient(135deg, #e76f51, #2a9d8f)'></div>
    <p style='left:44px;top:40px;color:white;font-size:36px'>In the world</p>
    <div style='left:60px;top:110px;width:200px;height:60px;background:#1d3557;transform:translateZ(60px)'></div>
    <div style='left:300px;top:230px;width:240px;height:160px;border-radius:30px;backdrop-filter:blur(8px)'></div>
    <div style='left:580px;top:30px;width:180px;height:180px;background:#8338ec;
        clip-path:polygon(50% 0, 100% 100%, 0 70%)'></div>
    <div style='left:580px;top:250px;width:180px;height:120px;opacity:0.5;isolation:isolate'>
        <div style='width:120px;height:80px;background:#fff'></div>
        <div style='left:60px;top:40px;width:120px;height:80px;background:#000'></div></div>
    <div style='left:20px;top:420px;width:760px;height:150px;background:#f1faee'></div></body>";
const GROUND: [[u8; 3]; 2] = [[0x26, 0x46, 0x53], [0xe9, 0xc4, 0x6a]];

/// As Host.cpp has it.
#[repr(C)]
struct View {
    rect: [i32; 4],
    /// For rows of numbers, as Unreal's matrices are.
    panel_to_clip: [[f32; 4]; 4],
    eye: [f32; 3],
    ray: [f32; 3],
    ray_x: [f32; 3],
    ray_y: [f32; 3],
    depth_map: [f32; 4],
    depth_decode: [f32; 4],
    glow: [f32; 4],
    wear: [f32; 4],
    mark: [f32; 4],
    mark_color: [f32; 4],
}

unsafe extern "C" {
    fn host_world(
        slot: i32,
        view: *const View,
        width: i32,
        height: i32,
        under: *const u16,
        depth: *const f32,
        into: *mut u16,
    );
}

/// Draws the page in the scene, and says what's wrong with the picture, if anything is.
pub fn check(host: &Host) -> Result<String, String> {
    let (mut doc, mut cpu) = (page("none"), page("linear-gradient(90deg, #264653 50%, #e9c46a 50%)"));
    doc.set_in_world(true);
    let viewport = Viewport {
        width: PAGE.0 as f32,
        height: PAGE.1 as f32,
        auto_height: false,
    };
    let damage = doc.update(viewport);
    let mut surface = Surface::new();
    surface.follow(&mut doc, damage, 1.0, PAGE);
    surface.send(host, SLOT, PAGE);

    cpu.update(viewport);
    let list = cpu.current().expect("a frame").display_list.clone();
    let page = ruin::paint::cpu::render(&list, cpu.engine_mut());

    let seen = scene(None);
    host.save_sized("world", SCENE, &seen);
    let mut off = 0;
    for y in 0..SCENE.1 {
        for x in 0..SCENE.0 {
            let want = match (x.checked_sub(LEFT), y.checked_sub(TOP)) {
                (Some(x), Some(y)) if x < PAGE.0 && y < PAGE.1 && !within(WALL, x, y) => {
                    if within([580, 250, 180, 120], x, y) {
                        continue;
                    }
                    let at = ((y * PAGE.0 + x) * 4) as usize;
                    [page.pixels[at], page.pixels[at + 1], page.pixels[at + 2]]
                }
                _ => ground(x),
            };
            off += u32::from(differs(pixel(&seen, x, y), want, 8));
        }
    }
    let share = off as f32 / (SCENE.0 * SCENE.1) as f32;
    // The edges of things, which the scene's light blends and the CPU the page's colors.
    if share > 0.006 {
        return Err(format!("{:.2}% of its pixels are off", share * 100.0));
    }
    // Half of white and half of black over the ground, as light: one that's see-through as a whole.
    for (at, over) in [((600, 260), 255), ((740, 350), 0), ((660, 310), 0)] {
        let under = ground(at.0 + LEFT).map(|v| light(v) * 0.5 + light(over) * 0.5);
        let (got, want) = (pixel(&seen, at.0 + LEFT, at.1 + TOP), under.map(encoded));
        if differs(got, want, 3) {
            return Err(format!("see-through at {at:?} it's {got:?}, not {want:?}"));
        }
    }
    // The pointer's mark, a red dot in a ring, which is over the page.
    let pressed = scene(Some(PRESSED));
    host.save_sized("world-pointer", SCENE, &pressed);
    let got = pixel(&pressed, PRESSED.0 + LEFT, PRESSED.1 + TOP);
    if differs(got, [255, 0, 0], 3) {
        return Err(format!("the pointer's mark is {got:?}"));
    }
    Ok(format!("{:.2}% of its pixels are off", share * 100.0))
}

fn page(ground: &str) -> Document {
    Document::from_html("world.html", &PAGE_HTML.replace("GROUND", ground))
}

/// What the scene is once the page is drawn in it, in the colors of a screen, with a mark where the pointer presses.
fn scene(pointer: Option<(u32, u32)>) -> Vec<u8> {
    let (mut under, mut depth) = (Vec::new(), Vec::new());
    for y in 0..SCENE.1 {
        for x in 0..SCENE.0 {
            under.extend(ground(x).map(|v| half(light(v))));
            under.push(half(1.0));
            let (x, y) = (x.wrapping_sub(LEFT), y.wrapping_sub(TOP));
            let away = match () {
                () if within(WALL, x, y) => FAR / 2.0,
                () if within(BEHIND, x, y) => FAR * 1.2,
                () => 100_000.0,
            };
            // As Unreal keeps it: 1 at the near plane, and 0 infinitely far away.
            depth.push(NEAR / away);
        }
    }
    let (w, h) = (PAGE.0 as f32, PAGE.1 as f32);
    let (x, y) = pointer.unwrap_or_default();
    let view = View {
        rect: [LEFT, TOP, LEFT + PAGE.0, TOP + PAGE.1].map(|v| v as i32),
        // What RuinWorldDraw.cpp makes of a camera straight before the page.
        panel_to_clip: [
            [2.0 * FAR / w, 0.0, 0.0, 0.0],
            [0.0, -2.0 * FAR / h, 0.0, 0.0],
            [0.0, 0.0, 0.0, -1.0],
            [0.0, 0.0, NEAR, FAR],
        ],
        eye: [0.0, 0.0, FAR],
        ray: [-w / 2.0 / FAR, -h / 2.0 / FAR, -1.0],
        ray_x: [1.0 / FAR, 0.0, 0.0],
        ray_y: [0.0, 1.0 / FAR, 0.0],
        depth_map: [1.0, 1.0, LEFT as f32, TOP as f32],
        depth_decode: [0.0, 0.0, 1.0 / NEAR, 0.0],
        glow: [1.0, 1.0, 0.0, 0.2],
        wear: [0.0, 1.0, 0.0, 0.0],
        mark: [x as f32, y as f32, if pointer.is_some() { 7.0 } else { 0.0 }, 0.0],
        mark_color: [1.0, 0.0, 0.0, 1.0],
    };
    let mut drawn = vec![0u16; under.len()];
    // SAFETY: Host.cpp reads and writes only during the call, as much as the scene's size says.
    unsafe {
        host_world(
            SLOT,
            &raw const view,
            SCENE.0 as i32,
            SCENE.1 as i32,
            under.as_ptr(),
            depth.as_ptr(),
            drawn.as_mut_ptr(),
        );
    }
    let pixels = drawn.as_chunks::<4>().0;
    (pixels.iter())
        .flat_map(|&[r, g, b, _]| [encoded(whole(r)), encoded(whole(g)), encoded(whole(b)), 255])
        .collect()
}

fn ground(x: u32) -> [u8; 3] {
    GROUND[usize::from(x >= LEFT + PAGE.0 / 2)]
}

fn within([left, top, width, height]: [u32; 4], x: u32, y: u32) -> bool {
    x.wrapping_sub(left) < width && y.wrapping_sub(top) < height
}

fn pixel(scene: &[u8], x: u32, y: u32) -> [u8; 3] {
    let at = ((y * SCENE.0 + x) * 4) as usize;
    [scene[at], scene[at + 1], scene[at + 2]]
}

fn differs(a: [u8; 3], b: [u8; 3], by: u8) -> bool {
    a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > by)
}

/// The light of an sRGB color.
fn light(v: u8) -> f32 {
    let v = f32::from(v) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn encoded(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let v = if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (v * 255.0).round() as u8
}

/// A light as a float of 16 bits, for one from 1/16384 up, or 0.
fn half(v: f32) -> u16 {
    if v < 1.0 / 16384.0 {
        return 0;
    }
    ((v.to_bits() + 0x1000 - (112 << 23)) >> 13) as u16
}

fn whole(v: u16) -> f32 {
    let (power, rest) = (v >> 10 & 31, f32::from(v & 1023) / 1024.0);
    let sign = if v >> 15 == 0 { 1.0 } else { -1.0 };
    sign * match power {
        0 => rest / 16384.0,
        _ => (1.0 + rest) * f32::powi(2.0, i32::from(power) - 15),
    }
}
