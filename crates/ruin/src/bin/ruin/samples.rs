//! The pages the playground offers, built in. Shared by `ruin playground` and the web build of it, which includes
//! this file. The style sheets, animations, images and fonts pages name are in `sample_files.rs`, which only the
//! command includes: a browser fetches the ones a page names when it shows it, so none is in the web build's download.
//!
//! Some pages come with Rust: effects they name in CSS, or an app that builds their UI ([`App`]). Its source is
//! built in too, for the playground to show beside the markup.

use ruin::Document;

// Relative to this file's folder in both crates that include it.
#[path = "../../../../../examples/rust/carousel_demo.rs"]
mod carousel_demo;
#[path = "../../../../../examples/rust/city_demo.rs"]
mod city_demo;
#[path = "../../../../../examples/rust/combat_demo.rs"]
mod combat_demo;
#[path = "../../../../../examples/rust/controls_demo.rs"]
mod controls_demo;
#[path = "../../../../../examples/rust/editor_demo.rs"]
mod editor_demo;
#[path = "../../../../../examples/rust/gallery_demo.rs"]
mod gallery_demo;
#[path = "../../../../../examples/rust/hud_demo.rs"]
mod hud_demo;
#[path = "../../../../../examples/rust/im_demo.rs"]
mod im_demo;
#[path = "../../../../../examples/rust/library_demo.rs"]
mod library_demo;
#[path = "../../../../../examples/rust/loot_demo.rs"]
pub(crate) mod loot_demo;
#[path = "../../../../../examples/rust/map_demo.rs"]
pub(crate) mod map_demo;
#[path = "../../../../../examples/rust/menu_demo.rs"]
mod menu_demo;
#[path = "../../../../../examples/rust/molecule_demo.rs"]
mod molecule_demo;
#[path = "../../../../../examples/rust/notebook_demo.rs"]
pub(crate) mod notebook_demo;
#[path = "../../../../../examples/rust/novel_demo.rs"]
mod novel_demo;
#[path = "../../../../../examples/rust/orbit.rs"]
mod orbit;
#[path = "../../../../../examples/rust/orbits_demo.rs"]
pub(crate) mod orbits_demo;
#[path = "../../../../../examples/rust/radar_demo.rs"]
mod radar_demo;
#[path = "../../../../../examples/rust/servers_demo.rs"]
mod servers_demo;
#[path = "../../../../../examples/rust/sparkle.rs"]
mod sparkle;
#[path = "../../../../../examples/rust/splitscreen_demo.rs"]
mod splitscreen_demo;
#[path = "../../../../../examples/rust/table_demo.rs"]
mod table_demo;
#[path = "../../../../../examples/rust/touch_demo.rs"]
mod touch_demo;
#[path = "../../../../../examples/rust/voxels_demo.rs"]
mod voxels_demo;
#[path = "../../../../../examples/rust/widgets_demo.rs"]
mod widgets_demo;

