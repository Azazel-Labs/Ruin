//! A game editor built with immediate mode: a menu bar, a toolbar, the scene's hierarchy on the left, an
//! inspector on the right, the viewport between them, a log under them and a status bar. The panels are docked:
//! drag a tab onto another panel's middle to stack it there, or onto an edge to split it, and the bars between
//! them to share the room out (View → Reset layout puts them back). Pick a flavor (the look: dark editor, light editor, app, HUD...) from the toolbar or the View menu;
//! a flavor is one style sheet of tokens, swapped.
//!
//! The scene is plain Rust data. The hierarchy's arrow keys move through it, a right click on an entity opens its
//! menu, and the inspector's number fields drag sideways or take typing when clicked.
//!
//! The inspector's rows come from the scene's structs, by `#[derive(Inspect)]`: a field's type picks what edits it, its
//! doc comment is its tooltip, and an arrow puts back what isn't as `Default` has it. Drag the line between the names
//! and the values, search the rows, and right-click one for its menu.

use ruin::Document;
use ruin::components::icons;
use ruin::im::{
    Context, DockLayout, Flavor, Inspect, InspectOptions, Level, Prop, PropsView, Selected, TreeNode, Ui, set_flavor,
};

/// The demo's own styles: the viewport and what's drawn in it. Everything else is the components' theme.
const CSS: &str = "
.viewport {
  flex: 1;
  position: relative;
  overflow: hidden;
  background:
    repeating-linear-gradient(0deg, transparent 0 31px, var(--ru-line) 31px 32px),
    repeating-linear-gradient(90deg, transparent 0 31px, var(--ru-line) 31px 32px),
    var(--ru-field);
}
.viewport.nogrid { background: var(--ru-field); }
.entity {
  position: absolute;
  border: 1px solid var(--ru-line-strong);
  border-radius: var(--ru-radius-small);
  color: var(--ru-strong);
  font-size: var(--ru-font-small);
  padding: 2px 4px;
}
.entity.on { border-color: var(--ru-accent); box-shadow: 0 0 0 2px var(--ru-accent-soft); }
.entity.hidden { opacity: 0.35; }
/* A phone shows the scene smaller, all of it. */
@media (max-width: 600px) { .viewport { --zoom: 0.7; } }
@media (max-height: 480px) { .viewport { --zoom: 0.55; } }
@media (max-width: 400px) {
  .ru-toolbar > .ru-tool { flex-shrink: 0; white-space: nowrap; }
  .ru-toolbar > .ru-combo { flex: 1; width: 0; }
}
.gizmo { position: absolute; left: 8px; bottom: 8px; color: var(--ru-muted); font-size: var(--ru-font-small); }
";

/// The room the window has for panels.
#[derive(Clone, Copy, PartialEq)]
enum Room {
    Wide,
    /// A phone's, upright or on its side.
    Tall,
    Short,
}

impl Room {
    fn of(doc: &Document) -> Option<Room> {
        let (w, h) = doc.current()?.layout.size;
        Some(match () {
            _ if w <= 600.0 => Room::Tall,
            _ if h <= 480.0 => Room::Short,
            _ => Room::Wide,
        })
    }
}

/// Where the panels are docked at first: the hierarchy, viewport and inspector side by side over the log and stats,
/// or on a phone, the viewport with the rest in tabs beside or under it.
fn default_layout(room: Room) -> DockLayout {
    match room {
        Room::Wide => "v0.8(h0.18([Hierarchy],h0.6([Viewport],[Inspector])),[Log|Stats])",
        Room::Tall => "v0.5([Viewport],[Hierarchy|Inspector|Log|Stats])",
        Room::Short => "h0.5([Viewport],[Hierarchy|Inspector|Log|Stats])",
    }
    .parse()
    .expect("the editor's layout parses")
}

/// What an entity is: its icon in the hierarchy.
#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Group,
    Camera,
    Light,
    Mesh,
    Sound,
}

