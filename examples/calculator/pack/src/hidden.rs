//! Works around two mistakes in how LLVM chooses instructions for the 68000, in 23.1 at least.
//!
//! Where a function reads `list[i]` from a list among its own locals, LLVM forgets the `i` (`SelectARID`, in its
//! `M68kISelDAGToDAG.cpp`, takes the place on the stack and drops the register to add). It only does so when it can tell
//! that the list is on the stack. So this goes through the program as LLVM's text, between Rust and LLVM's last step, and
//! hides that from it: the list's address goes through an empty piece of assembly, about which LLVM knows nothing.
//!
//! And where it reads a number of 8 or 16 bits, makes it 32 and stores that, LLVM copies 32 bits from the one place to the
//! other. So what's read goes through one of those too, and it can't make one copy of the two.

// DEBT(until LLVM no longer makes these mistakes for the 68000): this changes the program's text between Rust and LLVM.
use std::collections::{BTreeMap, BTreeSet};

/// Each `%name` in a line, and where it is.
fn names(line: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut from = 0;
    std::iter::from_fn(move || {
        let at = from + line[from..].find('%')?;
        let rest = &line[at + 1..];
        let len = match rest.strip_prefix('"') {
            Some(quoted) => quoted.find('"').expect("a closing quote") + 2,
            None => rest
                .find(|c: char| !c.is_ascii_alphanumeric() && !"$._-".contains(c))
                .unwrap_or(rest.len()),
        };
        from = at + 1 + len;
        Some((at, &line[at..from]))
    })
}

/// The locals of a function that are read or written at a place it works out as it runs.
fn indexed<'a>(function: &[&'a str]) -> BTreeSet<&'a str> {
    // Which local each address made from one points into.
    let mut into: BTreeMap<&str, &str> = BTreeMap::new();
    for (at, name) in names(function[0]) {
        if function[0][..at].rsplit(", ").next().unwrap().contains("byval(") {
            into.insert(name, name);
        }
    }
    let mut found = BTreeSet::new();
    // Twice, as an address can be used above where it's made, in a loop.
    for line in function.iter().chain(function) {
        let Some((to, what)) = line.trim_start().split_once(" = ") else {
            continue;
        };
        if what.starts_with("alloca ") {
            into.insert(to, to);
            continue;
        }
        let mut used = names(what);
        if what.starts_with("getelementptr ") {
            // The first name is the address, and any other is a number that isn't known until it runs.
            let Some(local) = used.next().and_then(|(_, base)| into.get(base).copied()) else {
                continue;
            };
            match used.next() {
                Some(_) => _ = found.insert(local),
                None => _ = into.insert(to, local),
            }
        } else if ["phi ptr", "select ", "ptrtoint ", "ptrtoaddr ", "freeze ptr"]
            .iter()
            .any(|w| what.starts_with(w))
        {
            found.extend(used.filter_map(|(_, name)| into.get(name).copied()));
        }
    }
    found
}

/// The numbers that a function reads that are made wider, or that LLVM may read less of and make wider.
fn widened<'a>(function: &[&'a str]) -> BTreeMap<&'a str, &'a str> {
    let part = |line: &&&str| {
        [" = and ", " = lshr ", " = ashr ", " = trunc "]
            .iter()
            .any(|op| line.contains(op))
    };
    let parts: BTreeSet<&str> = function
        .iter()
        .filter(part)
        .flat_map(|line| names(line).skip(1))
        .map(|(_, name)| name)
        .collect();
    let read = |line: &&'a str| {
        let (name, what) = line.trim_start().split_once(" = load ")?;
        let (kind, _) = what.split_once(',')?;
        (["i8", "i16"].contains(&kind) || kind == "i32" && parts.contains(name)).then_some((name, kind))
    };
    function.iter().filter_map(read).collect()
}

/// The program's text with those hidden, and how many there were of each.
pub fn hide(text: &str) -> (String, [usize; 2]) {
    let (mut out, mut count) = (String::new(), [0; 2]);
    let lines: Vec<&str> = text.lines().collect();
    let mut rest = &lines[..];
    while let Some(line) = rest.first() {
        if !line.starts_with("define ") {
            out += line;
            out.push('\n');
            rest = &rest[1..];
            continue;
        }
        let end = rest.iter().position(|line| *line == "}").expect("a function's end") + 1;
        let (function, after) = rest.split_at(end);
        rest = after;
        let hidden = indexed(function);
        let widened = widened(function);
        count[0] += hidden.len();
        count[1] += widened.len();
        // Not so far: a list that the function was given on the stack.
        let given = names(line).find(|(_, name)| hidden.contains(name));
        assert!(given.is_none(), "{given:?} is given on the stack and indexed: {line}");
        for line in function {
            // `lifetime` takes only the local itself.
            let place = line.contains("@llvm.lifetime.");
            let made = line.trim_start().split_once(" = ").map(|(name, _)| name);
            let made = made.filter(|name| hidden.contains(name) || widened.contains_key(name));
            let mut from = 0;
            for (at, name) in names(line) {
                if place && hidden.contains(name) || at < 4 && made == Some(name) {
                    out += &line[from..at];
                    out += &real(name);
                    from = at + name.len();
                }
            }
            out += &line[from..];
            out.push('\n');
            if let Some(name) = made {
                let (kind, register) = widened.get(name).map_or(("ptr", 'a'), |kind| (kind, 'd'));
                out += &format!(
                    "  {name} = call {kind} asm \"\", \"={register},0\"({kind} {})\n",
                    real(name)
                );
            }
        }
    }
    (out, count)
}

/// What the thing itself is called, once its name is that of the hidden one.
fn real(name: &str) -> String {
    match name.strip_prefix("%\"") {
        Some(name) => format!("%\"real.{name}"),
        None => format!("%real.{}", &name[1..]),
    }
}

#[test]
fn hides_what_llvm_gets_wrong() {
    let text = "define i32 @f(i32 %i) {
  %a = alloca [4 x i32], align 4
  %b = alloca [4 x i32], align 4
  call void @llvm.lifetime.start.p0(ptr %a)
  %c = getelementptr inbounds i8, ptr %a, i32 4
  %d = getelementptr inbounds i32, ptr %c, i32 %i
  %e = getelementptr inbounds i8, ptr %b, i32 4
  %v = load i16, ptr %e, align 2
  %w = load i32, ptr %e, align 2
  ret i32 0
}
";
    let (hidden, count) = hide(text);
    assert_eq!(count, [1, 1]);
    assert_eq!(
        hidden,
        "define i32 @f(i32 %i) {
  %real.a = alloca [4 x i32], align 4
  %a = call ptr asm \"\", \"=a,0\"(ptr %real.a)
  %b = alloca [4 x i32], align 4
  call void @llvm.lifetime.start.p0(ptr %real.a)
  %c = getelementptr inbounds i8, ptr %a, i32 4
  %d = getelementptr inbounds i32, ptr %c, i32 %i
  %e = getelementptr inbounds i8, ptr %b, i32 4
  %real.v = load i16, ptr %e, align 2
  %v = call i16 asm \"\", \"=d,0\"(i16 %real.v)
  %w = load i32, ptr %e, align 2
  ret i32 0
}
"
    );
}
