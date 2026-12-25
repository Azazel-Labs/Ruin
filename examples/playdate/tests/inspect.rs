//! Looks into the menu as `ruin-small-inspect` does, with no Playdate: what the device says makes a copy of its page, and a
//! line that's lost or damaged is only asked for again.
use menu::app::*;
use menu::paint::{H, STRIDE, Screen};
use ruin::User;
use ruin_small_bake::Format;
use ruin_small_inspect::Twin;
use ruin_small_inspect::wire::{Heard, Lines, Told};

struct Both {
    app: App,
    screen: Box<Screen>,
    inspect: Inspect,
    lines: Lines,
    twin: Twin,
}

impl Both {
    fn new(html: &str) -> Both {
        let mut both = Both {
            app: App::new(),
            screen: Box::new([0; STRIDE * H as usize]),
            inspect: menu::app::inspect(),
            lines: Lines::default(),
            twin: Twin::new(html, 400, 240, Format::Dots),
        };
        both.frame(0, 0.0);
        both
    }

    fn frame(&mut self, pushed: u32, crank: f32) {
        self.app.input(pushed, pushed, crank);
        _ = self.app.draw(&mut self.screen);
        self.app.tell(&mut self.inspect, [300, 200, 500], &self.screen);
    }

    /// Asks, and gives what's heard, with the lines that `keep` lets through.
    fn ask(&mut self, what: &str, keep: impl Fn(usize) -> bool) -> Option<Told> {
        self.inspect.hear(what);
        self.frame(0, 0.0);
        let mut told = None;
        let mut i = 0;
        while let Some(line) = self.inspect.next_line() {
            assert!(line.is_ascii() && line.len() < 160);
            if keep(i) {
                match self.lines.hear(line) {
                    Heard::Told(all) => told = Some(*all),
                    Heard::Piece => {}
                    other => panic!("{other:?}"),
                }
            }
            i += 1;
        }
        told
    }

    fn look(&mut self) -> Told {
        let told = self.ask("screen", |_| true).expect("a whole answer");
        self.twin.hear(told.clone()).unwrap();
        told
    }

    fn report(&self, id: &str) -> String {
        let n = self.twin.report.element_by_id(id).unwrap();
        let tree = self.twin.report.tree();
        tree.descendants(n).filter_map(|n| tree.node(n).text()).collect()
    }
}

const PAGE: &str = include_str!("../page.html");

#[test]
fn the_copy_is_as_the_device_has_the_page() {
    let mut both = Both::new(PAGE);
    assert!(both.inspect.next_line().is_none(), "it says nothing until it's asked");
    let told = both.look();
    assert_eq!(told.screen.unwrap().bytes, *both.screen);
    assert_eq!(told.took, [300, 200, 500]);
    let id = |both: &Both, id: &str| both.twin.page.element_by_id(id).unwrap();
    assert_eq!(both.twin.page.focused(User::FIRST), Some(id(&both, "continue")));
    // Down to the difficulty, which it changes.
    for button in [DOWN, DOWN, DOWN, RIGHT] {
        both.frame(button, 0.0);
    }
    for _ in 0..30 {
        both.frame(0, 0.0);
    }
    let told = both.look();
    assert!(told.layouts >= 1 && told.frames >= 34, "{told:?}");
    assert_eq!(both.twin.page.focused(User::FIRST), Some(id(&both, "difficulty")));
    let why = both.report("drew");
    assert!(
        why.contains("#difficulty") && why.contains(r#"from "Normal" to "Hard""#),
        "{why}"
    );
    // Scrolled to the end, each box is where Ruin has it.
    for _ in 0..90 {
        both.frame(0, 9.0);
    }
    let told = both.look();
    assert!(told.scroll > 0);
    assert!(
        both.report("drew").contains("The list scrolled"),
        "{}",
        both.report("drew")
    );
    assert_eq!(both.twin.apart(&told), Vec::<String>::new());
    // A box that isn't is told of.
    let mut moved = told;
    moved.areas[1][0] += 9;
    assert_eq!(both.twin.apart(&moved).len(), 1);
}

#[test]
fn a_lost_line_is_asked_for_again() {
    let mut both = Both::new(PAGE);
    let whole = both.ask("state", |_| true).unwrap();
    assert!(whole.screen.is_none());
    assert_eq!(both.ask("state", |i| i != 2), None);
    let again = both.ask("state", |_| true).unwrap();
    assert_eq!(again.areas, whole.areas);
    // Damaged, or the program's own, beside a console's time.
    both.inspect.hear("state");
    both.frame(0, 0.0);
    let line = both.inspect.next_line().unwrap().to_owned();
    let mut lines = Lines::default();
    let swapped = |c: char| if c == 'A' { "B".to_owned() } else { c.to_string() };
    let damaged: String = line.chars().map(swapped).collect();
    assert!(damaged != line);
    assert_eq!(lines.hear(&damaged), Heard::Piece);
    assert_eq!(lines.hear("score: 12"), Heard::Log);
    assert_eq!(lines.hear("about ~12 points"), Heard::Log);
    // Asked for something else, it says nothing.
    both.inspect.hear("state");
    while both.inspect.next_line().is_some() {}
    let mut quiet = Both::new(PAGE);
    quiet.inspect.hear("reset");
    quiet.frame(0, 0.0);
    assert!(quiet.inspect.next_line().is_none());
}

#[test]
fn another_page_isnt_taken_for_the_devices() {
    let mut both = Both::new(&PAGE.replace("Lantern", "Lamp"));
    let told = both.ask("state", |_| true).unwrap();
    assert!(both.twin.hear(told).unwrap_err().contains("another page"));
}