/// The pages the sample menu offers, by file name, in menu order. One built all from Rust has no markup.
pub const SAMPLES: &[(&str, &str)] = &[
    ("im.rs", ""),
    ("widgets.rs", ""),
    ("both.rs", ""),
    ("editor.rs", ""),
    ("gallery.rs", ""),
    ("table.rs", ""),
    ("hud.rs", ""),
    ("servers.rs", ""),
    (
        "title-screen.html",
        include_str!("../../../../../examples/title-screen.html"),
    ),
    ("hero.html", include_str!("../../../../../examples/hero.html")),
    (
        "carousel-3d.html",
        include_str!("../../../../../examples/carousel-3d.html"),
    ),
    ("radar.html", include_str!("../../../../../examples/radar.html")),
    ("molecule.html", include_str!("../../../../../examples/molecule.html")),
    ("orbits.html", include_str!("../../../../../examples/orbits.html")),
    ("notebook.html", include_str!("../../../../../examples/notebook.html")),
    ("library.html", include_str!("../../../../../examples/library.html")),
    ("heroes.html", include_str!("../../../../../examples/heroes.html")),
    ("character.html", include_str!("../../../../../examples/character.html")),
    ("store.html", include_str!("../../../../../examples/store.html")),
    ("map.html", include_str!("../../../../../examples/map.html")),
    ("city.html", include_str!("../../../../../examples/city.html")),
    ("voxels.html", include_str!("../../../../../examples/voxels.html")),
    ("loot.html", include_str!("../../../../../examples/loot.html")),
    (
        "visual-novel.html",
        include_str!("../../../../../examples/visual-novel.html"),
    ),
    ("journal.html", include_str!("../../../../../examples/journal.html")),
    ("newspaper.html", include_str!("../../../../../examples/newspaper.html")),
    (
        "combat-text.html",
        include_str!("../../../../../examples/combat-text.html"),
    ),
    (
        "achievements.html",
        include_str!("../../../../../examples/achievements.html"),
    ),
    (
        "leaderboard.html",
        include_str!("../../../../../examples/leaderboard.html"),
    ),
    ("squad.html", include_str!("../../../../../examples/squad.html")),
    ("loadout.html", include_str!("../../../../../examples/loadout.html")),
    ("settings.html", include_str!("../../../../../examples/settings.html")),
    ("players.html", include_str!("../../../../../examples/players.html")),
    ("headset.html", include_str!("../../../../../examples/headset.html")),
    (
        "splitscreen.html",
        include_str!("../../../../../examples/splitscreen.html"),
    ),
    ("menu.html", include_str!("../../../../../examples/menu.html")),
    (
        "touch-controls.html",
        include_str!("../../../../../examples/touch-controls.html"),
    ),
    ("carousels.html", include_str!("../../../../../examples/carousels.html")),
    ("gamepad.html", include_str!("../../../../../examples/gamepad.html")),
    ("anchors.html", include_str!("../../../../../examples/anchors.html")),
    ("music.html", include_str!("../../../../../examples/music.html")),
    ("dashboard.html", include_str!("../../../../../examples/dashboard.html")),
    (
        "grid-dashboard.html",
        include_str!("../../../../../examples/grid-dashboard.html"),
    ),
    ("effects.html", include_str!("../../../../../examples/effects.html")),
    ("radial.html", include_str!("../../../../../examples/radial.html")),
    (
        "goat-garden.html",
        include_str!("../../../../../examples/goat-garden.html"),
    ),
    ("glow.html", include_str!("../../../../../examples/glow.html")),
    ("blend.html", include_str!("../../../../../examples/blend.html")),
    (
        "flex-cards.html",
        include_str!("../../../../../examples/flex-cards.html"),
    ),
    (
        "text-showcase.html",
        include_str!("../../../../../examples/text-showcase.html"),
    ),
    (
        "text-styles.html",
        include_str!("../../../../../examples/text-styles.html"),
    ),
    (
        "decoration.html",
        include_str!("../../../../../examples/decoration.html"),
    ),
    (
        "transforms.html",
        include_str!("../../../../../examples/transforms.html"),
    ),
    ("cube-3d.html", include_str!("../../../../../examples/cube-3d.html")),
    ("cards-3d.html", include_str!("../../../../../examples/cards-3d.html")),
    ("animation.html", include_str!("../../../../../examples/animation.html")),
    ("property.html", include_str!("../../../../../examples/property.html")),
    ("stress.html", include_str!("../../../../../examples/stress.html")),
    ("clips.html", include_str!("../../../../../examples/clips.html")),
    (
        "corner-shapes.html",
        include_str!("../../../../../examples/corner-shapes.html"),
    ),
    (
        "backdrop-animation.html",
        include_str!("../../../../../examples/backdrop-animation.html"),
    ),
    ("text.html", include_str!("../../../../../examples/text.html")),
    ("text-fit.html", include_str!("../../../../../examples/text-fit.html")),
    (
        "directions.html",
        include_str!("../../../../../examples/directions.html"),
    ),
    ("loader.html", include_str!("../../../../../examples/loader.html")),
    ("controls.html", include_str!("../../../../../examples/controls.html")),
    ("input.html", include_str!("../../../../../examples/input.html")),
    ("drag.html", include_str!("../../../../../examples/drag.html")),
    ("inline.html", include_str!("../../../../../examples/inline.html")),
    ("gameplay.html", include_str!("../../../../../examples/gameplay.html")),
];

