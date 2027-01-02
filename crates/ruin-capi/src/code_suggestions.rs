//! What a code editor suggests as someone types: the words in its text, its language's snippets, and what the host knows,
//! such as a language server's answers.
//!
//! Experimental, as [`code_editor`](crate::code_editor) is, and declared with it.
//!
//! An editor asks the host when its [`RuinCodeSuggesting`] has [`RUIN_SUGGEST_APP`]. The host takes the questions, and
//! answers each at once or later:
//!
//! ```c
//! RuinCodeSuggesting suggesting = {0};
//! suggesting.flags = RUIN_SUGGEST_APP;
//! suggesting.characters = RUIN_STR(".");
//! options.suggesting = &suggesting; // of ruin_ui_code_editor; or ruin_document_set_code_suggesting
//!
//! // After each frame's input, for all of the page's editors:
//! RuinSuggestionsWanted wanted;
//! while (ruin_document_take_suggestions_wanted(doc, &wanted)) {
//!     RuinSuggestion all[2] = {0};
//!     all[0].label = RUIN_STR("push");
//!     all[0].kind = RUIN_SUGGESTION_METHOD;
//!     all[0].text = RUIN_STR("push(${1:value})$0");
//!     all[0].flags = RUIN_SUGGESTION_IS_SNIPPET;
//!     all[1].label = RUIN_STR("len");
//!     all[1].kind = RUIN_SUGGESTION_METHOD;
//!     ruin_document_suggest(doc, wanted.editor, wanted.id, all, 2, RUIN_SUGGESTED_ALL);
//! }
//! ```
#![cfg_attr(abi, values(RuinSuggestReason = RUIN_SUGGEST_REASON_*, RuinSuggested = RUIN_SUGGESTED_*, RuinSuggestionKind = RUIN_SUGGESTION_*))]
#![cfg_attr(abi, flags(RuinSuggestFlags = RUIN_SUGGEST_*, RuinSuggestionFlags = RUIN_SUGGESTION_IS_SNIPPET RUIN_SUGGESTION_KEEPS_INDENTATION RUIN_SUGGESTION_PRESELECT RUIN_SUGGESTION_DEPRECATED RUIN_SUGGESTION_MARKDOWN))]

use ruin::code::{Command, Edit, Place, SuggestReason, Suggested, Suggesting, Suggestion, SuggestionKind};
use ruin::{Change, NodeId};

use crate::document::{RuinDocument, RuinNode};
use crate::ffi::{Fail, RuinChange, RuinStr, slice, string, with, with_change};

/// [`RuinCodeSuggesting::flags`]: suggestions don't come by themselves when a word is begun, but only when asked for:
/// with Ctrl+Space, or one of [`RuinCodeSuggesting::characters`].
pub const RUIN_SUGGEST_WHEN_ASKED: u32 = 1;
/// [`RuinCodeSuggesting::flags`]: the words in the text aren't suggested. They are when the host has nothing.
pub const RUIN_SUGGEST_NO_WORDS: u32 = 2;
/// [`RuinCodeSuggesting::flags`]: the language's snippets aren't suggested.
pub const RUIN_SUGGEST_NO_SNIPPETS: u32 = 4;
/// [`RuinCodeSuggesting::flags`]: the host suggests too. It's asked with [`ruin_document_take_suggestions_wanted`] and
/// answers with [`ruin_document_suggest`].
pub const RUIN_SUGGEST_APP: u32 = 8;

const SUGGEST_FLAGS: u32 =
    RUIN_SUGGEST_WHEN_ASKED | RUIN_SUGGEST_NO_WORDS | RUIN_SUGGEST_NO_SNIPPETS | RUIN_SUGGEST_APP;

/// A word was begun.
pub const RUIN_SUGGEST_REASON_TYPING: u32 = 0;
/// One of [`RuinCodeSuggesting::characters`] was typed.
pub const RUIN_SUGGEST_REASON_CHARACTER: u32 = 1;
/// Someone asked for them.
pub const RUIN_SUGGEST_REASON_COMMAND: u32 = 2;
/// More was typed, and what the host gave before wasn't all there is.
pub const RUIN_SUGGEST_REASON_INCOMPLETE: u32 = 3;

