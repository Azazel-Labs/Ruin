//! Runs the list with no device: fingers on a page, and a pretend panel that shows it only if every row gets the right
//! pushes at the right time. `cargo test` puts pictures in `target/tmp`.
use panel::{Panel, Wire, Wires, picture};
use shopping::app::{App, COUNT};
use shopping::demo;
use shopping::epd::{Bus, Epd};
use shopping::ink::{BYTES, DEBT, Ink, PUSHES, ROWS, WIDTH, Wanted};
use shopping::screen::{Did, FRAME, Screen};

/// The page, upright.
const W: usize = 540;
const H: usize = 960;

/// Of so many frames, one is in the film.
const FILMED: usize = 3;

fn save(name: &str, rgb: &[u8]) {
    let mut out = format!("P6 {W} {H} 255\n").into_bytes();
    out.extend(rgb);
    std::fs::write(format!("{}/{name}.ppm", env!("CARGO_TARGET_TMPDIR")), out).unwrap();
}

/// The panel's end of the bus.
struct PanelBus(Wire);

impl Bus for PanelBus {
    fn send(&mut self, row: &[u8; BYTES]) {
        self.0.send(row);
    }
    fn wait(&mut self) {
        self.0.wait();
    }
}

type Clock = Box<dyn Fn() -> u64>;

fn screen(panel: &Panel) -> Screen<PanelBus, Wire, Wire, Clock> {
    let Wires {
        bus,
        spv,
        ckv,
        le,
        oe,
        power,
        delay,
    } = panel.wires();
    let epd = Epd {
        bus: PanelBus(bus),
        spv,
        ckv,
        le,
        oe,
        power,
        delay,
    };
    let clock = panel.clone();
    Screen::new(epd, Box::new(move || clock.now()), 2)
}

/// The device: the page, and the panel, which gets a frame for each time a finger is looked at.
struct Device {
    app: App,
    wanted: Wanted,
    panel: Panel,
    screen: Screen<PanelBus, Wire, Wire, Clock>,
    /// How many frames there have been since it's been filmed, if it is, and where the finger was in the pictures.
    film: Option<(usize, String)>,
    flashes: usize,
}

impl Device {
    fn new() -> Device {
        let panel = Panel::new();
        let mut device = Device {
            app: App::new(),
            wanted: Wanted::new(),
            screen: screen(&panel),
            panel,
            film: None,
            flashes: 0,
        };
        device.settle();
        device
    }

    fn step(&mut self, finger: Option<[i32; 2]>) {
        let now = self.panel.now();
        self.app.update((now / 1000) as u32, finger);
        self.app.draw(&self.wanted);
        self.flashes += usize::from(self.screen.update(&self.wanted) == Did::Flash);
        if let Some((frames, fingers)) = &mut self.film {
            if frames.is_multiple_of(FILMED) {
                let i = *frames / FILMED;
                save(&format!("../film/{i:04}"), &picture(&self.panel.ink()));
                if let Some([x, y]) = finger {
                    *fingers += &format!("{i} {x} {y}\n");
                }
            }
            *frames += 1;
        }
        // Nothing to do takes time too.
        let mut delay = self.panel.wires().delay;
        while self.panel.now() < now + FRAME {
            embedded_hal::delay::DelayNs::delay_us(&mut delay, 100);
        }
    }

    fn steps(&mut self, count: usize, finger: Option<[i32; 2]>) {
        for _ in 0..count {
            self.step(finger);
        }
    }

    /// Until nothing moves, and the panel's power is off.
    fn settle(&mut self) {
        for _ in 0..1000 {
            self.step(None);
            if self.app.is_resting() && !self.panel.is_on() {
                return;
            }
        }
        panic!("it never comes to rest");
    }

    fn tap(&mut self, item: Option<usize>) {
        let at = self.app.middle(item);
        self.steps(6, Some(at));
        self.step(None);
    }

    /// A finger that goes from one height to another in so many frames, and lets go.
    fn swipe(&mut self, from: i32, to: i32, frames: i32) {
        for i in 0..=frames {
            self.step(Some([270, from + (to - from) * i / frames]));
        }
        self.step(None);
    }

    /// The panel's dots that are nearer the other ink than the page's, and how far the worst of the rest is from its own.
    fn compare(&self) -> (usize, f32) {
        let sheet = self.app.sheet();
        let (mut wrong, mut ghost) = (0, 0f32);
        for (i, ink) in self.panel.ink().into_iter().enumerate() {
            let white = f32::from(sheet.get(i % W, i / W));
            let off = (ink - white).abs();
            wrong += usize::from(off > 0.5);
            ghost = ghost.max(off);
        }
        (wrong, ghost)
    }
}