/// The Rust behind a page, as `(file name, source)`: the app that builds it, or the effects it names.
pub fn sources(name: &str) -> &'static [(&'static str, &'static str)] {
    match name {
        "im.rs" => &[("im_demo.rs", include_str!("../../../../../examples/rust/im_demo.rs"))],
        "widgets.rs" => &[(
            "widgets_demo.rs",
            include_str!("../../../../../examples/rust/widgets_demo.rs"),
        )],
        "both.rs" => &[(
            "menu_demo.rs",
            include_str!("../../../../../examples/rust/menu_demo.rs"),
        )],
        "editor.rs" => &[(
            "editor_demo.rs",
            include_str!("../../../../../examples/rust/editor_demo.rs"),
        )],
        "gallery.rs" => &[(
            "gallery_demo.rs",
            include_str!("../../../../../examples/rust/gallery_demo.rs"),
        )],
        "table.rs" => &[(
            "table_demo.rs",
            include_str!("../../../../../examples/rust/table_demo.rs"),
        )],
        "servers.rs" => &[(
            "servers_demo.rs",
            include_str!("../../../../../examples/rust/servers_demo.rs"),
        )],
        "hud.rs" => &[
            ("hud_demo.rs", include_str!("../../../../../examples/rust/hud_demo.rs")),
            ("hud_game.rs", include_str!("../../../../../examples/rust/hud_game.rs")),
            ("hud_menu.rs", include_str!("../../../../../examples/rust/hud_menu.rs")),
            (
                "hud_world.rs",
                include_str!("../../../../../examples/rust/hud_world.rs"),
            ),
            (
                "hud_world.wgsl",
                include_str!("../../../../../examples/rust/hud_world.wgsl"),
            ),
            ("hud.html", include_str!("../../../../../examples/hud.html")),
            ("hud.css", include_str!("../../../../../examples/hud.css")),
        ],
        "effects.html" => &[
            (
                "lightning.rs",
                include_str!("../../../../ruin-layout/src/fx/lightning.rs"),
            ),
            ("orbit.rs", include_str!("../../../../../examples/rust/orbit.rs")),
            ("sparkle.rs", include_str!("../../../../../examples/rust/sparkle.rs")),
            ("register.rs", REGISTER),
        ],
        "radial.html" => &[
            (
                "custom.rs",
                include_str!("../../../../ruin-layout/src/layout/custom.rs"),
            ),
            ("define.rs", DEFINE),
        ],
        "carousel-3d.html" => &[(
            "carousel_demo.rs",
            include_str!("../../../../../examples/rust/carousel_demo.rs"),
        )],
        "library.html" => &[(
            "library_demo.rs",
            include_str!("../../../../../examples/rust/library_demo.rs"),
        )],
        "combat-text.html" => &[(
            "combat_demo.rs",
            include_str!("../../../../../examples/rust/combat_demo.rs"),
        )],
        "controls.html" => &[(
            "controls_demo.rs",
            include_str!("../../../../../examples/rust/controls_demo.rs"),
        )],
        "radar.html" => &[(
            "radar_demo.rs",
            include_str!("../../../../../examples/rust/radar_demo.rs"),
        )],
        "touch-controls.html" => &[(
            "touch_demo.rs",
            include_str!("../../../../../examples/rust/touch_demo.rs"),
        )],
        "orbits.html" => &[(
            "orbits_demo.rs",
            include_str!("../../../../../examples/rust/orbits_demo.rs"),
        )],
        "city.html" => &[
            (
                "city_demo.rs",
                include_str!("../../../../../examples/rust/city_demo.rs"),
            ),
            (
                "city_demo/view.rs",
                include_str!("../../../../../examples/rust/city_demo/view.rs"),
            ),
            (
                "city_demo/tiles.rs",
                include_str!("../../../../../examples/rust/city_demo/tiles.rs"),
            ),
            (
                "city_demo/labels.rs",
                include_str!("../../../../../examples/rust/city_demo/labels.rs"),
            ),
            (
                "city_demo/nav.rs",
                include_str!("../../../../../examples/rust/city_demo/nav.rs"),
            ),
            (
                "city_demo/built.rs",
                include_str!("../../../../../examples/rust/city_demo/built.rs"),
            ),
            (
                "city_demo/land.rs",
                include_str!("../../../../../examples/rust/city_demo/land.rs"),
            ),
            (
                "city_demo/plan.rs",
                include_str!("../../../../../examples/rust/city_demo/plan.rs"),
            ),
            (
                "city_demo/regions.rs",
                include_str!("../../../../../examples/rust/city_demo/regions.rs"),
            ),
            (
                "city_demo/marks.rs",
                include_str!("../../../../../examples/rust/city_demo/marks.rs"),
            ),
            (
                "city_demo/roads.rs",
                include_str!("../../../../../examples/rust/city_demo/roads.rs"),
            ),
            (
                "city_demo/town.rs",
                include_str!("../../../../../examples/rust/city_demo/town.rs"),
            ),
            (
                "city_demo/trace.rs",
                include_str!("../../../../../examples/rust/city_demo/trace.rs"),
            ),
            (
                "city_demo/places.rs",
                include_str!("../../../../../examples/rust/city_demo/places.rs"),
            ),
            (
                "city_demo/hand.rs",
                include_str!("../../../../../examples/rust/city_demo/hand.rs"),
            ),
        ],
        "voxels.html" => &[(
            "voxels_demo.rs",
            include_str!("../../../../../examples/rust/voxels_demo.rs"),
        )],
        "loot.html" => &[
            (
                "loot_labels.rs",
                include_str!("../../../../../examples/rust/loot_labels.rs"),
            ),
            (
                "loot_demo.rs",
                include_str!("../../../../../examples/rust/loot_demo.rs"),
            ),
        ],
        "map.html" => &[
            ("map_demo.rs", include_str!("../../../../../examples/rust/map_demo.rs")),
            (
                "map_world.rs",
                include_str!("../../../../../examples/rust/map_world.rs"),
            ),
            (
                "map_paint.rs",
                include_str!("../../../../../examples/rust/map_paint.rs"),
            ),
        ],
        "visual-novel.html" => &[
            (
                "novel_demo.rs",
                include_str!("../../../../../examples/rust/novel_demo.rs"),
            ),
            (
                "novel_story.rs",
                include_str!("../../../../../examples/rust/novel_story.rs"),
            ),
        ],
        "molecule.html" => &[(
            "molecule_demo.rs",
            include_str!("../../../../../examples/rust/molecule_demo.rs"),
        )],
        "notebook.html" => &[
            (
                "notebook_demo.rs",
                include_str!("../../../../../examples/rust/notebook_demo.rs"),
            ),
            (
                "notebook_math.rs",
                include_str!("../../../../../examples/rust/notebook_math.rs"),
            ),
            (
                "notebook_plot.rs",
                include_str!("../../../../../examples/rust/notebook_plot.rs"),
            ),
        ],
        // The web playground runs a sample's JavaScript on the page's thread, as its gameplay.
        "gameplay.html" => &[("gameplay.js", include_str!("../../../../../examples/gameplay.js"))],
        _ => &[],
    }
}

