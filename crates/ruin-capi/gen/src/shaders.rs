//! Translates the math of Ruin's WGSL shaders to HLSL with naga, for engines that compile HLSL or Slang.
//!
//! Each shader is two WGSL files: its math (paint.wgsl, fx.wgsl), which reads records only through `ruin_*`
//! accessors, and a wgpu prelude (paint_wgpu.wgsl, fx_wgpu.wgsl) that defines those accessors from its bindings
//! and holds the entry points. naga translates the two together, as wgpu does; [`core_hlsl`] then keeps the math
//! alone: what the prelude defines (its functions and resources, and the entry points' input and output structs)
//! is dropped, and the accessors are declared before the first function, for the engine's own bindings to define.
//! The result is the math the wgpu renderer runs, so the HLSL can't drift from the WGSL.

/// The accessor that says whether the target blends in linear light. In HLSL it's defined with the math, by a
/// macro, so an engine that leaves it alone blends in sRGB.
const LINEAR_BLEND: &str = "ruin_linear_blend";

/// [`LINEAR_BLEND`]'s definition in HLSL.
const LINEAR_BLEND_HLSL: &str = "\
// Whether the target blends in linear light: define RUIN_LINEAR_BLEND as 1 before this file if it does.
#ifndef RUIN_LINEAR_BLEND
#define RUIN_LINEAR_BLEND 0
#endif
bool ruin_linear_blend() { return RUIN_LINEAR_BLEND != 0; }";

/// The switch that says whether colors may be past white, as naga writes it and as HLSL has it.
const HDR: &str = "static const bool HDR = false;";
const HDR_HLSL: &str = "\
// Whether colors go past white, for a core that keeps them (ruin_core_keep_light): define RUIN_HDR as 1 before this file
// if it does.
#ifndef RUIN_HDR
#define RUIN_HDR 0
#endif
static const bool HDR = RUIN_HDR != 0;";

/// What follows `line` where it reads a color from its word, as the paint shader does in one place: a word whose alpha is
/// a 255th names a color past white (`ruin::render`'s lights.wgsl).
fn light_hlsl(line: &str) -> Option<String> {
    let (color, read) = line.trim().strip_prefix("float4 ")?.split_once(" = (float4(")?;
    let (word, rest) = read.split_once(" & 0xFF, ")?;
    rest.ends_with("/ 255.0);").then(|| {
        format!(
            "\n#if RUIN_HDR\n    if ({word} >> 24 == 1u) {{\n        {color} = ruin_light({word} & 0xFFFFFFu);\n    \
             }}\n#endif"
        )
    })
}
/// The prototype of what that calls, among the other records'.
const LIGHT_PROTOTYPE: &str = "
#if RUIN_HDR
float4 ruin_light(uint i);
#endif";

/// naga's HLSL for the WGSL module `wgsl`, whole.
fn hlsl(wgsl: &str) -> Result<String, String> {
    let module = naga::front::wgsl::parse_str(wgsl).map_err(|e| e.emit_to_string(wgsl))?;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
        .validate(&module)
        .map_err(|e| format!("{e:?}"))?;
    let options = naga::back::hlsl::Options {
        shader_model: naga::back::hlsl::ShaderModel::V5_1,
        ..Default::default()
    };
    let pipeline = naga::back::hlsl::PipelineOptions::default();
    let mut out = String::new();
    naga::back::hlsl::Writer::new(&mut out, &options, &pipeline)
        .write(&module, &info, None)
        .map_err(|e| format!("{e:?}"))?;
    Ok(out)
}

/// The names of the functions WGSL source `wgsl` defines, in order.
fn wgsl_functions(wgsl: &str) -> Vec<&str> {
    wgsl.lines()
        .filter_map(|l| l.strip_prefix("fn "))
        .filter_map(|l| l.split('(').next())
        .map(str::trim)
        .collect()
}

/// The names of the entry points WGSL source `wgsl` defines.
fn entry_points(wgsl: &str) -> Vec<&str> {
    let lines: Vec<&str> = wgsl.lines().collect();
    lines
        .windows(2)
        .filter(|w| matches!(w[0].trim(), "@vertex" | "@fragment" | "@compute"))
        .filter_map(|w| w[1].strip_prefix("fn ")?.split('(').next())
        .collect()
}

/// The name a top-level HLSL item declares: a function's or a struct's.
fn item_name(first: &str) -> Option<&str> {
    if let Some(rest) = first.strip_prefix("struct ") {
        return rest.split([' ', '{']).next();
    }
    let open = first.find('(')?;
    first[..open].rsplit(' ').next()
}

