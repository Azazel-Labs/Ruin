//! The C API called as a C program calls it: through the extern functions, with raw pointers. Also checks that the
//! committed header is current and that the contract's numbers are the shaders' own.

#![cfg(feature = "gpu")]
#![allow(unsafe_code)]

use std::path::Path;

use ruin_capi::density::*;
use ruin_capi::document::*;
use ruin_capi::drag::*;
use ruin_capi::environment::*;
use ruin_capi::ffi::*;
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::input::*;
use ruin_capi::lights::*;
use ruin_capi::markup::ruin_document_attr;
use ruin_capi::records::*;
use ruin_capi::render::*;
use ruin_capi::shaders::*;
use ruin_capi::text::*;

/// A page with a button that changes color on hover, a text field, a faded box and an isolated layer.
const PAGE: &str = r#"<!doctype html>
<html><head><style>
body { margin: 0; background: #20242c; color: #eeeeee; font: 16px sans-serif; }
#go { position: absolute; left: 20px; top: 20px; width: 120px; height: 40px; background: #33aa66;
      border: 2px solid #ffffff; border-radius: 8px; color: #ffffff; }
#go:hover { background: #cc6633; }
#name { position: absolute; left: 20px; top: 80px; width: 160px; height: 24px; }
.faded { position: absolute; left: 20px; top: 130px; width: 200px; height: 40px; background: #4455aa; opacity: 0.5; }
.layer { position: absolute; left: 240px; top: 130px; width: 60px; height: 40px; background: #aa4455;
         isolation: isolate; opacity: 0.75; }
</style></head><body>
<button id="go">Go</button>
<input id="name">
<div class="faded">Faded</div>
<div class="layer"><span>Layer</span></div>
</body></html>"#;

/// The bytes of a string Ruin returned.
fn text(s: RuinStr) -> String {
    if s.ptr.is_null() {
        return String::new();
    }
    // SAFETY: Ruin returns `len` readable bytes at `ptr`, valid until the next call that the function's docs
    // name, and this copies them at once.
    let bytes = unsafe { std::slice::from_raw_parts(s.ptr.cast::<u8>(), s.len) };
    String::from_utf8(bytes.to_vec()).expect("UTF-8")
}

/// An array Ruin returned, copied.
fn array<T: Copy>(ptr: *const T, count: usize) -> Vec<T> {
    if count == 0 {
        return Vec::new();
    }
    // SAFETY: Ruin returns `count` records at `ptr`, valid until the next call on the core, and this copies them
    // at once.
    unsafe { std::slice::from_raw_parts(ptr, count) }.to_vec()
}

/// A document made from `html`, updated once at 400 by 240 pixels, scale 1.
fn page(html: &str) -> *mut RuinDocument {
    // SAFETY: the HTML is `len` readable bytes.
    let doc = unsafe { ruin_document_from_html(RuinStr::of(html)) };
    assert!(!doc.is_null(), "{}", text(ruin_last_error()));
    // SAFETY: `doc` is live.
    assert_eq!(unsafe { ruin_document_update(doc, 400, 240, 1.0) }, RUIN_DAMAGE_FULL);
    doc
}

/// A pretend GPU: the backend's buffers and atlas, filled the way the contract says.
struct Gpu {
    buffers: Vec<Vec<u8>>,
    atlas: Vec<u8>,
    atlas_size: u32,
}

impl Gpu {
    fn new() -> Self {
        Self {
            buffers: vec![Vec::new(); RUIN_BUFFER_COUNT as usize],
            atlas: Vec::new(),
            atlas_size: 0,
        }
    }

    /// Steps 1 and 2 of the contract: grows the buffers and atlas, copies the writes, clears them.
    fn upload(&mut self, core: *mut RuinCore) {
        // SAFETY: `core` is live, and each array is copied before the next call on it.
        unsafe {
            for b in 0..RUIN_BUFFER_COUNT {
                let capacity = ruin_core_capacity(core, b) as usize;
                if self.buffers[b as usize].len() < capacity {
                    self.buffers[b as usize] = vec![0; capacity];
                }
            }
            let size = ruin_core_atlas_size(core);
            if size != self.atlas_size {
                self.atlas = vec![0; size as usize * size as usize];
                self.atlas_size = size;
            }
            let mut count = 0;
            for w in array(ruin_core_atlas_writes(core, &mut count), count) {
                assert_eq!(w.len, w.width as usize * w.height as usize);
                assert!(
                    w.x + w.width <= size && w.y + w.height <= size,
                    "an atlas write past the atlas"
                );
                let pixels = std::slice::from_raw_parts(w.pixels, w.len);
                for row in 0..w.height as usize {
                    let at = (w.y as usize + row) * size as usize + w.x as usize;
                    let from = row * w.width as usize;
                    self.atlas[at..at + w.width as usize].copy_from_slice(&pixels[from..from + w.width as usize]);
                }
            }
            for w in array(ruin_core_writes(core, &mut count), count) {
                assert!(w.buffer < RUIN_BUFFER_COUNT);
                assert_eq!(w.offset % 4, 0);
                assert_eq!(w.len % 4, 0);
                let buffer = &mut self.buffers[w.buffer as usize];
                let at = w.offset as usize;
                assert!(
                    at + w.len <= buffer.len(),
                    "a write past buffer {}'s capacity",
                    w.buffer
                );
                buffer[at..at + w.len].copy_from_slice(std::slice::from_raw_parts(w.data, w.len));
            }
            assert_eq!(ruin_core_clear_writes(core), RUIN_OK);
            assert!(!ruin_core_writes(core, &mut count).is_null());
            assert_eq!(count, 0);
        }
    }

    /// The instances the passes draw: one past the last.
    fn drawn(core: *mut RuinCore) -> u32 {
        let mut end = 0;
        // SAFETY: `core` is live.
        unsafe {
            for p in 0..ruin_core_pass_count(core) {
                let mut count = 0;
                for item in array(ruin_core_pass_items(core, p, &mut count), count) {
                    end = end.max(item.end);
                }
            }
        }
        end
    }
}

/// The pointer at the middle of element `id`, in target pixels.
fn middle(doc: *mut RuinDocument, id: &str) -> (RuinNode, f32, f32) {
    let mut r = RuinRect {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };
    // SAFETY: `doc` is live, `id` is `len` readable bytes and `r` writable.
    unsafe {
        let node = ruin_document_element(doc, RuinStr::of(id));
        assert_ne!(node, RUIN_NO_NODE, "no #{id}");
        assert_eq!(ruin_document_element_rect(doc, node, &mut r), RUIN_OK);
        (node, r.x + r.width / 2.0, r.y + r.height / 2.0)
    }
}

#[test]
fn the_header_and_hlsl_are_current() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let made = ruin_capi_gen::outputs(dir).expect("the header and shaders generate");
    for (path, contents) in &made {
        let committed = std::fs::read_to_string(path).unwrap_or_default();
        assert!(
            committed.replace("\r\n", "\n") == *contents,
            "{} is stale: run `cargo run -p ruin-capi-gen` and commit it",
            path.display()
        );
    }
    let functions = ruin_capi_gen::functions(&made[0].1);
    assert!(functions.iter().any(|f| f == "ruin_core_update"), "{functions:?}");
}

#[test]
fn versions_are_given() {
    assert_eq!(ruin_abi_version(), ruin_capi::RUIN_ABI_VERSION);
    let version = ruin_version();
    assert_eq!(text(version), env!("CARGO_PKG_VERSION"));
    // SAFETY: the string is followed by a NUL byte that `len` doesn't count.
    assert_eq!(unsafe { *version.ptr.add(version.len) }, 0);
    let build = text(ruin_build());
    let build: Vec<_> = build.split(' ').collect();
    assert_eq!(
        build[..2],
        ["ruin-build", concat!("version=", env!("CARGO_PKG_VERSION"))]
    );
    assert_eq!(build[3], "panic=unwind");
    for (feature, on) in [
        ("feature=math", cfg!(feature = "math")),
        ("feature=screen", cfg!(feature = "screen")),
        ("feature=settings", cfg!(feature = "settings")),
        ("feature=threads", cfg!(feature = "threads")),
        ("feature=inspector", cfg!(feature = "inspector")),
        ("feature=browser", cfg!(feature = "browser")),
        ("feature=word-breaks", cfg!(feature = "word-breaks")),
    ] {
        assert_eq!(build.contains(&feature), on, "{build:?}");
    }
    let shader = ruin_shader_wgsl();
    assert!(text(shader).contains("fn fs("));
    // SAFETY: as above.
    assert_eq!(unsafe { *shader.ptr.add(shader.len) }, 0);
    assert!(text(ruin_fx_shader_wgsl()).contains("fn fs("));
    // The math alone, in WGSL and HLSL, and the HLSL bindings that complete it.
    for (core, entry) in [
        (ruin_shader_wgsl_core(), "fn ruin_fragment("),
        (ruin_fx_shader_wgsl_core(), "fn ruin_fx_fragment("),
    ] {
        let core = text(core);
        assert!(core.contains(entry) && !core.contains("@fragment") && !core.contains("@group"));
    }
    for (core, bindings, entry) in [
        (
            ruin_shader_hlsl(),
            ruin_shader_hlsl_bindings(),
            "float4 ruin_fragment(Varyings",
        ),
        (
            ruin_fx_shader_hlsl(),
            ruin_fx_shader_hlsl_bindings(),
            "float4 ruin_fx_fragment(Vary",
        ),
    ] {
        // SAFETY: as above.
        assert_eq!(unsafe { *core.ptr.add(core.len) }, 0);
        let (core, bindings) = (text(core), text(bindings));
        assert!(core.contains(entry) && !core.contains("register("), "{core}");
        assert!(bindings.contains("float4 fs(") && bindings.contains("register(b0, space0)"));
    }
}

/// A core that keeps light has its colors past white in a palette, with what changed since the writes were cleared, and
/// the page is told that its screen shows them.
#[test]
fn a_core_that_keeps_light_has_a_palette() {
    const PAGE: &str = "<style>@media (dynamic-range: high) { div { background: color(srgb-linear 4 0 0) } }</style>\
                        <body><div style='width: 40px; height: 40px'>";
    let (mut count, mut changed) = (7, 7);
    // SAFETY: the handles are live until they're freed, and the pointers writable.
    unsafe {
        let doc = page(PAGE);
        let core = ruin_core_new(8192);
        assert_eq!(ruin_core_set_keeps_light(core, true), RUIN_CHANGED);
        ruin_document_update(doc, 100, 100, 1.0);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert!(!ruin_core_has_light(core), "an SDR screen");
        ruin_core_lights(core, &mut count, &mut changed);
        assert_eq!((count, changed), (0, 0));

        assert_eq!(ruin_document_set_high_dynamic_range(doc, true), RUIN_CHANGED);
        ruin_document_update(doc, 100, 100, 1.0);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert!(ruin_core_has_light(core));
        let lights = ruin_core_lights(core, &mut count, &mut changed);
        assert_eq!((count, changed), (1, 0));
        let red = *lights;
        // 4 times white, along sRGB's curve.
        assert!(
            (red.r - 1.825).abs() < 0.001 && (red.g, red.b, red.a) == (0.0, 0.0, 1.0),
            "{red:?}"
        );
        assert_eq!(ruin_core_clear_writes(core), RUIN_OK);
        ruin_core_lights(core, &mut count, &mut changed);
        assert_eq!((count, changed), (1, 1), "nothing new");

        // Clipped again, and built afresh.
        assert_eq!(ruin_core_set_keeps_light(core, false), RUIN_CHANGED);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert!(!ruin_core_has_light(core));
        ruin_core_free(core);
        ruin_document_free(doc);
    }

    // A picture brighter than white comes as half floats, and as 8 bits where light isn't kept.
    const STAR: &[u8] = include_bytes!("../../../examples/glow-star.png");
    for (keep, format, texel) in [(true, RUIN_TEXEL_RGBA16F, 8), (false, RUIN_TEXEL_RGBA8, 4)] {
        // SAFETY: as above.
        unsafe {
            let doc = page("<body><img src='star.png'>");
            let load = ruin_document_load_image(doc, RuinStr::of("star.png"), STAR.as_ptr(), STAR.len());
            assert_eq!(load, RUIN_OK);
            let core = ruin_core_new(8192);
            assert_eq!(ruin_core_set_keeps_light(core, false), RUIN_UNCHANGED, "off at first");
            assert_ne!(ruin_core_set_keeps_light(core, keep), RUIN_CHANGE_FAILED);
            ruin_document_update(doc, 200, 200, 1.0);
            assert_eq!(ruin_core_update(core, doc), RUIN_OK);
            assert_eq!(ruin_core_has_light(core), keep);
            let write = *ruin_core_texture_writes(core, &mut count);
            assert_eq!((count, write.format, write.width, write.height), (1, format, 176, 176));
            assert_eq!(write.len, 176 * 176 * texel);
            assert!(!write.pixels.is_null());
            ruin_core_free(core);
            ruin_document_free(doc);
        }
    }
    assert!(text(ruin_shader_wgsl_hdr()).contains("var lights: texture_2d<f32>"));
    assert!(text(ruin_fx_shader_wgsl_hdr()).contains("const HDR: bool = true;"));
    assert!(text(ruin_shader_hlsl_bindings()).contains("float4 ruin_light(uint i)"));
}

#[test]
fn null_handles_fail_without_crashing() {
    let mut count = 7;
    // SAFETY: null handles are allowed everywhere; `count` is writable.
    unsafe {
        assert_eq!(
            ruin_document_update(std::ptr::null_mut(), 10, 10, 1.0),
            RUIN_DAMAGE_ERROR
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert!(text(ruin_last_error()).contains("document"));
        assert_eq!(
            ruin_core_update(std::ptr::null_mut(), std::ptr::null_mut()),
            RUIN_ERROR_NULL
        );
        assert!(ruin_core_writes(std::ptr::null_mut(), &mut count).is_null());
        assert_eq!(count, 0);
        assert_eq!(ruin_core_pass_count(std::ptr::null_mut()), 0);
        let response = ruin_document_pointer_move(std::ptr::null_mut(), 1.0, 1.0);
        assert!(!response.taken);
        assert_eq!(response.outcome, RUIN_OUTCOME_IGNORED);
        ruin_document_free(std::ptr::null_mut());
        ruin_core_free(std::ptr::null_mut());
        ruin_image_free(std::ptr::null_mut());

        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, std::ptr::null_mut()), RUIN_ERROR_NULL);
        assert!(!ruin_core_writes(core, std::ptr::null_mut()).is_null());
        ruin_core_free(core);
    }
}