/// Every suggestion that could go there, so the editor narrows them down by itself as more is typed.
pub const RUIN_SUGGESTED_ALL: u32 = 0;
/// Some of them. It's asked again when more is typed, as others may fit then.
pub const RUIN_SUGGESTED_PART: u32 = 1;

/// A property, and what a suggestion is that says nothing else.
pub const RUIN_SUGGESTION_PROPERTY: u32 = 0;
pub const RUIN_SUGGESTION_METHOD: u32 = 1;
pub const RUIN_SUGGESTION_FUNCTION: u32 = 2;
pub const RUIN_SUGGESTION_CONSTRUCTOR: u32 = 3;
pub const RUIN_SUGGESTION_FIELD: u32 = 4;
pub const RUIN_SUGGESTION_VARIABLE: u32 = 5;
pub const RUIN_SUGGESTION_CLASS: u32 = 6;
pub const RUIN_SUGGESTION_STRUCT: u32 = 7;
pub const RUIN_SUGGESTION_INTERFACE: u32 = 8;
pub const RUIN_SUGGESTION_MODULE: u32 = 9;
pub const RUIN_SUGGESTION_EVENT: u32 = 10;
pub const RUIN_SUGGESTION_OPERATOR: u32 = 11;
pub const RUIN_SUGGESTION_UNIT: u32 = 12;
pub const RUIN_SUGGESTION_VALUE: u32 = 13;
pub const RUIN_SUGGESTION_CONSTANT: u32 = 14;
pub const RUIN_SUGGESTION_ENUM: u32 = 15;
pub const RUIN_SUGGESTION_ENUM_MEMBER: u32 = 16;
pub const RUIN_SUGGESTION_KEYWORD: u32 = 17;
pub const RUIN_SUGGESTION_TEXT: u32 = 18;
pub const RUIN_SUGGESTION_COLOR: u32 = 19;
pub const RUIN_SUGGESTION_FILE: u32 = 20;
pub const RUIN_SUGGESTION_REFERENCE: u32 = 21;
pub const RUIN_SUGGESTION_FOLDER: u32 = 22;
pub const RUIN_SUGGESTION_TYPE_PARAMETER: u32 = 23;
pub const RUIN_SUGGESTION_SNIPPET: u32 = 24;

/// The kinds, by their number.
const KINDS: [SuggestionKind; 25] = [
    SuggestionKind::Property,
    SuggestionKind::Method,
    SuggestionKind::Function,
    SuggestionKind::Constructor,
    SuggestionKind::Field,
    SuggestionKind::Variable,
    SuggestionKind::Class,
    SuggestionKind::Struct,
    SuggestionKind::Interface,
    SuggestionKind::Module,
    SuggestionKind::Event,
    SuggestionKind::Operator,
    SuggestionKind::Unit,
    SuggestionKind::Value,
    SuggestionKind::Constant,
    SuggestionKind::Enum,
    SuggestionKind::EnumMember,
    SuggestionKind::Keyword,
    SuggestionKind::Text,
    SuggestionKind::Color,
    SuggestionKind::File,
    SuggestionKind::Reference,
    SuggestionKind::Folder,
    SuggestionKind::TypeParameter,
    SuggestionKind::Snippet,
];

/// What a code editor suggests, and when. All zero is what an editor does by itself: words and snippets, as someone types.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeSuggesting {
    /// `RUIN_SUGGEST_*` flags.
    #[cfg_attr(abi, values(RuinSuggestFlags))]
    pub flags: u32,
    /// Typing one of these asks the host at once, such as `.` in most languages.
    pub characters: RuinStr,
}

