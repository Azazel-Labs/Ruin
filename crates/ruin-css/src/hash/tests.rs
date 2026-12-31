
use super::*;
use std::hash::{BuildHasher, Hash};

fn hash<T: Hash>(t: T) -> u64 {
    BuildHasherDefault::<FastHasher>::default().hash_one(t)
}

#[test]
fn keys_that_differ_hash_apart() {
    assert_ne!(hash("ab"), hash("ab\0"));
    assert_ne!(hash((1u32, 2u32)), hash((2u32, 1u32)));
    assert_ne!(hash(0u64), hash(1u64));
    assert_eq!(hash("same"), hash("same"));
}

#[test]
fn maps_work() {
    let mut m: SlimMap<String, usize> = SlimMap::default();
    for i in 0..1000 {
        m.insert(format!("key{i}"), i);
    }
    assert!((0..1000).all(|i| m[&format!("key{i}")] == i));
}
