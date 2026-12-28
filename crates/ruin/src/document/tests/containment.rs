use super::*;

/// Size containment sizes a box as if it had no content in the axes it holds, then lays its content out in that
/// size: a contained flex item or float shrinks to its padding, `contain: size` collapses an automatic
/// height, and given sizes, minimums and a stretched width still apply.
#[test]
fn size_containment_sizes_a_box_as_if_empty() {
    let mut doc = Document::from_html(
        "containment.html",
        r#"<style>
        body { margin: 0; font-size: 16px }
        .row { display: flex; width: 400px }
        .wide { width: 200px; height: 10px }
        </style>
        <div class="row">
          <div id="flex" style="contain: inline-size; padding: 0 5px">some text that is long</div>
          <div id="flex-min" style="contain: inline-size; min-width: 30px">some text</div>
          <div id="flex-sized" style="contain: inline-size; width: 70px">x</div>
        </div>
        <div id="float" style="float: left; contain: inline-size; padding: 2px; border: 1px solid">text</div><div style="clear: both"></div>
        <div id="block" style="contain: size; padding: 4px 0">tall<br>content</div>
        <div id="block-height" style="contain: size; height: 25px">x</div>
        <div id="stretched" style="contain: inline-size"><div class="wide"></div></div>
        <div id="inline-axis" style="contain: inline-size; width: 300px">line one<br>line two</div>"#,
    );
    step(&mut doc, |_| {});
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let rect = |s: &str| doc.element_rect(doc.element_by_id(s).unwrap()).unwrap();
    assert_eq!(rect("flex").w, 10.0, "padding only");
    assert_eq!(rect("flex-min").w, 30.0, "its minimum");
    assert_eq!(rect("flex-sized").w, 70.0, "its given width");
    assert_eq!(rect("float").w, 6.0, "padding and border only");
    assert_eq!(rect("block").h, 8.0, "an automatic height is its padding's");
    assert_eq!(rect("block-height").h, 25.0);
    assert_eq!(
        rect("stretched").w,
        viewport().width,
        "a block's stretched width isn't its content's"
    );
    assert!(
        rect("stretched").h >= 10.0,
        "inline-size containment leaves the height to the content"
    );
    assert!(rect("inline-axis").h > 30.0, "the content still sets the block size");
}
