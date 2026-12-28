//! Browsers compile WGSL with stricter rules than naga, which the native renderer uses. A float literal past f32's
//! range is one: naga rounds `3.40282347e38` down to `f32::MAX`, while Chrome rejects the whole shader module.

/// Every WGSL source Ruin ships, by path from this crate.
const SOURCES: [&str; 9] = [
    "src/render/paint.wgsl",
    "src/render/paint_wgpu.wgsl",
    "src/render/picture_many.wgsl",
    "src/render/picture_one.wgsl",
    "src/render/paths.wgsl",
    "src/render/world.wgsl",
    "src/render/world_wgpu.wgsl",
    "../ruin-layout/src/fx/fx.wgsl",
    "../ruin-layout/src/fx/fx_wgpu.wgsl",
];

/// The decimal float literals in `source`, with their line numbers. Comments are skipped; hex literals aren't
/// decimal, so they're left to naga, which reads them exactly.
fn decimal_floats(source: &str) -> Vec<(usize, String)> {
    let mut found = Vec::new();
    for (n, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        let bytes = code.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let c = bytes[i];
            let starts = (c.is_ascii_digit() || (c == b'.' && bytes.get(i + 1).is_some_and(u8::is_ascii_digit)))
                && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_'));
            if !starts {
                i += 1;
                continue;
            }
            if code[i..].starts_with("0x") || code[i..].starts_with("0X") {
                while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || b".+-".contains(&bytes[i])) {
                    i += 1;
                }
                continue;
            }
            let start = i;
            while i < bytes.len() {
                let b = bytes[i];
                let sign = (b == b'+' || b == b'-') && matches!(bytes[i - 1], b'e' | b'E');
                if b.is_ascii_digit() || b == b'.' || b == b'e' || b == b'E' || sign {
                    i += 1;
                } else {
                    break;
                }
            }
            let text = &code[start..i];
            if text.contains(['.', 'e', 'E']) {
                found.push((n + 1, text.to_string()));
            }
        }
    }
    found
}

#[test]
fn shader_float_literals_fit_in_f32() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut seen = 0;
    let mut over = Vec::new();
    for path in SOURCES {
        let source = std::fs::read_to_string(dir.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        for (line, text) in decimal_floats(&source) {
            seen += 1;
            let value: f64 = text.parse().unwrap_or_else(|e| panic!("{path}:{line}: {text}: {e}"));
            if value.abs() > f64::from(f32::MAX) {
                over.push(format!("{path}:{line}: {text}"));
            }
        }
    }
    assert!(seen > 50, "only {seen} float literals found: the scan is missing them");
    assert!(
        over.is_empty(),
        "float literals past f32's range, which browsers reject:\n{}",
        over.join("\n")
    );
}

#[test]
fn the_scan_finds_literals_past_f32() {
    let found = decimal_floats("const A: f32 = 3.40282347e38; // 9e99\nlet b = x1.5 + 0x1.fffffep+127f + .5e-3;");
    let texts: Vec<&str> = found.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(texts, ["3.40282347e38", ".5e-3"]);
}
