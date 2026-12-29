use super::*;
use crate::ink::{Refresh, dot};
use crate::reader::page;
use ruin::epaper::{Area, Sheet};

/// A screen that keeps what it was told to show.
struct Glass {
    size: (u32, u32),
    dots: Vec<u8>,
    did: Vec<(Area, Refresh)>,
}

impl Screen for Glass {
    fn size(&self) -> (u32, u32) {
        self.size
    }

    fn show(&mut self, sheet: &Sheet, area: Area, refresh: Refresh) -> Result<(), String> {
        for y in area.y..area.y + area.height {
            for x in area.x..area.x + area.width {
                self.dots[(y * self.size.0 + x) as usize] = dot(sheet, x, y, refresh);
            }
        }
        self.did.push((area, refresh));
        Ok(())
    }
}

struct Hand {
    on: Shown<Glass>,
}

impl Hand {
    fn new(size: (u32, u32), kept: &str) -> Hand {
        let mut doc = page();
        let reader = Reader::new(&mut doc, kept);
        let glass = Glass {
            size,
            dots: vec![0x55; (size.0 * size.1) as usize],
            did: Vec::new(),
        };
        let mut on = Shown::new(doc, reader, glass);
        on.frame().unwrap();
        Hand { on }
    }

    fn did(&mut self) -> Vec<Refresh> {
        std::mem::take(&mut self.on.screen.did)
            .into_iter()
            .map(|(_, r)| r)
            .collect()
    }

    /// Goes from one place to another, in parts of the screen.
    fn swipe(&mut self, from: (f32, f32), to: (f32, f32)) {
        let (w, h) = (self.on.screen.size.0 as f32, self.on.screen.size.1 as f32);
        self.on.hear(Heard::Touch(Touch::Down(from.0 * w, from.1 * h)));
        self.on.frame().unwrap();
        self.on.hear(Heard::Touch(Touch::Up(to.0 * w, to.1 * h)));
        self.on.frame().unwrap();
    }

    fn tap(&mut self, x: f32, y: f32) {
        self.swipe((x, y), (x, y));
    }

    /// Taps the middle of an element.
    fn press(&mut self, id: &str) {
        let doc = &self.on.doc;
        let at = doc.element_rect(doc.element_by_id(id).unwrap()).unwrap();
        let view = self.on.view;
        self.tap((at.x + at.w / 2.0) / view.width, (at.y + at.h / 2.0) / view.height);
    }

    fn text(&self, id: &str) -> String {
        let doc = &self.on.doc;
        let children = doc.tree().children(doc.element_by_id(id).unwrap());
        children.filter_map(|n| doc.tree().get(n)?.text()).collect()
    }

    /// Checks that the screen shows what a page that was never touched would, and keeps its picture in the folder
    /// PICTURES names, to look at.
    fn see(&mut self, name: &str) {
        let wrong = self.on.doc.diagnostics();
        assert!(wrong.is_empty(), "{wrong:?}");
        self.on.ink.settle(&mut self.on.screen).unwrap();
        let (w, h) = self.on.screen.size;
        let fresh = self.on.doc.frame(self.on.view);
        let image = self.on.doc.render(&fresh, self.on.scale);
        let mut sheet = Sheet::new(w, h, crate::ink::GRAYS);
        sheet.draw(&image.pixels, crate::ink::GRAYS, sheet.area());
        let wrong = (0..w * h)
            .filter(|i| self.on.screen.dots[*i as usize] != dot(&sheet, i % w, i / w, Refresh::Gray))
            .count();
        if let Some(dir) = std::env::var_os("PICTURES") {
            let mut picture = format!("P5 {w} {h} 255\n").into_bytes();
            picture.extend(&self.on.screen.dots);
            let path = std::path::Path::new(&dir).join(format!("{name}-{w}.pgm"));
            std::fs::write(path, picture).unwrap();
        }
        assert_eq!(wrong, 0, "dots on the screen aren't the page's: {name}");
    }
}

/// The reMarkable's screen, the Clara's and the Libra's.
const SIZES: [(u32, u32); 3] = [(1404, 1872), (1072, 1448), (1264, 1680)];

#[test]
fn a_book_is_read_on_a_remarkable() {
    read(SIZES[0]);
}

#[test]
fn a_book_is_read_on_a_clara() {
    read(SIZES[1]);
}

#[test]
fn a_book_is_read_on_a_libra() {
    read(SIZES[2]);
}