/// HLSL prototype for the function whose first line is `first`, its parameters named without naga's suffixes.
fn prototype(first: &str) -> String {
    let first = first.trim_end_matches(" {").trim_end();
    let (head, params) = first.split_once('(').unwrap_or((first, ")"));
    let params = params.trim_end_matches(')');
    let params: Vec<String> = params
        .split(", ")
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (ty, name) = p.rsplit_once(' ').unwrap_or(("", p));
            let name = name.trim_end_matches(|c: char| c.is_ascii_digit());
            let name = name.strip_suffix('_').filter(|n| !n.is_empty()).unwrap_or(name);
            format!("{ty} {name}")
        })
        .collect();
    format!("{head}({});", params.join(", "))
}

/// `line` without the doubled parentheses naga puts around an `if`'s condition (`if ((a == b)) {`), which clang
/// based compilers (dxc) warn about, when what's inside them is one expression.
fn single_parens(line: &str) -> String {
    let body = line.trim_start();
    let indent = &line[..line.len() - body.len()];
    let (lead, rest) = match body.strip_prefix("} else ") {
        Some(r) => ("} else ", r),
        None => ("", body),
    };
    if let Some(inner) = rest.strip_prefix("if ((").and_then(|r| r.strip_suffix(")) {")) {
        let mut depth = 0i32;
        let balanced = inner.chars().all(|c| {
            depth += match c {
                '(' => 1,
                ')' => -1,
                _ => 0,
            };
            depth >= 0
        }) && depth == 0;
        if balanced {
            return format!("{indent}{lead}if ({inner}) {{");
        }
    }
    line.to_owned()
}

/// The accessor the bindings needn't define: what it reads, `ruin_image` can too.
const PICTURE: &str = "ruin_picture";
/// [`PICTURE`], unless the bindings define it.
const PICTURE_HLSL: &str = "\
// The picture that source names at p, in texels, blended between the four around: made of ruin_image, unless the bindings
// define RUIN_PICTURE and a ruin_picture of their own that samples the texture linearly, once.
#ifndef RUIN_PICTURE
float4 ruin_picture(float2 p, uint source)
{
    const float2 at = floor(p - 0.5);
    const float2 f = p - 0.5 - at;
    const int2 i = int2(at);
    const float4 top = lerp(ruin_image(i, source), ruin_image(i + int2(1, 0), source), f.x);
    const float4 bottom = lerp(ruin_image(i + int2(0, 1), source), ruin_image(i + int2(1, 1), source), f.x);
    return lerp(top, bottom, f.y);
}
#endif";

/// The WGSL shader `wgsl`, bindings and entry points and all, as HLSL headed by `header`: for one with only uniforms,
/// which an engine binds, or with `RUIN_OWN_UNIFORMS` defined sets itself.
pub fn whole_hlsl(wgsl: &str, header: &str) -> Result<String, String> {
    let lines: Vec<String> = hlsl(wgsl)?
        .lines()
        .map(|l| {
            let l = single_parens(l);
            // `cbuffer cam : register(b0) { Camera cam; }`, or the engine's own way to it.
            match l.strip_prefix("cbuffer ").and_then(|c| c.split_once("{ ")) {
                Some((_, inside)) => {
                    let own = inside.trim_end_matches(" }");
                    format!("#ifdef RUIN_OWN_UNIFORMS\nstatic {own}\n#else\n{l}\n#endif")
                }
                None => l,
            }
        })
        .collect();
    Ok(format!("{}\n{}\n", comment(header), lines.join("\n").trim_end()))
}

/// `text` as lines of a comment.
fn comment(text: &str) -> String {
    let line = |l: &str| {
        if l.is_empty() {
            "//\n".to_owned()
        } else {
            format!("// {l}\n")
        }
    };
    text.lines().map(line).collect()
}

