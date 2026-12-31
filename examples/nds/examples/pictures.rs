//! Does what `tests/steps.txt` or another file says, and writes down each frame for `tests/play.cpp` to do on the console:
//! the buttons, the stylus, and a number for the picture both screens should show. `PICTURES=folder` saves the shots.
use xylophone::app::App;
use xylophone::sound::PITCHES;

#[path = "../tests/hands/mod.rs"]
mod hands;
use hands::{Do, Pictures, steps};

fn main() {
    let (mut app, mut pictures) = (App::new(), Pictures::new());
    let file = std::env::args().nth(1).unwrap_or("tests/steps.txt".into());
    let to = std::env::var("PICTURES");
    pictures.draw(&mut app);
    for (line, all) in steps(&file, &app) {
        println!("step {line}");
        for what in all {
            match what {
                Do::Frame(held, stylus) => {
                    // FNV-1a.
                    let number = |n: u32, c: &u16| (n ^ u32::from(*c)).wrapping_mul(0x0100_0193);
                    let shows = pictures.top.iter().chain(&pictures.touch).fold(0x811c_9dc5, number);
                    let [x, y] = stylus.unwrap_or([-1, -1]);
                    println!("frame {held} {x} {y} {shows:08x}");
                    app.frame(held, stylus);
                    pictures.draw(&mut app);
                }
                Do::Shot(name) => {
                    println!("shot {name}");
                    if let Ok(to) = &to {
                        pictures.save(&format!("{to}/{name}.ppm"));
                    }
                }
                Do::Hear(note) => {
                    println!(
                        "hear {note} {}",
                        PITCHES.map(|p| (f64::from(p) / 16.0).to_string()).join(" ")
                    );
                }
            }
        }
    }
}
