- In Rust, an item with a field that's NaN is given to the method a press calls, as any other is. It was taken for one that
  was gone.
- In C#, `look(item.inner)` where the item has none calls the method with `null`, as `look(item)` does for an item that's
  `null`. It wasn't called, and the problem said it "was given """.