/// The math of the shader made of `core` and `prelude` (WGSL), as HLSL: see the module docs. `header` heads it, as
/// lines of a comment, and `guard` names its include guard.
pub fn core_hlsl(core: &str, prelude: &str, header: &str, guard: &str) -> Result<String, String> {
    let whole = hlsl(&format!("{core}{prelude}"))?;
    let defined = wgsl_functions(prelude);
    let entries = entry_points(prelude);
    // The top-level items, as naga writes them: separated by blank lines outside any braces.
    let mut items: Vec<Vec<&str>> = vec![Vec::new()];
    let mut depth = 0i32;
    for line in whole.lines() {
        if line.trim().is_empty() && depth == 0 {
            if items.last().is_some_and(|i| !i.is_empty()) {
                items.push(Vec::new());
            }
            continue;
        }
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
        if let Some(item) = items.last_mut() {
            item.push(line);
        }
    }
    let mut kept: Vec<String> = Vec::new();
    let mut prototypes: Vec<(&str, String)> = Vec::new();
    let mut found: Vec<&str> = Vec::new();
    let mut first_function = None;
    for item in items.iter().filter(|i| !i.is_empty()) {
        let first = item[0];
        let name = item_name(first);
        let is_struct = first.starts_with("struct ");
        if is_struct && name.is_some_and(|n| n.starts_with("VertexOutput_") || n.starts_with("FragmentInput_")) {
            continue;
        }
        let is_function = !is_struct && first.contains('(') && !first.trim_end().ends_with(';');
        if is_function {
            if let Some(n) = name.filter(|n| defined.contains(n)) {
                found.push(n);
                if !entries.contains(&n) && n != LINEAR_BLEND {
                    prototypes.push((n, prototype(first)));
                }
                continue;
            }
            first_function.get_or_insert(kept.len());
        }
        // Resources are the prelude's: a line at the top level with a register, or a sampler from the heap of them.
        let lines: Vec<String> = item
            .iter()
            .filter(|l| !l.contains(" register(") && !l.contains(" nagaSamplerHeap["))
            .map(|l| single_parens(l))
            .collect();
        if !lines.is_empty() {
            kept.push(lines.join("\n"));
        }
    }
    if let Some(missing) = defined.iter().find(|d| !found.contains(d)) {
        return Err(format!("naga's HLSL has no function `{missing}`: was it renamed?"));
    }
    if let Some(typedef) = kept
        .iter()
        .flat_map(|k| k.lines())
        .find(|l| l.trim_start().starts_with("typedef "))
    {
        return Err(format!(
            "naga's HLSL has `{typedef}`, which Unreal's dead-code remover drops: use a vector, not an array"
        ));
    }
    prototypes.sort_by_key(|(n, _)| defined.iter().position(|d| d == n));
    let prototypes: Vec<String> = prototypes.into_iter().map(|(_, p)| p).collect();
    let at = first_function.unwrap_or(kept.len());
    let mut lit = false;
    for item in &mut kept {
        *item = item.replace(HDR, HDR_HLSL);
        let light = item.lines().find_map(|l| Some((l.to_owned(), light_hlsl(l)?)));
        if let Some((line, light)) = light {
            *item = item.replacen(&line, &format!("{line}{light}"), 1);
            lit = true;
        }
    }
    let declared = format!(
        "// What the bindings define: each record or texel the math reads, by its index or position.\n{}{}",
        prototypes.join("\n"),
        if lit { LIGHT_PROTOTYPE } else { "" }
    );
    kept.insert(at, declared);
    if defined.contains(&LINEAR_BLEND) {
        kept.insert(at + 1, LINEAR_BLEND_HLSL.to_owned());
    }
    if defined.contains(&PICTURE) {
        kept.push(PICTURE_HLSL.to_owned());
    }
    let mut out = comment(header);
    out.push_str(&format!("\n#ifndef {guard}\n#define {guard}\n\n"));
    out.push_str(&kept.join("\n\n"));
    out.push_str(&format!("\n\n#endif // {guard}\n"));
    Ok(out.replace("// \n", "//\n"))
}

#[cfg(test)]
mod tests {
    use super::core_hlsl;

    #[test]
    fn the_linear_blending_switch_is_a_macro_engines_may_leave_alone() {
        let math = "fn shade(x: f32) -> f32 { return select(x, x * x, ruin_linear_blend()); }\n";
        let prelude = "fn ruin_linear_blend() -> bool {\n    return false;\n}\n";
        let hlsl = core_hlsl(math, prelude, "Test.", "TEST_H").expect("it translates");
        assert_eq!(hlsl.matches("bool ruin_linear_blend()").count(), 1, "{hlsl}");
        let (define, body) = (hlsl.find("#define RUIN_LINEAR_BLEND 0"), hlsl.find("float shade("));
        assert!(define.is_some() && define < body, "{hlsl}");
    }

    #[test]
    fn bindings_may_leave_out_what_samples_a_picture() {
        let math = "fn shade(x: vec2<f32>) -> vec4<f32> { return ruin_picture(x, 1u); }\n";
        let prelude =
            "fn ruin_picture(p: vec2<f32>, source: u32) -> vec4<f32> {\n    return vec4(p, 0.0, f32(source));\n}\n";
        let hlsl = core_hlsl(math, prelude, "Test.", "TEST_H").expect("it translates");
        let declared = hlsl.find("float4 ruin_picture(float2 p, uint source);");
        let (used, given) = (hlsl.find("float4 shade("), hlsl.find("#ifndef RUIN_PICTURE"));
        assert!(declared.is_some() && declared < used && used < given, "{hlsl}");
    }

    #[test]
    fn math_whose_hlsl_has_a_typedef_is_refused() {
        let with_array = "fn pick(x: f32, i: u32) -> f32 { var a = array<f32, 2>(x, 2.0 * x); return a[i]; }
";
        let err = core_hlsl(with_array, "", "Test.", "TEST_H").expect_err("an array constructor is refused");
        assert!(err.contains("typedef"), "{err}");
        let with_vector = "fn pick(x: f32, i: u32) -> f32 { let a = vec2(x, 2.0 * x); return a[i]; }
";
        let hlsl = core_hlsl(with_vector, "", "Test.", "TEST_H").expect("a vector is fine");
        assert!(hlsl.contains("pick(") && !hlsl.contains("typedef"), "{hlsl}");
    }
}
