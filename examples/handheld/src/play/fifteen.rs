use ruin::PadButton;

use super::{Chance, Game, Square, toward};

const SIDE: usize = 4;
const TILES: usize = SIDE * SIDE;

pub struct Fifteen {
    chance: Chance,
    /// The number on each square, 0 for the gap.
    tiles: [usize; TILES],
    moves: u32,
}

impl Fifteen {
    pub fn new(seed: u64) -> Fifteen {
        let mut fifteen = Fifteen {
            chance: Chance(seed),
            tiles: [0; TILES],
            moves: 0,
        };
        fifteen.again();
        fifteen
    }

    fn solved(&self) -> bool {
        self.tiles.iter().enumerate().all(|(i, tile)| *tile == (i + 1) % TILES)
    }

    /// Slides the tile beside the gap into it, `to` that side.
    fn slide(&mut self, to: (isize, isize)) -> bool {
        let gap = self.tiles.iter().position(|tile| *tile == 0).unwrap_or(0);
        let (x, y) = (
            (gap % SIDE).wrapping_sub_signed(to.0),
            (gap / SIDE).wrapping_sub_signed(to.1),
        );
        let there = x < SIDE && y < SIDE;
        if there {
            self.tiles.swap(gap, y * SIDE + x);
        }
        there
    }
}

impl Game for Fifteen {
    fn size(&self) -> (usize, usize) {
        (SIDE, SIDE)
    }

    fn press(&mut self, button: PadButton) {
        if let Some(to) = toward(button) {
            self.moves += u32::from(self.slide(to));
        }
    }

    fn square(&self, x: usize, y: usize) -> Square {
        let i = y * SIDE + x;
        match self.tiles[i] {
            0 => Square::default(),
            tile => Square {
                class: if tile == i + 1 { "t4" } else { "t1" }.to_owned(),
                text: tile.to_string(),
            },
        }
    }

    /// The fewer moves the better: what's left of a thousand.
    fn score(&self) -> u32 {
        1000u32.saturating_sub(self.moves)
    }

    fn over(&self) -> Option<&'static str> {
        self.solved().then_some("In order")
    }

    /// Slid out of order, so that it can be put back.
    fn again(&mut self) {
        self.tiles = std::array::from_fn(|i| (i + 1) % TILES);
        while self.solved() {
            for _ in 0..400 {
                let to = [(1, 0), (-1, 0), (0, 1), (0, -1)][self.chance.below(4)];
                self.slide(to);
            }
        }
        self.moves = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tile_slides_into_the_gap() {
        let mut game = Fifteen::new(9);
        assert!(!game.solved());
        game.tiles = std::array::from_fn(|i| (i + 1) % TILES);
        // The gap is at the bottom right: nothing is below or to its right.
        game.press(PadButton::Up);
        game.press(PadButton::Left);
        assert!(game.solved() && game.moves == 0);
        game.press(PadButton::Down);
        assert_eq!((game.tiles[11], game.tiles[15], game.moves), (0, 12, 1));
        game.press(PadButton::Up);
        assert!(game.over().is_some());
    }
}
