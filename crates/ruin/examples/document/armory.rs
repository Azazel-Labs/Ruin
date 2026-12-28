//! An armory in a game: weapons that come in, are sorted, filtered and sold, and open into a screen of their own, with no
//! animation in the code. It changes the page at once; `armory.css` says how the change is shown, in four ways:
//! `@starting-style` for what comes in, `@-ruin-exit-style` for what goes, `transition: -ruin-layout` for what's laid out elsewhere,
//! and a view transition for one screen becoming another.
//!
//! `cargo run -p ruin --release --example armory [dir] [frames a second]` plays it with a script and writes every
//! frame to `dir` as a PNG (`armory` by default, at 30).

use std::fmt::Write;
use std::path::Path;

use ruin::document::{Document, Image, NodeId, Viewport};

struct Weapon {
    name: &'static str,
    power: u32,
    common: bool,
    colors: [&'static str; 2],
    /// Its shape, in a 100 by 100 box.
    shape: &'static str,
    about: &'static str,
}

const SWORD: &str = "M46 8 L54 8 L56 62 L70 62 L70 69 L54 69 L54 88 L46 88 L46 69 L30 69 L30 62 L44 62 Z";
const AXE: &str = "M46 12 L54 12 L54 18 Q74 12 84 30 Q80 50 54 46 L54 90 L46 90 L46 46 Q20 50 16 30 Q26 12 46 18 Z";
const BOW: &str = "M34 8 Q84 50 34 92 L30 88 Q70 50 30 12 Z M31 14 L34 14 L34 86 L31 86 Z M10 48 L78 48 L78 43 L90 50 L78 57 L78 52 L10 52 Z";
const STAFF: &str = "M46 40 L54 40 L54 94 L46 94 Z M50 6 L68 22 L50 40 L32 22 Z";

const WEAPONS: [Weapon; 8] = [
    weapon(
        "Dawnbreaker",
        88,
        false,
        ["#e8a33d", "#8c2f1b"],
        SWORD,
        "Forged on the longest night. Its edge is warm to the touch.",
    ),
    weapon(
        "Woodcutter",
        24,
        true,
        ["#6f7f8f", "#39434f"],
        AXE,
        "It has seen more pines than battles.",
    ),
    weapon(
        "Galewing",
        71,
        false,
        ["#3fb6a8", "#175a6b"],
        BOW,
        "Its arrows bend around the wind, or it bends for them.",
    ),
    weapon(
        "Hedge Staff",
        31,
        true,
        ["#7c8a62", "#3f4a30"],
        STAFF,
        "Still has leaves on it.",
    ),
    weapon(
        "Militia Sword",
        38,
        true,
        ["#7d8797", "#3d4654"],
        SWORD,
        "One of nine thousand.",
    ),
    weapon(
        "Stormcaller",
        95,
        false,
        ["#7a6bf0", "#2c2370"],
        STAFF,
        "Hold it by the middle. Nobody holds it by the end twice.",
    ),
    weapon(
        "Ashen Maul",
        64,
        false,
        ["#c2556d", "#4c1a35"],
        AXE,
        "What it breaks stays warm for a day.",
    ),
    weapon("Short Bow", 19, true, ["#8d7a63", "#4a3d30"], BOW, "Good for rabbits."),
];

const fn weapon(
    name: &'static str,
    power: u32,
    common: bool,
    colors: [&'static str; 2],
    shape: &'static str,
    about: &'static str,
) -> Weapon {
    Weapon {
        name,
        power,
        common,
        colors,
        shape,
        about,
    }
}

impl Weapon {
    /// Its picture and name, which both screens show: under one name each, so they travel between the two.
    fn art(&self, k: usize) -> String {
        let [a, b] = self.colors;
        format!(
            "<div class=\"art\" style=\"--a: {a}; --b: {b}; --art: art-{k}\"><svg viewBox=\"0 0 100 100\">\
             <path d=\"{}\" fill=\"rgb(255 255 255 / 0.88)\"/></svg></div>",
            self.shape
        )
    }

    fn title(&self, k: usize) -> String {
        format!("<h2 class=\"name\" style=\"--name: name-{k}\">{}</h2>", self.name)
    }
}

fn page() -> String {
    let mut cards = String::new();
    for (k, w) in WEAPONS.iter().enumerate() {
        let _ = write!(
            cards,
            "<div class=\"card{}\" id=\"card-{k}\" style=\"--i: {k}\">{}{}<div class=\"power\">Power {}</div></div>",
            if w.common { " common" } else { "" },
            w.art(k),
            w.title(k),
            w.power
        );
    }
    format!(
        "<!doctype html><html><head><title>Armory</title><style>{}</style></head><body>\
         <div class=\"screen\" id=\"list\"><header><h1>Armory</h1><span class=\"pill\" id=\"sort\">By power</span>\
         <span class=\"pill\" id=\"rare\">Rare only</span></header><div class=\"grid\" id=\"grid\">{cards}</div></div>\
         <div class=\"screen\" id=\"detail\"></div></body></html>",
        include_str!("armory.css")
    )
}

struct Armory {
    doc: Document,
    /// The weapons there are, as they came.
    has: Vec<usize>,
    toast: Option<NodeId>,
}

impl Armory {
    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).expect("an element of the page")
    }

