//! A page behind the keys of a Stream Deck, for someone who streams. It says what it would do; nothing is streamed.

use std::error::Error;
use std::time::{Duration, Instant};

use elgato_streamdeck::{StreamDeck, StreamDeckInput, list_devices, new_hidapi};
use going_live::{Deck, Keys, PAGE, Show, Usb};
use ruin::Document;
use ruin::window::{FrameFn, Options, run_app};

/// How long a frame is at least. Between two it waits for a key.
const FRAME: Duration = Duration::from_millis(33);

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::args().any(|a| a == "--window") {
        return window();
    }
    let usb = new_hidapi()?;
    let found = list_devices(&usb)
        .into_iter()
        .find(|(kind, _)| Keys::of(*kind).fit_the_page());
    let Some((kind, serial)) = found else {
        println!("No Stream Deck with 15 keys is plugged in, so here's the page in a window.");
        return window();
    };
    let device = StreamDeck::connect(&usb, kind, &serial)?;
    println!("{} ({serial})", device.product()?);
    device.reset()?;
    device.set_brightness(80)?;
    run(device)
}

fn run(device: StreamDeck) -> Result<(), Box<dyn Error>> {
    let mut deck = Deck::new(Keys::of(device.kind()), Document::from_html("page.html", PAGE));
    let mut show = Show::new(deck.doc());
    let mut usb = Usb::new(device);
    let start = Instant::now();
    loop {
        let begun = Instant::now();
        let time = start.elapsed().as_secs_f64();
        for asked in show.step(deck.doc(), time) {
            println!("{asked}");
        }
        let changed = deck.draw(time);
        usb.show(&deck, changed)?;
        // Every press is taken in by itself, so a quick one is never missed.
        let left = FRAME.saturating_sub(begun.elapsed()).max(Duration::from_millis(1));
        if let StreamDeckInput::ButtonStateChange(down) = usb.device().read_input(Some(left))? {
            deck.press(&down);
        }
    }
}

/// The same page with the mouse on it, and with what a Stream Deck hides between its keys.
fn window() -> Result<(), Box<dyn Error>> {
    let size = Keys::of(elgato_streamdeck::info::Kind::Mk2).viewport();
    let options = Options {
        title: Some("Going live".into()),
        size: (size.width, size.height),
        ..Options::default()
    };
    let doc = Document::from_html("page.html", PAGE);
    run_app(
        "going-live",
        doc,
        options,
        Box::new(|doc, _| -> FrameFn {
            doc.set_event_log(true);
            let mut show = Show::new(doc);
            Box::new(move |doc, frame| {
                for asked in show.step(doc, frame.time()) {
                    println!("{asked}");
                }
            })
        }),
    )?;
    Ok(())
}