fn read(size: (u32, u32)) {
    let mut hand = Hand::new(size, "");
    assert_eq!(hand.did(), [Refresh::Flash]);
    hand.see("shelf");
    hand.tap(0.25, 0.3);
    assert_eq!(hand.text("title"), "The Last Keeper");
    assert!(hand.text("place").starts_with("1 of "), "{}", hand.text("place"));
    hand.see("first");
    let pages: usize = hand.text("place").rsplit(' ').next().unwrap().parse().unwrap();
    assert!((4..20).contains(&pages), "{pages} pages");
    hand.did();
    // To the end and one more, by tap and by swipe.
    for page in 1..=pages {
        match page % 2 {
            0 => hand.tap(0.9, 0.5),
            _ => hand.swipe((0.8, 0.5), (0.5, 0.52)),
        }
        let at = (page + 1).min(pages);
        assert_eq!(hand.text("place"), format!("{at} of {pages}"));
        if page < 3 || at == pages {
            hand.see(&format!("page-{at}"));
        }
    }
    // Back.
    hand.tap(0.1, 0.5);
    assert_eq!(hand.text("place"), format!("{} of {pages}", pages - 1));
    hand.swipe((0.3, 0.5), (0.6, 0.5));
    assert_eq!(hand.text("place"), format!("{} of {pages}", pages - 2));
}

#[test]
fn every_sixth_page_or_so_flashes() {
    let mut hand = Hand::new(SIZES[1], "5\n");
    hand.tap(0.25, 0.3);
    hand.did();
    let mut refreshes = Vec::new();
    for _ in 0..12 {
        hand.tap(0.9, 0.5);
        refreshes.extend(hand.did());
    }
    let flashes = refreshes.iter().filter(|r| **r == Refresh::Flash).count();
    assert!((1..=2).contains(&flashes), "{refreshes:?}");
    assert!(!refreshes.contains(&Refresh::Quick), "{refreshes:?}");
}

#[test]
fn the_menu_has_other_letters_and_the_way_back() {
    let mut hand = Hand::new(SIZES[0], "");
    hand.tap(0.25, 0.3);
    for _ in 0..3 {
        hand.tap(0.9, 0.5);
    }
    let left = hand.on.reader.kept();
    hand.tap(0.5, 0.5);
    hand.see("menu");
    let before = hand.text("place");
    hand.press("larger");
    assert_eq!(hand.text("size"), "4");
    assert_ne!(hand.text("place"), before, "larger letters take more pages");
    hand.see("larger");
    // The paragraph that was first is on the page still.
    let paragraph = |kept: &str| {
        kept.lines()
            .nth(1)
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
            .parse::<i32>()
            .unwrap()
    };
    assert_eq!(paragraph(&hand.on.reader.kept()), paragraph(&left));
    hand.press("smaller");
    assert_eq!(hand.text("place"), before);
    // A tap beside the menu only puts it away.
    hand.tap(0.9, 0.5);
    assert_eq!(hand.text("place"), before);
    hand.see("menu-gone");
    hand.tap(0.5, 0.5);
    hand.press("library");
    hand.see("shelf-again");
    // What was read is there the next time.
    let kept = hand.on.reader.kept();
    let mut again = Hand::new(SIZES[0], &kept);
    again.see("shelf-kept");
    again.tap(0.25, 0.3);
    assert_eq!(again.text("place"), before);
    again.tap(0.5, 0.5);
    again.press("start");
    assert!(again.text("place").starts_with("1 of "));
    again.tap(0.5, 0.5);
    again.press("library");
    again.press("close");
    assert!(again.on.reader.is_done());
}

#[test]
fn a_press_is_quick_and_gets_its_grays_after() {
    let mut hand = Hand::new(SIZES[0], "");
    hand.tap(0.25, 0.3);
    hand.tap(0.5, 0.5);
    hand.did();
    let doc = &hand.on.doc;
    let at = doc.element_rect(doc.element_by_id("larger").unwrap()).unwrap();
    let scale = hand.on.scale;
    hand.on
        .hear(Heard::Touch(Touch::Down((at.x + 9.0) * scale, (at.y + 9.0) * scale)));
    hand.on.frame().unwrap();
    assert_eq!(hand.did(), [Refresh::Quick]);
    hand.see("pressed");
    assert_eq!(hand.did(), [Refresh::Gray]);
    assert!(hand.on.ink.is_settled());
}
