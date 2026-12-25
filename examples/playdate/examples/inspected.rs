//! The menu with no Playdate, playing by itself, for `ruin-small-inspect` to look into over TCP:
//!
//!     cargo run --features inspect --example inspected
//!     cargo run --manifest-path ../small/Cargo.toml -p ruin-small-inspect -- page.html 400x240 dots 127.0.0.1:7879
//!     ruin inspect 127.0.0.1:7878
use menu::app::*;
use menu::paint::{H, STRIDE, Screen};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

fn main() -> std::io::Result<()> {
    let host = TcpListener::bind("127.0.0.1:7879")?;
    host.set_nonblocking(true)?;
    println!("listening at 127.0.0.1:7879");
    let mut app = App::new();
    let mut screen: Box<Screen> = Box::new([0; STRIDE * H as usize]);
    let mut inspect = menu::app::inspect();
    let mut link = None;
    let mut line = Vec::new();
    for frame in 0u32.. {
        if let Ok((new, _)) = host.accept() {
            new.set_nonblocking(true)?;
            link = Some(new);
            line.clear();
        }
        let start = Instant::now();
        // A button each second.
        let pushed = match frame % 50 {
            25 => [DOWN, RIGHT, DOWN, RIGHT, DOWN, RIGHT, UP, UP][(frame / 50 % 8) as usize],
            _ => 0,
        };
        app.input(pushed, pushed, 0.0);
        let input = start.elapsed();
        _ = app.draw(&mut screen);
        let all = start.elapsed();
        let took = [input, all - input, all].map(|t| t.as_micros() as u32);
        app.tell(&mut inspect, took, &screen);
        if let Some(stream) = &mut link {
            let mut byte = [0];
            while stream.read(&mut byte).is_ok_and(|n| n > 0) {
                if byte[0] == b'\n' {
                    inspect.hear(std::str::from_utf8(&line).unwrap_or(""));
                    line.clear();
                } else {
                    line.push(byte[0]);
                }
            }
            // As many as the Playdate sends.
            for _ in 0..8 {
                let Some(line) = inspect.next_line() else { break };
                if writeln!(stream, "{line}").is_err() {
                    link = None;
                    break;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(20).saturating_sub(start.elapsed()));
    }
    Ok(())
}
