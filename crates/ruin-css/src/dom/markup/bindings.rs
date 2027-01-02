//! Names retired from bound pages. The parser, model and upgrader agree on
//! which names are bindings. Ordinary host data and row metadata stay data.

pub fn binding_name(tag: &str, name: &str) -> Option<String> {
    let what = name.strip_prefix("data-")?;
    match what {
        "if" | "for" | "t" => Some(what.into()),
        "value" if matches!(tag, "input" | "select" | "textarea") => Some(what.into()),
        "checked" if tag == "input" => Some(what.into()),
        _ => {
            let (kind, part) = what.split_once('-')?;
            match kind {
                "attr" => Some(part.into()),
                "on" | "class" | "style" => Some(format!("{kind}:{part}")),
                _ => None,
            }
        }
    }
}

pub fn old_binding(tag: &str, name: &str, value: &str) -> Option<String> {
    let new = binding_name(tag, name)?;
    let replacement = match name {
        "data-if" => format!("{{if {value}}}…{{/if}}"),
        "data-for" => format!("{{for {value}}}…{{/for}}"),
        "data-t" => format!("{{t('{value}')}}"),
        _ => format!("{new}=\"{{{value}}}\""),
    };
    Some(format!(
        "`{name}` was removed. Use `{replacement}` or run `ruin upgrade`"
    ))
}

/// Where the first `{{` in `text` is that isn't between `{raw}` and `{/raw}`.
pub fn find_old_braces(text: &str) -> Option<usize> {
    let mut at = 0;
    loop {
        let old = at + text[at..].find("{{")?;
        let raw = text[at..old].find("{raw}").map(|i| at + i);
        match raw.and_then(|i| Some(i + text[i..].find("{/raw}")? + "{/raw}".len())) {
            Some(end) => at = end,
            None => return Some(old),
        }
    }
}

pub fn old_braces(text: &str) -> String {
    let name = text
        .strip_prefix("{{")
        .and_then(|s| s.split_once("}}"))
        .map_or("name", |(body, _)| body);
    format!("double-brace bindings were removed. Use `{{{name}}}` or run `ruin upgrade`")
}
