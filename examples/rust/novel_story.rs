//! The visual novel's story, read from the page's `<novel-story>`, and when each letter of a line types.

use ruin::{Document, NodeId};

/// Seconds a letter takes to type, and how many times that a letter of a `slow` word does.
const LETTER: f64 = 0.034;
const SLOW: f64 = 4.0;

/// The words whose letters move by themselves: they're made of boxes, a word at a time.
const MOVING: [&str; 3] = ["wave", "shake", "glow"];

/// What someone does: as they start a line, or when the typing reaches a `<novel-cue>` in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cue {
    pub who: String,
    pub face: Option<String>,
    pub motion: Option<String>,
    pub emote: Option<String>,
    pub fx: Option<String>,
    /// Seconds the typing holds.
    pub wait: f64,
}

/// A piece of a line, as its markup has them.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text(String),
    /// An `<em>` with these classes starts, and ends.
    Open(String),
    Close,
    Cue(Cue),
}

#[derive(Clone, Debug)]
pub struct Line {
    pub start: Cue,
    pub enter: Vec<String>,
    pub leave: Vec<String>,
    pub goto: Option<String>,
    /// What's said, in each language.
    pub said: Vec<Vec<Piece>>,
}

#[derive(Clone, Debug)]
pub struct Answer {
    pub goto: String,
    /// Its words, in each language.
    pub words: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum Step {
    Place(String),
    Line(Line),
    Choice(Vec<Answer>),
}

pub struct Story {
    pub steps: Vec<Step>,
    /// Each step's `id`, for a `goto` to find it by.
    ids: Vec<Option<String>>,
}

impl Story {
    /// Reads the story under `root`, in the languages `langs`.
    pub fn read(doc: &Document, root: NodeId, langs: &[String]) -> Story {
        let mut story = Story {
            steps: Vec::new(),
            ids: Vec::new(),
        };
        for node in elements(doc, root) {
            let attr = |name: &str| doc.attr(node, name).map(str::to_owned);
            let list = |name: &str| -> Vec<String> {
                let names = doc.attr(node, name).unwrap_or_default();
                names.split_ascii_whitespace().map(str::to_owned).collect()
            };
            let step = match tag(doc, node) {
                "novel-place" => Step::Place(attr("name").unwrap_or_default()),
                "novel-line" => Step::Line(Line {
                    start: cue(doc, node),
                    enter: list("enter"),
                    leave: list("leave"),
                    goto: attr("goto"),
                    said: langs.iter().map(|l| pieces(doc, node, l)).collect(),
                }),
                "novel-choice" => Step::Choice(
                    elements(doc, node)
                        .into_iter()
                        .map(|option| Answer {
                            goto: doc.attr(option, "goto").unwrap_or_default().to_owned(),
                            words: langs.iter().map(|l| plain(&pieces(doc, option, l))).collect(),
                        })
                        .collect(),
                ),
                _ => continue,
            };
            story.steps.push(step);
            story.ids.push(attr("id"));
        }
        story
    }

    /// The step with this `id`.
    pub fn find(&self, id: &str) -> Option<usize> {
        self.ids.iter().position(|i| i.as_deref() == Some(id))
    }

