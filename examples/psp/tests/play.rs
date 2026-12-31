//! Plays the market with no console.

use market::{Market, PadButton};

fn wait(market: &mut Market, time: &mut f64, seconds: f64) {
    for _ in 0..(seconds * 60.0) as u32 {
        *time += 1.0 / 60.0;
        market.update(*time);
    }
}

fn press(market: &mut Market, time: &mut f64, button: PadButton) {
    market.button(button, true);
    wait(market, time, 0.05);
    market.button(button, false);
    wait(market, time, 0.5);
}

#[test]
fn the_page_has_nothing_ruin_ignores() {
    let market = Market::new();
    let found: Vec<_> = market.doc.diagnostics().iter().map(|d| d.message.clone()).collect();
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn it_plays_by_button() {
    let (mut market, mut time) = (Market::new(), 0.0);
    wait(&mut market, &mut time, 0.5);
    assert_eq!(market.picked().name, "Squid skewer");
    press(&mut market, &mut time, PadButton::Down);
    assert_eq!(market.picked().name, "Dumplings");
    press(&mut market, &mut time, PadButton::South);
    assert_eq!(market.coins(), 182);
    // What's bought isn't bought again.
    press(&mut market, &mut time, PadButton::South);
    assert_eq!(market.coins(), 182);
    press(&mut market, &mut time, PadButton::LeftBumper);
    assert_eq!(market.picked().name, "Quiet bell");
    for _ in 0..2 {
        press(&mut market, &mut time, PadButton::Down);
    }
    press(&mut market, &mut time, PadButton::South);
    assert_eq!(market.coins(), 92);
    // The next stall over is the first, and the one after it has a lamp for less than there is.
    for button in [PadButton::RightBumper, PadButton::RightBumper] {
        press(&mut market, &mut time, button);
    }
    for _ in 0..3 {
        press(&mut market, &mut time, PadButton::Down);
    }
    press(&mut market, &mut time, PadButton::South);
    assert_eq!(market.coins(), 17);
    press(&mut market, &mut time, PadButton::Up);
    press(&mut market, &mut time, PadButton::South);
    assert_eq!(market.coins(), 17, "the hook costs more than that");
}

#[test]
fn nothing_is_drawn_while_nothing_happens() {
    let (mut market, mut time) = (Market::new(), 0.0);
    wait(&mut market, &mut time, 1.0);
    assert!(market.update(time + 1.0).is_empty());
}
