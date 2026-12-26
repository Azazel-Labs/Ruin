//! Spec coverage, measured: walks the JSON schema of Lottie 1.0.1 (`conform/lottie/spec/`) and checks every
//! object type, property and enumeration value it defines against what the parser knows ([`DEFS`], [`ENUMS`]),
//! then prints what's drawn, per section (`cargo test -p ruin-paint --lib coverage -- --nocapture`).

use super::*;

/// The schema's object types and enumerations, by their names (`shapes/fill`).
fn schema() -> Vec<(String, Value)> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../conform/lottie/spec/lottie-1.0.1.schema.json"
    );
    let text = std::fs::read_to_string(path).expect("the vendored schema");
    let v = json::parse(&text).expect("the schema is JSON");
    assert_eq!(v.at("$version").as_f64(), Some(f64::from(SPEC_VERSION)));
    let mut defs = Vec::new();
    if let Value::Object(sections) = v.at("$defs") {
        for (section, types) in sections {
            if let Value::Object(types) = types {
                defs.extend(types.iter().map(|(name, t)| (format!("{section}/{name}"), t.clone())));
            }
        }
    }
    defs
}

/// The properties an object type declares itself (its own and its alternatives', not the ones of the types it
/// references), and the types it's made of (`allOf`); the types it may be instead (`oneOf`) are read apart.
fn declared(v: &Value, props: &mut Vec<String>, refs: &mut Vec<String>) {
    if let Value::Object(p) = v.at("properties") {
        for (k, _) in p {
            if !props.contains(k) {
                props.push(k.clone());
            }
        }
    }
    for key in ["allOf", "oneOf", "anyOf"] {
        for item in v.at(key).items() {
            if let (Some(r), "allOf") = (item.at("$ref").as_str(), key) {
                refs.push(r.trim_start_matches("#/$defs/").to_string());
            }
            declared(item, props, refs);
        }
    }
}

