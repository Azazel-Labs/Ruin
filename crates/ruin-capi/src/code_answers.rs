//! What the host knows about the text in a code editor, such as a language server's answers: what's wrong with it, what
//! there's to say about a word, where something is defined, and what changes when it has another name.
//!
//! Experimental, as [`code_editor`](crate::code_editor) is, and declared with it.
//!
//! What's wrong is set when the host finds out, with [`ruin_document_set_code_problems`]. The rest is asked when someone
//! wants it, if the editor was told that the host answers:
//!
//! ```c
//! ruin_document_set_code_answers(doc, editor, RUIN_CODE_ANSWERS_HOVERS | RUIN_CODE_ANSWERS_DEFINITIONS);
//!
//! // After each frame's input, for all of the page's editors:
//! RuinCodeQuestion asked;
//! while (ruin_document_take_code_question(doc, &asked)) {
//!     if (asked.ask == RUIN_CODE_ASK_HOVER) {
//!         RuinCodeHoverPart parts[2] = {0};
//!         parts[0].kind = RUIN_CODE_HOVER_CODE;
//!         parts[0].language = RUIN_STR("rust");
//!         parts[0].text = RUIN_STR("let count: i32");
//!         parts[1].text = RUIN_STR("How many there are.");
//!         ruin_document_answer_code_hover(doc, asked.editor, asked.id, parts, 2, NULL);
//!     } else if (asked.ask == RUIN_CODE_ASK_DEFINITION) {
//!         RuinCodeTarget target = {0};
//!         target.range = my_definition(asked.line, asked.column);
//!         ruin_document_answer_code_definition(doc, asked.editor, asked.id, &target, 1);
//!     }
//! }
//! ```
//!
//! An answer can come frames later. One to a question that's no longer asked, as someone has gone elsewhere since, is
//! unchanged, and not a failure. In immediate mode, [`RuinUiResponse`](crate::immediate::RuinUiResponse)'s `node` can stand for the editor.
#![cfg_attr(abi, values(RuinCodeSeverity = RUIN_CODE_HINT RUIN_CODE_INFO RUIN_CODE_WARNING RUIN_CODE_ERROR, RuinCodeAsk = RUIN_CODE_ASK_*, RuinCodeHoverKind = RUIN_CODE_HOVER_*))]
#![cfg_attr(abi, flags(RuinCodeProblemFlags = RUIN_CODE_PROBLEM_*, RuinCodeAnswers = RUIN_CODE_ANSWERS_*))]

use ruin::Change;
use ruin::code::{Answers, Ask, Command, Edit, Editor, Hover, HoverPart, Problem, RenamePlace, Severity, Target};

use crate::code_suggestions::{RuinCodeEdit, RuinCodeRange, RuinSuggestion, editor, range, suggestion};
use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RuinChange, RuinStatus, RuinStr, keep, slice, string, with, with_change, with_status};

/// Something that could be better: three dots under it.
pub const RUIN_CODE_HINT: u32 = 0;
/// Something to know about the text.
pub const RUIN_CODE_INFO: u32 = 1;
pub const RUIN_CODE_WARNING: u32 = 2;
pub const RUIN_CODE_ERROR: u32 = 3;

/// [`RuinCodeProblem::flags`]: the text has no use, so it's faded.
pub const RUIN_CODE_PROBLEM_UNNECESSARY: u32 = 1;
/// [`RuinCodeProblem::flags`]: what the text names is going away, so it's crossed out.
pub const RUIN_CODE_PROBLEM_DEPRECATED: u32 = 2;

/// Something that's wrong with the text of a code editor.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeProblem {
    /// Where it is. It goes with the text as that's edited, until there are other problems.
    pub range: RuinCodeRange,
    /// How bad it is: `RUIN_CODE_HINT` to `RUIN_CODE_ERROR`.
    #[cfg_attr(abi, values(RuinCodeSeverity))]
    pub severity: u32,
    /// `RUIN_CODE_PROBLEM_*` flags.
    #[cfg_attr(abi, values(RuinCodeProblemFlags))]
    pub flags: u32,
    /// What's wrong, as plain text, which can have several lines.
    pub message: RuinStr,
    /// What found it, such as `rustc`. Can be empty.
    pub source: RuinStr,
    /// What that calls it, such as `E0308`. Can be empty.
    pub code: RuinStr,
}