/// What the host is asked: what can go at a place in an editor's text, which
/// [`ruin_document_value`](crate::document::ruin_document_value) has.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinSuggestionsWanted {
    /// The `code-editor` element that asks.
    pub editor: RuinNode,
    /// Which question of that editor's it is, for the answer.
    pub id: u64,
    /// The line that the cursor is in, from 0.
    pub line: usize,
    /// How many bytes of the line are before the cursor.
    pub column: usize,
    /// Why it's asked: `RUIN_SUGGEST_REASON_*`.
    #[cfg_attr(abi, values(RuinSuggestReason))]
    pub reason: u32,
    /// The character that was typed, as its Unicode number, with [`RUIN_SUGGEST_REASON_CHARACTER`]; else 0.
    pub character: u32,
}

/// Part of an editor's text: from one place to another, each a line, from 0, and how many bytes of it are before the place.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeRange {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

/// Text put in the place of other text.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinCodeEdit {
    pub range: RuinCodeRange,
    pub text: RuinStr,
}

/// [`RuinSuggestion::flags`]: its text is a snippet, as in VS Code's files: `$1` is a place to go to with Tab.
pub const RUIN_SUGGESTION_IS_SNIPPET: u32 = 1;
/// [`RuinSuggestion::flags`]: its text's lines are put in as they are, and not indented as the line they're put in.
pub const RUIN_SUGGESTION_KEEPS_INDENTATION: u32 = 2;
/// [`RuinSuggestion::flags`]: it's the one that's chosen first of those that fit best.
pub const RUIN_SUGGESTION_PRESELECT: u32 = 4;
/// [`RuinSuggestion::flags`]: it's crossed out.
pub const RUIN_SUGGESTION_DEPRECATED: u32 = 8;
/// [`RuinSuggestion::flags`]: its documentation is written in Markdown, as language servers' is.
pub const RUIN_SUGGESTION_MARKDOWN: u32 = 16;

const SUGGESTION_FLAGS: u32 = RUIN_SUGGESTION_IS_SNIPPET
    | RUIN_SUGGESTION_KEEPS_INDENTATION
    | RUIN_SUGGESTION_PRESELECT
    | RUIN_SUGGESTION_DEPRECATED
    | RUIN_SUGGESTION_MARKDOWN;

/// Something to put in the text for someone who's typing. All but the label can be zero.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RuinSuggestion {
    /// What the list shows, and what's put in when `text` is empty. One without a label isn't offered.
    pub label: RuinStr,
    /// What's right after the label in the list and isn't looked at, such as a function's parameters.
    pub label_detail: RuinStr,
    /// What's at the other end of the list's row, such as the file it's from.
    pub description: RuinStr,
    /// What it is, which its icon says: `RUIN_SUGGESTION_PROPERTY` to `RUIN_SUGGESTION_SNIPPET`.
    #[cfg_attr(abi, values(RuinSuggestionKind))]
    pub kind: u32,
    /// `RUIN_SUGGESTION_IS_SNIPPET` and the four after it.
    #[cfg_attr(abi, values(RuinSuggestionFlags))]
    pub flags: u32,
    /// A line about it, such as its type.
    pub detail: RuinStr,
    /// More about it, as plain text, or Markdown with `RUIN_SUGGESTION_MARKDOWN`.
    pub documentation: RuinStr,
    /// What's put in, when that isn't the label.
    pub text: RuinStr,
    /// What it's sorted by when it fits what's typed as well as others do, when that isn't the label.
    pub sort: RuinStr,
    /// What's compared with what's typed, when that isn't the label.
    pub filter: RuinStr,
    /// What's replaced, which is on the cursor's line and has the cursor in it or at its edge, or the suggestion isn't
    /// offered. With null, it's the word before the cursor.
    #[cfg_attr(abi, optional)]
    pub range: *const RuinCodeRange,
    /// What Shift and Enter replaces, which begins where `range` does. With null, it's `range` or the whole word.
    #[cfg_attr(abi, optional)]
    pub wide_range: *const RuinCodeRange,
    /// Typing one of these takes it, and then types the character.
    pub commit_characters: RuinStr,
    /// What else changes in the text, such as a line at its top that brings a name in: `edit_count` of them.
    pub edits: *const RuinCodeEdit,
    pub edit_count: usize,
    /// What's done once it's in the text, by VS Code's name for it, such as `editor.action.triggerSuggest`.
    pub command: RuinStr,
    /// A number of the host's own for it, which [`RuinCodeQuestion`](crate::code_answers::RuinCodeQuestion) has when it
    /// asks for the rest of it. The editor doesn't look at it.
    pub id: u64,
}

