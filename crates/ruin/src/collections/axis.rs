use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;

/// Why an axis could not be built or updated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AxisError<K> {
    /// Two items have this key.
    Duplicate(K),
    /// The key to resize is absent.
    Missing(K),
    /// The size must be finite and greater than zero, and the sum must fit in a page coordinate.
    InvalidSize(K),
}

/// An ordered set of keys with a pixel size for each. Use one for rows and another for columns.
/// Construction takes linear time and space. Finding an index by key takes expected constant time.
/// A resize, offset lookup or viewport query takes logarithmic time.
///
/// ```
/// use ruin::collections::Axis;
/// let mut rows = Axis::new([("header", 32.0), ("a", 22.0), ("b", 22.0)]).unwrap();
/// assert_eq!(rows.window(32.0, 24.0), 1..3);
/// rows.resize(&"a", 40.0).unwrap();
/// assert_eq!(rows.window(32.0, 24.0), 1..2);
/// assert_eq!(rows.offset(2), 72.0);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Axis<K: Eq + Hash> {
    keys: Vec<K>,
    index: HashMap<K, usize>,
    sizes: Vec<f32>,
    // One-based Fenwick tree. Accumulate in f64 so a long run of short rows doesn't
    // lose its fractional pixels. Only the final coordinates are rounded for layout.
    sums: Vec<f64>,
}

impl<K: Eq + Hash> Axis<K> {
    /// Build the axis in display order. An empty axis has no visible items.
    pub fn new(items: impl IntoIterator<Item = (K, f32)>) -> Result<Self, AxisError<K>>
    where
        K: Clone,
    {
        let items = items.into_iter();
        let count = items.size_hint().0;
        let mut keys = Vec::with_capacity(count);
        let mut index = HashMap::with_capacity(count);
        let mut sizes = Vec::with_capacity(count);
        let mut total = 0.0;
        for (key, size) in items {
            total += f64::from(size);
            if !size.is_finite() || size <= 0.0 || total > f64::from(f32::MAX) {
                return Err(AxisError::InvalidSize(key));
            }
            if index.insert(key.clone(), keys.len()).is_some() {
                return Err(AxisError::Duplicate(key));
            }
            keys.push(key);
            sizes.push(size);
        }
        let mut sums = vec![0.0; keys.len() + 1];
        for i in 1..sums.len() {
            sums[i] += f64::from(sizes[i - 1]);
            let parent = i + (i & i.wrapping_neg());
            if parent < sums.len() {
                sums[parent] += sums[i];
            }
        }
        Ok(Self {
            keys,
            index,
            sizes,
            sums,
        })
    }

    /// All keys in display order.
    pub fn keys(&self) -> &[K] {
        &self.keys
    }

    /// Display position of `key`, if still present.
    pub fn index(&self, key: &K) -> Option<usize> {
        self.index.get(key).copied()
    }

    /// Size of the item at the given display position, in pixels.
    pub fn size(&self, index: usize) -> Option<f32> {
        self.sizes.get(index).copied()
    }

    /// Resize one item, for instance after measuring it. Returns whether it changed.
    pub fn resize(&mut self, key: &K, size: f32) -> Result<bool, AxisError<K>>
    where
        K: Clone,
    {
        let index = self.index(key).ok_or_else(|| AxisError::Missing(key.clone()))?;
        let change = f64::from(size) - f64::from(self.sizes[index]);
        if change == 0.0 {
            return Ok(false);
        }
        if !size.is_finite() || size <= 0.0 || self.sum(self.keys.len()) + change > f64::from(f32::MAX) {
            return Err(AxisError::InvalidSize(key.clone()));
        }
        self.sizes[index] = size;
        let mut i = index + 1;
        while i < self.sums.len() {
            self.sums[i] += change;
            i += i & i.wrapping_neg();
        }
        Ok(true)
    }

    fn sum(&self, mut end: usize) -> f64 {
        let mut sum = 0.0;
        while end > 0 {
            sum += self.sums[end];
            end &= end - 1;
        }
        sum
    }

    /// Offset of an item's start. At or beyond the end this is [`Self::total`].
    pub fn offset(&self, index: usize) -> f32 {
        self.sum(index.min(self.keys.len())) as f32
    }

    /// Total length in pixels.
    pub fn total(&self) -> f32 {
        self.offset(self.keys.len())
    }

    // Largest prefix whose rendered boundary precedes the given edge.
    fn prefix(&self, before: impl Fn(f32) -> bool) -> usize {
        let mut step = self.sums.len().next_power_of_two() / 2;
        let (mut i, mut sum) = (0, 0.0);
        while step != 0 {
            let next = i + step;
            if next < self.sums.len() && before((sum + self.sums[next]) as f32) {
                sum += self.sums[next];
                i = next;
            }
            step >>= 1;
        }
        i
    }

    /// Indices intersecting `[start, start + length)`. Partial items count, items touching only
    /// an edge do not. A non-finite coordinate or non-positive length gives an empty range.
    pub fn window(&self, start: f32, length: f32) -> Range<usize> {
        let end = start + length;
        if !start.is_finite() || !length.is_finite() || end <= start || end <= 0.0 {
            return 0..0;
        }
        let first = self.prefix(|at| at <= start);
        let last = (self.prefix(|at| at < end) + 1).min(self.keys.len());
        first..last
    }
}
