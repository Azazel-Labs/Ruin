//! What a formatted file is made of before it's known where its lines end, and the printer that decides that: a group is on
//! one line when it fits there, and otherwise each of its [`Doc::Line`]s is a new one.

/// How far what's in something is from it.
const INDENT: usize = 4;

#[derive(Debug, Clone)]
pub(super) enum Doc {
    /// Has no line break.
    Text(String),
    /// What's written as the author has it, line breaks and all: a text of several lines.
    Raw(String),
    /// A space, or a new line when its group is on several.
    Line,
    /// Nothing, or a new line when its group is on several.
    Soft,
    /// A new line.
    Hard,
    /// One with an empty line before it.
    Blank,
    Indent(Box<Doc>),
    All(Vec<Doc>),
    Group {
        doc: Box<Doc>,
        /// On several lines, whether it would fit on one or not.
        broken: bool,
        /// Whether it fits is for itself alone: with too much after it, that's not made better by lines in it.
        alone: bool,
    },
    /// Pieces with what's between every two of them, each on the line of the one before for as long as they fit.
    Fill(Vec<Doc>),
    /// Lines of the author's, which stay while all of them fit. When one doesn't, they're all one [`Doc::Fill`].
    Lines {
        kept: Vec<Doc>,
        filled: Box<Doc>,
    },
}

impl Doc {
    pub fn text(text: impl Into<String>) -> Doc {
        Doc::Text(text.into())
    }

    /// Code of the author's that stays as it is.
    pub fn raw(text: &str) -> Doc {
        if text.contains('\n') {
            Doc::Raw(text.to_owned())
        } else {
            Doc::text(text)
        }
    }

    pub fn indent(self) -> Doc {
        Doc::Indent(Box::new(self))
    }

    /// A group, which is on several lines when something in it is.
    pub fn group(self) -> Doc {
        let broken = self.breaks();
        self.group_as(broken)
    }

    pub fn group_as(self, broken: bool) -> Doc {
        Doc::Group {
            broken: broken || self.breaks(),
            doc: Box::new(self),
            alone: false,
        }
    }

    /// A group that's on several lines only when it's too long by itself.
    pub fn group_alone(self, broken: bool) -> Doc {
        Doc::Group {
            broken: broken || self.breaks(),
            doc: Box::new(self),
            alone: true,
        }
    }

    /// There's a new line in it in any case.
    pub fn breaks(&self) -> bool {
        match self {
            Doc::Hard | Doc::Blank | Doc::Raw(_) => true,
            Doc::Text(_) | Doc::Line | Doc::Soft => false,
            Doc::Indent(doc) => doc.breaks(),
            Doc::All(all) | Doc::Fill(all) => all.iter().any(Doc::breaks),
            Doc::Group { broken, .. } => *broken,
            Doc::Lines { kept, .. } => kept.len() > 1,
        }
    }

    /// It can be on several lines.
    pub fn can_break(&self) -> bool {
        match self {
            Doc::Text(_) => false,
            Doc::Indent(doc) | Doc::Group { doc, .. } => doc.can_break(),
            Doc::All(all) | Doc::Fill(all) => all.iter().any(Doc::can_break),
            _ => true,
        }
    }

    /// How many characters it has on one line.
    fn width(&self) -> usize {
        match self {
            Doc::Text(text) | Doc::Raw(text) => text.chars().count(),
            Doc::Line => 1,
            Doc::Soft | Doc::Hard | Doc::Blank => 0,
            Doc::Indent(doc) | Doc::Group { doc, .. } | Doc::Lines { filled: doc, .. } => doc.width(),
            Doc::All(all) | Doc::Fill(all) => all.iter().map(Doc::width).sum(),
        }
    }

    /// It with its own lines as the spaces they are on one line. The groups in it have theirs still.
    pub fn on_one_line(self) -> Doc {
        match self {
            Doc::Line => Doc::text(" "),
            Doc::Soft => Doc::text(""),
            Doc::Indent(doc) => doc.on_one_line().indent(),
            Doc::All(all) => Doc::All(all.into_iter().map(Doc::on_one_line).collect()),
            doc => doc,
        }
    }
}

/// How the lines of a piece are written.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    OneLine,
    Several,
}

/// What's left to print: how far in, how, and what.
type Piece<'a> = (usize, Mode, What<'a>);