#[test]
fn bad_strings_are_errors() {
    let bytes = b"<p>\xff\xfe</p>";
    let bad = RuinStr {
        ptr: bytes.as_ptr().cast(),
        len: bytes.len(),
    };
    let nowhere = RuinStr {
        ptr: std::ptr::null(),
        len: 5,
    };
    // SAFETY: each string is as many readable bytes as its length says, or NUL-terminated for `RUIN_NUL`.
    unsafe {
        assert!(ruin_document_from_html(bad).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_UTF8);
        assert!(!text(ruin_last_error()).is_empty());
        assert!(ruin_document_from_html(nowhere).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        let missing = "no/such/page.html";
        assert!(ruin_document_open(RuinStr::of(missing)).is_null());
        assert_eq!(ruin_last_status(), RUIN_ERROR_IO);

        let doc = ruin_document_from_html(RuinStr::of("<p id=\"p\">Hi</p>"));
        assert!(!doc.is_null());
        let p = ruin_document_element(doc, RuinStr::of("p"));
        assert_ne!(p, RUIN_NO_NODE);
        assert_eq!(ruin_document_set_text(doc, p, bad), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_UTF8);
        assert_eq!(
            ruin_document_set_text(doc, 999_999, RuinStr::of("x")),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        ruin_document_free(doc);
    }
}

#[test]
fn a_core_needs_an_updated_document() {
    // SAFETY: the handles are live until freed.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of("<p>Hi</p>"));
        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, doc), RUIN_ERROR_STATE);
        assert!(!ruin_core_is_prepared(core));
        assert_eq!(ruin_document_update(doc, 100, 50, 1.0), RUIN_DAMAGE_FULL);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert!(ruin_core_is_prepared(core));
        let view = ruin_core_view(core);
        assert_eq!((view.width, view.height, view.x, view.y), (100, 50, 0.0, 0.0));
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

/// Parses `const NAME: u32 = N;` from a shader.
fn wgsl_consts(src: &str) -> Vec<(String, u32)> {
    src.lines()
        .filter_map(|l| {
            let rest = l.trim().strip_prefix("const ")?;
            let (name, rest) = rest.split_once(": u32 = ")?;
            let value = rest.trim_end_matches(';').trim_end_matches('u');
            let value = match value.strip_prefix("0x") {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => value.parse().ok()?,
            };
            Some((name.to_string(), value))
        })
        .collect()
}

/// Parses `@group(g) @binding(b) var... name: type;` from a shader.
fn wgsl_bindings(src: &str) -> Vec<(u32, u32, String)> {
    src.lines()
        .filter_map(|l| {
            let rest = l.trim().strip_prefix("@group(")?;
            let (group, rest) = rest.split_once(") @binding(")?;
            let (binding, rest) = rest.split_once(") var")?;
            let name = rest.split(':').next()?.rsplit([' ', '>']).next()?;
            Some((group.parse().ok()?, binding.parse().ok()?, name.to_string()))
        })
        .collect()
}

/// The size of a WGSL struct of scalars and vectors, as a storage or uniform buffer lays it out.
fn wgsl_size(src: &str, name: &str) -> u32 {
    let start = src
        .find(&format!("struct {name} {{"))
        .unwrap_or_else(|| panic!("no struct {name}"));
    let body = &src[start..src[start..].find('}').map(|e| start + e).unwrap()];
    let (mut size, mut align) = (0u32, 4u32);
    for line in body.lines().skip(1) {
        let line = line.trim();
        if line.starts_with("//") || !line.contains(':') {
            continue;
        }
        let ty = line.rsplit(':').next().unwrap().trim().trim_end_matches(',');
        let (s, a) = match ty {
            "u32" | "f32" | "i32" => (4, 4),
            "vec2<f32>" | "vec2<u32>" => (8, 8),
            "vec4<f32>" | "vec4<u32>" => (16, 16),
            other => panic!("struct {name}: unknown type {other}"),
        };
        size = size.next_multiple_of(a) + s;
        align = align.max(a);
    }
    size.next_multiple_of(align)
}

#[test]
fn the_contract_matches_the_shaders() {
    let paint = text(ruin_shader_wgsl());
    let consts = wgsl_consts(&paint);
    let theirs = |name: &str| {
        consts
            .iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("no {name}"))
            .1
    };
    for (name, ours) in [
        ("FILL", RUIN_KIND_FILL),
        ("LINEAR", RUIN_KIND_LINEAR),
        ("RADIAL", RUIN_KIND_RADIAL),
        ("BORDER", RUIN_KIND_BORDER),
        ("SHADOW", RUIN_KIND_SHADOW),
        ("INSET", RUIN_KIND_INSET),
        ("GLYPH", RUIN_KIND_GLYPH),
        ("LAYER", RUIN_KIND_LAYER),
        ("HOST", RUIN_KIND_HOST),
        ("MASKED", RUIN_KIND_MASKED),
        ("CONIC", RUIN_KIND_CONIC),
        ("IMAGE", RUIN_KIND_IMAGE),
        ("BLUR", RUIN_KIND_BLUR),
        ("FIELD", RUIN_KIND_FIELD),
        ("PATH", RUIN_KIND_PATH),
        ("BLUR_DOWN", RUIN_BLUR_DOWN),
        ("BLUR_SHRINK", RUIN_BLUR_SHRINK),
        ("BLUR_GROW", RUIN_BLUR_GROW),
        ("BLUR_GATED", RUIN_BLUR_GATED),
        ("BLUR_FLOOR", RUIN_BLUR_FLOOR),
        ("BLUR_CEIL", RUIN_BLUR_CEIL),
        ("BLUR_LEVEL_SHIFT", RUIN_BLUR_LEVEL_SHIFT),
        ("LAYER_GROW", RUIN_LAYER_GROW),
        ("LAYER_MATRIX", RUIN_LAYER_MATRIX),
        ("LAYER_TRITONE", RUIN_LAYER_TRITONE),
        ("IMAGE_NEAREST", RUIN_IMAGE_NEAREST),
        ("IMAGE_REPEAT_X", RUIN_IMAGE_REPEAT_X),
        ("IMAGE_REPEAT_Y", RUIN_IMAGE_REPEAT_Y),
        ("IMAGE_JOIN_TOP", RUIN_IMAGE_JOIN_TOP),
        ("IMAGE_JOIN_RIGHT", RUIN_IMAGE_JOIN_TOP << 1),
        ("IMAGE_JOIN_BOTTOM", RUIN_IMAGE_JOIN_TOP << 2),
        ("IMAGE_JOIN_LEFT", RUIN_IMAGE_JOIN_TOP << 3),
        ("BARE_GLYPH", RUIN_KIND_BARE_GLYPH),
        ("ONE_COLOR", RUIN_BORDER_ONE_COLOR),
        ("DOTTED", RUIN_BORDER_DOTTED),
        ("REPEATING", RUIN_GRADIENT_REPEATING),
        ("TILED", RUIN_GRADIENT_TILED),
        ("TILE_X", RUIN_GRADIENT_TILE_X),
        ("TILE_Y", RUIN_GRADIENT_TILE_Y),
        ("TILE_GAPS", RUIN_GRADIENT_TILE_GAPS),
        ("FILL_JOIN_TOP", RUIN_FILL_JOIN_TOP),
        ("GRADIENT_RAMP", RUIN_GRADIENT_RAMP),
        ("IMAGE_GAPS", RUIN_IMAGE_GAPS),
        ("IMAGE_PIXELATED", RUIN_IMAGE_PIXELATED),
        ("IMAGE_GLYPH", RUIN_IMAGE_GLYPH),
        ("IMAGE_STRAIGHT", RUIN_IMAGE_STRAIGHT),
        ("IMAGE_LINEAR", RUIN_IMAGE_LINEAR),
        ("IMAGE_OPAQUE", RUIN_IMAGE_OPAQUE),
        ("IMAGE_GRAY", RUIN_IMAGE_GRAY),
        ("IMAGE_LEVELS", RUIN_IMAGE_LEVELS),
        ("FADES", RUIN_CLIP_FADES),
        ("ANIMATION", RUIN_TRACK_ANIMATION),
    ] {
        assert_eq!(theirs(name), ours, "the shader's {name}");
    }

    let bindings = wgsl_bindings(&paint);
    for (name, group, binding) in [
        ("g", RUIN_GROUP_PAINT, RUIN_BINDING_GLOBALS),
        ("clips", RUIN_GROUP_PAINT, RUIN_BINDING_CLIPS),
        ("stops", RUIN_GROUP_PAINT, RUIN_BINDING_STOPS),
        ("atlas", RUIN_GROUP_PAINT, RUIN_BINDING_ATLAS),
        ("xforms", RUIN_GROUP_PAINT, RUIN_BINDING_XFORMS),
        ("colds", RUIN_GROUP_PAINT, RUIN_BINDING_COLDS),
        ("images", RUIN_GROUP_PAINT, RUIN_BINDING_IMAGES),
        ("layer", RUIN_GROUP_LAYER, RUIN_BINDING_LAYER),
        ("mask_layer", RUIN_GROUP_LAYER, RUIN_BINDING_MASK_LAYER),
        ("picture", RUIN_GROUP_PICTURE, RUIN_BINDING_PICTURE),
        ("smooth_sampler", RUIN_GROUP_PICTURE, RUIN_BINDING_PICTURE_SAMPLER),
    ] {
        assert!(
            bindings.contains(&(group, binding, name.to_string())),
            "{name} isn't at {group}/{binding}: {bindings:?}"
        );
    }
    assert_eq!(bindings.len(), 11, "{bindings:?}");
    for (location, field) in [
        (RUIN_LOCATION_RECT, "rect"),
        (RUIN_LOCATION_HEAD, "head"),
        (RUIN_LOCATION_COLOR, "color"),
    ] {
        assert!(
            paint.contains(&format!("@location({location}) {field}:")),
            "{field} isn't at location {location}"
        );
    }

    assert_eq!(wgsl_size(&paint, "Cold"), size_of::<RuinCold>() as u32);
    // The shader reads the common track and its extra components as two cold slots.
    assert_eq!(
        wgsl_size(&paint, "Track"),
        std::mem::offset_of!(RuinTrack, extra_from) as u32
    );
    assert_eq!(size_of::<RuinTrack>() as u32, RUIN_TRACK_STRIDE);
    assert_eq!(RUIN_TRACK_STRIDE, 2 * RUIN_COLD_STRIDE);
    assert_eq!(wgsl_size(&paint, "Clip"), size_of::<RuinClip>() as u32);
    assert_eq!(wgsl_size(&paint, "Xform"), size_of::<RuinXform>() as u32);
    assert_eq!(wgsl_size(&paint, "Stop"), size_of::<RuinStop>() as u32);
    assert!(wgsl_size(&paint, "Globals") <= RUIN_GLOBALS_SIZE);
    assert_eq!(size_of::<RuinGlobals>() as u32, RUIN_GLOBALS_SIZE);

    let fx = text(ruin_fx_shader_wgsl());
    assert_eq!(wgsl_bindings(&fx), vec![(0, RUIN_FX_BINDING_GLOBALS, "g".to_string())]);
    assert_eq!(wgsl_size(&fx, "Globals"), RUIN_FX_GLOBALS_SIZE);
    for location in 0..5 {
        assert!(
            fx.contains(&format!("@location({location}) ")),
            "the effect shader has no location {location}"
        );
    }
}