    fn sort(&mut self, by_power: bool) {
        let mut order = self.has.clone();
        if by_power {
            order.sort_by_key(|&k| std::cmp::Reverse(WEAPONS[k].power));
        }
        let (grid, pill) = (self.id("grid"), self.id("sort"));
        self.doc.set_class(pill, "on", by_power);
        for k in order {
            let card = self.id(&format!("card-{k}"));
            self.doc.move_node(card, grid, None).expect("a card moves in its grid");
        }
    }

    fn rare_only(&mut self, on: bool) {
        let (grid, pill) = (self.id("grid"), self.id("rare"));
        self.doc.set_class(grid, "common-off", on);
        self.doc.set_class(pill, "on", on);
    }

    /// Opens weapon `k`'s screen, or goes back to the list.
    fn open(&mut self, weapon: Option<usize>) {
        self.doc
            .start_view_transition(&[if weapon.is_some() { "into" } else { "back" }]);
        let (body, detail) = (self.doc.body().expect("a body"), self.id("detail"));
        self.doc.set_class(body, "one", weapon.is_some());
        let Some(k) = weapon else { return };
        let w = &WEAPONS[k];
        let html = format!(
            "{}<div class=\"side\">{}<p>{}</p><div class=\"stat\">Power<div class=\"bar\"><i style=\"--v: {}%\"></i></div>\
             </div><div class=\"stat\">Speed<div class=\"bar\"><i style=\"--v: {}%\"></i></div></div>\
             <div class=\"go\">Equip</div></div>",
            w.art(k),
            w.title(k),
            w.about,
            w.power,
            110 - w.power
        );
        let old: Vec<NodeId> = self.doc.tree().children(detail).collect();
        for n in old {
            self.doc.remove(n).expect("the last weapon's screen");
        }
        self.doc.insert_html(detail, None, &html).expect("the screen's markup");
    }

    fn equip(&mut self, k: usize) {
        self.say(&format!("{} equipped", WEAPONS[k].name));
    }

    /// Takes weapon `k` out of the list. It's gone when this returns: what's seen going is a picture of it.
    fn sell(&mut self, k: usize) {
        self.has.retain(|&w| w != k);
        let card = self.id(&format!("card-{k}"));
        self.doc.remove(card).expect("a card to sell");
        self.say(&format!("{} sold", WEAPONS[k].name));
    }

    fn say(&mut self, what: &str) {
        self.hush();
        let body = self.doc.body().expect("a body");
        let html = format!("<div class=\"toast\">{what}</div>");
        let toast = self.doc.insert_html(body, None, &html).expect("the toast's markup");
        self.toast = toast.first().copied();
    }

    fn hush(&mut self) {
        if let Some(toast) = self.toast.take() {
            self.doc.remove(toast).expect("the toast");
        }
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(args.next().unwrap_or_else(|| "armory".into()));
    let fps: u32 = args.next().and_then(|n| n.parse().ok()).unwrap_or(30);
    std::fs::create_dir_all(&dir).expect("create the folder");
    let viewport = Viewport {
        width: 960.0,
        height: 540.0,
        auto_height: false,
    };
    let mut app = Armory {
        doc: Document::from_html("armory.html", &page()),
        has: (0..WEAPONS.len()).collect(),
        toast: None,
    };
    let diagnostics = app.doc.diagnostics();
    assert!(diagnostics.is_empty(), "{}", app.doc.render_diagnostics(&diagnostics));

    // What the player does, and when. The last but one interrupts the one before it halfway.
    type Step = (f64, fn(&mut Armory));
    let script: [Step; 13] = [
        (1.3, |a| a.sort(true)),
        (2.4, |a| a.rare_only(true)),
        (3.7, |a| a.rare_only(false)),
        (5.0, |a| a.sell(6)),
        (5.8, |a| a.sell(3)),
        (6.9, |a| a.hush()),
        (7.6, |a| a.open(Some(5))),
        (8.7, |a| a.equip(5)),
        (9.9, |a| a.hush()),
        (10.6, |a| a.open(None)),
        (11.7, |a| a.open(Some(0))),
        (11.95, |a| a.open(None)),
        (12.8, |a| a.sort(false)),
    ];
    let mut steps = script.into_iter().peekable();
    let frames = (13.8 * f64::from(fps)) as u32;
    for i in 0..frames {
        let time = f64::from(i) / f64::from(fps);
        app.doc.set_time(time);
        while let Some((_, step)) = steps.next_if(|s| s.0 <= time) {
            step(&mut app);
        }
        app.doc.update(viewport);
        let frame = app.doc.current().expect("a frame").clone();
        let image = app.doc.render(&frame, 1.0);
        write_png(&dir.join(format!("{i:05}.png")), &image);
    }
    println!("wrote {frames} frames to {}", dir.display());
}

fn write_png(path: &Path, image: &Image) {
    let file = std::fs::File::create(path).expect("create the png");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().expect("png header");
    writer.write_image_data(&image.pixels).expect("png data");
}