    /// The step after step `at`: where it goes to, or else the next.
    pub fn after(&self, at: usize) -> usize {
        match &self.steps[at] {
            Step::Line(Line { goto: Some(id), .. }) => self.find(id).unwrap_or(at + 1),
            _ => at + 1,
        }
    }
}

/// `node`'s child elements.
pub fn elements(doc: &Document, node: NodeId) -> Vec<NodeId> {
    let tree = doc.tree();
    tree.children(node).filter(|&n| tree.element(n).is_some()).collect()
}

/// An element's tag, or nothing for any other node.
pub fn tag(doc: &Document, node: NodeId) -> &str {
    doc.tree().element(node).map_or("", |e| doc.atoms().name(e.tag))
}

fn cue(doc: &Document, node: NodeId) -> Cue {
    let attr = |name: &str| doc.attr(node, name).map(str::to_owned);
    Cue {
        who: attr("who").unwrap_or_default(),
        face: attr("face"),
        motion: attr("move"),
        emote: attr("emote"),
        fx: attr("fx"),
        wait: doc.attr(node, "wait").and_then(|w| w.parse().ok()).unwrap_or(0.0),
    }
}

/// What the `<p>` of language `lang` under `node` says.
fn pieces(doc: &Document, node: NodeId, lang: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    if let Some(p) = elements(doc, node)
        .into_iter()
        .find(|&p| doc.attr(p, "lang") == Some(lang))
    {
        collect(doc, p, &mut out);
    }
    out
}

fn collect(doc: &Document, node: NodeId, out: &mut Vec<Piece>) {
    for child in doc.tree().children(node) {
        if let Some(text) = doc.tree().get(child).and_then(|n| n.text()) {
            out.push(Piece::Text(text.to_owned()));
        } else if tag(doc, child) == "novel-cue" {
            out.push(Piece::Cue(cue(doc, child)));
        } else {
            out.push(Piece::Open(doc.attr(child, "class").unwrap_or_default().to_owned()));
            collect(doc, child, out);
            out.push(Piece::Close);
        }
    }
}

/// The words of `pieces` alone.
pub fn plain(pieces: &[Piece]) -> String {
    let mut out = String::new();
    for piece in pieces {
        if let Piece::Text(t) = piece {
            out.push_str(t);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A piece of a line with the time it's typed at, in seconds from the line's start.
#[derive(Clone, Debug, PartialEq)]
pub enum Typed {
    /// An `<em>` starts: with its classes, and its time if it lands whole (a `stamp`).
    Open(String, Option<f64>),
    /// A word of an `<em>` whose letters move starts: a box.
    Word,
    /// The `Open` or `Word` last started ends.
    Close,
    /// Letters that show together: one, or a whole word where its letters can't part.
    Letter(String, f64),
    /// Text with no time of its own: spaces, and what's in a stamp.
    Still(String),
}

/// A line laid out in time.
pub struct Script {
    pub typed: Vec<Typed>,
    pub cues: Vec<(f64, Cue)>,
    /// When the last letter has typed and the last cue has played.
    pub end: f64,
}

/// Times `pieces`. With `joined`, for a script whose letters join, the letters of a word that moves stay together
/// and the word moves whole.
pub fn script(pieces: &[Piece], joined: bool) -> Script {
    let mut out = Script {
        typed: Vec::new(),
        cues: Vec::new(),
        end: 0.0,
    };
    // Each open `<em>`'s classes, from the outermost.
    let mut open: Vec<&str> = Vec::new();
    let has = |open: &[&str], class: &str| open.iter().any(|c| c.split_ascii_whitespace().any(|c| c == class));
    let mut at = 0.0;
    // The pause a comma or a full stop asks for, taken before whatever comes after it.
    let mut pause = 0.0;
    for piece in pieces {
        match piece {
            Piece::Open(classes) => {
                open.push(classes);
                let stamp = has(&open, "stamp");
                if stamp {
                    at += pause;
                    pause = 0.0;
                }
                out.typed.push(Typed::Open(classes.clone(), stamp.then_some(at)));
            }
            Piece::Close => {
                open.pop();
                out.typed.push(Typed::Close);
            }
            Piece::Cue(cue) => {
                at += pause;
                pause = 0.0;
                out.cues.push((at, cue.clone()));
                at += cue.wait;
            }
            Piece::Text(text) if has(&open, "stamp") => {
                out.typed.push(Typed::Still(text.clone()));
                at += LETTER * 8.0;
            }
            Piece::Text(text) => {
                let each = LETTER * if has(&open, "slow") { SLOW } else { 1.0 };
                let moving = MOVING.iter().any(|m| has(&open, m));
                for part in words(text) {
                    if part.starts_with(char::is_whitespace) {
                        out.typed.push(Typed::Still(" ".into()));
                        at += each;
                        continue;
                    }
                    at += pause;
                    if moving {
                        out.typed.push(Typed::Word);
                    }
                    if moving && joined {
                        out.typed.push(Typed::Letter(part.to_owned(), at));
                        at += each * part.chars().count() as f64;
                    } else {
                        for letter in letters(part) {
                            out.typed.push(Typed::Letter(letter.to_owned(), at));
                            at += each;
                        }
                    }
                    if moving {
                        out.typed.push(Typed::Close);
                    }
                    pause = part.chars().next_back().map_or(0.0, rest);
                }
            }
        }
    }
    out.end = at;
    out
}

/// How long the typing rests after a word that ends in `c`.
fn rest(c: char) -> f64 {
    match c {
        ',' | ';' | ':' | '،' | '؛' => 0.13,
        '.' | '!' | '?' | '؟' | '…' => 0.3,
        _ => 0.0,
    }
}

/// `text` cut into words and the spaces between them.
fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    let mut space = None;
    for (i, c) in text.char_indices() {
        let is = c.is_whitespace();
        if space.is_some_and(|s| s != is) {
            out.push(&text[from..i]);
            from = i;
        }
        space = Some(is);
    }
    if from < text.len() {
        out.push(&text[from..]);
    }
    out
}

/// `word` cut into what types as one letter: a letter with its marks, and Arabic's lam with the alef after it, which
/// are one glyph.
fn letters(word: &str) -> Vec<&str> {
    let mut starts = Vec::new();
    let mut base = '\0';
    for (i, c) in word.char_indices() {
        let mark = matches!(c, '\u{300}'..='\u{36f}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{200d}' | '\u{fe0f}');
        let ligature = base == 'ل' && matches!(c, 'ا' | 'أ' | 'إ' | 'آ');
        if starts.is_empty() || !(mark || ligature) {
            starts.push(i);
        }
        if !mark {
            base = c;
        }
    }
    let ends = starts.iter().skip(1).copied().chain([word.len()]);
    starts.iter().zip(ends).map(|(&a, b)| &word[a..b]).collect()
}
