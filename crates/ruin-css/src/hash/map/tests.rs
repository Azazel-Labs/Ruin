
use super::super::SlimMap;
use super::*;
use std::collections::HashMap;

/// Everything done to one is done to a standard one, and they stay the same.
#[test]
fn it_does_as_the_standard_librarys() {
    let mut state = 7u32;
    let mut random = move |below: u32| {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (state >> 8) % below
    };
    for keys in [6, 40, 3000] {
        let (mut mine, mut theirs) = (Map::<u32, u32>::default(), HashMap::new());
        for step in 0..20_000 {
            let (k, v) = (random(keys), random(100));
            match random(12) {
                0..5 => assert_eq!(mine.insert(k, v), theirs.insert(k, v)),
                5..8 => assert_eq!(mine.remove(&k), theirs.remove(&k)),
                8 | 9 => {
                    *mine.entry(k).or_insert(v) = {
                        let e = theirs.entry(k).or_insert(v);
                        *e += 1;
                        *e
                    }
                }
                10 if step % 97 == 0 => {
                    mine.retain(|k, _| k % 3 != 0);
                    theirs.retain(|k, _| k % 3 != 0);
                }
                11 if step % 501 == 0 => {
                    mine.clear();
                    theirs.clear();
                }
                _ => assert_eq!(mine.get(&k), theirs.get(&k)),
            }
            assert_eq!(mine.len(), theirs.len());
        }
        let mut all: Vec<_> = mine.iter().map(|(&k, &v)| (k, v)).collect();
        let mut same: Vec<_> = theirs.into_iter().collect();
        all.sort_unstable();
        same.sort_unstable();
        assert_eq!(all, same);
    }
}

#[test]
fn it_keeps_the_order_items_came_in() {
    let map: Map<&str, usize> = ["d", "a", "c", "b"].into_iter().zip(0..).collect();
    assert_eq!(map.keys().copied().collect::<Vec<_>>(), ["d", "a", "c", "b"]);
}

#[test]
fn strings_are_found_by_what_they_say() {
    let mut map: SlimMap<String, u32> = SlimMap::default();
    for i in 0..100 {
        map.insert(i.to_string(), i);
    }
    assert_eq!((map["42"], map.get("100")), (42, None));
}