/// The host's settings as an editor has them.
///
/// # Safety
///
/// `characters` is readable for its length.
pub(crate) unsafe fn suggesting(from: &RuinCodeSuggesting) -> Result<Suggesting, Fail> {
    if from.flags & !SUGGEST_FLAGS != 0 {
        return Err(Fail::range(format!(
            "{:#x} has flags that aren't RUIN_SUGGEST_*",
            from.flags
        )));
    }
    let has = |flag| from.flags & flag != 0;
    Ok(Suggesting {
        as_typed: !has(RUIN_SUGGEST_WHEN_ASKED),
        words: !has(RUIN_SUGGEST_NO_WORDS),
        snippets: !has(RUIN_SUGGEST_NO_SNIPPETS),
        app: has(RUIN_SUGGEST_APP),
        // SAFETY: the caller promises readable text.
        characters: unsafe { string(from.characters)? }.to_owned(),
    })
}

pub(crate) fn range(r: &RuinCodeRange) -> std::ops::Range<Place> {
    Place::new(r.line, r.column)..Place::new(r.end_line, r.end_column)
}

/// A suggestion of the host's as an editor has it.
///
/// # Safety
///
/// Its strings are readable for their lengths, its ranges null or readable, and its edits readable for their count.
pub(crate) unsafe fn suggestion(from: &RuinSuggestion) -> Result<Suggestion, Fail> {
    let kind = (KINDS.get(from.kind as usize))
        .ok_or_else(|| Fail::range(format!("{} isn't a RUIN_SUGGESTION_* kind", from.kind)))?;
    if from.flags & !SUGGESTION_FLAGS != 0 {
        let why = format!("{:#x} has flags that a suggestion doesn't", from.flags);
        return Err(Fail::range(why));
    }
    let has = |flag| from.flags & flag != 0;
    // SAFETY: the caller promises readable text, ranges and edits.
    unsafe {
        let own = |text| string(text).map(str::to_owned);
        let given = |text| own(text).map(|text| Some(text).filter(|text| !text.is_empty()));
        let edits = slice(from.edits, from.edit_count)?.iter();
        let edits = edits.map(|e| Ok(Edit::new(range(&e.range), own(e.text)?)));
        let then = match string(from.command)? {
            "" => None,
            name => Some(Command::named(name).ok_or_else(|| Fail::range(format!("there's no command {name:?}")))?),
        };
        Ok(Suggestion {
            id: from.id,
            label: own(from.label)?,
            label_detail: own(from.label_detail)?,
            description: own(from.description)?,
            kind: *kind,
            detail: own(from.detail)?,
            documentation: own(from.documentation)?,
            documentation_is_markdown: has(RUIN_SUGGESTION_MARKDOWN),
            text: given(from.text)?,
            is_snippet: has(RUIN_SUGGESTION_IS_SNIPPET),
            keeps_indentation: has(RUIN_SUGGESTION_KEEPS_INDENTATION),
            sort: given(from.sort)?,
            filter: given(from.filter)?,
            range: from.range.as_ref().map(range),
            wide_range: from.wide_range.as_ref().map(range),
            commit_characters: own(from.commit_characters)?,
            edits: edits.collect::<Result<_, Fail>>()?,
            preselect: has(RUIN_SUGGESTION_PRESELECT),
            deprecated: has(RUIN_SUGGESTION_DEPRECATED),
            then,
        })
    }
}

/// The code editor that `node` is, or what's wrong with it.
pub(crate) fn editor(d: &mut RuinDocument, node: RuinNode) -> Result<&mut ruin::code::Editor, Fail> {
    let node: NodeId = d.node(node)?;
    let why = || Fail::range("it isn't a code-editor element");
    d.doc.code_editor_mut(node).ok_or_else(why)
}

