//! The last six views of examples/visualizers.html: many points, amounts and land, as people who study them draw them.
//!
//! What takes a while to work out, the shells round a cloud and the lit land, is made once, in [`Charts::new`], and drawn each frame.

use std::sync::Arc;

use ruin::view3d::math::{add, along};
use ruin::view3d::show::{ColorScale, Cover, Rulers, Shells, Spread, Stream, Terrain, Towers};
use ruin::view3d::{Camera, Color, Draw3d, Mesh, Model3d, Px, Stroke, Transform, Vec3, World};

const INK: u32 = 0xe8edf5;
const DIM: u32 = 0x8b97a8;
const BLUE: u32 = 0x5aa9ff;
const GOLD: u32 = 0xffc857;
const SLATE: u32 = 0x56647a;
const DARK: u32 = 0x434f61;

fn hex(c: u32) -> Color {
    Color::from_hex(c)
}

/// How many views are here.
pub const VIEWS: usize = 6;
/// The box with rulers, and the land.
const RULERS: usize = 3;
const LAND: usize = 4;

/// Whether view `view` has the ground's grid under it. The land is ground, and a box has lines of its own.
pub fn on_ground(view: usize) -> bool {
    view != RULERS && view != LAND
}

/// Numbers that look random and are the same each time.
struct Dice(u32);

impl Dice {
    /// From 0 to 1, each as likely.
    fn even(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }

    /// Round 0, mostly within 1 of it: what many small chances add up to.
    fn near(&mut self) -> f32 {
        (-2.0 * self.even().max(1e-6).ln()).sqrt() * (std::f32::consts::TAU * self.even()).cos()
    }

    /// A place round `middle`, mostly within `wide` of it each way.
    fn place(&mut self, middle: Vec3, wide: Vec3) -> Vec3 {
        [0, 1, 2].map(|k| middle[k] + wide[k] * self.near())
    }
}

