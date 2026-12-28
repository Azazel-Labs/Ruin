//! Turns the assembly that LLVM writes for the 68000 into what a 68000 runs, for GNU's assembler.
//!
//! LLVM, in 23.1 at least, takes copying a register to leave the flags alone, and puts copies between a comparison and the
//! branch that goes by it. On this chip a copy sets the flags, so the branch goes by the copied value instead. `movem` is
//! the one kind of copy that doesn't set them: so each copy made while the flags are still wanted becomes one of those.
//! It also uses two instructions that only later chips have, and some on addresses that no chip does.

// DEBT(until LLVM writes assembly that a 68000 runs): this puts right the assembly it wrote.
use std::collections::HashMap;

/// A line of the text: what it does, and to what.
struct Line<'a> {
    text: &'a str,
    label: Option<&'a str>,
    op: &'a str,
    /// `.b`, `.w`, `.l`, or nothing.
    size: &'a str,
    args: &'a str,
}

const CONDITIONS: [&str; 14] = [
    "eq", "ne", "cc", "cs", "hi", "ls", "lt", "gt", "le", "ge", "mi", "pl", "vs", "vc",
];

impl<'a> Line<'a> {
    fn new(text: &'a str) -> Line<'a> {
        // A `;` starts a comment here, but splits statements for GNU's assembler.
        let text = if text.contains('"') {
            text
        } else {
            text.split(';').next().unwrap()
        }
        .trim_end();
        let mut line = Line {
            text,
            label: None,
            op: "",
            size: "",
            args: "",
        };
        if !text.starts_with(char::is_whitespace) {
            line.label = text.strip_suffix(':');
            return line;
        }
        let (op, args) = text
            .trim_start()
            .split_once(char::is_whitespace)
            .unwrap_or((text.trim_start(), ""));
        if !op.starts_with('.') {
            (line.op, line.size) = op.split_at(op.find('.').unwrap_or(op.len()));
            line.args = args.trim_start();
        }
        line
    }

    /// Whether it goes elsewhere on a condition.
    fn branches(&self) -> bool {
        self.op.strip_prefix('b').is_some_and(|c| CONDITIONS.contains(&c))
    }

    /// Whether what it does depends on the flags.
    fn reads_flags(&self) -> bool {
        // `move` to these sets them, and from them saves them.
        let saves = self.op == "move" && (self.args.starts_with("%ccr") || self.args.starts_with("%sr"));
        saves || self.branches() || self.op.strip_prefix('s').is_some_and(|c| CONDITIONS.contains(&c)) || self.extends()
    }

    /// Whether it carries on from the last one, for numbers of more than 32 bits.
    fn extends(&self) -> bool {
        ["addx", "subx", "negx", "roxl", "roxr"].contains(&self.op)
    }

    /// What it writes to: the last thing after a comma that isn't in brackets.
    fn to(&self) -> &'a str {
        let mut depth = 0;
        let at = self.args.rfind(|c| {
            depth += (c == ')') as i32 - (c == '(') as i32;
            c == ',' && depth == 0
        });
        self.args[at.map_or(0, |at| at + 1)..].trim()
    }

    fn is_copy(&self) -> bool {
        ["move", "moveq", "clr"].contains(&self.op)
            && !is_address(self.to())
            && !self.args.contains("%ccr")
            && !self.args.contains("%sr")
    }

    fn sets_flags(&self) -> bool {
        let leaves = [
            "", "lea", "pea", "movem", "exg", "jmp", "bra", "bsr", "adda", "suba", "link", "unlk", "nop",
        ];
        let to_address = ["move", "add", "sub", "addq", "subq"].contains(&self.op) && is_address(self.to());
        !(leaves.contains(&self.op) || to_address || self.reads_flags() && !self.extends())
    }

    /// The same copy, leaving the flags alone.
    fn quiet(&self) -> String {
        let to = self.to();
        let from = self.args[..self.args.len() - to.len()].trim_end().trim_end_matches(',');
        let data = |arg: &str| arg.starts_with("%d");
        match (self.op, self.size, from) {
            ("moveq", _, n) if data(to) => format!("\tpea\t{}\n\tmovem.l\t(%sp)+, {to}", &n[1..]),
            // Between registers there's only by way of the stack. The rest of the register may change, if this copies
            // less than all of it: LLVM takes that to be of no use in a copy.
            ("move", _, from) if from.starts_with('%') && data(to) => {
                format!("\tmovem.l\t{from}, -(%sp)\n\tmovem.l\t(%sp)+, {to}")
            }
            ("move", ".l", from) if from.starts_with('%') || data(to) && !from.starts_with('#') => {
                format!("\tmovem.l\t{from}, {to}")
            }
            _ => panic!("no way to leave the flags alone in: {}", self.text),
        }
    }
}

