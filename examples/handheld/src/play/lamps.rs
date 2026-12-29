use ruin::PadButton;

use super::{Chance, Game, Square, toward};

const SIDE: usize = 5;

pub struct Lamps {
    chance: Chance,
    lit: [[bool; SIDE]; SIDE],
    here: (usize, usize),
    presses: u32,
}

impl Lamps {
    pub fn new(seed: u64) -> Lamps {
        let mut lamps = Lamps {
            chance: Chance(seed),
            lit: [[true; SIDE]; SIDE],
            here: (2, 2),
            presses: 0,
        };
        lamps.again();
        lamps
    }

    /// Turns over a lamp and the four beside it.
    fn turn(&mut self, x: usize, y: usize) {
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            let (x, y) = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
            if x < SIDE && y < SIDE {
                self.lit[y][x] ^= true;
            }
        }
    }

    fn all_lit(&self) -> bool {
        self.lit.iter().flatten().all(|lit| *lit)
    }
}

impl Game for Lamps {
    fn size(&self) -> (usize, usize) {
        (SIDE, SIDE)
    }

    fn press(&mut self, button: PadButton) {
        if button == PadButton::South {
            self.turn(self.here.0, self.here.1);
            self.presses += 1;
        } else if let Some((dx, dy)) = toward(button) {
            let to = |at: usize, by| at.saturating_add_signed(by).min(SIDE - 1);
            self.here = (to(self.here.0, dx), to(self.here.1, dy));
        }
    }

    fn square(&self, x: usize, y: usize) -> Square {
        let lit = if self.lit[y][x] { "lit" } else { "" };
        let here = if self.here == (x, y) { " here" } else { "" };
        Square {
            class: format!("{lit}{here}"),
            text: String::new(),
        }
    }

    /// The fewer presses the better: what's left of a hundred.
    fn score(&self) -> u32 {
        100u32.saturating_sub(self.presses)
    }

    fn over(&self) -> Option<&'static str> {
        self.all_lit().then_some("All lit")
    }

    /// Turned over from all lit, so that it can be done.
    fn again(&mut self) {
        self.lit = [[true; SIDE]; SIDE];
        while self.all_lit() {
            for _ in 0..6 {
                let (x, y) = (self.chance.below(SIDE), self.chance.below(SIDE));
                self.turn(x, y);
            }
        }
        self.here = (2, 2);
        self.presses = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_turns_five_over() {
        let mut lamps = Lamps::new(7);
        assert!(lamps.over().is_none());
        lamps.lit = [[true; SIDE]; SIDE];
        lamps.turn(0, 0);
        assert_eq!(lamps.lit.iter().flatten().filter(|lit| !**lit).count(), 3);
        for button in [
            PadButton::Up,
            PadButton::Up,
            PadButton::Up,
            PadButton::Left,
            PadButton::Left,
        ] {
            lamps.press(button);
        }
        lamps.press(PadButton::South);
        assert_eq!((lamps.over(), lamps.score()), (Some("All lit"), 99));
    }
}
