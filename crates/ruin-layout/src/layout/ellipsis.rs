//! `block-ellipsis`: what a text's last line ends in where a clamp cuts the text, or what comes after it.

use super::*;
use crate::text::{Band, FitLines, LineTrim, TextAlign, WrapStyle};

/// How many layouts of a text with an ellipsis are kept: at the widths it's measured at, then laid out at.
const KEPT: usize = 3;

/// What a text ends in when it's cut.
#[derive(Clone)]
pub(crate) struct Ending {
    text: Arc<str>,
    /// The text as a run, its style one of its block's.
    run: TextRun,
    /// Whether what's cut comes after the text, which is whole.
    pub(crate) cut: bool,
    laid: Vec<Laid>,
}

/// A paragraph with its ellipsis, and what it's of.
#[derive(Clone)]
struct Laid {
    width: Option<f32>,
    of: Arc<Paragraph>,
    paragraph: Arc<Paragraph>,
}

impl Leaf {
    /// What it ends in when it's cut, if anything.
    pub(crate) fn ending(&self) -> Option<&Ending> {
        self.rare.as_ref()?.ending.as_deref()
    }

    /// Takes whether what comes after it is cut, and says whether that's new.
    pub(crate) fn set_cut(&mut self, cut: bool) -> bool {
        let Some(ending) = self.rare.as_mut().and_then(|r| r.ending.as_mut()) else {
            return false;
        };
        std::mem::replace(&mut ending.cut, cut) != cut
    }

    /// Keeps only `lines` of its lines, or all, with what comes after it `cut` or not, and says whether that's new.
    pub(crate) fn clamp(&mut self, lines: Option<u16>, cut: bool) -> bool {
        let other = self.set_cut(cut) | (std::mem::replace(&mut self.max_lines, lines) != lines);
        if other {
            self.cache = Measures::NONE;
        }
        other
    }

    /// Whether a clamp cut what holds the `i`th of its floats and positioned boxes ([`Leaf::floats`]), its text laid out
    /// `width` wide beside `bands`: the line a float is met in, or the inline element that is a positioned box's
    /// containing block.
    pub(crate) fn cuts(&mut self, engine: &mut TextEngine, width: f32, bands: &[Band], i: usize, float: bool) -> bool {
        if self.max_lines.is_none() {
            return false;
        }
        let at = if float {
            let at = self.floats().and_then(|f| f.get(i));
            at.map(|at| (at & !(BLOCK_LEVEL | EDGED)) as usize)
        } else {
            self.held().and_then(|h| h.start(i))
        };
        let Some(at) = at else { return false };
        let params = self.params(Some(width + 1e-3), TextAlign::Left);
        let p = self.laid(engine, &params, bands);
        if !p.clamped {
            return false;
        }
        let Some(line) = p.lines.last() else { return true };
        // Spaces that end the line are on it, but not the line break after them.
        let text = &self.content.text;
        let end = line.range.end.min(text.len());
        let ends = text[..end].trim_end_matches('\n').len();
        let after = text[ends..].len() - text[ends..].trim_start_matches(' ').len();
        // A float is met in the line it's after the last of, but an element that starts there has nothing on it.
        at > ends + after || !float && at == ends + after
    }

