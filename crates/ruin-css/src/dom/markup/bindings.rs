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
        "data-if" => format!("{{{{if {value}}}}}…{{{{/if}}}}"),
        "data-for" => format!("{{{{for {value}}}}}…{{{{/for}}}}"),
        "data-t" => format!("{{{{t('{value}')}}}}"),
        _ => format!("{new}=\"{{{{{value}}}}}\""),
    };
    Some(format!(
        "`{name}` was removed. Use `{replacement}` or run `ruin upgrade`"
    ))
}

/// Where the first `{{` in `text` is. Nearly every text and attribute has no brace at all, which is the quick answer.
pub fn braces_start(text: &str) -> Option<usize> {
    let mut at = 0;
    while let Some(i) = text.as_bytes()[at..].iter().position(|b| *b == b'{') {
        at += i;
        if text.as_bytes().get(at + 1) == Some(&b'{') {
            return Some(at);
        }
        at += 1;
    }
    None
}

/// Where what opens with the `{{` at `open` ends, after its `}}`. Braces in quotes belong to it, and so do an
/// object's: `{{json({a: {b: 1}})}}` is one. There's no end when another `{{` comes first.
pub fn braces_end(text: &str, open: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let (mut quote, mut inside, mut at) = (None, 0usize, open + 2);
    while let Some(&b) = bytes.get(at) {
        let twice = bytes.get(at + 1) == Some(&b);
        match (quote, b) {
            (Some(q), _) if q == b => quote = None,
            (Some(_), _) => {}
            (None, b'\'' | b'"') => quote = Some(b),
            (None, b'{') if twice => return None,
            (None, b'{') => inside += 1,
            (None, b'}') if inside > 0 => inside -= 1,
            (None, b'}') if twice => return Some(at + 2),
            _ => {}
        }
        at += 1;
    }
    None
}
