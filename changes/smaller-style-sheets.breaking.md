- Breaking: in ruin-css, a parsed selector's lists take less memory: `Compound`'s `classes` is a `Packed`, and its `attrs`, `logical`, `filtered_nth`, `languages` and `has` are each a `Rare`. They read as slices, as before. Code that builds one by hand collects into them.
- Breaking: in ruin-css, `Source`'s `text` is a `SourceText`, which reads as a `str`: `.to_string()` makes a `String` of it. `Decl` has what's in its `ListStyleImage`, `BorderImageSource`, `BorderImageSlice`, `Navigation`, `ScrollbarColor`, `Fill` and `Stroke` in a `Box`.
<!-- upgrade: none, a compiler finds it -->