/// How the playground registers its effects, shown with them.
const REGISTER: &str = r#"// An app registers each effect once, under the name pages use in CSS (`effect: orbit`), and gives the
// registry to its documents. The playground does this for every page:
let mut effects = Effects::new();
effects.register("lightning", Lightning::default());
effects.register("orbit", Orbit);
effects.register("sparkle", Sparkle);
doc.set_effects(effects);
"#;

/// How the playground defines its layouts, shown with them.
const DEFINE: &str = r#"// An app defines each layout once, under the name pages use in CSS (`display: layout(radial)`), and gives
// the set to its documents. The playground does this for every page:
let mut layouts = Layouts::new();
layouts.define("radial", Radial);
doc.set_layouts(layouts);
// A layout of your own implements `CustomLayout` (in custom.rs): it says which custom properties it reads,
// then measures and places the items it's given.
"#;

/// Which heading of the sample menu a page is under.
pub fn group(name: &str) -> &'static str {
    match name {
        "im.rs" | "widgets.rs" | "both.rs" | "editor.rs" | "gallery.rs" | "table.rs" | "hud.rs" | "servers.rs" => {
            "Built from Rust"
        }
        "title-screen.html"
        | "hero.html"
        | "carousel-3d.html"
        | "radar.html"
        | "library.html"
        | "heroes.html"
        | "character.html"
        | "store.html"
        | "map.html"
        | "journal.html"
        | "achievements.html"
        | "leaderboard.html"
        | "squad.html"
        | "loadout.html"
        | "settings.html"
        | "players.html"
        | "headset.html"
        | "menu.html"
        | "carousels.html"
        | "gamepad.html"
        | "touch-controls.html"
        | "anchors.html"
        | "city.html"
        | "controls.html"
        | "newspaper.html"
        | "combat-text.html"
        | "loot.html"
        | "visual-novel.html"
        | "voxels.html" => "Game screens",
        "music.html" | "dashboard.html" | "grid-dashboard.html" | "molecule.html" | "orbits.html" | "notebook.html" => {
            "App screens"
        }
        "effects.html" | "goat-garden.html" | "blend.html" | "corner-shapes.html" | "text-showcase.html" => "Effects",
        "radial.html" => "Layouts",
        "gameplay.html" => "Played from JavaScript",
        _ => "Pages",
    }
}

