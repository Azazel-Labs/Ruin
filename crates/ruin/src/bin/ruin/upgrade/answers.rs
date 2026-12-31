//! `with c-answers`: C functions that answer with something else than they did, in calls that a C compiler still takes.
//! `ruin_document_set_text(…) == RUIN_OK` was a success, and now it's a failure, as `RUIN_CHANGE_FAILED` is 0 too.

use std::ops::Range;

use super::code::Language;
use super::css::{Found, What};

/// These answered with a `RuinStatus`, and answer with a `RuinChange`.
const STATUS: &[&str] = &[
    "ruin_answer_set",
    "ruin_core_set_atlas_budget",
    "ruin_core_set_blocks",
    "ruin_core_set_draws_3d",
    "ruin_core_set_image_budget",
    "ruin_core_set_layer_budget",
    "ruin_core_set_reads_blocks",
    "ruin_core_set_time",
    "ruin_core_set_view",
    "ruin_document_lottie_set_speed",
    "ruin_document_set_acting_as",
    "ruin_document_set_attr",
    "ruin_document_set_class",
    "ruin_document_set_class_id",
    "ruin_document_set_cues",
    "ruin_document_set_edit_menu",
    "ruin_document_set_effect_input",
    "ruin_document_set_env_variables",
    "ruin_document_set_event_log",
    "ruin_document_set_image_rgba",
    "ruin_document_set_image_texture",
    "ruin_document_set_image_texture_as",
    "ruin_document_set_in_world",
    "ruin_document_set_input_distances",
    "ruin_document_set_input_hints",
    "ruin_document_set_input_user",
    "ruin_document_set_jobs",
    "ruin_document_set_keyboard_mode",
    "ruin_document_set_media_input",
    "ruin_document_set_media_preferences",
    "ruin_document_set_media_resolution",
    "ruin_document_set_media_screen",
    "ruin_document_set_pad",
    "ruin_document_set_perf_overlay_budget",
    "ruin_document_set_perf_overlay_key",
    "ruin_document_set_player_input",
    "ruin_document_set_playing_with",
    "ruin_document_set_samples3d",
    "ruin_document_set_screen_density",
    "ruin_document_set_screen_kind",
    "ruin_document_set_site",
    "ruin_document_set_stylesheet",
    "ruin_document_set_stylesheet_origin",
    "ruin_document_set_system_accent",
    "ruin_document_set_system_fonts",
    "ruin_document_set_text",
    "ruin_document_set_theme",
    "ruin_document_set_time",
    "ruin_document_set_touch_adjustment",
    "ruin_document_set_touch_editing",
    "ruin_document_set_touch_place",
    "ruin_document_set_update_timing",
    "ruin_model_set",
    "ruin_model_set_list",
    "ruin_model_set_list_value",
    "ruin_model_set_record",
    "ruin_model_set_translator",
    "ruin_scene_clear",
    "ruin_scene_pin",
    "ruin_scene_set_class",
    "ruin_scene_set_light",
    "ruin_scene_set_material",
    "ruin_scene_set_mesh",
    "ruin_scene_set_model",
    "ruin_scene_set_name",
    "ruin_scene_set_property",
    "ruin_scene_set_shape",
    "ruin_scene_set_transform",
    "ruin_scene_use_material",
    "ruin_string_set",
    "ruin_view3d_end",
    "ruin_view3d_fit",
    "ruin_view3d_fit_points",
    "ruin_view3d_pin",
    "ruin_view3d_rank_pin",
    "ruin_view3d_remove",
    "ruin_view3d_set_camera",
    "ruin_view3d_set_samples",
    "ruin_view3d_unpin",
    "ruin_view3d_unrank_pin",
];

/// These answered with a `bool`, and answer with a `RuinChange`.
const BOOL: &[&str] = &[
    "ruin_document_focus",
    "ruin_document_scroll_to",
    "ruin_document_select_option",
    "ruin_document_set_checked",
    "ruin_document_set_custom_state",
    "ruin_document_set_indeterminate",
    "ruin_document_set_option_selected",
    "ruin_document_set_target",
    "ruin_document_set_value",
];