/// An enumeration's values, as the file writes them.
fn values(v: &Value) -> Vec<String> {
    v.at("oneOf")
        .items()
        .iter()
        .filter_map(|c| match c.get("const")? {
            Value::Number(n) => Some(format!("{n}")),
            Value::String(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_parser_knows_every_type_property_and_value_of_the_spec() {
    let schema = schema();
    let find = |name: &str| schema.iter().find(|(n, _)| n == name).map(|(_, v)| v);
    let mut problems = Vec::new();
    // Each of the parser's parts is a type of the schema's, with just the properties it declares.
    for def in DEFS {
        let have: Vec<&str> = def.spec.iter().map(|(p, _)| *p).collect();
        for (path, props) in def.spec {
            let Some(t) = find(path) else {
                problems.push(format!("{}: `{path}` isn't in the schema", def.name));
                continue;
            };
            let (mut declares, mut refs) = (Vec::new(), Vec::new());
            declared(t, &mut declares, &mut refs);
            for k in &declares {
                if !props.iter().any(|(p, _)| p == k) {
                    problems.push(format!(
                        "{}: `{path}` declares `{k}`, which the parser doesn't know",
                        def.name
                    ));
                }
            }
            for (k, _) in *props {
                if !declares.iter().any(|d| d == k) {
                    problems.push(format!("{}: `{path}` declares no `{k}`", def.name));
                }
            }
            // And the types it's made of are parts too.
            for r in refs
                .iter()
                .filter(|r| find(r).is_some_and(|t| t.at("type").as_str() == Some("object")))
            {
                if !have.contains(&r.as_str()) {
                    problems.push(format!(
                        "{}: `{path}` is made of `{r}`, which isn't one of its parts",
                        def.name
                    ));
                }
            }
        }
        for (k, _) in def.ext {
            if def.spec.iter().any(|(_, props)| props.iter().any(|(p, _)| p == k)) {
                problems.push(format!("{}: `{k}` is the spec's, not an extension", def.name));
            }
        }
    }
    // Every object type of the schema is one of them, and every enumeration's values are known.
    for (name, t) in &schema {
        let is_object = t.at("type").as_str() == Some("object");
        if is_object && !DEFS.iter().any(|d| d.spec.iter().any(|(p, _)| p == name)) {
            problems.push(format!("the parser reads no `{name}`"));
        }
        if name.starts_with("constants/") {
            match ENUMS.iter().find(|e| e.path == name) {
                Some(e) if values(t) != e.values => {
                    problems.push(format!("`{name}` is {:?}, the parser's {:?}", values(t), e.values));
                }
                Some(_) => {}
                None => problems.push(format!("the parser reads no `{name}`")),
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");

    // The report: each section's types, and its properties by what's done with them.
    println!("Lottie {SPEC_VERSION} coverage (types, properties: drawn / label / warned)");
    let mut seen: Vec<&str> = Vec::new();
    let sections = [
        "assets",
        "composition",
        "constants",
        "helpers",
        "layers",
        "properties",
        "shapes",
        "values",
    ];
    for section in sections {
        let (mut types, mut counts) = (0, [0; 3]);
        for def in DEFS {
            for (path, props) in def.spec {
                if path.split('/').next() != Some(section) || seen.contains(path) {
                    continue;
                }
                seen.push(path);
                types += 1;
                for (_, u) in *props {
                    counts[*u as usize] += 1;
                }
            }
        }
        if section == "constants" {
            let n: usize = ENUMS.iter().map(|e| e.values.len()).sum();
            println!("  {section}: {} enumerations, {n} values, all read", ENUMS.len());
        } else {
            let [d, l, w] = counts;
            println!("  {section}: {types} types, {} properties: {d} / {l} / {w}", d + l + w);
        }
    }
    let ext: Vec<&str> = DEFS.iter().filter(|d| d.spec.is_empty()).map(|d| d.name).collect();
    let keys: usize = DEFS.iter().map(|d| d.ext.len()).sum();
    println!(
        "  extensions: {} objects ({}), {keys} keys on objects",
        ext.len(),
        ext.join(", ")
    );
}

/// Draws a one-layer file whose layer is `layer`, at frame `f`.
fn drawn(layer: &str, f: f32, extra: &str) -> (Animation, Vec<Cmd>) {
    let text = format!(r#"{{"fr":10,"ip":0,"op":10,"w":100,"h":100,{extra}"layers":[{layer}]}}"#);
    let a = Animation::parse(&text).unwrap();
    let mut out = Vec::new();
    a.draw(f, &IDENTITY, &mut out);
    (a, out)
}

#[test]
fn spec_defaults_are_drawn() {
    // Base Stroke: a cap and join left out are round, the miter limit 0.
    let (a, out) = drawn(
        r#"{"ty":4,"ip":0,"op":10,"ks":{},"shapes":[{"ty":"rc","p":{"a":0,"k":[50,50]},"s":{"a":0,"k":[20,20]},
            "r":{"a":0,"k":0}},{"ty":"st","c":{"a":0,"k":[0,0,0,1]},"o":{"a":0,"k":100},"w":{"a":0,"k":4}}]}"#,
        0.0,
        "",
    );
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    let Some(Cmd::Path {
        style: PathStyle::Stroke(s),
        ..
    }) = out.first()
    else {
        panic!("{out:?}")
    };
    assert_eq!((s.cap, s.join), (LineCap::Round, LineJoin::Round));
    // Mask: a mode left out intersects (so a lone mask clips to itself).
    let (_, out) = drawn(
        r##"{"ty":1,"ip":0,"op":10,"ks":{},"sw":100,"sh":100,"sc":"#ff0000","masksProperties":[
            {"pt":{"a":0,"k":{"c":true,"v":[[0,0],[10,0],[10,10]],"i":[[0,0],[0,0],[0,0]],"o":[[0,0],[0,0],[0,0]]}}}]}"##,
        0.0,
        "",
    );
    let Some(Cmd::PushClipPath(clip)) = out.first() else {
        panic!("{out:?}")
    };
    assert_eq!(clip.parts.last().unwrap().op, ClipOp::Intersect);
}

#[test]
fn what_the_spec_and_extensions_leave_out_is_named() {
    let (a, _) = drawn(
        r#"{"ty":4,"ip":0,"op":10,"ks":{},"zz":1,"shapes":[{"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"lc":3}]}"#,
        0.0,
        r#""ver":20000,"#,
    );
    let said = |w: &str| a.warnings.iter().any(|x| x.contains(w));
    assert!(said("targets Lottie 2.0"), "{:?}", a.warnings);
    assert!(said("`zz` on a shape layer"), "{:?}", a.warnings);
    assert!(said("`lc` on a fill"), "{:?}", a.warnings);
    // A newer patch of the same minor version is read without a word.
    let (a, _) = drawn(r#"{"ty":3,"ip":0,"op":10,"ks":{}}"#, 0.0, r#""ver":10009,"#);
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
}

#[test]
fn slots_give_properties_their_values() {
    let layer = r#"{"ty":4,"ip":0,"op":10,"ks":{},"shapes":[
        {"ty":"rc","p":{"a":0,"k":[50,50]},"s":{"sid":"size"},"r":{"a":0,"k":0}},
        {"ty":"fl","c":{"a":0,"k":[1,0,0,1],"sid":"tint"},"o":{"a":0,"k":100}}]}"#;
    let color = |out: &[Cmd]| match out.first() {
        Some(Cmd::Path {
            brush: Brush::Solid(c), ..
        }) => [c.r, c.g, c.b],
        other => panic!("{other:?}"),
    };
    let slots = r#""slots":{"tint":{"p":{"a":0,"k":[0,0,1,1]}},"size":{"p":{"a":0,"k":[20,20]}}},"#;
    let (a, out) = drawn(layer, 0.0, slots);
    assert!(a.warnings.is_empty(), "{:?}", a.warnings);
    assert_eq!(color(&out), [0.0, 0.0, 1.0]);
    // A slot the file lacks leaves the property its own value; a slot naming a slot isn't followed.
    let (_, out) = drawn(layer, 0.0, r#""slots":{"size":{"p":{"a":0,"k":[20,20]}}},"#);
    assert_eq!(color(&out), [1.0, 0.0, 0.0]);
    let (a, _) = drawn(
        layer,
        0.0,
        r#""slots":{"tint":{"p":{"sid":"tint"}},"size":{"p":{"a":0,"k":[20,20]}}},"#,
    );
    assert!(a.warnings.iter().any(|w| w.contains("name a slot")), "{:?}", a.warnings);
}

#[test]
fn auto_oriented_layers_turn_along_their_path() {
    // Right, then down: turned 0°, then 90°.
    let (_, out) = drawn(
        r#"{"ty":4,"ip":0,"op":10,"ao":1,"ks":{"p":{"a":1,"k":[{"t":0,"s":[0,0]},{"t":5,"s":[50,0]},
            {"t":10,"s":[50,50]}]}},"shapes":[{"ty":"rc","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[10,4]},
            "r":{"a":0,"k":0}},{"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":100}}]}"#,
        2.0,
        "",
    );
    let turn = |out: &[Cmd]| match out.first() {
        Some(Cmd::Path { transform: t, .. }) => t[1].atan2(t[0]).to_degrees(),
        other => panic!("{other:?}"),
    };
    assert!(turn(&out).abs() < 0.01, "{}", turn(&out));
    let (_, out) = drawn(
        r#"{"ty":4,"ip":0,"op":10,"ao":1,"ks":{"p":{"a":1,"k":[{"t":0,"s":[0,0]},{"t":5,"s":[50,0]},
            {"t":10,"s":[50,50]}]}},"shapes":[{"ty":"rc","p":{"a":0,"k":[0,0]},"s":{"a":0,"k":[10,4]},
            "r":{"a":0,"k":0}},{"ty":"fl","c":{"a":0,"k":[1,0,0,1]},"o":{"a":0,"k":100}}]}"#,
        7.0,
        "",
    );
    assert!((turn(&out) - 90.0).abs() < 0.01, "{}", turn(&out));
}