impl Shape {
    /// The hierarchy icon, an inline svg.
    fn icon(self) -> &'static str {
        match self {
            Shape::Group => icons::GROUP,
            Shape::Camera => icons::CAMERA,
            Shape::Light => icons::LIGHT,
            Shape::Mesh => icons::CUBE,
            Shape::Sound => icons::SOUND,
        }
    }

    /// The glyph drawn on the viewport.
    fn glyph(self) -> &'static str {
        match self {
            Shape::Group => "■",
            Shape::Camera => "●",
            Shape::Light => "☀",
            Shape::Mesh => "◆",
            Shape::Sound => "♪",
        }
    }
}

/// How an entity casts shadows: a picker in the inspector.
#[derive(Clone, Copy, PartialEq, Inspect)]
enum Shadows {
    Off,
    Hard,
    Soft,
}

#[derive(Clone, Copy, PartialEq, Inspect)]
enum Material {
    CrateWood,
    BrushedMetal,
    Cloth,
    Glass,
}

/// What a mesh looks like.
#[derive(Clone, PartialEq, Inspect)]
#[inspect(default)]
struct Look {
    material: Material,
    /// Multiplied with the material's color.
    #[inspect(color)]
    tint: [f32; 4],
    /// 0 is a mirror, 1 is chalk.
    #[inspect(range = 0.0..=1.0, slider)]
    roughness: f32,
    shadows: Shadows,
    /// Higher layers draw over lower ones.
    #[inspect(range = 0..=31)]
    layer: i32,
    /// Drawn over the material, the first at the bottom.
    decals: Vec<Decal>,
}