/// These answered with 1, 0 or -1, and answer with a `bool`.
const QUESTIONS: &[&str] = &[
    "ruin_document_checked",
    "ruin_document_indeterminate",
    "ruin_document_is_open",
    "ruin_document_is_valid",
    "ruin_document_option_selected",
];

const NOW_CHANGE: &str = "this answers with a `RuinChange` now, where `RUIN_CHANGE_FAILED` is 0, as `RUIN_OK` is: see what's \
                          done with the answer";
const WAS_BOOL: &str = "this answers with a `RuinChange` now: `== RUIN_CHANGED` is what `true` was, and what was so already \
                        isn't `false` any more, but `RUIN_UNCHANGED`";
const NO_LONGER_MINUS: &str =
    "this answers with a `bool` now: it's `false`, not -1, for an element that it doesn't fit";

/// Finds the calls to change in `code`, which starts `at` in its file. `rest` is what's neither a string nor a comment.
pub fn find(code: &str, at: usize, lang: Language, rest: &[Range<usize>], out: &mut Vec<Found>) {
    // C#'s own types of these don't mix.
    if !matches!(lang, Language::C | Language::Lua) || !code.contains("ruin_") {
        return;
    }
    // A string is an argument like another, and a comment is a space.
    let mut plain = vec![b' '; code.len()];
    for r in rest {
        plain[r.clone()].copy_from_slice(&code.as_bytes()[r.clone()]);
    }
    let word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || !b.is_ascii();
    let mut i = 0;
    while i < plain.len() {
        if !word(plain[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < plain.len() && word(plain[i]) {
            i += 1;
        }
        let Some(name) = std::str::from_utf8(&plain[start..i])
            .ok()
            .filter(|n| n.starts_with("ruin_"))
        else {
            continue;
        };
        let was = |list: &[&str]| list.contains(&name);
        if !(was(STATUS) || was(BOOL) || was(QUESTIONS)) {
            continue;
        }
        let Some(end) = call(&plain, i) else { continue };
        let before = Before::of(&plain[..start], lang);
        let (after, op) = compared(&plain[end..]);
        let left = |why: &str| Found {
            span: at + start..at + i,
            what: What::Left(why.into()),
        };
        if before == Before::Nothing && after.is_empty() {
            continue;
        }
        // Written for this answer.
        if before == Before::Change || ["RUIN_CHANGE", "RUIN_UNCHANGED"].iter().any(|n| after.contains(n)) {
            continue;
        }
        if was(QUESTIONS) {
            // `if (checked(…))` took -1 for a yes, and is right now.
            let kept = before == Before::Kept || lang == Language::Lua;
            let odd = !after.is_empty() && !matches!(&*after, "== 1" | "== 0" | "!= 0" | "== true" | "== false");
            if kept || odd {
                out.push(left(NO_LONGER_MINUS));
            }
        } else if was(BOOL) {
            out.push(left(WAS_BOOL));
        } else {
            let new = match &*after {
                "== RUIN_OK" if lang == Language::C => "!= RUIN_CHANGE_FAILED",
                "!= RUIN_OK" if lang == Language::C => "== RUIN_CHANGE_FAILED",
                _ => {
                    out.push(left(NOW_CHANGE));
                    continue;
                }
            };
            out.push(Found {
                span: at + end + op.start..at + end + op.end,
                what: What::Change(new.into()),
            });
        }
    }
}

/// What a call is written after, as far as it says what happens with the answer.
#[derive(Clone, Copy, PartialEq)]
enum Before {
    /// The start of a statement: nobody looks at the answer.
    Nothing,
    /// A `RuinChange` that it's kept in.
    Change,
    /// Something else that it's kept in, or handed back as.
    Kept,
    /// A condition, an argument.
    Used,
}

impl Before {
    fn of(plain: &[u8], lang: Language) -> Before {
        let mut before = plain.trim_ascii_end();
        // `C.name` in Lua, `::name` in C++.
        while let Some(rest) = before.strip_suffix(b".").or(before.strip_suffix(b"::")) {
            before = rest.trim_ascii_end();
            let n = before
                .iter()
                .rev()
                .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
                .count();
            before = before[..before.len() - n].trim_ascii_end();
        }
        let statement = &before[before.iter().rposition(|b| b";{}".contains(b)).map_or(0, |i| i + 1)..];
        let has = |w: &[u8]| statement.windows(w.len()).any(|s| s == w);
        if has(b"RuinChange") {
            return Before::Change;
        }
        let last = before
            .iter()
            .rev()
            .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
            .count();
        let last = &before[before.len() - last..];
        if last == b"return"
            || before.ends_with(b"=")
                && ![&b"=="[..], b"!=", b"<=", b">=", b"~="]
                    .iter()
                    .any(|o| before.ends_with(o))
        {
            return Before::Kept;
        }
        match before.last() {
            None | Some(b';' | b'{' | b'}' | b':') => Before::Nothing,
            Some(b')') if ends_condition(before) => Before::Nothing,
            _ if [&b"else"[..], b"do", b"then"].contains(&last) => Before::Nothing,
            // Lua's statements need no mark between them, so only what an expression goes on from is one.
            Some(b) if lang == Language::Lua => match b"=(,<>+-*/~{[".contains(b)
                || [&b"not"[..], b"and", b"or", b"if", b"while", b"until"].contains(&last)
            {
                true => Before::Used,
                false => Before::Nothing,
            },
            _ => Before::Used,
        }
    }
}

/// Whether the `)` at the end is of `(void)`, `if (…)`, `for (…)` or `while (…)`, so that a statement starts after it.
fn ends_condition(plain: &[u8]) -> bool {
    let mut depth = 0;
    let open = plain.iter().rposition(|b| {
        depth += i32::from(*b == b')') - i32::from(*b == b'(');
        depth == 0
    });
    let Some(open) = open else { return false };
    let before = plain[..open].trim_ascii_end();
    let word = before
        .iter()
        .rev()
        .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
        .count();
    plain[open + 1..plain.len() - 1].trim_ascii() == b"void"
        || [&b"if"[..], b"for", b"while"].contains(&&before[before.len() - word..])
}

/// Where the call ends whose name ends at `i`: past its `)`.
fn call(plain: &[u8], i: usize) -> Option<usize> {
    let open = i + plain[i..].iter().position(|b| !b.is_ascii_whitespace())?;
    if plain[open] != b'(' {
        return None;
    }
    let mut depth = 0;
    let end = plain[open..].iter().position(|b| {
        depth += i32::from(*b == b'(') - i32::from(*b == b')');
        depth == 0
    });
    end.map(|e| open + e + 1)
}

/// What the answer of a call is compared with, `== RUIN_OK` with one space, and where that is. Nothing when it isn't.
fn compared(after: &[u8]) -> (String, Range<usize>) {
    let space = |from: usize| from + after[from..].iter().take_while(|b| b.is_ascii_whitespace()).count();
    let start = space(0);
    let n = after[start..].iter().take_while(|b| b"=!<>~".contains(b)).count();
    if n == 0 {
        return (String::new(), start..start);
    }
    let from = space(start + n);
    let len = after[from..]
        .iter()
        .take_while(|b| b.is_ascii_alphanumeric() || b"_-.:".contains(b))
        .count();
    let text = |r: Range<usize>| String::from_utf8_lossy(&after[r]).into_owned();
    (
        format!("{} {}", text(start..start + n), text(from..from + len)),
        start..from + len,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::upgrade::{apply, code, controls::Controls, rules::rules};

    /// `code` after an upgrade, and how many calls were left.
    fn up(code: &str, lang: Language) -> (String, usize) {
        let rules = rules("## 0.9.0\nwith c-answers\n", None).unwrap();
        let mut out = Vec::new();
        code::find(code, 0, lang, &rules, &Controls::default(), &mut out);
        let left = out.iter().filter(|f| matches!(f.what, What::Left(_))).count();
        (apply(code, &out), left)
    }

    #[test]
    fn a_comparison_that_would_mean_the_opposite() {
        for (old, new) in [
            (
                "assert(ruin_document_set_text(d, n, f(\")\"), 1) == RUIN_OK);",
                "assert(ruin_document_set_text(d, n, f(\")\"), 1) != RUIN_CHANGE_FAILED);",
            ),
            (
                "if (ruin_document_set_time(d, 1.0)\n    !=RUIN_OK) return;",
                "if (ruin_document_set_time(d, 1.0)\n    == RUIN_CHANGE_FAILED) return;",
            ),
            (
                "ok = ::ruin_view3d_end(d, 0) == RUIN_OK && x;",
                "ok = ::ruin_view3d_end(d, 0) != RUIN_CHANGE_FAILED && x;",
            ),
        ] {
            assert_eq!(up(old, Language::C), (new.into(), 0));
            assert_eq!(up(new, Language::C), (new.into(), 0), "again");
        }
    }

    #[test]
    fn calls_that_are_left_or_fine() {
        for (code, left) in [
            // Nobody looks, or it's right as it is.
            ("ruin_document_set_text(d, n, t);", 0),
            (
                "{ (void)ruin_document_set_text(d, n, t); if (x) ruin_model_set(m, k, v); else ruin_model_set(m, k, w); }",
                0,
            ),
            ("RuinChange c = ruin_document_set_text(d, n, t);", 0),
            ("if (ruin_document_set_text(d, n, t) == RUIN_CHANGED) {}", 0),
            (
                "if (ruin_document_checked(d, n) && ruin_document_is_open(d, n) == 1) {}",
                0,
            ),
            (
                "// ruin_document_set_text(d, n, t) == RUIN_OK\nmy_ruin_document_set_text(x) == RUIN_OK; ruin_document_update(d) == RUIN_OK;",
                0,
            ),
            // Someone does.
            ("RuinStatus s = ruin_document_set_text(d, n, t);", 1),
            ("CHECK(ruin_document_set_text(d, n, t));", 1),
            ("if (ruin_document_set_text(d, n, t)) return;", 1),
            ("if (ruin_document_set_text(d, n, t) == RUIN_ERROR_RANGE) return;", 1),
            ("if (RUIN_OK == ruin_document_set_text(d, n, t)) return;", 1),
            ("if (ruin_document_focus(d, 1, n)) redraw();", 1),
            ("ruin_document_focus(d, 1, n);", 0),
            ("int on = ruin_document_checked(d, n);", 1),
            ("if (ruin_document_checked(d, n) == -1) {}", 1),
            ("return ruin_document_checked(d, n);", 1),
        ] {
            assert_eq!(up(code, Language::C), (code.into(), left), "{code}");
        }
        for (code, left) in [
            (
                "local x = 1\nC.ruin_document_set_text(d, n, t)\nC.ruin_model_set(m, k, v)",
                0,
            ),
            ("if C.ruin_document_set_text(d, n, t) == N.RUIN_OK then end", 1),
            ("if C.ruin_document_checked(d, n) == 1 then end", 1),
        ] {
            assert_eq!(up(code, Language::Lua), (code.into(), left), "{code}");
        }
        // Its own types tell C#'s compiler.
        assert_eq!(up("x = RuinNative.ruin_document_checked(d, n);", Language::CSharp).1, 0);
    }

    /// The functions that the C API still has answer with what this says they do.
    #[test]
    fn the_functions_answer_so() {
        let api = include_str!("../../../../../ruin-capi/include/ruin.h");
        for (names, answer) in [(STATUS, "RuinChange"), (BOOL, "RuinChange"), (QUESTIONS, "bool")] {
            for name in names.iter().filter(|n| api.contains(&format!(" {n}("))) {
                assert!(
                    api.contains(&format!("\n{answer} {name}(")),
                    "{name} answers with a {answer}"
                );
            }
        }
    }
}