#[test]
fn updates_replay_to_what_a_fresh_core_writes() {
    let doc = page(PAGE);
    // SAFETY: the handles are live until freed.
    unsafe {
        let core = ruin_core_new(4096);
        let mut gpu = Gpu::new();
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        gpu.upload(core);
        assert!(Gpu::drawn(core) > 0);

        // Hover the button: a paint, which the core patches in place.
        let (_, x, y) = middle(doc, "go");
        ruin_document_pointer_move(doc, x, y);
        assert_eq!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_PAINT);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let patched = ruin_core_uploaded(core);
        gpu.upload(core);

        // The same frame from scratch.
        let fresh = ruin_core_new(4096);
        let mut again = Gpu::new();
        assert_eq!(ruin_core_update(fresh, doc), RUIN_OK);
        assert!(ruin_core_uploaded(fresh) > patched, "the patch rewrote everything");
        again.upload(fresh);

        let drawn = Gpu::drawn(core) as usize;
        assert_eq!(drawn, Gpu::drawn(fresh) as usize);
        for (buffer, stride) in [
            (RUIN_BUFFER_INSTANCES, RUIN_INSTANCE_STRIDE),
            (RUIN_BUFFER_COLORS, RUIN_COLOR_STRIDE),
        ] {
            let bytes = drawn * stride as usize;
            assert!(
                gpu.buffers[buffer as usize][..bytes] == again.buffers[buffer as usize][..bytes],
                "buffer {buffer} differs after the patch"
            );
        }
        assert_eq!(ruin_core_pass_count(core), ruin_core_pass_count(fresh));

        // Nothing changed: nothing to do but the clock.
        assert_eq!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_NONE);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let mut count = 0;
        let writes = array(ruin_core_writes(core, &mut count), count);
        assert!(
            writes.iter().all(|w| w.buffer == RUIN_BUFFER_COLDS && w.len <= 16),
            "{count} writes"
        );

        // A new scale is a full build, whatever the document's damage; a new size moves the view.
        ruin_document_update(doc, 600, 400, 2.0);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert!(ruin_core_uploaded(core) > patched);
        gpu.upload(core);
        ruin_document_update(doc, 300, 200, 1.0);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        gpu.upload(core);
        let view = ruin_core_view(core);
        assert_eq!((view.width, view.height), (300, 200));

        // A view of its own, then back to the document's.
        assert_eq!(ruin_core_set_view(core, 100, 80, 10.0, 20.0), RUIN_CHANGED);
        let mut pass = std::mem::zeroed::<RuinPass>();
        assert_eq!(ruin_core_pass(core, 0, &mut pass), RUIN_OK);
        assert_eq!(pass.frame_size, [100, 80]);
        assert_eq!(pass.frame_origin, [10.0, 20.0]);
        gpu.upload(core);
        let globals = &gpu.buffers[RUIN_BUFFER_GLOBALS as usize][pass.globals_offset as usize..];
        let size = f32::from_le_bytes(globals[0..4].try_into().unwrap());
        let origin_y = f32::from_le_bytes(globals[12..16].try_into().unwrap());
        assert_eq!((size, origin_y), (100.0, 20.0));
        assert_eq!(ruin_core_set_view(core, 0, 0, 0.0, 0.0), RUIN_CHANGED);
        assert_eq!(ruin_core_view(core).width, 300);

        let canvas = ruin_core_canvas(core);
        assert!(canvas.a > 0.99, "the body's background is the canvas");
        let stats = ruin_core_atlas_stats(core);
        assert_eq!(stats.size, ruin_core_atlas_size(core));
        assert!(stats.masks > 0, "the text's glyphs are in the atlas");

        ruin_core_free(fresh);
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