/// What the views show.
pub struct Charts {
    falls: Vec<Vec3>,
    shells: Shells,
    where_most: ColorScale,
    /// Each gun's hits, how they spread, and in what color.
    guns: [(Vec<Vec3>, Spread, u32, &'static str); 2],
    pillar: Arc<Mesh>,
    pub wind: ColorScale,
    streams: Vec<Arc<Mesh>>,
    /// Three amounts for each weapon, and the box they're in.
    weapons: Vec<Vec3>,
    rulers: Rulers<'static>,
    pub damage: ColorScale,
    land: Model3d,
    visits: Towers,
}

/// The wind round a pillar at the middle, some of it going up behind.
fn wind([x, _, z]: Vec3) -> Vec3 {
    let near = (x * x + z * z).max(0.3);
    let k = 0.56 / (near * near);
    let lift = 0.35 * (-z * z * 1.2).exp() * (x * 1.2).clamp(0.0, 1.0);
    [1.0 - k * (x * x - z * z), lift, -2.0 * k * x * z]
}

/// How high the land is: hills on hills, and lower toward its edges.
fn land(x: f32, z: f32) -> f32 {
    let (mut high, mut size, mut fine) = (0.0, 0.62, 0.75);
    for i in 0..5 {
        let k = i as f32 * 1.7;
        let (a, b) = (
            x * fine + k + 0.6 * (z * fine * 0.8).sin(),
            z * fine * 1.1 + k * 0.6 + 0.5 * (x * fine * 0.7).cos(),
        );
        high += size * a.sin() * b.cos();
        size *= 0.42;
        fine *= 2.05;
    }
    let out = (x * x / 9.5 + z * z / 6.0).sqrt();
    (0.75 + 1.05 * high - 0.9 * (out - 0.55).max(0.0)).max(-0.4)
}

impl Charts {
    pub fn new() -> Charts {
        let mut dice = Dice(11);
        let mut falls = Vec::new();
        for (middle, wide, many) in [
            ([-0.6, 0.85, 0.2], [0.75, 0.3, 0.4], 150),
            ([0.75, 0.8, -0.6], [0.35, 0.3, 0.55], 90),
            ([-2.0, 0.7, 1.2], [0.3, 0.25, 0.3], 45),
        ] {
            falls.extend((0..many).map(|_| {
                let at = dice.place(middle, wide);
                [at[0], at[1].max(0.15), at[2]]
            }));
        }
        let shells = Shells::new(&falls, &[0.3, 0.6, 0.9]);

        // The rifle's hits scatter along the way it kicks, and the shotgun's all round.
        let gun = |dice: &mut Dice, middle: Vec3, lean: f32, wide: Vec3| -> Vec<Vec3> {
            let tilt = Transform::translate(middle).rotate([0.0, 0.0, 1.0], lean);
            (0..170).map(|_| tilt.put(dice.place([0.0; 3], wide))).collect()
        };
        let guns = [
            ([-1.55, 1.35, 0.0], 15.0, [0.62, 0.22, 0.22], BLUE, "rifle"),
            ([1.6, 1.15, 0.2], 0.0, [0.34, 0.36, 0.34], GOLD, "shotgun"),
        ]
        .map(|(middle, lean, wide, color, name)| {
            let hits = gun(&mut dice, middle, lean, wide);
            let spread = Spread::of(&hits).expect("many hits");
            (hits, spread, color, name)
        });

        let speeds = ColorScale::lines([0.0, 2.0]);
        let space = [[-3.6, 0.0, -2.6], [3.6, 3.4, 2.6]];
        let starts = [0.45, 1.15, 1.85]
            .into_iter()
            .flat_map(|y| [-1.7, -1.15, -0.65, -0.22, 0.22, 0.65, 1.15, 1.7].map(|z| [-3.6, y, z]));
        let streams = starts
            .map(|at| Arc::new(Stream::follow(wind, at, space).tube(0.045, &speeds)))
            .collect();

        // The further a weapon reaches the more it does, and how often it fires has little to do with either.
        let weapons: Vec<Vec3> = (0..70)
            .map(|_| {
                let far = 0.08 + 0.84 * dice.even();
                let does = (0.12 + 0.7 * far * far + 0.05 * dice.near()).clamp(0.03, 0.97);
                [far * 20.0, does * 100.0, (20.0 + 7.0 * dice.near()).clamp(2.0, 38.0)]
            })
            .collect();
        let rulers =
            Rulers::over(&weapons, [[-1.9, 0.0, -1.5], [1.9, 2.3, 1.5]]).names(["Range, m", "Damage", "Shots/s"]);

        let mut hills = Terrain::new([[-3.2, -2.3], [3.2, 2.3]], [181, 133], land);
        hills.water = Some(0.28);
        hills.lines = 0.16;
        hills.cover = Cover::Land { sand: 0.32, snow: 1.45 };

        let mut visits = Vec::new();
        for (middle, wide, many) in [
            ([-1.05, 0.0, -0.63], [0.67, 0.0, 0.5], 420),
            ([1.05, 0.0, 0.42], [0.46, 0.0, 0.59], 260),
            ([0.0, 0.0, 0.97], [1.05, 0.0, 0.38], 150),
        ] {
            visits.extend((0..many).map(|_| dice.place(middle, wide)));
        }
        Charts {
            where_most: ColorScale::lines(shells.between()),
            falls,
            shells,
            guns,
            pillar: Arc::new(Mesh::tube(&[[0.0; 3], [0.0, 2.6, 0.0]], &[0.72], &[])),
            wind: speeds,
            streams,
            damage: ColorScale::lines([0.0, 100.0]),
            weapons,
            rulers,
            land: hills.model(),
            visits: Towers::count(&visits, [[-2.73, 0.0, -1.89], [2.73, 2.3, 1.89]], [13, 9]),
        }
    }

    pub fn draw(&self, view: usize, camera: &Camera, d: &mut Draw3d<'_>) {
        match view {
            0 => self.falls(d),
            1 => self.guns(d),
            2 => {
                d.no_stroke().fill(hex(SLATE)).mesh(&self.pillar);
                d.fill(Color::WHITE);
                for stream in &self.streams {
                    d.mesh(stream);
                }
            }
            RULERS => self.weapons(camera, d),
            LAND => {
                d.model(&self.land);
            }
            _ => self.visits(d),
        }
    }

    fn falls(&self, d: &mut Draw3d<'_>) {
        d.no_stroke();
        for (color, at, size) in [
            (DARK, [-1.9, 0.6, -1.0], [1.6, 1.2, 0.25]),
            (SLATE, [1.7, 0.6, 0.2], [0.25, 1.2, 2.2]),
            (DARK, [-0.2, 0.3, 1.3], [0.9, 0.6, 0.6]),
        ] {
            d.fill(hex(color)).block(at, size);
        }
        d.fill(hex(INK).with_alpha(0.7));
        for at in &self.falls {
            d.disc(*at, Px(1.4)).facing_camera();
        }
        d.shells(&self.shells, &self.where_most);
        d.fill(hex(INK)).label([-0.5, 2.3, 0.2], "Most fall here", 13.0);
    }

    fn guns(&self, d: &mut Draw3d<'_>) {
        for (hits, spread, color, name) in &self.guns {
            d.no_stroke();
            for hit in hits {
                // One of the few outside stands out.
                let inside = spread.holds(*hit, 0.95);
                d.fill(hex(if inside { *color } else { INK }));
                d.disc(*hit, Px(if inside { 1.8 } else { 2.6 })).facing_camera();
            }
            d.fill(hex(*color).with_alpha(0.16))
                .stroke(Stroke::px(1.4).color(hex(*color)));
            d.spread(spread, 0.95);
            let top = spread
                .axes
                .iter()
                .map(|a| (a[1] * spread.out(0.95)).powi(2))
                .sum::<f32>()
                .sqrt();
            d.fill(hex(*color));
            d.label(
                along(spread.middle, [0.0, 1.0, 0.0], top + 0.3),
                &format!("95% of {name} hits"),
                13.0,
            );
        }
    }

    fn weapons(&self, camera: &Camera, d: &mut Draw3d<'_>) {
        d.fill(hex(0xb9c4d4)).stroke(Stroke::px(1.2).color(hex(DIM)));
        d.rulers(&self.rulers, camera);
        d.no_fill().shadows(&self.rulers, &self.weapons, 0.045, camera);
        d.no_stroke();
        for weapon in &self.weapons {
            d.fill(self.damage.color(weapon[1]));
            d.sphere(self.rulers.at(*weapon), World(0.065));
        }
    }

    fn visits(&self, d: &mut Draw3d<'_>) {
        d.towers(&self.visits, &self.visits.scale());
        if let Some((square, most)) = self.visits.most() {
            d.fill(hex(INK));
            d.label(
                add(self.visits.top(square), [0.0, 0.3, 0.0]),
                &format!("{most} visits"),
                13.0,
            );
        }
    }
}