/// What there's to say about what the mouse is on: [`ruin_document_answer_code_hover`].
pub const RUIN_CODE_ANSWERS_HOVERS: u32 = 1;
/// Where something is defined, for F12 and a click with Ctrl, or Command on a Mac: [`ruin_document_answer_code_definition`].
pub const RUIN_CODE_ANSWERS_DEFINITIONS: u32 = 2;
/// What changes when something has another name, for F2: [`ruin_document_answer_code_rename`].
pub const RUIN_CODE_ANSWERS_RENAMES: u32 = 4;
/// Which text is the name, before someone types another: [`ruin_document_answer_code_rename_place`]. Without this it's the
/// word at the cursor.
pub const RUIN_CODE_ANSWERS_RENAME_PLACES: u32 = 8;
/// More about the suggestion that's chosen, for a host that gives a long list at once and the rest of each when someone
/// looks at it: [`ruin_document_answer_code_suggestion`].
pub const RUIN_CODE_ANSWERS_SUGGESTION_DETAILS: u32 = 16;

const ANSWERS: u32 = RUIN_CODE_ANSWERS_HOVERS
    | RUIN_CODE_ANSWERS_DEFINITIONS
    | RUIN_CODE_ANSWERS_RENAMES
    | RUIN_CODE_ANSWERS_RENAME_PLACES
    | RUIN_CODE_ANSWERS_SUGGESTION_DETAILS;

/// What there's to say about what's there.
pub const RUIN_CODE_ASK_HOVER: u32 = 0;
/// Where what's there is defined.
pub const RUIN_CODE_ASK_DEFINITION: u32 = 1;
/// Which text is renamed there.
pub const RUIN_CODE_ASK_RENAME_PLACE: u32 = 2;
/// What changes, in this text and in other files, for what's there to have the name in [`RuinCodeQuestion::text`].
pub const RUIN_CODE_ASK_RENAME: u32 = 3;
/// To show [`RuinCodeQuestion::range`] of the file in [`RuinCodeQuestion::text`], where someone is going. There's no answer
/// to it. An editor that has the file shows it with [`ruin_document_show_code_place`].
pub const RUIN_CODE_ASK_OPEN: u32 = 4;
/// The rest of the suggestion that [`RuinCodeQuestion::suggestion`] says: someone has chosen it in the list, or taken it.
pub const RUIN_CODE_ASK_SUGGESTION: u32 = 5;

/// What a code editor asks the host about its text, which [`ruin_document_value`](crate::document::ruin_document_value) has.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeQuestion {
    /// The `code-editor` element that asks.
    pub editor: RuinNode,
    /// Which question of that editor's it is, for the answer.
    pub id: u64,
    /// The line that it's about, from 0.
    pub line: usize,
    /// How many bytes of the line are before what it's about.
    pub column: usize,
    /// What's asked: `RUIN_CODE_ASK_*`.
    #[cfg_attr(abi, values(RuinCodeAsk))]
    pub ask: u32,
    /// The new name or the file, for those that say so. Valid until the next call on the document.
    pub text: RuinStr,
    /// What to show of the file, with [`RUIN_CODE_ASK_OPEN`].
    pub range: RuinCodeRange,
    /// The [`id`](crate::code_suggestions::RuinSuggestion::id) of the one to say more about, with
    /// [`RUIN_CODE_ASK_SUGGESTION`].
    pub suggestion: u64,
}

/// Plain text.
pub const RUIN_CODE_HOVER_TEXT: u32 = 0;
/// Code in [`RuinCodeHoverPart::language`], colored as the editor's own text is.
pub const RUIN_CODE_HOVER_CODE: u32 = 1;
/// Text written in Markdown, as language servers send it. HTML in it is left out, and a picture is its description.
pub const RUIN_CODE_HOVER_MARKDOWN: u32 = 2;

/// A part of what's said about something.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeHoverPart {
    /// `RUIN_CODE_HOVER_*`.
    #[cfg_attr(abi, values(RuinCodeHoverKind))]
    pub kind: u32,
    pub text: RuinStr,
    /// The id of the language that code is in, such as `rust`.
    pub language: RuinStr,
}

/// A place to go to.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeTarget {
    /// The file it's in, by whatever name the host has for it. Empty is the one that the editor has.
    pub file: RuinStr,
    /// What's there, such as the name of a function. The cursor goes to its start.
    pub range: RuinCodeRange,
}

/// The flags of `RUIN_CODE_ANSWERS_*` as an editor has them.
pub(crate) fn answers(flags: u32) -> Result<Answers, Fail> {
    if flags & !ANSWERS != 0 {
        return Err(Fail::range(format!(
            "{flags:#x} has flags that aren't RUIN_CODE_ANSWERS_*"
        )));
    }
    let has = |flag| flags & flag != 0;
    Ok(Answers {
        hovers: has(RUIN_CODE_ANSWERS_HOVERS),
        definitions: has(RUIN_CODE_ANSWERS_DEFINITIONS),
        renames: has(RUIN_CODE_ANSWERS_RENAMES),
        rename_places: has(RUIN_CODE_ANSWERS_RENAME_PLACES),
        suggestion_details: has(RUIN_CODE_ANSWERS_SUGGESTION_DETAILS),
    })
}