/// The document for page `name`: an empty [`Document::new`] for one built all from Rust, with no markup.
pub fn document(name: &str, html: &str) -> Document {
    if html.trim().is_empty() {
        Document::new()
    } else {
        Document::from_html(name, html)
    }
}

/// An app that builds a page's UI from Rust and runs with it, frame by frame.
pub trait App {
    /// Called every frame before the page's update, with the page's time in seconds: handles what the user did
    /// since the last frame, and builds or changes the UI.
    fn frame(&mut self, doc: &mut Document, time: f64);

    /// What the host measured the last frame to cost, in milliseconds: the app's frame and the page's update,
    /// then drawing it, and what the GPU took for the newest frame it timed, where the host times the GPU. Hosts
    /// with no clock in the app's reach call it (the web playground: WebAssembly has none in `std`); an app that
    /// shows its cost can take it, and the rest ignore it.
    #[allow(
        dead_code,
        reason = "the command's own hosts leave apps to their clock; the web build calls it"
    )]
    fn timing(&mut self, _update_ms: f64, _draw_ms: f64, _gpu_ms: Option<f64>) {}

    /// What draws the page's `canvas` elements, if the app draws any: a game's world under its HUD, say. A host
    /// that draws canvases asks once, after mounting the app, and calls it every frame; the app may change the
    /// page for it (drop a still backdrop the canvas now covers). Hosts that don't draw canvases never ask.
    fn canvases(&mut self, _doc: &mut Document) -> Option<Arc<dyn Canvases>> {
        None
    }
}

pub use ruin::gpu::{HostDraw, wgpu};
pub use ruin::paint::cpu::{HostSlot, Image};
use std::sync::Arc;

/// A page's canvases, drawn by an app as a game draws its own view: on the GPU in a pass of its own between
/// Ruin's, and on the CPU, where there's no GPU, as the same pixels. Natively, a host may draw it on a thread of
/// its own.
pub trait Canvases: wgpu::WasmNotSendSync {
    /// Draws `canvas.draw`'s canvas: into its target, inside its scissor, in passes recorded on `encoder`.
    fn draw(&self, canvas: &CanvasDraw<'_>, encoder: &mut wgpu::CommandEncoder);

    /// The same canvas drawn on the CPU, at the page's `time` and `scale` device pixels to a CSS pixel: an image
    /// the size of `slot`'s region, or `None` to leave what's under it.
    fn paint(&self, slot: &HostSlot, time: f64, scale: f32) -> Option<Image>;

    /// The GPU was lost: lets go of what was made on it, and returns whether [`Canvases::draw`] makes it anew.
    fn gpu_lost(&self) -> bool {
        false
    }
}

/// A canvas to draw on the GPU, with what to draw it with.
pub struct CanvasDraw<'a> {
    pub device: &'a wgpu::Device,
    pub queue: &'a wgpu::Queue,
    pub draw: &'a HostDraw<'a>,
    /// The page's time, in seconds.
    pub time: f64,
    /// Device pixels to a CSS pixel.
    pub scale: f32,
}

/// Mounts the app that goes with page `name` on `doc`, if it has one. Those with no markup take the whole page.
pub fn app(name: &str, doc: &mut Document) -> Option<Box<dyn App>> {
    match name {
        "im.rs" => Some(Box::new(im_demo::ImDemo::new(doc))),
        "widgets.rs" => Some(Box::new(widgets_demo::WidgetsDemo::new(doc))),
        "both.rs" => Some(Box::new(menu_demo::MenuDemo::new(doc))),
        "editor.rs" => Some(Box::new(editor_demo::EditorDemo::new(doc))),
        "gallery.rs" => Some(Box::new(gallery_demo::GalleryDemo::new(doc))),
        "table.rs" => Some(Box::new(table_demo::TableDemo::new(doc))),
        "hud.rs" => Some(Box::new(hud_demo::HudDemo::new(doc))),
        "servers.rs" => Some(Box::new(servers_demo::ServersDemo::new(doc))),
        "carousel-3d.html" => Some(Box::new(carousel_demo::CarouselDemo::new(doc))),
        "library.html" => Some(Box::new(library_demo::LibraryDemo::new(doc))),
        "radar.html" => Some(Box::new(radar_demo::RadarDemo::new(doc))),
        "combat-text.html" => Some(Box::new(combat_demo::CombatDemo::new(doc))),
        "controls.html" => Some(Box::new(controls_demo::ControlsDemo::new(doc))),
        "molecule.html" => Some(Box::new(molecule_demo::MoleculeDemo::new(doc))),
        "orbits.html" => Some(Box::new(orbits_demo::OrbitsDemo::new(doc))),
        "notebook.html" => Some(Box::new(notebook_demo::NotebookDemo::new(doc))),
        "city.html" => Some(Box::new(city_demo::CityDemo::new(doc))),
        "loot.html" => Some(Box::new(loot_demo::LootDemo::new(doc))),
        "map.html" => Some(Box::new(map_demo::MapDemo::new(doc))),
        "splitscreen.html" => Some(Box::new(splitscreen_demo::SplitscreenDemo::new(doc))),
        "touch-controls.html" => Some(Box::new(touch_demo::TouchDemo::new(doc))),
        "visual-novel.html" => Some(Box::new(novel_demo::NovelDemo::new(doc))),
        "voxels.html" => Some(Box::new(voxels_demo::VoxelsDemo::new(doc))),
        _ => None,
    }
}