impl Default for Look {
    fn default() -> Look {
        Look {
            material: Material::CrateWood,
            tint: [1.0; 4],
            roughness: 0.6,
            shadows: Shadows::Soft,
            layer: 0,
            decals: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq, Inspect)]
struct Decal {
    #[inspect(summary)]
    image: String,
    #[inspect(range = 0.0..=1.0, slider)]
    opacity: f32,
    offset: [f32; 2],
}

impl Default for Decal {
    fn default() -> Decal {
        Decal {
            image: "scratches.png".into(),
            opacity: 1.0,
            offset: [0.0; 2],
        }
    }
}

#[derive(Clone, PartialEq, Inspect)]
#[inspect(default)]
struct Light {
    /// How bright it is, in thousands of lux.
    #[inspect(range = 0.0..=120.0, slider, decimals = 1)]
    intensity: f32,
    #[inspect(color)]
    color: [f32; 3],
    /// In kelvin, and only used while it's checked: lower is warmer.
    #[inspect(when = use_temperature, range = 1000.0..=12000.0, speed = 20.0, decimals = 0)]
    temperature: f32,
    use_temperature: bool,
    #[inspect(group = "Shadows")]
    shadows: Shadows,
    /// Raise it when surfaces shadow themselves in stripes.
    #[inspect(group = "Shadows", name = "Bias", range = 0.0..=1.0, speed = 0.001)]
    shadow_bias: f32,
    #[inspect(group = "Shadows", range = 1..=8)]
    cascades: i32,
}

impl Default for Light {
    fn default() -> Light {
        Light {
            intensity: 75.0,
            color: [1.0, 0.95, 0.85],
            temperature: 5600.0,
            use_temperature: false,
            shadows: Shadows::Soft,
            shadow_bias: 0.05,
            cascades: 4,
        }
    }
}

#[derive(Clone, PartialEq, Inspect)]
#[inspect(default)]
struct Body {
    /// In kilograms. Unchecked, it's worked out from the size.
    #[inspect(when = own_mass, name = "Mass", range = 0.0..=1000.0, speed = 0.5, decimals = 1)]
    mass: f32,
    own_mass: bool,
    #[inspect(range = 0.0..=1.0, slider)]
    friction: f32,
    #[inspect(range = 0.0..=1.0, slider)]
    bounce: f32,
    #[inspect(group = "Advanced", closed)]
    gravity: bool,
    /// How far it may move in one step before it's checked for what it passed through.
    #[inspect(group = "Advanced", range = 0.0..=10.0)]
    max_step: f32,
}

impl Default for Body {
    fn default() -> Body {
        Body {
            mass: 20.0,
            own_mass: false,
            friction: 0.5,
            bounce: 0.1,
            gravity: true,
            max_step: 0.5,
        }
    }
}

#[derive(Clone)]
struct Entity {
    name: String,
    shape: Shape,
    parent: Option<usize>,
    position: [f32; 3],
    rotation: [f32; 3],
    scale: [f32; 3],
    visible: bool,
    look: Look,
    light: Light,
    body: Body,
    tags: Vec<String>,
}

/// The tools of the toolbar.
#[derive(Clone, Copy, PartialEq)]
enum Tool {
    Move,
    Rotate,
    Scale,
}

pub struct EditorDemo {
    im: Context,
    ed: Editor,
}

/// What the editor shows and edits.
struct Editor {
    flavor: Flavor,
    scene: Vec<Entity>,
    selected: Option<usize>,
    filter: String,
    /// Where the inspector's divider is, and what its rows are searched for.
    props: PropsView,
    tool: Tool,
    playing: bool,
    grid: bool,
    snap: bool,
    layout: DockLayout,
    /// The room the layout was made for.
    room: Room,
    log: Vec<(Level, String)>,
    frames: u64,
    last: f64,
}

const FLAVORS: &[(Flavor, &str)] = &[
    (Flavor::Editor, "Editor"),
    (Flavor::EditorLight, "Editor light"),
    (Flavor::App, "App"),
    (Flavor::AppDark, "App dark"),
    (Flavor::Hud, "HUD"),
    (Flavor::Base, "Base"),
];

impl EditorDemo {
    /// Takes over the page: an empty [`Document::new`] is all it needs.
    pub fn new(doc: &mut Document) -> EditorDemo {
        let im = Context::new(doc);
        doc.set_stylesheet("editor-demo", CSS);
        let flavor = Flavor::Editor;
        set_flavor(doc, flavor);
        let entity = |name: &str, shape, parent, position| Entity {
            name: name.into(),
            shape,
            parent,
            position,
            rotation: [0.0; 3],
            scale: [1.0; 3],
            visible: true,
            look: Look::default(),
            light: Light::default(),
            body: Body::default(),
            tags: Vec::new(),
        };
        let mut scene = vec![
            entity("World", Shape::Group, None, [0.0; 3]),
            entity("Main camera", Shape::Camera, Some(0), [40.0, 30.0, -10.0]),
            entity("Sun", Shape::Light, Some(0), [260.0, 24.0, 50.0]),
            entity("Player", Shape::Group, Some(0), [120.0, 160.0, 0.0]),
            entity("Body", Shape::Mesh, Some(3), [130.0, 190.0, 0.0]),
            entity("Footsteps", Shape::Sound, Some(3), [170.0, 230.0, 0.0]),
            entity("Crates", Shape::Group, None, [0.0; 3]),
            entity("Crate A", Shape::Mesh, Some(6), [300.0, 200.0, 0.0]),
            entity("Crate B", Shape::Mesh, Some(6), [360.0, 260.0, 0.0]),
        ];
        scene[2].rotation = [-42.0, 30.0, 0.0];
        scene[2].light.use_temperature = true;
        scene[2].light.temperature = 4800.0;
        scene[8].look.tint = [1.0, 0.72, 0.4, 1.0];
        scene[8].look.decals = vec![
            Decal::default(),
            Decal {
                image: "fragile.png".into(),
                opacity: 0.8,
                offset: [0.2, 0.1],
            },
        ];
        scene[8].tags = vec!["breakable".into(), "loot".into()];
        let log = vec![
            (Level::Info, "Editor started.".to_string()),
            (Level::Info, "Scene \"Courtyard\" loaded: 9 entities.".to_string()),
            (Level::Warn, "Crate B has no collider.".to_string()),
            (Level::Debug, "Shaders compiled in 41 ms.".to_string()),
        ];
        let ed = Editor {
            flavor,
            scene,
            selected: Some(8),
            filter: String::new(),
            props: PropsView::default(),
            tool: Tool::Move,
            playing: false,
            grid: true,
            snap: false,
            layout: default_layout(Room::Wide),
            room: Room::Wide,
            log,
            frames: 0,
            last: 0.0,
        };
        EditorDemo { im, ed }
    }

