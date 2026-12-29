use ruin::PadButton;

use super::{Chance, Game, Square, toward};

const SIZE: (usize, usize) = (16, 12);
/// The rows of bricks, from the second down, and each one's color.
const ROWS: [&str; 4] = ["t6", "t7", "t8", "body"];
/// How long the bat is.
const BAT: usize = 4;

pub struct Bricks {
    chance: Chance,
    bricks: [[bool; SIZE.0]; ROWS.len()],
    ball: (usize, usize),
    /// Which way the ball goes: right or left, and down or up.
    going: (isize, isize),
    /// The bat's left end, and the side it's held to.
    bat: usize,
    held: isize,
    waited: f64,
    slid: f64,
    boards: u32,
    score: u32,
    lost: bool,
}

impl Bricks {
    pub fn new(seed: u64) -> Bricks {
        let mut bricks = Bricks {
            chance: Chance(seed),
            bricks: [[true; SIZE.0]; ROWS.len()],
            ball: (0, 0),
            going: (1, -1),
            bat: 0,
            held: 0,
            waited: 0.0,
            slid: 0.0,
            boards: 0,
            score: 0,
            lost: false,
        };
        bricks.again();
        bricks
    }

    /// The bricks as they are at first, with the ball on the bat.
    fn set(&mut self) {
        self.bricks = [[true; SIZE.0]; ROWS.len()];
        self.ball = (self.bat + 1, SIZE.1 - 2);
        self.going = (if self.chance.below(2) == 0 { 1 } else { -1 }, -1);
        self.waited = -0.6;
    }

    /// Whether there's a brick there, which there isn't any more.
    fn hit(&mut self, x: usize, y: usize) -> bool {
        let brick = y
            .checked_sub(1)
            .and_then(|row| self.bricks.get_mut(row))
            .map(|row| &mut row[x]);
        let hit = brick.is_some_and(std::mem::take);
        self.score += u32::from(hit);
        hit
    }

    fn step(&mut self) {
        let (x, y) = self.ball;
        // Each way by itself first, then the corner.
        let across = |going: isize| x.checked_add_signed(going).filter(|x| *x < SIZE.0);
        if across(self.going.0).is_none_or(|x| self.hit(x, y)) {
            self.going.0 = -self.going.0;
        }
        let bat = self.bat..self.bat + BAT;
        let blocked = match y.checked_add_signed(self.going.1) {
            None => true,
            Some(to) if to == SIZE.1 - 1 => {
                // The ends of the bat send it out to their side.
                if x == bat.start {
                    self.going.0 = -1;
                } else if x + 1 == bat.end {
                    self.going.0 = 1;
                }
                bat.contains(&x)
            }
            Some(to) => self.hit(x, to),
        };
        if blocked {
            self.going.1 = -self.going.1;
        }
        let to = (across(self.going.0).unwrap_or(x), y.saturating_add_signed(self.going.1));
        if self.hit(to.0, to.1) {
            self.going.1 = -self.going.1;
        } else {
            self.ball = to;
        }
        self.lost = self.ball.1 >= SIZE.1 - 1;
        if self.bricks.iter().flatten().all(|brick| !brick) {
            self.boards += 1;
            self.set();
        }
    }

    fn slide(&mut self, by: isize) {
        self.bat = self.bat.saturating_add_signed(by).min(SIZE.0 - BAT);
    }
}

impl Game for Bricks {
    fn size(&self) -> (usize, usize) {
        SIZE
    }

    fn press(&mut self, button: PadButton) {
        if let Some((side, 0)) = toward(button) {
            self.held = side;
            self.slid = -0.08;
            self.slide(side);
        }
    }

    fn release(&mut self, button: PadButton) {
        if let Some((side, 0)) = toward(button)
            && side == self.held
        {
            self.held = 0;
        }
    }

    fn pass(&mut self, seconds: f64) {
        self.slid += seconds;
        while self.held != 0 && self.slid >= 0.04 {
            self.slid -= 0.04;
            self.slide(self.held);
        }
        self.waited += seconds;
        // Faster on each board.
        let wait = 0.11 * 0.85f64.powi(self.boards.min(6) as i32);
        while self.waited >= wait && self.runs() {
            self.waited -= wait;
            self.step();
        }
    }

    fn runs(&self) -> bool {
        !self.lost
    }

    fn square(&self, x: usize, y: usize) -> Square {
        let brick = y
            .checked_sub(1)
            .filter(|row| self.bricks.get(*row).is_some_and(|row| row[x]));
        let class = match brick {
            _ if (x, y) == self.ball => "ball",
            Some(row) => ROWS[row],
            None if y == SIZE.1 - 1 && (self.bat..self.bat + BAT).contains(&x) => "head",
            None => "",
        };
        Square {
            class: class.to_owned(),
            text: String::new(),
        }
    }

    fn score(&self) -> u32 {
        self.score
    }

    fn over(&self) -> Option<&'static str> {
        self.lost.then_some("Missed it")
    }

    fn again(&mut self) {
        self.bat = SIZE.0 / 2 - BAT / 2;
        self.held = 0;
        (self.boards, self.score) = (0, 0);
        self.lost = false;
        self.set();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bat_under_the_ball_clears_the_board() {
        let mut game = Bricks::new(3);
        for _ in 0..20_000 {
            // Off the middle, and at times off an end, so that it doesn't go round in circles.
            let off = 1 + (game.score as usize + game.chance.below(3)) % 2 + game.chance.below(2);
            game.bat = game.ball.0.saturating_sub(off).min(SIZE.0 - BAT);
            game.step();
            assert!(
                game.runs() && game.ball.0 < SIZE.0,
                "at {:?} over {}",
                game.ball,
                game.bat
            );
            if game.boards == 2 {
                break;
            }
        }
        assert_eq!((game.boards, game.score), (2, 128));
        // Held to a side, the bat stops at it. Then the ball falls past.
        game.press(PadButton::Left);
        for _ in 0..200 {
            game.pass(0.1);
        }
        assert!(game.bat == 0 || game.lost);
    }

    #[test]
    fn a_ball_nobody_hits_is_lost() {
        let mut game = Bricks::new(3);
        for _ in 0..200 {
            game.bat = if game.ball.0 < SIZE.0 / 2 { SIZE.0 - BAT } else { 0 };
            if game.runs() {
                game.step();
            }
        }
        assert!(game.over().is_some() && game.score > 0);
        game.again();
        assert!(game.runs() && game.score == 0);
    }
}