/// A problem of the host's as an editor has it.
///
/// # Safety
///
/// Its strings are readable for their lengths.
unsafe fn problem(from: &RuinCodeProblem) -> Result<Problem, Fail> {
    let severity = match from.severity {
        RUIN_CODE_HINT => Severity::Hint,
        RUIN_CODE_INFO => Severity::Info,
        RUIN_CODE_WARNING => Severity::Warning,
        RUIN_CODE_ERROR => Severity::Error,
        other => return Err(Fail::range(format!("{other} isn't RUIN_CODE_HINT to RUIN_CODE_ERROR"))),
    };
    if from.flags & !(RUIN_CODE_PROBLEM_UNNECESSARY | RUIN_CODE_PROBLEM_DEPRECATED) != 0 {
        let why = format!("{:#x} has flags that aren't RUIN_CODE_PROBLEM_*", from.flags);
        return Err(Fail::range(why));
    }
    // SAFETY: the caller promises readable text.
    let (message, source, code) = unsafe { (string(from.message)?, string(from.source)?, string(from.code)?) };
    let mut problem = Problem::new(range(&from.range), severity, message).from(source, code);
    problem.unnecessary = from.flags & RUIN_CODE_PROBLEM_UNNECESSARY != 0;
    problem.deprecated = from.flags & RUIN_CODE_PROBLEM_DEPRECATED != 0;
    Ok(problem)
}

/// Says what's wrong with the text of a code editor, in the place of what was said before: `count` problems, in any order.
/// Each is underlined and goes with the text as that's edited. F8 goes from one to the next.
///
/// # Safety
///
/// `doc` is null or live. `all` is readable for `count`, and so are their strings. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(no = "a list of problems is made in each language's own way"))]
pub unsafe extern "C" fn ruin_document_set_code_problems(
    doc: *mut RuinDocument,
    node: RuinNode,
    all: *const RuinCodeProblem,
    count: usize,
) -> RuinChange {
    // SAFETY: the caller promises a live handle and readable problems.
    unsafe {
        with_change(doc, |d| {
            let all = slice(all, count)?.iter().map(|p| problem(p));
            let all: Vec<Problem> = all.collect::<Result<_, Fail>>()?;
            Ok(editor(d, node)?.set_problems(all))
        })
    }
}

/// Says what the host answers about a code editor's text, as `RUIN_CODE_ANSWERS_*` flags: for an editor in markup, or one
/// whose options leave it out. It isn't asked about the rest.
///
/// # Safety
///
/// `doc` is null or live.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_set_code_answers(
    doc: *mut RuinDocument,
    node: RuinNode,
    #[cfg_attr(abi, values(RuinCodeAnswers))] answers: u32,
) -> RuinChange {
    // SAFETY: the caller promises a live handle.
    unsafe {
        with_change(doc, |d| {
            let answers = self::answers(answers)?;
            Ok(editor(d, node)?.set_answers(answers))
        })
    }
}

/// Takes what a code editor asks the host into `out`: false when nothing is asked. Each question is taken once, whichever
/// of the page's editors asks it, and answered with the function that its `RUIN_CODE_ANSWERS_*` flag names, now or later.
///
/// # Safety
///
/// `doc` is null or live, and `out` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_take_code_question(doc: *mut RuinDocument, out: *mut RuinCodeQuestion) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let Some((editor, question)) = d.doc.take_code_question() else {
                return Ok(false);
            };
            let mut place = question.place..question.place;
            let mut suggestion = 0;
            let (ask, text) = match question.ask {
                Ask::Hover => (RUIN_CODE_ASK_HOVER, String::new()),
                Ask::Definition => (RUIN_CODE_ASK_DEFINITION, String::new()),
                Ask::RenamePlace => (RUIN_CODE_ASK_RENAME_PLACE, String::new()),
                Ask::Rename { to } => (RUIN_CODE_ASK_RENAME, to),
                Ask::Open(target) => {
                    place = target.range;
                    (RUIN_CODE_ASK_OPEN, target.file.unwrap_or_default())
                }
                Ask::Suggestion(id) => {
                    suggestion = id;
                    (RUIN_CODE_ASK_SUGGESTION, String::new())
                }
                other => return Err(Fail::range(format!("C has no number for {other:?}"))),
            };
            *out = RuinCodeQuestion {
                editor: editor.to_bits(),
                id: question.id,
                line: question.place.line,
                column: question.place.at,
                ask,
                text: keep(&mut d.out, &text),
                range: RuinCodeRange {
                    line: place.start.line,
                    column: place.start.at,
                    end_line: place.end.line,
                    end_column: place.end.at,
                },
                suggestion,
            };
            Ok(true)
        })
    }
}

