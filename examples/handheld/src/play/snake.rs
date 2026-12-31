use std::collections::VecDeque;

use ruin::PadButton;

use super::{Chance, Game, Square, toward};

const SIZE: (usize, usize) = (16, 12);

pub struct Snake {
    chance: Chance,
    /// Its head first.
    body: VecDeque<(usize, usize)>,
    /// Where it's going, and the turns to take after, so that two quick ones both count.
    going: (isize, isize),
    turns: VecDeque<(isize, isize)>,
    food: (usize, usize),
    waited: f64,
    dead: bool,
}

impl Snake {
    pub fn new(seed: u64) -> Snake {
        let mut snake = Snake {
            chance: Chance(seed),
            body: VecDeque::new(),
            going: (1, 0),
            turns: VecDeque::new(),
            food: (11, 6),
            waited: 0.0,
            dead: false,
        };
        snake.again();
        snake
    }

    fn step(&mut self) {
        if let Some(turn) = self.turns.pop_front() {
            self.going = turn;
        }
        let (x, y) = self.body[0];
        let x = x.checked_add_signed(self.going.0).filter(|x| *x < SIZE.0);
        let y = y.checked_add_signed(self.going.1).filter(|y| *y < SIZE.1);
        let (Some(x), Some(y)) = (x, y) else {
            self.dead = true;
            return;
        };
        let ate = (x, y) == self.food;
        if !ate {
            self.body.pop_back();
        }
        if self.body.contains(&(x, y)) {
            self.dead = true;
            return;
        }
        self.body.push_front((x, y));
        if ate {
            self.feed();
        }
    }

    fn feed(&mut self) {
        let free: Vec<_> = (0..SIZE.0 * SIZE.1)
            .map(|i| (i % SIZE.0, i / SIZE.0))
            .filter(|at| !self.body.contains(at))
            .collect();
        match free.is_empty() {
            true => self.dead = true,
            false => self.food = free[self.chance.below(free.len())],
        }
    }
}

impl Game for Snake {
    fn size(&self) -> (usize, usize) {
        SIZE
    }

    fn press(&mut self, button: PadButton) {
        let last = self.turns.back().copied().unwrap_or(self.going);
        if let Some(to) = toward(button)
            && to.0 != last.0
            && to.1 != last.1
            && self.turns.len() < 2
        {
            self.turns.push_back(to);
        }
    }

    fn pass(&mut self, seconds: f64) {
        self.waited += seconds;
        while self.runs() {
            // A little faster with each bite.
            let wait = 0.18 - 0.003 * f64::from(self.score().min(30));
            if self.waited < wait {
                break;
            }
            self.waited -= wait;
            self.step();
        }
    }

    fn runs(&self) -> bool {
        !self.dead
    }

    fn square(&self, x: usize, y: usize) -> Square {
        let class = match self.body.iter().position(|at| *at == (x, y)) {
            Some(0) => "head",
            Some(_) => "body",
            None if (x, y) == self.food => "food",
            None => "",
        };
        Square {
            class: class.to_owned(),
            text: String::new(),
        }
    }

    fn score(&self) -> u32 {
        self.body.len().saturating_sub(3) as u32
    }

    fn over(&self) -> Option<&'static str> {
        self.dead.then_some("Ouch")
    }

    fn again(&mut self) {
        self.body = [(5, 6), (4, 6), (3, 6)].into();
        self.going = (1, 0);
        self.turns.clear();
        self.food = (11, 6);
        self.waited = 0.0;
        self.dead = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_grows_turns_and_dies() {
        let mut snake = Snake::new(1);
        for _ in 0..6 {
            snake.step();
        }
        assert_eq!((snake.body[0], snake.score()), ((11, 6), 1));
        // It can't turn back on itself, and takes two turns one after the other.
        snake.press(PadButton::Left);
        snake.press(PadButton::Up);
        snake.press(PadButton::Left);
        snake.step();
        snake.step();
        assert_eq!(snake.body[0], (10, 5));
        assert!(snake.runs());
        for _ in 0..11 {
            snake.step();
        }
        assert!(snake.over().is_some());
        snake.again();
        assert_eq!((snake.score(), snake.runs()), (0, true));
    }
}
