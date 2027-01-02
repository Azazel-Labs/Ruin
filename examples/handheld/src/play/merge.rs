use ruin::PadButton;

use super::{Chance, Game, Square, toward};

const SIDE: usize = 4;

pub struct Merge {
    chance: Chance,
    /// The power of two on each square, 0 for none.
    tiles: [[u8; SIDE]; SIDE],
    score: u32,
}

impl Merge {
    pub fn new(seed: u64) -> Merge {
        let mut merge = Merge {
            chance: Chance(seed),
            tiles: [[0; SIDE]; SIDE],
            score: 0,
        };
        merge.again();
        merge
    }

    fn deal(&mut self) {
        let free: Vec<_> = (0..SIDE * SIDE)
            .filter(|i| self.tiles[i / SIDE][i % SIDE] == 0)
            .collect();
        if !free.is_empty() {
            let i = free[self.chance.below(free.len())];
            self.tiles[i / SIDE][i % SIDE] = if self.chance.below(10) == 0 { 2 } else { 1 };
        }
    }

    /// The tiles after a slide `to` a side, and what it scores.
    fn slid(&self, to: (isize, isize)) -> ([[u8; SIDE]; SIDE], u32) {
        let mut tiles = [[0; SIDE]; SIDE];
        let mut score = 0;
        for line in 0..SIDE {
            // The line's squares from the side the tiles go to.
            let at = |i: usize| match to {
                (-1, _) => (i, line),
                (1, _) => (SIDE - 1 - i, line),
                (_, -1) => (line, i),
                _ => (line, SIDE - 1 - i),
            };
            let mut put: Vec<u8> = Vec::new();
            let mut last = 0;
            for (x, y) in (0..SIDE).map(at) {
                let tile = self.tiles[y][x];
                if tile == 0 {
                    continue;
                }
                if tile == last {
                    *put.last_mut().expect("the last tile is in it") += 1;
                    score += 1 << (tile + 1);
                    // One made in this slide stays as it is.
                    last = 0;
                } else {
                    put.push(tile);
                    last = tile;
                }
            }
            for (i, tile) in put.into_iter().enumerate() {
                let (x, y) = at(i);
                tiles[y][x] = tile;
            }
        }
        (tiles, score)
    }
}

impl Game for Merge {
    fn size(&self) -> (usize, usize) {
        (SIDE, SIDE)
    }

    fn press(&mut self, button: PadButton) {
        let Some(to) = toward(button) else { return };
        let (tiles, score) = self.slid(to);
        if tiles != self.tiles {
            self.tiles = tiles;
            self.score += score;
            self.deal();
        }
    }

    fn square(&self, x: usize, y: usize) -> Square {
        match self.tiles[y][x] {
            0 => Square::default(),
            tile => Square {
                class: format!("t{}", tile.min(11)),
                text: (1u32 << tile).to_string(),
            },
        }
    }

    fn score(&self) -> u32 {
        self.score
    }

    fn over(&self) -> Option<&'static str> {
        let stuck = [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .into_iter()
            .all(|to| self.slid(to).0 == self.tiles);
        stuck.then_some("No room left")
    }

    fn again(&mut self) {
        self.tiles = [[0; SIDE]; SIDE];
        self.score = 0;
        self.deal();
        self.deal();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_tiles_merge_once() {
        let mut merge = Merge::new(1);
        merge.tiles = [[1, 1, 1, 1], [2, 1, 1, 0], [0, 0, 0, 3], [1, 2, 1, 2]];
        assert_eq!(
            merge.slid((-1, 0)),
            ([[2, 2, 0, 0], [2, 2, 0, 0], [3, 0, 0, 0], [1, 2, 1, 2]], 12)
        );
        assert_eq!(merge.slid((1, 0)).0[1], [0, 0, 2, 2]);
        assert!(merge.over().is_none());
        merge.tiles = [[1, 2, 1, 2], [2, 1, 2, 1], [1, 2, 1, 2], [2, 1, 2, 1]];
        assert!(merge.over().is_some());
    }
}
