//! `ruin-small-inspect page.html 400x240 dots /dev/ttyACM0`: looks into a page on a small device with `ruin inspect`.
use ruin::remote::{PORT, TcpHost};
use ruin_small_bake::Format;
use ruin_small_inspect::wire::{Heard, Lines};
use ruin_small_inspect::{Twin, device};
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

const HELP: &str = "ruin-small-inspect PAGE WIDTHxHEIGHT FORMAT LINK [--say WORD] [--port N]

Asks a small device what its page is doing, and answers `ruin inspect 127.0.0.1:7878` with it.

PAGE     the HTML file the device's page was compiled from
FORMAT   dots, bgr555, rgb565, argb2222 or paper: what it was compiled for
LINK     the device's serial port, such as /dev/ttyACM0 or COM3, set up already, or HOST:PORT
--say    a word before each line to the device: the Playdate's is msg
--port   where to answer `ruin inspect` on this computer (7878)";

/// How long after an answer the device is asked again, and how long it has to send one.
const PAUSE: Duration = Duration::from_millis(50);
const PATIENCE: Duration = Duration::from_secs(5);

struct Args {
    page: String,
    size: (u32, u32),
    format: Format,
    link: String,
    say: Option<String>,
    port: u16,
}

fn args() -> Option<Args> {
    let (mut plain, mut say, mut port) = (Vec::new(), None, PORT);
    let mut all = std::env::args().skip(1);
    while let Some(a) = all.next() {
        match a.as_str() {
            "--say" => say = Some(all.next()?),
            "--port" => port = all.next()?.parse().ok()?,
            a if a.starts_with("--") => return None,
            _ => plain.push(a),
        }
    }
    let [page, size, format, link] = <[String; 4]>::try_from(plain).ok()?;
    let (w, h) = size.split_once('x')?;
    Some(Args {
        page,
        size: (w.parse().ok()?, h.parse().ok()?),
        format: match format.as_str() {
            "dots" => Format::Dots,
            "bgr555" => Format::Bgr555,
            "rgb565" => Format::Rgb565,
            "argb2222" => Format::Argb2222,
            "paper" => Format::Paper,
            _ => return None,
        },
        link,
        say,
        port,
    })
}

fn main() {
    let Some(args) = args() else {
        eprintln!("{HELP}");
        std::process::exit(2);
    };
    if let Err(why) = run(&args) {
        eprintln!("{why}");
        std::process::exit(1);
    }
}

fn open(link: &str) -> std::io::Result<(Box<dyn Read + Send>, Box<dyn Write>)> {
    // `COM3` has no colon, and neither has a path to a port.
    if link.contains(':') {
        let stream = TcpStream::connect(link)?;
        return Ok((Box::new(stream.try_clone()?), Box::new(stream)));
    }
    let port: File = OpenOptions::new().read(true).write(true).open(link)?;
    Ok((Box::new(port.try_clone()?), Box::new(port)))
}

/// Reads lines away from the rest, as a serial port waits for them.
fn lines(from: Box<dyn Read + Send>) -> Receiver<String> {
    let (to, lines) = channel();
    std::thread::spawn(move || {
        let mut from = BufReader::new(from);
        let mut line = Vec::new();
        while from.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
            if to.send(String::from_utf8_lossy(&line).trim_end().to_owned()).is_err() {
                return;
            }
            line.clear();
        }
    });
    lines
}

fn run(args: &Args) -> Result<(), String> {
    let html = std::fs::read_to_string(&args.page).map_err(|e| format!("can't read {}: {e}", args.page))?;
    let mut twin = Twin::new(&html, args.size.0, args.size.1, args.format);
    let (from, mut to) = open(&args.link).map_err(|e| format!("can't open {}: {e}", args.link))?;
    let heard = lines(from);
    // This computer's programs alone, as the page can be read there.
    let host = TcpHost::here(args.port).map_err(|e| format!("can't listen at port {}: {e}", args.port))?;
    let mut device = device(&format!("{} on {}", args.page, args.link), host);
    println!("ready for `ruin inspect 127.0.0.1:{}`", args.port);
    let mut parts = Lines::default();
    let mut said = String::new();
    // When it's to be asked next.
    let mut next = Instant::now();
    loop {
        loop {
            let line = match heard.try_recv() {
                Ok(line) => line,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Err("the device is gone".to_owned()),
            };
            let wrong = match parts.hear(&line) {
                Heard::Told(told) => {
                    next = Instant::now() + PAUSE;
                    twin.hear(*told).err()
                }
                Heard::Piece => {
                    next = Instant::now() + PATIENCE;
                    None
                }
                Heard::Log => {
                    println!("{line}");
                    None
                }
                Heard::Unknown(why) => Some(why),
            };
            if let Some(why) = wrong.filter(|why| *why != said) {
                eprintln!("{why}");
                said = why;
            }
        }
        twin.serve(&mut device);
        // Nobody looking, the device is left alone.
        if device.is_connected() && Instant::now() >= next {
            let what = if twin.wants_screen() { "screen" } else { "state" };
            let line = match &args.say {
                Some(word) => format!("{word} {what}\n"),
                None => format!("{what}\n"),
            };
            to.write_all(line.as_bytes())
                .and_then(|()| to.flush())
                .map_err(|e| format!("the device is gone: {e}"))?;
            next = Instant::now() + PATIENCE;
        }
        std::thread::sleep(Duration::from_millis(8));
    }
}
