use super::*;

/// A splice of a list `len` long, from `seed`: a few runs cut and a few added, in order and apart.
fn some_splice(seed: &mut u64, len: usize) -> Splice {
    let mut next = |n: usize| {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (*seed >> 33) as usize % n.max(1)
    };
    let mut cut = Vec::new();
    let mut at = 0;
    while at < len {
        at += next(6);
        let n = next(4);
        if n > 0 && at + n <= len {
            cut.push(at..at + n);
        }
        at += n + 1;
    }
    let now = len - cut.iter().map(|r| r.len()).sum::<usize>();
    let mut added = Vec::new();
    let (mut at, mut kept) = (0, 0);
    while kept <= now {
        let k = next(5);
        (at, kept) = (at + k, kept + k);
        if kept > now {
            break;
        }
        let n = next(4);
        if n > 0 {
            added.push(at..at + n);
        }
        at += n + 1;
        kept += 1;
    }
    Splice {
        cut,
        added,
        changed: Vec::new(),
    }
}

/// Two splices one after the other, as one: the list before both, spliced with it, is the list after both, and
/// what each kept is where the two put it.
#[test]
fn splices_one_after_another_are_one_splice() {
    let mut seed = 7;
    for round in 0..400 {
        let a: Vec<u32> = (0..30 + round % 17).collect();
        let mut fresh = 1000;
        let (first, second) = (some_splice(&mut seed, a.len()), some_splice(&mut seed, 0));
        let mut b = a.clone();
        first.apply(&mut b, |_| {
            fresh += 1;
            fresh
        });
        let second = if b.is_empty() {
            second
        } else {
            some_splice(&mut seed, b.len())
        };
        let mut c = b.clone();
        second.apply(&mut c, |_| {
            fresh += 1;
            fresh
        });
        let mut both = first.clone();
        both.then(&second, c.len());
        let mut d = a.clone();
        both.apply(&mut d, |i| c[i]);
        assert_eq!(d, c, "{round}: {first:?} then {second:?} as {both:?}");
        // What it adds is what either added and the second kept: none of the list before.
        for r in &both.added {
            assert!(c[r.clone()].iter().all(|&x| x > 1000), "{round}: {both:?}");
        }
        for w in both.added.windows(2).chain(both.cut.windows(2)) {
            assert!(w[0].end < w[1].start, "{round}: runs in order, apart: {both:?}");
        }
    }
}
