//! Plays `tests/steps.txt`, or the steps in another file it's given, against the pretend console, and prints a number for
//! each picture, for `tests/play.c` to compare the real cartridge's with.
use menu::app::App;

#[path = "../tests/console/mod.rs"]
mod console;
use console::{Console, band};

const KEYS: [&str; 10] = ["a", "b", "select", "start", "right", "left", "up", "down", "r", "l"];

fn main() {
    let (mut app, mut console, mut band) = (App::new(), Console::new(), band());
    let mut show = |app: &mut App| {
        app.draw(&mut band, &mut console);
        console.show(app, &app.tiles);
        app.shown();
        // FNV-1a.
        let number = |n: u32, c: &u16| (n ^ u32::from(*c)).wrapping_mul(0x0100_0193);
        println!("{:08x}", console.picture(app).iter().fold(0x811c_9dc5, number));
    };
    show(&mut app);
    let mut before = 0;
    let file = std::env::args().nth(1).unwrap_or("tests/steps.txt".into());
    let steps = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{file}: {e}"));
    for line in steps.lines().filter(|l| !l.starts_with('#')) {
        let mut parts = line.split_whitespace().skip(1);
        let (Some(key), Some(frames)) = (parts.next(), parts.next()) else {
            continue;
        };
        let held = KEYS.iter().position(|k| *k == key).map_or(0, |i| 1 << i);
        for _ in 0..frames.parse().unwrap() {
            app.input(held, held & !before);
            before = held;
            show(&mut app);
        }
    }
}
