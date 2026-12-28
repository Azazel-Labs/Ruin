//! Borders as box-drawing characters: what of a cell's middle lines reach each of its sides, and the character that
//! draws them.

/// How a line is drawn, as far as a terminal tells.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Weight {
    #[default]
    Light,
    Heavy,
    Double,
}

/// A line's gaps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Gaps {
    #[default]
    None,
    Dashed,
    Dotted,
}

/// The lines from a cell's middle to its sides: up, right, down and left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Joint {
    pub to: [bool; 4],
    pub weight: Weight,
    pub gaps: Gaps,
    pub round: bool,
}

impl Joint {
    /// The lines of both, drawn as the later is: two borders that share a cell meet in it.
    pub fn and(self, later: Joint) -> Joint {
        let mut to = later.to;
        for (to, was) in to.iter_mut().zip(self.to) {
            *to |= was;
        }
        Joint { to, ..later }
    }

    pub fn char(self) -> char {
        let light = self.weight == Weight::Light;
        let at = self
            .to
            .iter()
            .enumerate()
            .map(|(i, &on)| usize::from(on) << i)
            .sum::<usize>();
        // By which sides it reaches: up 1, right 2, down 4, left 8. One alone is drawn as if it went through.
        let of = |set: &str| set.chars().nth(at).expect("sixteen characters");
        if matches!(at, 1 | 4 | 5) || matches!(at, 2 | 8 | 10) {
            let across = matches!(at, 2 | 8 | 10);
            match (self.gaps, self.weight, across) {
                (_, Weight::Double, _) | (Gaps::None, ..) => {}
                (Gaps::Dashed, Weight::Light, true) => return '╌',
                (Gaps::Dashed, Weight::Light, false) => return '╎',
                (Gaps::Dashed, Weight::Heavy, true) => return '╍',
                (Gaps::Dashed, Weight::Heavy, false) => return '╏',
                (Gaps::Dotted, Weight::Light, true) => return '┈',
                (Gaps::Dotted, Weight::Light, false) => return '┊',
                (Gaps::Dotted, Weight::Heavy, true) => return '┉',
                (Gaps::Dotted, Weight::Heavy, false) => return '┋',
            }
        }
        if self.round && light {
            match at {
                3 => return '╰',
                6 => return '╭',
                9 => return '╯',
                12 => return '╮',
                _ => {}
            }
        }
        match self.weight {
            Weight::Light => of(" │─└││┌├─┘─┴┐┤┬┼"),
            Weight::Heavy => of(" ┃━┗┃┃┏┣━┛━┻┓┫┳╋"),
            Weight::Double => of(" ║═╚║║╔╠═╝═╩╗╣╦╬"),
        }
    }
}