/// Answers a question of editor `node`'s.
///
/// # Safety
///
/// `doc` is null or live.
unsafe fn answer(
    doc: *mut RuinDocument,
    node: RuinNode,
    with_it: impl FnOnce(&mut Editor) -> Result<Change, Fail>,
) -> RuinChange {
    // SAFETY: the caller promises a live handle where non-null.
    unsafe { with_change(doc, |d| with_it(editor(d, node)?)) }
}

/// Answers [`RUIN_CODE_ASK_HOVER`] with what's said about it: `count` parts, each under the one before. None is an answer
/// too. `range` is what they're about, and with null that's the word which was asked about.
///
/// # Safety
///
/// `doc` is null or live. `parts` is readable for `count`, and so are their strings. `range` is null or readable. No pointers
/// are retained.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    optional(range),
    element(no = "it answers a question that was taken from the document")
)]
pub unsafe extern "C" fn ruin_document_answer_code_hover(
    doc: *mut RuinDocument,
    node: RuinNode,
    id: u64,
    parts: *const RuinCodeHoverPart,
    count: usize,
    range: *const RuinCodeRange,
) -> RuinChange {
    // SAFETY: the caller promises a live handle, readable parts and a readable range where non-null.
    unsafe {
        answer(doc, node, |editor| {
            let part = |part: &RuinCodeHoverPart| {
                let text = string(part.text)?.to_owned();
                match part.kind {
                    RUIN_CODE_HOVER_TEXT => Ok(HoverPart::Text(text)),
                    RUIN_CODE_HOVER_CODE => Ok(HoverPart::Code {
                        language: string(part.language)?.to_owned(),
                        text,
                    }),
                    RUIN_CODE_HOVER_MARKDOWN => Ok(HoverPart::Markdown(text)),
                    other => Err(Fail::range(format!("{other} isn't a RUIN_CODE_HOVER_* value"))),
                }
            };
            let parts: Vec<HoverPart> = slice(parts, count)?.iter().map(part).collect::<Result<_, Fail>>()?;
            let mut hover = Hover::new(parts);
            hover.range = range.as_ref().map(self::range);
            Ok(editor.answer_hover(id, hover))
        })
    }
}

/// Answers [`RUIN_CODE_ASK_DEFINITION`] with each place that defines it, `count` of them, or none. With several, someone
/// who goes there goes to the first.
///
/// # Safety
///
/// `doc` is null or live. `all` is readable for `count`, and so are their strings. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(no = "it answers a question that was taken from the document"))]
pub unsafe extern "C" fn ruin_document_answer_code_definition(
    doc: *mut RuinDocument,
    node: RuinNode,
    id: u64,
    all: *const RuinCodeTarget,
    count: usize,
) -> RuinChange {
    // SAFETY: the caller promises a live handle and readable targets.
    unsafe {
        answer(doc, node, |editor| {
            let target = |target: &RuinCodeTarget| {
                let to = range(&target.range);
                Ok(match string(target.file)? {
                    "" => Target::here(to),
                    file => Target::in_file(file, to),
                })
            };
            let all: Vec<Target> = slice(all, count)?.iter().map(target).collect::<Result<_, Fail>>()?;
            Ok(editor.answer_definition(id, all))
        })
    }
}

/// Answers [`RUIN_CODE_ASK_RENAME_PLACE`]: `range` is the name, and with null it's the word that's there. The field for the
/// new name begins with `text`, or with the name when that's empty. When `refused` isn't empty, it can't have another
/// name, and that says why, at the cursor.
///
/// # Safety
///
/// `doc` is null or live, `range` null or readable, and the strings are readable for their lengths. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    optional(range),
    element(no = "it answers a question that was taken from the document")
)]
pub unsafe extern "C" fn ruin_document_answer_code_rename_place(
    doc: *mut RuinDocument,
    node: RuinNode,
    id: u64,
    range: *const RuinCodeRange,
    text: RuinStr,
    refused: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises a live handle, readable text and a readable range where non-null.
    unsafe {
        answer(doc, node, |editor| {
            let text = Some(string(text)?).filter(|text| !text.is_empty()).map(str::to_owned);
            let place = match (string(refused)?, range.as_ref()) {
                ("", None) if text.is_some() => {
                    return Err(Fail::range("text needs the range that it's for"));
                }
                ("", None) => RenamePlace::Word,
                ("", Some(range)) => RenamePlace::Text {
                    range: self::range(range),
                    text,
                },
                (why, _) => RenamePlace::No(why.to_owned()),
            };
            Ok(editor.answer_rename_place(id, place))
        })
    }
}