    /// Builds the frame: called once per frame, before the page's update.
    pub fn frame(&mut self, doc: &mut Document, time: f64) {
        let ed = &mut self.ed;
        ed.frames += 1;
        let dt = (time - ed.last).clamp(0.0, 0.1) as f32;
        ed.last = time;
        if ed.playing
            && let Some(player) = ed.scene.iter_mut().find(|e| e.name == "Player")
        {
            // Playing moves the player around the courtyard.
            let t = time as f32;
            player.position[0] = 160.0 + (t * 0.9).cos() * 90.0;
            player.position[1] = 150.0 + (t * 0.9).sin() * 50.0;
            player.rotation[1] = (player.rotation[1] + dt * 90.0) % 360.0;
        }
        // Turned on its side, a phone docks the panels anew, unless the user has moved them.
        if let Some(room) = Room::of(doc)
            && room != ed.room
        {
            if ed.layout == default_layout(ed.room) {
                ed.layout = default_layout(room);
            }
            ed.room = room;
        }
        let flavor = ed.flavor;
        self.im.frame(doc, |ui| self.ed.build(ui));
        if self.ed.flavor != flavor {
            set_flavor(doc, self.ed.flavor);
        }
    }
}

impl Editor {
    fn build(&mut self, ui: &mut Ui<'_>) {
        ui.app(|ui| {
            self.menus(ui);
            self.toolbar(ui);
            let mut layout = std::mem::take(&mut self.layout);
            ui.dock("editor", &mut layout, |ui, panel| match panel {
                "Hierarchy" => self.hierarchy(ui),
                "Viewport" => self.viewport(ui),
                "Inspector" => self.inspector(ui),
                "Log" => ui.log("log", &self.log, |(level, text)| (*level, text.as_str())),
                _ => self.stats(ui),
            });
            self.layout = layout;
            ui.status_bar(|ui| {
                let state = if self.playing { "Playing" } else { "Editing" };
                ui.text(format_args!("{state} · {} entities", self.scene.len()));
                let name = self.selected.map_or("nothing", |i| self.scene[i].name.as_str());
                ui.text(format_args!("Selected: {name}"));
                ui.text(format_args!("Flavor: {}", self.flavor.name()));
            });
        });
    }

    fn menus(&mut self, ui: &mut Ui<'_>) {
        ui.menu_bar(|ui| {
            ui.menu("File", |ui| {
                if ui.menu_item("New scene", "Ctrl+N").clicked() {
                    self.say(Level::Info, "A new scene is a demo away.");
                }
                ui.menu_item("Open…", "Ctrl+O");
                ui.menu("Open recent", |ui| {
                    for name in ["Courtyard", "Dungeon", "Title screen"] {
                        if ui.menu_item(name, "").clicked() {
                            self.say(Level::Info, &format!("Opened \"{name}\"."));
                        }
                    }
                });
                ui.separator();
                if ui.menu_item("Save", "Ctrl+S").clicked() {
                    self.say(Level::Info, "Scene saved.");
                }
            });
            ui.menu("Edit", |ui| {
                ui.menu_item("Undo", "Ctrl+Z");
                ui.menu_item("Redo", "Ctrl+Y");
                ui.separator();
                if ui.menu_item("Duplicate", "Ctrl+D").clicked() {
                    self.duplicate();
                }
                if ui.menu_item("Delete", "Del").clicked() {
                    self.delete();
                }
            });
            ui.menu("View", |ui| {
                ui.menu_check("Grid", "G", &mut self.grid);
                ui.menu_check("Snap to grid", "", &mut self.snap);
                if ui.menu_item("Reset layout", "").clicked() {
                    self.layout = default_layout(self.room);
                }
                ui.menu("Flavor", |ui| {
                    for &(flavor, name) in FLAVORS {
                        let mut on = self.flavor == flavor;
                        if ui.menu_check(name, "", &mut on).clicked() {
                            self.flavor = flavor;
                        }
                    }
                });
            });
            ui.menu("Help", |ui| {
                if ui.menu_item("About", "").clicked() {
                    self.say(Level::Info, "Ruin editor demo: immediate-mode tool controls.");
                }
            });
        });
    }