/// Says what a code editor suggests, and when: for one in markup, or one whose options leave it out.
///
/// # Safety
///
/// `doc` is null or live, and `suggesting` is null or readable, with text that's readable for its length.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(method))]
pub unsafe extern "C" fn ruin_document_set_code_suggesting(
    doc: *mut RuinDocument,
    node: RuinNode,
    suggesting: *const RuinCodeSuggesting,
) -> RuinChange {
    // SAFETY: the caller promises a live handle and readable settings where non-null.
    unsafe {
        with_change(doc, |d| {
            let given = suggesting.as_ref().ok_or_else(|| Fail::null("suggesting"))?;
            let given = self::suggesting(given)?;
            Ok(editor(d, node)?.set_suggesting(given))
        })
    }
}

/// Takes what the host is asked to suggest into `out`: false when nothing is asked. Each question is taken once, whichever
/// of the page's editors asks it, and answered with [`ruin_document_suggest`], now or later.
///
/// # Safety
///
/// `doc` is null or live, and `out` null or writable.
#[unsafe(no_mangle)]
#[cfg_attr(abi, required(out))]
pub unsafe extern "C" fn ruin_document_take_suggestions_wanted(
    doc: *mut RuinDocument,
    out: *mut RuinSuggestionsWanted,
) -> bool {
    // SAFETY: the caller promises a live handle and writable output where non-null.
    unsafe {
        with(doc, false, |d| {
            let out = out.as_mut().ok_or_else(|| Fail::null("out"))?;
            let Some((editor, wanted)) = d.doc.take_suggestions_wanted() else {
                return Ok(false);
            };
            let (reason, character) = match wanted.reason {
                SuggestReason::Typing => (RUIN_SUGGEST_REASON_TYPING, 0),
                SuggestReason::Character(c) => (RUIN_SUGGEST_REASON_CHARACTER, c as u32),
                SuggestReason::Command => (RUIN_SUGGEST_REASON_COMMAND, 0),
                SuggestReason::Incomplete => (RUIN_SUGGEST_REASON_INCOMPLETE, 0),
            };
            *out = RuinSuggestionsWanted {
                editor: editor.to_bits(),
                id: wanted.id,
                line: wanted.place.line,
                column: wanted.place.at,
                reason,
                character,
            };
            Ok(true)
        })
    }
}

/// Answers a question that [`ruin_document_take_suggestions_wanted`] gave, by its editor and `id`, with `count`
/// suggestions. `given` says whether they're all there are: `RUIN_SUGGESTED_*`.
///
/// The editor sorts them, and keeps those that fit what's typed as more is. An answer to a question that's no longer asked,
/// as someone has gone elsewhere since, is unchanged, and not a failure.
///
/// # Safety
///
/// `doc` is null or live. `all` is readable for `count`, and so is what each points to. No pointers are retained.
#[unsafe(no_mangle)]
#[cfg_attr(abi, element(no = "it answers a question that was taken from the document"))]
pub unsafe extern "C" fn ruin_document_suggest(
    doc: *mut RuinDocument,
    node: RuinNode,
    id: u64,
    all: *const RuinSuggestion,
    count: usize,
    #[cfg_attr(abi, values(RuinSuggested))] given: u32,
) -> RuinChange {
    // SAFETY: the caller promises a live handle and readable suggestions.
    unsafe {
        with_change(doc, |d| {
            let editor = editor(d, node)?;
            let given = match given {
                RUIN_SUGGESTED_ALL => Suggested::All,
                RUIN_SUGGESTED_PART => Suggested::Part,
                _ => return Err(Fail::range(format!("{given} isn't a RUIN_SUGGESTED_* value"))),
            };
            let all = slice(all, count)?.iter().map(|s| suggestion(s));
            let all: Vec<Suggestion> = all.collect::<Result<_, Fail>>()?;
            if editor.suggestions_wanted().is_none_or(|wanted| wanted.id != id) {
                return Ok(Change::Unchanged);
            }
            Ok(editor.suggest(id, all, given))
        })
    }
}
