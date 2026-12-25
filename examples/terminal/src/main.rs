//! A noodle counter in a terminal. Order with the keys or the mouse; nothing is cooked.

use ruin::terminal::{Drawing, Frame, Options, run_app};
use ruin::{Document, EventKind, NodeId};

const PAGE: &str = include_str!("../page.html");

/// What each choice adds to the bill.
const PRICES: [(&str, u32); 9] = [
    ("shoyu", 9),
    ("miso", 9),
    ("tonkotsu", 11),
    ("spicy", 10),
    ("egg", 2),
    ("pork", 3),
    ("nori", 1),
    ("onion", 1),
    ("cake", 1),
];

const FIRMNESS: [&str; 5] = ["soft", "tender", "right", "firm", "wire"];

/// How long an order takes, in seconds, as long as the page's bar.
const COOKING: f64 = 6.0;

fn main() {
    let options = Options {
        title: Some("Night Noodles".to_owned()),
        drawing: match std::env::args().any(|a| a == "--pixels") {
            true => Drawing::Pixels,
            false => Drawing::Cells,
        },
        ..Options::default()
    };
    let mut counter = Counter::default();
    let page = Document::from_html("page.html", PAGE);
    if let Err(e) = run_app(page, &options, |doc, frame| counter.serve(doc, frame)) {
        eprintln!("noodles: {e}");
        std::process::exit(1);
    }
    if counter.orders > 0 {
        println!("Thanks! That's ${} for {}.", counter.owed, bowls(counter.orders));
    }
}

fn bowls(n: u32) -> String {
    match n {
        1 => "a bowl".to_owned(),
        n => format!("{n} bowls"),
    }
}

/// What's been ordered.
#[derive(Default)]
struct Counter {
    orders: u32,
    owed: u32,
    /// When the bowl being made is ready.
    ready_at: Option<f64>,
}

impl Counter {
    /// Runs before each frame: takes in what the guest did and brings the page up to date.
    fn serve(&mut self, doc: &mut Document, frame: &mut Frame) {
        let node = |doc: &Document, id: &str| doc.element_by_id(id).expect("it's in the page");
        let total: u32 = PRICES
            .iter()
            .filter(|(id, _)| doc.checked(node(doc, id)) == Some(true))
            .map(|(_, price)| price)
            .sum();
        let at = node(doc, "total");
        doc.set_text(at, &format!("${total}"));
        let firm = doc.range(node(doc, "firm")).map_or(2, |(.., value)| value as usize);
        let at = node(doc, "firm-is");
        doc.set_text(at, FIRMNESS[firm.min(4)]);

        // F2 goes between characters and pixels, where the terminal shows pictures.
        if frame.pressed("F2") {
            frame.set_drawing(match frame.drawing() {
                Drawing::Cells => Drawing::Pixels,
                Drawing::Pixels => Drawing::Cells,
            });
        }

        let (order, name) = (node(doc, "order"), node(doc, "name"));
        let ordered = doc.events().iter().any(|e| {
            (e.node == order && e.kind == EventKind::Activated) || (e.node == name && e.kind == EventKind::Submitted)
        });
        let kitchen = node(doc, "kitchen");
        if ordered && self.ready_at.is_none() {
            self.orders += 1;
            self.owed += total;
            self.ready_at = Some(frame.time() + COOKING);
            show(doc, kitchen, "making");
            doc.set_text(order, "Cooking");
        }
        if let Some(at) = self.ready_at {
            if frame.time() < at {
                frame.again_in(std::time::Duration::from_secs_f64(at - frame.time()));
                return;
            }
            self.ready_at = None;
            let guest = doc.value(name).filter(|n| !n.is_empty()).map(str::to_owned);
            let ready = node(doc, "ready");
            let call = match guest {
                Some(guest) => format!("Order up, {guest}! Bowl {} is on the counter.", self.orders),
                None => format!("Order up! Bowl {} is on the counter.", self.orders),
            };
            doc.set_text(ready, &call);
            show(doc, kitchen, "done");
            doc.set_text(order, "Another");
        }
    }
}

/// Puts the kitchen in one state, and out of the other.
fn show(doc: &mut Document, kitchen: NodeId, state: &str) {
    for class in ["making", "done"] {
        doc.set_class(kitchen, class, class == state);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_page_checks_clean() {
        let page = ruin::Document::from_html("page.html", super::PAGE);
        let problems = page.diagnostics();
        assert!(problems.is_empty(), "{}", page.render_diagnostics(&problems));
    }
}