#[test]
fn the_page_is_ruins_own() {
    let mut app = App::new();
    let wanted = Wanted::new();
    app.draw(&wanted);
    let dots = |bytes: &[u8]| -> Vec<f32> {
        let row = |row: &[u8]| {
            (0..W)
                .map(|x| f32::from(row[x / 8] >> (7 - x % 8) & 1))
                .collect::<Vec<_>>()
        };
        bytes.chunks(W.div_ceil(8)).flat_map(row).collect()
    };
    let ruin = ruin_small_bake::sheet(include_str!("../page.html"), W as u32, H as u32, &[]);
    let (ours, ruin) = (dots(app.sheet().bytes()), dots(ruin.bytes()));
    save("page", &picture(&ours));
    save("page-ruin", &picture(&ruin));
    // The bar above is empty at first here, and full on the page as it's written. And only here is there one to scroll by.
    let bar = |i: usize| (102..124).contains(&(i / W)) || i % W > W - 12;
    let off = (0..W * H).filter(|&i| ours[i] != ruin[i] && !bar(i)).count();
    println!("{off} dots aren't Ruin's");
    // Letters are up to half a pixel off, as they're only placed at whole ones here.
    assert!(off < 7000, "{off} dots aren't Ruin's");
}

#[test]
fn every_dot_goes_its_own_way() {
    let (mut ink, wanted) = (Ink::new(), Wanted::new());
    let mut out = [0; BYTES];
    // It starts all white. The first dot is to be black, for good; the second turns round after two pushes; and the third
    // sets off after the second.
    let dots = |out: &[u8; BYTES]| [out[0] >> 6, out[0] >> 4 & 3, out[0] >> 2 & 3];
    wanted.set(7, 0, &[!0b110 << 29 | 0x1fff_ffff]);
    let mut seen = Vec::new();
    for i in 0..10 {
        if i == 2 {
            wanted.set(7, 0, &[0b010 << 29 | 0x1fff_ffff]);
        }
        ink.push(7, &wanted, &mut out);
        seen.push(dots(&out));
    }
    let ways = |i: usize| seen.iter().map(|d| d[i]).collect::<Vec<_>>();
    assert_eq!(ways(0), [1, 1, 1, 1, 1, 1, 0, 0, 0, 0]);
    assert_eq!(ways(1), [1, 1, 2, 2, 0, 0, 0, 0, 0, 0]);
    assert_eq!(ways(2), [0, 0, 1, 1, 1, 1, 1, 1, 0, 0]);
    assert!(!ink.is_moving());
    assert_eq!(PUSHES, 6);
}

#[test]
fn the_panel_shows_what_a_finger_does() {
    let mut d = Device::new();
    assert_eq!(d.compare().0, 0, "the first page");
    save("panel-start", &picture(&d.panel.ink()));

    d.tap(Some(0));
    d.tap(Some(2));
    // While the ink is still on its way.
    d.steps(4, None);
    save("panel-ticking", &picture(&d.panel.ink()));
    d.settle();
    assert_eq!(d.app.bought(), 2);
    assert_eq!(d.compare().0, 0, "two things ticked off");

    // It follows the finger, and goes on without it.
    d.swipe(700, 500, 12);
    let let_go = d.app.scroll();
    assert!((160..=200).contains(&let_go), "{let_go}");
    save("panel-gliding", &picture(&d.panel.ink()));
    d.settle();
    assert!(
        d.app.scroll() > let_go + 100,
        "it glides from {let_go} to {}",
        d.app.scroll()
    );
    let (wrong, ghost) = d.compare();
    assert_eq!(wrong, 0, "it's come to rest");
    save("panel-scrolled", &picture(&d.panel.ink()));
    println!("the worst ghost after a swipe is {:.0}%", ghost * 100.0);

    // A finger that stops it ticks nothing off.
    d.swipe(700, 500, 8);
    d.tap(Some(9));
    d.settle();
    assert_eq!(d.app.bought(), 2);

    d.tap(None);
    d.settle();
    assert_eq!(d.app.bought(), 0);
    assert_eq!(d.compare().0, 0, "all of it unticked");
    assert!(d.app.layout_is_fresh());
}

