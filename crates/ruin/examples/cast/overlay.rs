//! An overlay for a stream, from a program with no window: a goal that fills up and a list of who helped. Run it, and add
//! the address it prints to OBS as a browser source, 1920 by 1080:
//!
//! ```sh
//! cargo run -p ruin --example cast_overlay --features cast
//! ```
//!
//! With `--asks`, the button works in a browser too. `--port 0` takes a free port, and the default is
//! [`ruin::cast::PORT`]. `scripts/cast-browser.mjs` checks the browser's end with it.

use std::io;
use std::time::{Duration, Instant};

use ruin::cast::{Host, PORT};
use ruin::{Document, User, Viewport};

const NAMES: [&str; 5] = ["Ada", "Grace", "Linus", "Margaret", "Ken"];
/// How many of the latest alerts are shown.
const SHOWN: usize = 4;

struct Overlay {
    doc: Document,
    bowls: usize,
}

impl Overlay {
    fn new() -> Overlay {
        let mut doc = Document::from_html("overlay.html", include_str!("overlay.html"));
        // To hear of the button.
        doc.set_event_log(true);
        Overlay { doc, bowls: 0 }
    }

    /// One more towards the goal, from whoever is next.
    fn another(&mut self) -> Result<(), ruin::EditError> {
        let doc = &mut self.doc;
        self.bowls += 1;
        let id = |doc: &Document, id| doc.element_by_id(id).expect("overlay.html has it");
        let (bar, count, alerts) = (id(doc, "bar"), id(doc, "count"), id(doc, "alerts"));
        let text = doc.tree().children(count).next().expect("the count's text");
        doc.set_text(text, &format!("{} of 100", self.bowls.min(100)));
        let _ = doc.set_style(bar, "width", Some(&format!("{}%", self.bowls.min(100))));
        let first = doc.tree().children(alerts).next();
        let alert = doc.create_element(alerts, first, "li", &[])?;
        let who = NAMES[self.bowls % NAMES.len()];
        doc.create_text(alert, None, &format!("{who} had a bowl"))?;
        let old: Vec<_> = doc.tree().children(alerts).skip(SHOWN).collect();
        for alert in old {
            doc.remove(alert)?;
        }
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let port = args.iter().position(|a| a == "--port").and_then(|i| args.get(i + 1));
    let mut cast = Host::here(port.map_or(Ok(PORT), |p| p.parse())?)?;
    if args.iter().any(|a| a == "--asks") {
        cast.allow_asks(Some(User::FIRST));
    }
    println!("add a browser source in OBS: {}", cast.url());
    io::Write::flush(&mut io::stdout())?;

    let mut overlay = Overlay::new();
    let started = Instant::now();
    let mut next = 1.0;
    loop {
        let now = started.elapsed().as_secs_f64();
        overlay.doc.set_time(now);
        // The button, pressed in a browser since the last frame.
        let presses = overlay
            .doc
            .events()
            .iter()
            .filter(|e| e.kind == ruin::EventKind::Activated)
            .count();
        for _ in 0..presses {
            overlay.another()?;
        }
        if now > next {
            overlay.another()?;
            next = now + 2.5;
        }
        overlay.doc.update(Viewport {
            width: 1920.0,
            height: 1080.0,
            auto_height: false,
        });
        cast.frame(&mut overlay.doc);
        std::thread::sleep(Duration::from_millis(16));
    }
}