fn is_address(arg: &str) -> bool {
    arg.starts_with("%a") || arg == "%sp" || arg == "%fp"
}

/// Whether the flags are still wanted after each line.
fn wanted(lines: &[Line]) -> Vec<bool> {
    let labels: HashMap<&str, usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, l)| Some((l.label?, i)))
        .collect();
    let mut before = vec![false; lines.len() + 1];
    let mut after = vec![false; lines.len()];
    // From the end to the start, and again for as long as a branch back changes something.
    loop {
        let mut changed = false;
        for (i, line) in lines.iter().enumerate().rev() {
            let target = labels.get(line.args).is_some_and(|to| before[*to]);
            after[i] = match line.op {
                "bra" | "jmp" | "rts" => target,
                _ => before[i + 1] || line.branches() && target,
            };
            let now = line.reads_flags() || after[i] && !(line.sets_flags() && !line.is_copy());
            changed |= now != before[i];
            before[i] = now;
        }
        if !changed {
            return after;
        }
    }
}

/// The text to assemble, and how many copies were in the way.
pub fn older(text: &str) -> (String, usize) {
    let lines: Vec<Line> = text.lines().map(Line::new).collect();
    let wanted = wanted(&lines);
    let (mut out, mut count) = (String::new(), 0);
    // What the flag that carries into the next 32 bits was set by.
    let mut carry = "";
    for (line, wanted) in lines.iter().zip(wanted) {
        if line.extends() {
            // `cmp` sets the others, but not that one.
            assert!(
                !line.op.is_empty() && !carry.starts_with("cmp"),
                "{} goes by a comparison",
                line.text
            );
        }
        if line.sets_flags() && !line.is_copy() {
            carry = line.op;
        }
        let new = match line.op {
            _ if line.is_copy() && wanted => {
                count += 1;
                line.quiet()
            }
            // The two for later chips. `start.s` has the first, which reads which registers from what's after the call.
            "mulu" if line.size == ".l" => {
                let register = |arg: &str| arg.trim().strip_prefix("%d").unwrap().parse::<u8>().unwrap() * 4;
                let (from, to) = line.args.split_once(',').unwrap();
                format!("\tjsr\tmultiply\n\t.byte\t{}, {}", register(from), register(to))
            }
            // LLVM uses these on an address, which no chip can.
            "and" | "or" | "eor" | "not" | "neg" | "ext" if is_address(line.to()) => {
                let (to, swap) = (line.to(), format!("\texg\t%d0, {}", line.to()));
                assert!(!line.args.contains("%d0"), "{}", line.text);
                format!("{swap}\n{}\n{swap}", line.text.replace(to, "%d0"))
            }
            "bra" if line.size == ".l" => format!("\tjmp\t{}", line.args),
            _ => line.text.to_string(),
        };
        // GNU's takes an index to be 16 bits unless told. It's the second register in brackets.
        let mut done = 0;
        for (at, _) in new.match_indices(')').filter(|_| !line.op.is_empty()) {
            let place = new[..at].rsplit('(').next().unwrap();
            if place.matches('%').count() == 2 {
                out += &new[done..at];
                out += ".l";
                done = at;
            }
        }
        out += &new[done..];
        out.push('\n');
    }
    (out, count)
}

#[test]
fn keeps_flags_that_are_wanted() {
    let text = "f:
\tcmpi.l\t#0, %d7                        ; a comment
\tmove.l\t%d6, %d2
\tbeq\t.L1
\tmove.l\t(4,%a2,%d0), %d3
\tsub.l\t%d1, %d2
\tmoveq\t#5, %d1
.L2:
\tmove.l\t(8,%sp), %d0
\tmove.l\t%d0, %a0
\tbne\t.L1
\tmulu.l\t%d3, %d4
\tand.l\t#65535, %a3
.L1:
\trts
";
    let (older, count) = older(text);
    assert_eq!(count, 3);
    assert_eq!(
        older,
        "f:
\tcmpi.l\t#0, %d7
\tmovem.l\t%d6, -(%sp)
\tmovem.l\t(%sp)+, %d2
\tbeq\t.L1
\tmove.l\t(4,%a2,%d0.l), %d3
\tsub.l\t%d1, %d2
\tpea\t5
\tmovem.l\t(%sp)+, %d1
.L2:
\tmovem.l\t(8,%sp), %d0
\tmove.l\t%d0, %a0
\tbne\t.L1
\tjsr\tmultiply
\t.byte\t12, 16
\texg\t%d0, %a3
\tand.l\t#65535, %d0
\texg\t%d0, %a3
.L1:
\trts
"
    );
}