/// Answers [`RUIN_CODE_ASK_RENAME`] with what changes in this editor's text, `count` edits, which one undo takes back. What
/// changes in other files is the host's to do. When `refused` isn't empty, nothing changes, and that says why, at the
/// cursor. It fails when edits are over each other.
///
/// # Safety
///
/// `doc` is null or live. `edits` is readable for `count`, and so are their strings and `refused`. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(no = "it answers a question that was taken from the document"))]
pub unsafe extern "C" fn ruin_document_answer_code_rename(
    doc: *mut RuinDocument,
    node: RuinNode,
    id: u64,
    edits: *const RuinCodeEdit,
    count: usize,
    refused: RuinStr,
) -> RuinChange {
    // SAFETY: the caller promises a live handle and readable edits.
    unsafe {
        answer(doc, node, |editor| {
            let edit = |e: &RuinCodeEdit| Ok(Edit::new(range(&e.range), string(e.text)?));
            let edits: Vec<Edit> = slice(edits, count)?.iter().map(edit).collect::<Result<_, Fail>>()?;
            Ok(editor.answer_rename(
                id,
                match string(refused)? {
                    "" => Ok(edits),
                    why => Err(why.to_owned()),
                },
            ))
        })
    }
}

/// Answers [`RUIN_CODE_ASK_SUGGESTION`] with the same suggestion and what was left out of it, such as its documentation.
/// Its label, what it's compared with and what it replaces stay as they were in the list. When someone has taken it since,
/// its `edits` are made now, unless something before them has changed: then that's unchanged.
///
/// # Safety
///
/// `doc` is null or live. `all` is readable, and so are its strings, ranges and edits. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(
    abi,
    required(all),
    element(no = "it answers a question that was taken from the document")
)]
pub unsafe extern "C" fn ruin_document_answer_code_suggestion(
    doc: *mut RuinDocument,
    node: RuinNode,
    id: u64,
    all: *const RuinSuggestion,
) -> RuinChange {
    // SAFETY: the caller promises a live handle and a readable suggestion.
    unsafe {
        answer(doc, node, |editor| {
            let all = all.as_ref().ok_or_else(|| Fail::null("all"))?;
            Ok(editor.answer_suggestion(id, suggestion(all)?))
        })
    }
}

/// Does one of a code editor's commands, as its key does: `command` is VS Code's name for it, such as
/// `editor.action.commentLine`. It fails when there's none of that name.
///
/// # Safety
///
/// `doc` is null or live, and `command` is readable for its length.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_run_code_command(
    doc: *mut RuinDocument,
    node: RuinNode,
    command: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller promises a live handle and readable text.
    unsafe {
        with_status(doc, |d| {
            let name = string(command)?;
            let command = Command::named(name).ok_or_else(|| Fail::range(format!("there's no command {name:?}")))?;
            editor(d, node)?.run(command);
            Ok(())
        })
    }
}

/// Puts the cursor of a code editor at the start of `range`, which comes into view and is marked for a moment: for someone
/// who has gone there, such as by [`RUIN_CODE_ASK_OPEN`] from another file.
///
/// # Safety
///
/// `doc` is null or live.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_show_code_place(
    doc: *mut RuinDocument,
    node: RuinNode,
    range: RuinCodeRange,
) -> RuinStatus {
    // SAFETY: the caller promises a live handle.
    unsafe {
        with_status(doc, |d| {
            editor(d, node)?.show_place(self::range(&range));
            Ok(())
        })
    }
}

/// Says something at the cursor of a code editor, in a small box that goes with the next key or click: such as why what
/// someone asked for can't be done.
///
/// # Safety
///
/// `doc` is null or live, and `text` is readable for its length.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_show_code_notice(
    doc: *mut RuinDocument,
    node: RuinNode,
    text: RuinStr,
) -> RuinStatus {
    // SAFETY: the caller promises a live handle and readable text.
    unsafe {
        with_status(doc, |d| {
            let text = string(text)?;
            let editor = editor(d, node)?;
            let caret = editor.selections()[0].caret;
            editor.show_notice(caret, text);
            Ok(())
        })
    }
}