/// Whether sample `name` comes with an [`app`].
pub fn has_app(name: &str) -> bool {
    matches!(
        name,
        "im.rs"
            | "widgets.rs"
            | "both.rs"
            | "editor.rs"
            | "gallery.rs"
            | "table.rs"
            | "hud.rs"
            | "servers.rs"
            | "carousel-3d.html"
            | "library.html"
            | "radar.html"
            | "combat-text.html"
            | "controls.html"
            | "molecule.html"
            | "orbits.html"
            | "notebook.html"
            | "city.html"
            | "loot.html"
            | "map.html"
            | "splitscreen.html"
            | "touch-controls.html"
            | "visual-novel.html"
            | "voxels.html"
    )
}

/// The name of the sample whose app ([`app`]) may drive `page`: the page's own, for a sample `built` from Rust,
/// or the file name of one of the repository's own `examples/*.html` (the radar, the hero carousel), which a small
/// app drives as it does in the playground.
pub fn app_name(page: &std::path::Path, built: bool) -> Option<String> {
    if built {
        return Some(page.to_string_lossy().into_owned());
    }
    let examples = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .canonicalize()
        .ok()?;
    let page = page.canonicalize().ok()?;
    (page.parent()? == examples).then(|| page.file_name()?.to_str().map(str::to_owned))?
}

/// Noto Sans Arabic and Noto Sans Hebrew (OFL: `crates/ruin/fonts/Noto-OFL.txt`), which every page the CLI
/// and the playground draw falls back to for the scripts the built-in Inter lacks, so they draw the same on every
/// machine and on the web, where installed fonts can't be read.
pub const FALLBACK_FONTS: &[(&str, &[u8])] = &[
    (
        "fonts/NotoSansArabic.ttf",
        include_bytes!("../../../fonts/NotoSansArabic.ttf"),
    ),
    (
        "fonts/NotoSansHebrew.ttf",
        include_bytes!("../../../fonts/NotoSansHebrew.ttf"),
    ),
];

/// [`FALLBACK_FONTS`], made once.
pub fn fallback_fonts() -> &'static [ruin::text::FallbackFont] {
    static FONTS: std::sync::OnceLock<Vec<ruin::text::FallbackFont>> = std::sync::OnceLock::new();
    FONTS.get_or_init(|| {
        FALLBACK_FONTS
            .iter()
            .map(|(_, data)| ruin::text::FallbackFont::new(data.to_vec()))
            .collect()
    })
}

/// Gives `doc` the [`fallback_fonts`].
pub fn add_fallback_fonts(doc: &mut Document) {
    for font in fallback_fonts() {
        doc.add_fallback_font(font);
    }
}

/// The effects the playground's pages can name in CSS: `effect: lightning`, `effect: orbit`, `effect: sparkle`.
pub fn effects() -> ruin::fx::effect::Effects {
    let mut effects = ruin::fx::effect::Effects::new();
    effects.register("lightning", ruin::fx::lightning::Lightning::default());
    effects.register("orbit", orbit::Orbit);
    effects.register("sparkle", sparkle::Sparkle);
    effects
}

/// The layouts the playground's pages can name in CSS: `display: layout(radial)`.
pub fn layouts() -> ruin::layout::custom::Layouts {
    let mut layouts = ruin::layout::custom::Layouts::new();
    layouts.define("radial", ruin::layout::custom::Radial);
    layouts
}

pub fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