    /// Its lines as `params` has them, beside `bands`, at the left and ending in its ellipsis: `None` when it has none, or
    /// isn't cut. Its content is as they have it when `keep`.
    pub(crate) fn ended(
        &mut self,
        engine: &mut TextEngine,
        params: &ParagraphParams,
        bands: &[Band],
        keep: bool,
    ) -> Option<Arc<Paragraph>> {
        let ending = self.ending()?;
        if params.width.is_none() || params.max_lines == Some(0) || !ending.cut && self.max_lines.is_none() {
            return None;
        }
        let cut = ending.cut;
        // Lines fitted to their width are first broken as they are, then fitted together.
        let mut each = ParagraphParams {
            align: TextAlign::Left,
            fit: None,
            ..*params
        };
        let fitted = params.fit.filter(|_| bands.is_empty());
        if fitted.is_some() {
            each.metrics.trim = LineTrim::default();
        }
        // Lines are cut first, and those left are balanced.
        let balanced = params.wrap_style == WrapStyle::Balance && fitted.is_none() && bands.is_empty();
        let rare = self.rare.as_mut()?;
        let balanced = balanced && rare.first.is_none();
        if balanced {
            each.wrap_style = WrapStyle::Auto;
        }
        let (p, content, styles) = match &mut rare.first {
            Some(first) => {
                let (p, content) = first.lay(engine, &each, bands);
                (p, content, first.line.run_styles.len() as u32)
            }
            None => {
                let content = self.content.clone();
                let (text, runs) = (&content.text, &content.runs);
                let p = if bands.is_empty() {
                    engine.layout_unaligned(text, runs, &each).0
                } else {
                    engine.layout_around(text, runs, &each, bands)
                };
                (p, content, 0)
            }
        };
        if !p.clamped && !cut {
            return None;
        }
        let ending = rare.ending.as_mut()?;
        let kept = |l: &&Laid| l.width == params.width && Arc::ptr_eq(&l.of, &p);
        let ended = match ending.laid.iter().find(kept) {
            Some(l) => l.paragraph.clone(),
            None => {
                let run = TextRun {
                    style: ending.run.style + styles,
                    ..ending.run.clone()
                };
                let end = (&*ending.text, &run);
                let mut e = engine.ended(&p, &content.text, &content.runs, &each, end);
                if balanced {
                    e = engine.ended_balanced(e, &content.text, &content.runs, &each, end);
                }
                if let Some(fit) = fitted {
                    let lines = match fit.lines {
                        FitLines::Box => FitLines::Consistent,
                        lines => lines,
                    };
                    let to = ParagraphParams {
                        align: TextAlign::Left,
                        fit: Some(crate::text::TextFit { lines, ..fit }),
                        ..*params
                    };
                    e = engine.fitted(&e, &content.text, &to);
                }
                let e = Arc::new(e);
                if ending.laid.len() == KEPT {
                    ending.laid.remove(0);
                }
                ending.laid.push(Laid {
                    width: params.width,
                    of: p,
                    paragraph: e.clone(),
                });
                e
            }
        };
        let ended = match self.first().map(|f| f.indent) {
            Some(indent) => self.sided_first(ended, &content, params, indent),
            None => self.sided(ended, moves::room(params)),
        };
        if keep {
            self.content = content;
        }
        Some(ended)
    }
}

impl Builder<'_> {
    /// What the text `content` of a block styled `style` ends in when a clamp cuts it, if anything: its style is one of
    /// the text's.
    pub(crate) fn ending(
        &mut self,
        owner: NodeId,
        style: &ComputedStyle,
        content: &mut Arc<InlineText>,
    ) -> Option<Box<Ending>> {
        let text = style.block_ellipsis()?;
        let (mut s, size) = self.run_style(owner, style);
        if style.writing_mode.is_vertical() {
            s.spacing.standing = spacing::standing(style, style.writing_mode);
        }
        let look = s.kept(owner);
        let known = content.run_styles.iter().position(|k| *k == look);
        let index = known.unwrap_or_else(|| {
            let styles = &mut Arc::make_mut(content).run_styles;
            styles.push(look);
            styles.len() - 1
        });
        // Line breaks are spaces in it, each few together one, and spaces collapse as in the text.
        let breaks = |c: char| matches!(c, '\n'..='\r' | '\u{85}' | '\u{2028}' | '\u{2029}');
        let whole;
        let text = if text.contains(breaks) {
            let mut one = String::with_capacity(text.len());
            let mut parts = text.split(breaks).filter(|p| !p.is_empty()).peekable();
            if text.starts_with(breaks) {
                one.push(' ');
            }
            while let Some(part) = parts.next() {
                one.push_str(part);
                if parts.peek().is_some() || text.ends_with(breaks) {
                    one.push(' ');
                }
            }
            whole = one;
            &whole
        } else {
            text
        };
        let text: Arc<str> = match style.white_space.collapse {
            WhiteSpaceCollapse::Collapse | WhiteSpaceCollapse::PreserveBreaks if text.contains("  ") => {
                let mut last = ' ';
                let once = text.chars().filter(|&c| {
                    let again = c == ' ' && last == ' ';
                    last = c;
                    !again
                });
                once.collect::<String>().into()
            }
            _ => text.into(),
        };
        Some(Box::new(Ending {
            run: TextRun {
                range: 0..text.len(),
                font: s.font,
                size,
                line_height: s.line_height,
                style: index as u32,
                letter_spacing: s.letter_spacing,
                language: s.language,
                inline_box: None,
                vertical_align: Default::default(),
                edges: [0.0; 2],
                spaces: crate::text::SpaceHandling::Hang,
                features: s.features,
                spacing: crate::text::RunSpacing { tab: None, ..s.spacing },
            },
            text,
            cut: false,
            laid: Vec::new(),
        }))
    }
}
