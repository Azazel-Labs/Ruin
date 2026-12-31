use super::*;
use crate::document::{FocusFrom, Key, KeyOutcome, User};
use crate::dom::tree::numbered_alike;

#[test]
fn escaped_stylesheets_render_all_examples_identically() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "html") {
            continue;
        }
        let html = std::fs::read_to_string(&path).unwrap();
        let mut escaped = String::new();
        let mut rest = html.as_str();
        while let Some(start) = rest.find("<style") {
            let content = start + rest[start..].find('>').unwrap() + 1;
            let end = content + rest[content..].find("</style>").unwrap();
            escaped.push_str(&rest[..content]);
            escaped.push_str(&escaped_spelling(&rest[content..end]));
            rest = &rest[end..];
        }
        escaped.push_str(rest);
        let name = path.to_string_lossy();
        let [mut a, mut b] = numbered_alike(|| [&html, &escaped].map(|html| Document::from_html(&name, html)));
        let plain = a.frame(viewport());
        let changed = b.frame(viewport());
        assert!(b.diagnostics().is_empty(), "{}", b.render_diagnostics(&b.diagnostics()));
        // Escaped spellings report what the plain ones do (a page whose linked sheet isn't loaded here can
        // warn about what that sheet would have changed), at the same places in their own source.
        let said = |d: &[Diagnostic]| d.iter().map(|d| (d.code, d.message.clone())).collect::<Vec<_>>();
        assert_eq!(
            said(&plain.diagnostics),
            said(&changed.diagnostics),
            "{}",
            path.display()
        );
        assert_eq!(plain.display_list, changed.display_list, "{}", path.display());
        checked += 1;
    }
    assert!(checked > 0, "the example inventory must not be empty");
}

#[test]
fn escaped_class_dependencies_and_directional_ids_update_live() {
    let mut doc = Document::from_html(
        "escapes.html",
        r"<style>
        #source {width:30px;height:20px; nav-right:#\31 \:target}
        .state\:on #\31 \:target {width:77px}
        #\31 \:target {width:25px;height:20px}
        </style><div id='parent'><button id='source'>Start</button><button id='1:target'>Target</button></div>",
    );
    let parent = doc.element_by_id("parent").unwrap();
    let source = doc.element_by_id("source").unwrap();
    let target = doc.element_by_id("1:target").unwrap();
    step(&mut doc, |_| {});
    step(&mut doc, |d| {
        d.set_class(parent, "state:on", true);
    });
    assert_eq!(doc.element_rect(target).unwrap().w, 77.0);
    step(&mut doc, |d| {
        d.focus(User::FIRST, Some(source), FocusFrom::Keyboard);
    });
    let mut outcome = KeyOutcome::Ignored;
    step(&mut doc, |d| {
        outcome = d.key_down(User::FIRST, Key::Right, Modifiers::NONE)
    });
    assert_eq!(outcome, KeyOutcome::Focused(target));
    step(&mut doc, |d| {
        d.set_class(parent, "state:on", false);
    });
    assert_eq!(doc.element_rect(target).unwrap().w, 25.0);
    assert!(doc.diagnostics().is_empty());
}

/// Test helper: escape one code point in every name while preserving token boundaries.
fn escaped_spelling(css: &str) -> String {
    use crate::style::token::{Tok, tokenize};
    let mut result = String::new();
    let mut end = 0;
    for token in tokenize(css) {
        let start = token.span.start as usize;
        let at = match token.tok {
            Tok::Ident(_) | Tok::Function(_) => start,
            Tok::AtKeyword(_) | Tok::Hash(_) => start + 1,
            Tok::Dimension(_, unit) => token.span.end as usize - unit.len(),
            Tok::Url(_) => start,
            Tok::Str(s) if !s.is_empty() && !s.contains('\\') => start + 1,
            _ => continue,
        };
        let ch = css[at..].chars().next().unwrap();
        if ch == '\\' {
            continue;
        }
        result.push_str(&css[end..at]);
        result.push_str(&format!("\\{:x} ", u32::from(ch)));
        end = at + ch.len_utf8();
    }
    result.push_str(&css[end..]);
    result
}