    fn toolbar(&mut self, ui: &mut Ui<'_>) {
        ui.toolbar(|ui| {
            for (tool, icon, name) in [
                (Tool::Move, icons::MOVE, "Move"),
                (Tool::Rotate, icons::ROTATE, "Rotate"),
                (Tool::Scale, icons::SCALE, "Scale"),
            ] {
                let r = ui
                    .icon(icon)
                    .tool(&format!("##{name}"), Selected::when(self.tool == tool));
                if r.clicked() {
                    self.tool = tool;
                }
                ui.tooltip(&r, name);
            }
            ui.tool_separator();
            let play = ui
                .icon(if self.playing { icons::STOP } else { icons::PLAY })
                .tool("##play", Selected::when(self.playing));
            if play.clicked() {
                self.playing = !self.playing;
                self.say(Level::Info, if self.playing { "Play." } else { "Stopped." });
            }
            ui.tooltip(&play, if self.playing { "Stop" } else { "Play" });
            ui.tool_separator();
            ui.combo_enum("Flavor", &mut self.flavor, FLAVORS);
        });
    }

    fn hierarchy(&mut self, ui: &mut Ui<'_>) {
        ui.search("Filter", &mut self.filter);
        ui.tree_view("scene", |ui| {
            for i in 0..self.scene.len() {
                if self.scene[i].parent.is_none() {
                    self.entity_row(ui, i);
                }
            }
        });
    }

    /// Entity `i`'s row in the hierarchy, and its children's under it. With a filter, the rows that match and
    /// those holding them.
    fn entity_row(&mut self, ui: &mut Ui<'_>, i: usize) {
        if !self.filter.is_empty() && !self.matches(i) {
            return;
        }
        let kids: Vec<usize> = (0..self.scene.len())
            .filter(|&k| self.scene[k].parent == Some(i))
            .collect();
        let e = &self.scene[i];
        ui.default_open().icon(e.shape.icon());
        let r = ui.tree_item(
            &format!("{}###{i}", e.name),
            Selected::when(self.selected == Some(i)),
            TreeNode::when(kids.is_empty()),
            |ui| {
                for &k in &kids {
                    self.entity_row(ui, k);
                }
            },
        );
        if r.clicked() {
            self.selected = Some(i);
        }
        ui.context_menu(r.node(), |ui| {
            if ui.menu_item("Select", "").clicked() {
                self.selected = Some(i);
            }
            if ui.menu_item("Duplicate", "Ctrl+D").clicked() {
                self.selected = Some(i);
                self.duplicate();
            }
            let mut visible = self.scene[i].visible;
            if ui.menu_check("Visible", "", &mut visible).clicked() {
                self.scene[i].visible = visible;
            }
        });
    }

    /// Whether entity `i` or one under it has the filter in its name.
    fn matches(&self, i: usize) -> bool {
        let needle = self.filter.to_lowercase();
        self.scene[i].name.to_lowercase().contains(&needle)
            || (0..self.scene.len()).any(|k| self.scene[k].parent == Some(i) && self.matches(k))
    }

    fn viewport(&mut self, ui: &mut Ui<'_>) {
        let mut markup = String::new();
        for (i, e) in self.scene.iter().enumerate() {
            if e.shape == Shape::Group {
                continue;
            }
            let on = if self.selected == Some(i) { " on" } else { "" };
            let hidden = if e.visible { "" } else { " hidden" };
            let [x, y, _] = e.position;
            markup.push_str(&format!(
                r#"<div class="entity{on}{hidden}" style="left: calc({x:.0}px * var(--zoom, 1)); top: calc({y:.0}px * var(--zoom, 1)); transform: rotate({:.0}deg)">{} {}</div>"#,
                e.rotation[1],
                e.shape.glyph(),
                escape(&e.name)
            ));
        }
        let tool = match self.tool {
            Tool::Move => "Move",
            Tool::Rotate => "Rotate",
            Tool::Scale => "Scale",
        };
        markup.push_str(&format!(
            r#"<div class="gizmo">{tool} · {} fps</div>"#,
            if self.playing { 60 } else { 0 }
        ));
        ui.class(if self.grid { "viewport" } else { "viewport nogrid" })
            .html(&markup);
    }

