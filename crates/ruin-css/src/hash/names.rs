//! Where a name is in a table that's known when Ruin is compiled, found without making anything at run time.

/// Places of names in a list, by their hashes: `N` slots, a power of two and well over how many names there are. It's made
/// when it's compiled, and holds one more than each place, with 0 for none.
pub(crate) struct Names<const N: usize>([u16; N]);

impl<const N: usize> Names<N> {
    /// The first of `names` with a name is the one that's found.
    pub const fn new(names: &[&str]) -> Self {
        assert!(N.is_power_of_two() && names.len() < N && names.len() < u16::MAX as usize);
        let mut slots = [0; N];
        let mut i = 0;
        while i < names.len() {
            let mut at = hash(names[i]) & (N - 1);
            while slots[at] != 0 && !same(names[slots[at] as usize - 1], names[i]) {
                at = (at + 1) & (N - 1);
            }
            if slots[at] == 0 {
                slots[at] = i as u16 + 1;
            }
            i += 1;
        }
        Names(slots)
    }

    /// Where `name` is, with `name_at` the name at a place.
    pub fn find(&self, name: &str, name_at: impl Fn(usize) -> &'static str) -> Option<usize> {
        let mut at = hash(name) & (N - 1);
        loop {
            let place = usize::from(self.0[at]).checked_sub(1)?;
            if name_at(place) == name {
                return Some(place);
            }
            at = (at + 1) & (N - 1);
        }
    }
}

/// FNV-1a, its high half mixed into the low one.
const fn hash(name: &str) -> usize {
    let bytes = name.as_bytes();
    let mut hash = 0x811c_9dc5_u32;
    let mut i = 0;
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u32).wrapping_mul(0x0100_0193);
        i += 1;
    }
    (hash ^ (hash >> 16)) as usize
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    i == a.len() && i == b.len()
}

#[cfg(test)]
mod tests {
    use super::Names;

    #[test]
    fn finds_the_first_of_each_name_and_nothing_else() {
        const NAMES: [&str; 5] = ["color", "width", "", "color", "widths"];
        static INDEX: Names<8> = Names::new(&NAMES);
        let find = |name| INDEX.find(name, |i| NAMES[i]);
        assert_eq!(
            [find("color"), find("width"), find(""), find("widths")],
            [Some(0), Some(1), Some(2), Some(4)]
        );
        assert_eq!([find("colo"), find("height"), find("Color")], [None; 3]);
    }
}