#[test]
fn passes_and_items_hang_together() {
    let doc = page(PAGE);
    // SAFETY: the handles are live until freed.
    unsafe {
        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let instances = (ruin_core_capacity(core, RUIN_BUFFER_INSTANCES) / RUIN_INSTANCE_STRIDE as u64) as u32;
        let mut count = 0;
        let targets = array(ruin_core_targets(core, &mut count), count);
        let passes = ruin_core_pass_count(core);
        assert!(passes >= 2, "the isolated layer has a pass of its own");
        assert!(!targets.is_empty());
        let mut layers = 0;
        for p in 0..passes {
            let mut pass = std::mem::zeroed::<RuinPass>();
            assert_eq!(ruin_core_pass(core, p, &mut pass), RUIN_OK);
            assert_eq!(pass.globals_offset, p * RUIN_GLOBALS_STRIDE);
            if p == 0 {
                assert_eq!((pass.target, pass.composited), (0, 1));
            } else {
                assert!(pass.target as usize <= targets.len());
            }
            let items = array(ruin_core_pass_items(core, p, &mut count), count);
            assert_eq!(items.len(), pass.item_count as usize);
            for item in items {
                assert!(item.first <= item.end && item.end <= instances);
                match item.kind {
                    RUIN_ITEM_INSTANCES => assert_eq!(item.pass, RUIN_NO_PASS),
                    RUIN_ITEM_LAYER => {
                        layers += 1;
                        assert!(item.pass < passes && item.pass != p);
                        assert_eq!(item.end, item.first + 1);
                    }
                    RUIN_ITEM_MASKED => assert!(item.pass < passes),
                    other => panic!("this page has no item of kind {other}"),
                }
            }
        }
        assert!(layers >= 1);

        let mut pass = std::mem::zeroed::<RuinPass>();
        assert_eq!(ruin_core_pass(core, passes, &mut pass), RUIN_ERROR_RANGE);
        assert!(ruin_core_pass_items(core, passes, &mut count).is_null());
        let mut host = std::mem::zeroed::<RuinHostPlace>();
        assert_eq!(ruin_core_host_place(core, 0, 0, &mut host), RUIN_ERROR_RANGE);
        let mut effect = std::mem::zeroed::<RuinEffectPlace>();
        assert_eq!(ruin_core_effect_place(core, 0, 0, &mut effect), RUIN_ERROR_RANGE);
        assert_eq!(ruin_core_capacity(core, RUIN_BUFFER_COUNT), 0);
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

/// Panels over a page's background: what shows of the background, between them, comes as trimmed items, each
/// naming its rectangle, and the trimmed items draw the instances the whole ones do.
#[test]
fn trimmed_items_name_what_shows_of_partly_hidden_instances() {
    let doc = page(
        r#"<html><head><style>
        body { margin: 0; background: #456 } div { position: absolute }
        #top { left: 0; top: 0; right: 0; height: 36px; background: #223 }
        #left { left: 0; top: 40px; width: 150px; bottom: 44px; background: #eee }
        #main { left: 154px; top: 40px; right: 104px; bottom: 44px; background: #fff }
        #right { right: 0; top: 40px; width: 100px; bottom: 44px; background: #ccd }
        #bottom { left: 0; right: 0; bottom: 0; height: 40px; background: #ccc }
        </style></head><body><div id="top">Menu</div><div id="left">Files</div><div id="main">Text</div>
        <div id="right">Tools</div><div id="bottom">Log</div></body></html>"#,
    );
    // SAFETY: the handles are live until freed.
    unsafe {
        let core = ruin_core_new(4096);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let mut count = 0;
        let mut trimmed = 0;
        for p in 0..ruin_core_pass_count(core) {
            let mut pass = std::mem::zeroed::<RuinPass>();
            assert_eq!(ruin_core_pass(core, p, &mut pass), RUIN_OK);
            let trims = array(ruin_core_pass_trims(core, p, &mut count), count);
            let whole = array(ruin_core_pass_items(core, p, &mut count), count);
            let items = array(ruin_core_pass_items_trimmed(core, p, &mut count), count);
            let drawn = |items: &[RuinPassItem]| {
                let mut v: Vec<u32> = items
                    .iter()
                    .filter(|i| matches!(i.kind, RUIN_ITEM_INSTANCES | RUIN_ITEM_TRIMMED))
                    .flat_map(|i| i.first..i.end)
                    .collect();
                v.dedup();
                v
            };
            assert_eq!(drawn(&items), drawn(&whole), "pass {p}");
            let mut seen = Vec::new();
            for item in items.iter().filter(|i| i.kind == RUIN_ITEM_TRIMMED) {
                let t = trims[item.index as usize];
                assert_eq!((t.instance, item.end), (item.first, item.first + 1));
                assert!(t.size[0] > 0 && t.size[1] > 0);
                assert!(
                    t.origin[0] + t.size[0] <= 400 && t.origin[1] + t.size[1] <= 240,
                    "{t:?}"
                );
                seen.push(item.index);
            }
            assert_eq!(
                seen,
                (0..trims.len() as u32).collect::<Vec<_>>(),
                "each rectangle once, in order"
            );
            assert!(whole.iter().all(|i| i.kind != RUIN_ITEM_TRIMMED));
            trimmed += seen.len();
        }
        assert!(trimmed >= 2, "the background shows between the panels in pieces");
        assert!(ruin_core_pass_trims(core, 99, &mut count).is_null());
        ruin_core_free(core);
        ruin_document_free(doc);
    }
}

#[test]
fn input_comes_back_as_outcomes() {
    let doc = page(PAGE);
    // SAFETY: `doc` is live until freed, and each string is NUL-terminated or as long as its length says.
    unsafe {
        let (go, x, y) = middle(doc, "go");
        assert!(ruin_document_pointer_move(doc, x, y).taken);
        assert!(ruin_document_pointer_down(doc, x, y, RUIN_BUTTON_PRIMARY).taken);
        let up = ruin_document_pointer_up(doc, x, y, RUIN_BUTTON_PRIMARY);
        assert_eq!((up.outcome, up.node), (RUIN_OUTCOME_ACTIVATED, go));
        ruin_document_update(doc, 400, 240, 1.0);

        let (name, x, y) = middle(doc, "name");
        let event = RuinPointerEvent {
            phase: RUIN_PHASE_DOWN,
            kind: RUIN_POINTER_MOUSE,
            button: RUIN_BUTTON_PRIMARY,
            id: 0,
            x,
            y,
            pressure: 0.5,
            time: -1.0,
        };
        let down = ruin_document_pointer_event(doc, &event);
        assert!(down.taken);
        ruin_document_pointer_event(
            doc,
            &RuinPointerEvent {
                phase: RUIN_PHASE_UP,
                pressure: 0.0,
                ..event
            },
        );
        ruin_document_update(doc, 400, 240, 1.0);
        let typed = ruin_document_text(doc, RuinStr::of("hi"));
        assert_eq!((typed.outcome, typed.node), (RUIN_OUTCOME_EDITED, name));
        assert_eq!(text(ruin_document_value(doc, name)), "hi");
        let enter = ruin_document_key(doc, RuinStr::of("Enter"), RuinStr::of("Enter"), RUIN_PRESS_DOWN, 0);
        assert_eq!(enter.outcome, RUIN_OUTCOME_SUBMITTED);
        ruin_document_key(doc, RuinStr::of("Enter"), RuinStr::EMPTY, RUIN_PRESS_UP, 0);
        assert_ne!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_NONE);

        let wheel = ruin_document_wheel(doc, 0.0, 50.0);
        assert!(wheel.unscrolled_y >= 0.0);
        assert!(!ruin_document_pointer_leave(doc).taken);
        assert_eq!(ruin_document_set_input_user(doc, 0), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_set_input_user(doc, 2), RUIN_CHANGED);
        ruin_document_free(doc);
    }
}

#[test]
fn a_reloaded_page_keeps_what_was_typed() {
    let old = page(PAGE);
    // SAFETY: both documents are live until freed, and each string is NUL-terminated.
    unsafe {
        let (name, x, y) = middle(old, "name");
        ruin_document_pointer_down(old, x, y, RUIN_BUTTON_PRIMARY);
        ruin_document_pointer_up(old, x, y, RUIN_BUTTON_PRIMARY);
        ruin_document_text(old, RuinStr::of("kept"));
        let doc = ruin_document_from_html(RuinStr::of(PAGE));
        assert_eq!(ruin_document_keep_state_from(doc, doc), RUIN_ERROR_STATE);
        assert_eq!(ruin_document_keep_state_from(doc, old), RUIN_OK);
        ruin_document_free(old);
        ruin_document_update(doc, 400, 240, 1.0);
        assert!(
            !ruin_capi::tree::ruin_document_contains(doc, name),
            "the old page's number names nothing here"
        );
        let name = ruin_document_element(doc, RuinStr::of("name"));
        assert_eq!(text(ruin_document_value(doc, name)), "kept");
        let typed = ruin_document_text(doc, RuinStr::of("!"));
        assert_eq!(
            (typed.outcome, typed.node),
            (RUIN_OUTCOME_EDITED, name),
            "focus carried over"
        );
        assert_eq!(text(ruin_document_value(doc, name)), "kept!");
        ruin_document_free(doc);
    }
}

#[test]
fn edits_from_the_host_redraw() {
    let doc = page(PAGE);
    // SAFETY: `doc` is live until freed, and each string is NUL-terminated or as long as its length says.
    unsafe {
        let go = ruin_document_element(doc, RuinStr::of("go"));
        assert_eq!(ruin_document_set_text(doc, go, RuinStr::of("Stop")), RUIN_CHANGED);
        assert_ne!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_NONE);
        assert_eq!(ruin_document_set_class(doc, go, RuinStr::of("big"), true), RUIN_CHANGED);
        assert_eq!(
            ruin_document_set_attr(doc, go, RuinStr::of("title"), RuinStr::of("t")),
            RUIN_CHANGED
        );
        assert_eq!(
            ruin_document_set_attr(doc, go, RuinStr::of("title"), RuinStr::EMPTY),
            RUIN_CHANGED
        );
        assert_eq!(
            ruin_document_set_style(doc, go, RuinStr::of("width"), RuinStr::of("77px")),
            RUIN_CHANGED
        );
        assert_ne!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_NONE);
        assert_eq!(text(ruin_document_attr(doc, go, RuinStr::of("style"))), "width: 77px");
        assert_eq!(
            ruin_document_set_style(doc, go, RuinStr::of("widht"), RuinStr::of("77px")),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_FORMAT);
        assert!(text(ruin_last_error()).contains("did you mean `width`"));
        assert_eq!(
            ruin_document_set_style(doc, go, RuinStr::of("width"), RuinStr::EMPTY),
            RUIN_CHANGED
        );
        assert_eq!(text(ruin_document_attr(doc, go, RuinStr::of("style"))), "");
        let css = "#go { background: #123456; }";
        let name = "host.css";
        let status = ruin_document_set_stylesheet(doc, RuinStr::of(name), RuinStr::of(css));
        assert_eq!(status, RUIN_CHANGED);
        assert_ne!(ruin_document_update(doc, 400, 240, 1.0), RUIN_DAMAGE_NONE);
        assert_eq!(ruin_document_set_time(doc, 1.5), RUIN_CHANGED);
        let (mut w, mut h) = (0.0, 0.0);
        assert_eq!(ruin_document_page_size(doc, &mut w, &mut h), RUIN_OK);
        assert!(w >= 400.0 && h > 0.0, "{w} by {h}");
        assert_eq!(
            ruin_document_page_size(doc, std::ptr::null_mut(), std::ptr::null_mut()),
            RUIN_OK
        );
        ruin_document_free(doc);
    }
}