#[test]
fn a_long_day_leaves_no_ghosts_and_wears_nothing_out() {
    let mut d = Device::new();
    // A finger that's in no hurry to let the ink settle, but the same each time.
    let mut seed = 7u32;
    let mut next = |most: u32| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) % most
    };
    let mut worst = 0f32;
    for _ in 0..12 {
        for _ in 0..8 {
            match next(4) {
                0 => d.tap(None),
                1 => {
                    // One that's on the screen now.
                    let item = (0..COUNT).find(|&i| (200..760).contains(&d.app.middle(Some(i))[1]));
                    d.tap(item);
                }
                _ => {
                    let (from, to) = (250 + next(500) as i32, 250 + next(500) as i32);
                    d.swipe(from, to, 4 + next(12) as i32);
                }
            }
            let pause = next(20) as usize;
            d.steps(pause, None);
        }
        d.settle();
        let (wrong, ghost) = d.compare();
        assert_eq!(wrong, 0);
        worst = worst.max(ghost);
    }
    // No dot has been pushed one way much more than the other.
    let push = FRAME as f32;
    let whole = PUSHES as f32 * push;
    let [white, black] = d.panel.one_way().map(|us| us / push);
    println!(
        "the worst ghost was {:.0}%; {white:.1} and {black:.1} pushes one way",
        worst * 100.0
    );
    let most = (PUSHES + DEBT) as f32 + 0.5;
    assert!(white < most && -black < most, "{white} and {black} pushes one way");

    // Left alone, it clears the ghosts and pays all of it back: a dot is where it began, or one whole way from it.
    d.steps(500, None);
    let (wrong, ghost) = d.compare();
    let [white, black] = d.panel.one_way();
    println!("after a flash, {:.1}%; {white} and {black} us one way", ghost * 100.0);
    assert_eq!((d.flashes, wrong), (1, 0));
    assert!(ghost < 0.01, "a ghost of {ghost}");
    assert!(
        white < 0.02 * whole && black > -1.02 * whole,
        "{white} and {black} us one way"
    );
}

#[test]
fn at_rest_it_has_no_power() {
    let mut d = Device::new();
    d.panel.frames();
    d.steps(100, None);
    assert!(!d.panel.is_on());
    assert_eq!(d.panel.frames(), 0);
    d.tap(Some(1));
    assert!(d.panel.is_on());
}

#[test]
fn the_page_stands_upright_on_the_panel() {
    // The page's top left corner is the first dot of the panel's last row.
    let (mut sheet, wanted) = (shopping::paint::Sheet::new(), Wanted::new());
    sheet.fill([0, 1], 0, 0);
    sheet.fill([539, 540], 40, 0);
    shopping::paint::show(&sheet, shopping::paint::SCREEN, &wanted);
    let mut ink = Ink::new();
    let mut black = Vec::new();
    for y in 0..ROWS {
        let mut out = [0; BYTES];
        ink.push(y, &wanted, &mut out);
        black.extend(
            (0..WIDTH)
                .filter(|x| out[x / 4] >> (6 - 2 * (x % 4)) & 3 == 1)
                .map(|x| [x, y]),
        );
    }
    assert_eq!(black, [[40, 0], [0, 539]]);
}

/// What the chip's program has to print in a simulator goes in `target/tmp/demo.txt`.
#[test]
fn the_demo_ticks_one_off_and_flings_the_list() {
    let (mut app, wanted) = (App::new(), Wanted::new());
    for step in 0..demo::STEPS {
        let finger = demo::finger(&app, step);
        app.update(step * demo::STEP, finger);
        app.draw(&wanted);
    }
    assert!(app.is_resting());
    assert_eq!(app.bought(), 1);
    assert!(app.scroll() > 200, "{}", app.scroll());
    let sheet = app.sheet();
    save(
        "demo",
        &picture(
            &(0..W * H)
                .map(|i| f32::from(sheet.get(i % W, i / W)))
                .collect::<Vec<_>>(),
        ),
    );
    let said = format!("the demo ends with {:08x}", demo::sum(&app));
    std::fs::write(concat!(env!("CARGO_TARGET_TMPDIR"), "/demo.txt"), said).unwrap();
}

/// Not a check: it draws the README's animation in `target/film`, 28 pictures a second.
#[test]
#[ignore = "it's for the README's animation"]
fn film() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("../film");
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    let mut d = Device::new();
    // The first time isn't in it, so that it starts with what it ends with.
    for is_filmed in [false, true] {
        d.film = is_filmed.then(Default::default);
        d.steps(50, None);
        for item in [0, 1, 3] {
            d.steps(12, Some(d.app.middle(Some(item))));
            d.steps(22, None);
        }
        d.steps(20, None);
        d.swipe(640, 420, 22);
        d.steps(150, None);
        let shown = |d: &Device| {
            (0..COUNT)
                .filter(|&i| (260..700).contains(&d.app.middle(Some(i))[1]))
                .nth(2)
        };
        d.steps(12, Some(d.app.middle(shown(&d))));
        d.steps(50, None);
        d.swipe(360, 720, 16);
        d.steps(130, None);
        assert_eq!(d.app.scroll(), 0);
        d.steps(14, Some(d.app.middle(None)));
        d.steps(80, None);
    }
    std::fs::write(folder.join("fingers.txt"), d.film.unwrap().1).unwrap();
}