    fn inspector(&mut self, ui: &mut Ui<'_>) {
        let Some(i) = self.selected else {
            ui.text("Nothing selected.");
            return;
        };
        let options = InspectOptions::default();
        let step = if self.snap {
            options.clone().speed(1.0).decimals(0)
        } else {
            options.clone().speed(0.5).decimals(1)
        };
        let mut said = None;
        let e = &mut self.scene[i];
        ui.props_bar(&mut self.props);
        ui.scope(i, |ui| {
            ui.props_with(&mut self.props, |ui| {
                ui.inspect("Name", &mut e.name);
                ui.inspect("Visible", &mut e.visible);
                ui.inspect(Prop::new("Tags").tip("Words scripts find it by"), &mut e.tags);
                ui.prop_group("Transform", |ui| {
                    ui.inspect_or("Position", &mut e.position, &[0.0; 3], &step);
                    ui.inspect_or("Rotation", &mut e.rotation, &[0.0; 3], &step);
                    ui.inspect_or("Scale", &mut e.scale, &[1.0; 3], &options.clone().range(0.0, 100.0));
                    // A row with no name takes the whole width.
                    ui.prop_wide(|ui| {
                        if ui.button("Drop to floor").clicked() {
                            e.position[2] = 0.0;
                            said = Some(format!("{} is on the floor.", e.name));
                        }
                        if ui.button("Face camera").clicked() {
                            e.rotation = [0.0, 180.0, 0.0];
                        }
                    });
                });
                match e.shape {
                    Shape::Light => {
                        ui.prop_group("Light", |ui| ui.inspect_rows(&mut e.light));
                    }
                    Shape::Mesh => {
                        ui.prop_group("Rendering", |ui| ui.inspect_rows(&mut e.look));
                        ui.prop_group("Physics", |ui| ui.inspect_rows(&mut e.body));
                    }
                    _ => {}
                }
            });
        });
        if let Some(said) = said {
            self.say(Level::Info, &said);
        }
    }

    fn stats(&mut self, ui: &mut Ui<'_>) {
        ui.props(|ui| {
            ui.prop("Frames", |ui| ui.text(self.frames));
            ui.prop("Entities", |ui| ui.text(self.scene.len()));
            ui.prop("Log lines", |ui| ui.text(self.log.len()));
        });
    }

    fn say(&mut self, level: Level, text: &str) {
        self.log.push((level, text.to_string()));
    }

    fn duplicate(&mut self) {
        let Some(i) = self.selected else { return };
        let e = &self.scene[i];
        let mut copy = e.clone();
        copy.name = format!("{} copy", e.name);
        copy.position[0] += 20.0;
        copy.position[1] += 20.0;
        self.say(Level::Info, &format!("Duplicated {}.", e.name));
        self.scene.push(copy);
        self.selected = Some(self.scene.len() - 1);
    }

    fn delete(&mut self) {
        let Some(i) = self.selected else { return };
        if self.scene.iter().any(|e| e.parent == Some(i)) {
            self.say(Level::Error, "An entity with children can't be deleted in this demo.");
            return;
        }
        let gone = self.scene.remove(i);
        for e in &mut self.scene {
            e.parent = e.parent.map(|p| if p > i { p - 1 } else { p });
        }
        self.selected = None;
        self.say(Level::Warn, &format!("Deleted {}.", gone.name));
    }
}

/// `text` safe to put in markup.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;")
}

impl super::App for EditorDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        EditorDemo::frame(self, doc, time);
    }
}
