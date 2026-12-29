//! What one stage of a shader needs of its WGSL. Reading a shader takes memory by its length, and the vertex and the
//! fragment stage of Ruin's share little: read one after the other, they take two thirds of what the whole does at once.

use std::collections::HashMap;

/// `wgsl` with what its entry points marked `attribute` (`@vertex`, `@fragment`) use, each declaration as it's written,
/// without comments. What's used is told by name, so something may stay that needn't.
pub(crate) fn of_stage(wgsl: &str, attribute: &str) -> String {
    let declared = declarations(wgsl);
    let named: HashMap<&str, usize> = (declared.iter().enumerate())
        .filter_map(|(i, d)| Some((name(d)?, i)))
        .collect();
    let mut kept: Vec<bool> = (declared.iter())
        .map(|d| name(d).is_none() || d.contains(attribute))
        .collect();
    let mut to_read: Vec<usize> = (0..declared.len()).filter(|&i| kept[i]).collect();
    while let Some(i) = to_read.pop() {
        for used in words(&declared[i]).filter_map(|word| named.get(word)) {
            if !std::mem::replace(&mut kept[*used], true) {
                to_read.push(*used);
            }
        }
    }
    let mut out = String::with_capacity(
        declared
            .iter()
            .zip(&kept)
            .filter(|(_, k)| **k)
            .map(|(d, _)| d.len())
            .sum(),
    );
    declared
        .iter()
        .zip(&kept)
        .filter(|(_, kept)| **kept)
        .for_each(|(d, _)| out.push_str(d));
    out
}

/// The declarations and directives of `wgsl`, without comments: each ends with its `;` or the `}` of its body.
fn declarations(wgsl: &str) -> Vec<String> {
    let (mut out, mut open, mut depth) = (Vec::new(), String::new(), 0);
    for line in wgsl.lines() {
        let code = line.split_once("//").map_or(line, |(code, _)| code).trim_end();
        let mut from = 0;
        for (at, byte) in code.bytes().enumerate() {
            depth += i32::from(matches!(byte, b'{' | b'(')) - i32::from(matches!(byte, b'}' | b')'));
            if depth == 0 && matches!(byte, b'}' | b';') {
                open.push_str(&code[from..=at]);
                open.push('\n');
                out.push(std::mem::take(&mut open));
                from = at + 1;
            }
        }
        if !code[from..].is_empty() {
            open.push_str(&code[from..]);
            open.push('\n');
        }
    }
    out.push(open);
    out
}

/// What a declaration declares; `None` for anything else, as a directive.
fn name(declaration: &str) -> Option<&str> {
    let mut words = words(declaration);
    words.find(|word| matches!(*word, "fn" | "struct" | "const" | "var" | "alias" | "override"))?;
    // `var<storage, read> name`
    words.find(|word| {
        !matches!(
            *word,
            "storage" | "uniform" | "private" | "workgroup" | "read" | "read_write"
        )
    })
}

fn words(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_has_what_it_uses_and_nothing_else() {
        let wgsl = "enable f16;
struct Out { @builtin(position) at: vec4f, }
struct Unused { a: f32 } // } fn vs
@group(0) @binding(1) var<storage, read> sizes: array<f32>;
const HALF: f32 = 0.5; const LEFT = 2.0;
fn half(a: f32) -> f32 { if a > 1.0 { return HALF; } return a * HALF; }
fn seen() -> f32 { return LEFT; }
@vertex
fn vs(@builtin(vertex_index) i: u32) -> Out { return Out(vec4f(half(sizes[i]))); }
@fragment fn fs() -> @location(0) vec4f {
    return vec4f(seen()); // half(1.0)
}
";
        let vertex = of_stage(wgsl, "@vertex");
        let names = |code: &str| {
            declarations(code)
                .iter()
                .filter_map(|d| name(d).map(str::to_owned))
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&vertex), ["Out", "sizes", "HALF", "half", "vs"]);
        assert_eq!(names(&of_stage(wgsl, "@fragment")), ["LEFT", "seen", "fs"]);
        assert!(vertex.starts_with("enable f16;\n"), "a directive stays, in front");
    }
}