#[test]
fn a_page_says_which_text_is_drawn_from_distance_fields() {
    // SAFETY: the document is live until it's freed, and null is allowed.
    unsafe {
        let doc = ruin_document_from_html(RuinStr::of("<p>Text</p>"));
        let first = RuinTextFields {
            from: 48.0,
            zoomed_from: 20.0,
            em: 64.0,
        };
        assert_eq!(ruin_document_text_fields(doc), first);
        let fields = RuinTextFields {
            from: 20.0,
            zoomed_from: 16.0,
            em: 32.0,
        };
        assert_eq!(ruin_document_set_text_fields(doc, fields), RUIN_CHANGED);
        assert_eq!(ruin_document_set_text_fields(doc, fields), RUIN_UNCHANGED);
        for (from, em) in [(-1.0, 64.0), (20.0, 8.0), (f32::NAN, 64.0)] {
            let fields = RuinTextFields { from, em, ..first };
            assert_eq!(ruin_document_set_text_fields(doc, fields), RUIN_CHANGE_FAILED);
            assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        }
        assert_eq!(ruin_document_text_fields(doc), fields);
        ruin_document_free(doc);
        let null = std::ptr::null_mut();
        assert_eq!(ruin_document_set_text_fields(null, fields), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(ruin_document_text_fields(null), RuinTextFields::default());
    }
}

#[test]
fn a_document_learns_how_dense_its_screen_is() {
    let doc = page(PAGE);
    // SAFETY: `doc` is live until freed; the pointers are to locals.
    unsafe {
        let mut source = 99;
        assert_eq!(ruin_document_screen_density(doc, &mut source), 96.0);
        assert_eq!(source, RUIN_DENSITY_UNKNOWN);
        assert_eq!(ruin_document_inches(doc, 0.5), 48.0);
        assert_eq!(
            ruin_document_set_screen_density(doc, 192.0, RUIN_DENSITY_MEASURED),
            RUIN_CHANGED
        );
        assert_eq!(ruin_document_screen_density(doc, &mut source), 192.0);
        assert_eq!(source, RUIN_DENSITY_MEASURED);
        assert_eq!(ruin_document_inches(doc, 0.5), 96.0);
        // A wrong measurement is refused and changes nothing; a wrong guess is no guess.
        assert_eq!(
            ruin_document_set_screen_density(doc, 5000.0, RUIN_DENSITY_MEASURED),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_document_screen_density(doc, std::ptr::null_mut()), 192.0);
        assert_eq!(
            ruin_document_set_screen_density(doc, f32::NAN, RUIN_DENSITY_GUESSED),
            RUIN_CHANGED
        );
        assert_eq!(ruin_document_screen_density(doc, &mut source), 96.0);
        assert_eq!(source, RUIN_DENSITY_UNKNOWN);
        assert_eq!(ruin_document_set_screen_density(doc, 96.0, 7), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_document_set_input_distances(doc, 0.15, 0.0, -1.0), RUIN_CHANGED);
        ruin_document_free(doc);

        let mut edid = [0u8; 128];
        edid[..8].copy_from_slice(&[0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x00]);
        (edid[21], edid[22]) = (60, 34);
        let mut mm = [0.0f32; 2];
        assert!(ruin_edid_size_mm(edid.as_ptr(), edid.len(), mm.as_mut_ptr()));
        assert_eq!(mm, [600.0, 340.0]);
        assert!(!ruin_edid_size_mm(edid.as_ptr(), 64, mm.as_mut_ptr()));
        assert!(!ruin_edid_size_mm(std::ptr::null(), 0, mm.as_mut_ptr()));
    }
}

#[test]
fn the_cpu_renderer_draws_the_frame() {
    let doc = page(PAGE);
    // SAFETY: `doc` is live until freed, and `image` writable.
    unsafe {
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        assert_eq!((image.width, image.height), (400, 240));
        assert_eq!(image.len, 400 * 240 * 4);
        let pixels = std::slice::from_raw_parts(image.pixels, image.len);
        // The button's green, at its middle-left (away from its label).
        let at = (40 * 400 + 30) * 4;
        assert_eq!(&pixels[at..at + 4], &[0x33, 0xaa, 0x66, 0xff]);
        ruin_image_free(&mut image);
        assert!(image.pixels.is_null() && image.len == 0);
        ruin_image_free(&mut image);
        ruin_document_free(doc);
    }
}

#[test]
fn images_load_draw_and_reach_the_image_atlas() {
    let html = r#"<html><head><style>body { margin: 0 }</style></head><body>
        <img src="file.png"><img id="m" src="mine" style="width: 8px; image-rendering: pixelated"></body></html>"#;
    let doc = page(html);
    let qoi = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ruin-paint/tests/image/fixtures/rgb.png"
    ))
    .unwrap();
    // A 2 by 1 image of the host's own: red, then blue.
    let mine = [255u8, 0, 0, 255, 0, 0, 255, 255];
    // SAFETY: every handle is live until freed, and every pointer readable for its length.
    unsafe {
        assert_eq!(
            ruin_document_load_image(doc, RuinStr::of("bad"), b"nope".as_ptr(), 4),
            RUIN_ERROR_FORMAT
        );
        assert_eq!(
            ruin_document_set_image_rgba(doc, RuinStr::of("mine"), 2, 1, std::ptr::null()),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(
            ruin_document_load_image(doc, RuinStr::of("file.png"), qoi.as_ptr(), qoi.len()),
            RUIN_OK,
            "{}",
            text(ruin_last_error())
        );
        assert_eq!(
            ruin_document_set_image_rgba(doc, RuinStr::of("mine"), 2, 1, mine.as_ptr()),
            RUIN_CHANGED
        );
        ruin_document_update(doc, 400, 240, 1.0);
        let core = ruin_core_new(8192);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        assert_eq!(ruin_core_set_image_budget(core, 512 * 512 * 4), RUIN_CHANGED);
        assert_eq!(ruin_core_update(core, doc), RUIN_OK);
        let size = ruin_core_image_atlas_size(core);
        assert!((RUIN_ATLAS_PAGE..=512).contains(&size), "{size}");
        let mut count = 0;
        let writes = array(ruin_core_image_writes(core, &mut count), count);
        assert_eq!(writes.len(), 2, "one level of each image");
        for w in &writes {
            assert_eq!(w.len, (w.width * w.height * 4) as usize);
            assert!(w.x + w.width <= size && w.y + w.height <= size);
        }
        let own = writes.iter().find(|w| (w.width, w.height) == (2, 1)).unwrap();
        assert_eq!(std::slice::from_raw_parts(own.pixels, own.len), mine);
        assert_eq!(ruin_core_image_atlas_stats(core).masks, 2);
        // The pixelated one draws red then blue, four pixels each.
        let mut image = RuinImage {
            width: 0,
            height: 0,
            pixels: std::ptr::null_mut(),
            len: 0,
        };
        assert_eq!(ruin_document_render_cpu(doc, &mut image), RUIN_OK);
        let (_, x, y) = middle(doc, "m");
        let px = std::slice::from_raw_parts(image.pixels, image.len);
        let at = |x: f32| ((y as usize) * 400 + x as usize) * 4;
        assert_eq!(&px[at(x - 3.0)..][..4], &[255, 0, 0, 255]);
        assert_eq!(&px[at(x + 2.0)..][..4], &[0, 0, 255, 255]);
        ruin_image_free(&mut image);
        // Taken back, it's empty.
        assert_eq!(ruin_document_remove_image(doc, RuinStr::of("mine")), RUIN_OK);
        ruin_document_free(doc);
        ruin_core_free(core);
    }
}