#[derive(Clone, Copy)]
enum What<'a> {
    Doc(&'a Doc),
    /// The rest of a [`Doc::Fill`], from one of its pieces on.
    Fill(&'a [Doc]),
}

/// `doc` as text whose lines have `width` characters where that can be.
pub(super) fn print(doc: &Doc, width: usize) -> String {
    let mut p = Printer {
        out: String::new(),
        column: 0,
        width,
    };
    p.print(doc);
    p.out
}

struct Printer {
    out: String,
    column: usize,
    width: usize,
}

impl Printer {
    fn text(&mut self, text: &str) {
        self.out.push_str(text);
        match text.rfind('\n') {
            Some(i) => self.column = text[i + 1..].chars().count(),
            None => self.column += text.chars().count(),
        }
    }

    fn line(&mut self, indent: usize, empty_before: bool) {
        self.out.truncate(self.out.trim_end_matches([' ', '\t']).len());
        if !self.out.is_empty() {
            self.out.push_str(if empty_before { "\n\n" } else { "\n" });
        }
        self.out.extend(std::iter::repeat_n(' ', indent));
        self.column = indent;
    }

    fn print(&mut self, doc: &Doc) {
        // The next one is the last.
        let mut left: Vec<Piece<'_>> = vec![(0, Mode::Several, What::Doc(doc))];
        while let Some((indent, mode, what)) = left.pop() {
            let doc = match what {
                What::Doc(doc) => doc,
                What::Fill(all) => {
                    self.fill(indent, mode, all, &mut left);
                    continue;
                }
            };
            match doc {
                Doc::Text(text) | Doc::Raw(text) => self.text(text),
                Doc::Line if mode == Mode::OneLine => self.text(" "),
                Doc::Soft if mode == Mode::OneLine => {}
                Doc::Line | Doc::Soft | Doc::Hard => self.line(indent, false),
                Doc::Blank => self.line(indent, true),
                Doc::Indent(doc) => left.push((indent + INDENT, mode, What::Doc(doc))),
                Doc::All(all) => left.extend(all.iter().rev().map(|d| (indent, mode, What::Doc(d)))),
                Doc::Group { doc, broken, alone } => {
                    let after = if *alone { &[] } else { &left[..] };
                    let fits = !broken && (mode == Mode::OneLine || self.fits(&[doc], after));
                    let mode = if fits { Mode::OneLine } else { Mode::Several };
                    left.push((indent, mode, What::Doc(doc)));
                }
                Doc::Fill(all) => left.push((indent, mode, What::Fill(all))),
                Doc::Lines { kept, filled } => {
                    let room = self.width.saturating_sub(indent);
                    if kept.iter().any(|line| line.width() > room) {
                        left.push((indent, mode, What::Doc(filled)));
                        continue;
                    }
                    for (i, line) in kept.iter().enumerate().rev() {
                        left.push((indent, Mode::OneLine, What::Doc(line)));
                        if i > 0 {
                            left.push((indent, mode, What::Doc(&Doc::Hard)));
                        }
                    }
                }
            }
        }
    }

    /// Prints the first of `all`, which is a piece, or what's between two when there's an even number of them left.
    fn fill<'a>(&mut self, indent: usize, mode: Mode, all: &'a [Doc], left: &mut Vec<Piece<'a>>) {
        let Some((first, rest)) = all.split_first() else { return };
        let mut first_mode = mode;
        if all.len().is_multiple_of(2) {
            // After the last one comes what's left, and after another there can be a new line.
            let after = if rest.len() == 1 { &left[..] } else { &[] };
            let next = &rest[0];
            let fits = mode == Mode::OneLine || self.fits(&[next, first], after);
            first_mode = if fits { Mode::OneLine } else { Mode::Several };
        }
        left.push((indent, mode, What::Fill(rest)));
        left.push((indent, first_mode, What::Doc(first)));
    }

    /// Whether `first` on one line, its last before the others, and what's in `left` up to where that can start a new line,
    /// has room on this one.
    fn fits(&self, first: &[&Doc], left: &[Piece<'_>]) -> bool {
        let mut room = self.width as isize - self.column as isize;
        let mut next: Vec<_> = first.iter().map(|&d| (Mode::OneLine, What::Doc(d))).collect();
        let mut left = left.iter().rev();
        loop {
            if room < 0 {
                return false;
            }
            let Some((mode, what)) = next.pop().or_else(|| left.next().map(|&(_, mode, what)| (mode, what))) else {
                return true;
            };
            let doc = match what {
                What::Doc(doc) => doc,
                What::Fill([]) => continue,
                What::Fill(all) if all.len() % 2 == 0 && mode == Mode::Several => return true,
                What::Fill(all) => {
                    next.push((mode, What::Fill(&all[1..])));
                    &all[0]
                }
            };
            match doc {
                Doc::Text(text) => room -= text.chars().count() as isize,
                Doc::Raw(text) => {
                    let line = text.lines().next().unwrap_or_default();
                    return room >= line.chars().count() as isize;
                }
                Doc::Line if mode == Mode::OneLine => room -= 1,
                Doc::Soft if mode == Mode::OneLine => {}
                Doc::Line | Doc::Soft | Doc::Hard | Doc::Blank => return true,
                Doc::Indent(doc) => next.push((mode, What::Doc(doc))),
                Doc::All(all) => next.extend(all.iter().rev().map(|d| (mode, What::Doc(d)))),
                Doc::Group { doc, broken, .. } => {
                    let mode = if *broken { Mode::Several } else { mode };
                    next.push((mode, What::Doc(doc)));
                }
                // On one line it's that with all of its pieces.
                Doc::Fill(all) if mode == Mode::OneLine => next.extend(all.iter().rev().map(|d| (mode, What::Doc(d)))),
                Doc::Fill(all) => next.push((mode, What::Fill(all))),
                Doc::Lines { filled, .. } => next.push((mode, What::Doc(filled))),
            }
        }
    }
}