/// A file from the system's drag, as a C host gives it: by path, its name and type found from it.
fn file_item(path: &str) -> RuinDragItem {
    RuinDragItem {
        kind: RUIN_DRAG_FILE,
        mime: RuinStr::EMPTY,
        name: RuinStr::EMPTY,
        path: RuinStr::of(path),
        value: RuinStr::EMPTY,
    }
}

/// The bytes of a string in a dropped item, which ends with a NUL byte.
fn item_text(RuinStr { ptr, len }: RuinStr) -> String {
    // SAFETY: Ruin wrote `len` readable bytes and a NUL at `ptr`, valid until the next call on the document.
    let bytes = unsafe { std::slice::from_raw_parts(ptr.cast::<u8>(), len + 1) };
    assert_eq!(bytes[len], 0, "ends with a NUL byte");
    String::from_utf8(bytes[..len].to_vec()).expect("UTF-8")
}

#[test]
fn files_dragged_from_the_system_drop_on_a_target_that_takes_them() {
    let doc = page(
        "<body style='margin: 0'><div id=pics dropzone='.png .jpg' style='height: 100px'></div>\
         <div id=other style='height: 100px'></div></body>",
    );
    let (pics, x, y) = middle(doc, "pics");
    let (_, ox, oy) = middle(doc, "other");
    let png = file_item("C:/art/hero.png");
    let txt = file_item("/home/me/notes.txt");
    // SAFETY: `doc` is live, the items readable for the calls, and `out` writable.
    unsafe {
        // Not what it takes.
        let r = ruin_document_drag(doc, RUIN_DRAG_ENTER, x, y, &txt, 1);
        assert!(!r.taken);
        assert!(!ruin_document_drag(doc, RUIN_DRAG_DROP, x, y, std::ptr::null(), 0).taken);
        assert_eq!(ruin_document_dropped_count(doc), 0);
        // What it takes, over somewhere else, then over it.
        assert!(!ruin_document_drag(doc, RUIN_DRAG_ENTER, ox, oy, &png, 1).taken);
        assert!(ruin_document_drag(doc, RUIN_DRAG_OVER, x, y, std::ptr::null(), 0).taken);
        let r = ruin_document_drag(doc, RUIN_DRAG_DROP, x, y, std::ptr::null(), 0);
        assert_eq!((r.outcome, r.node), (RUIN_OUTCOME_DROPPED, pics));
        assert_eq!(ruin_document_dropped_count(doc), 1);
        let mut out = file_item("");
        assert!(ruin_document_dropped_item(doc, 0, &mut out));
        assert_eq!(out.kind, RUIN_DRAG_FILE);
        assert_eq!(item_text(out.name), "hero.png");
        assert_eq!(item_text(out.mime), "image/png");
        assert_eq!(item_text(out.path), "C:/art/hero.png");
        assert!(!ruin_document_dropped_item(doc, 1, &mut out));
        // Bad input fails without crashing.
        let r = ruin_document_drag(doc, 9, x, y, std::ptr::null(), 0);
        assert_eq!(r.outcome, RUIN_OUTCOME_IGNORED);
        assert!(text(ruin_last_error()).contains("drag phase"));
        let r = ruin_document_drag(doc, RUIN_DRAG_ENTER, x, y, std::ptr::null(), 2);
        assert!(!r.taken);
        // Kept until the next update.
        ruin_document_update(doc, 400, 240, 1.0);
        assert_eq!(ruin_document_dropped_count(doc), 0);
        ruin_document_free(doc);
    }
}
