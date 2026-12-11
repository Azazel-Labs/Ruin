use super::*;

#[test]
fn text_stroke_widths_compute_before_inheritance_and_shorthands_reset() {
    let d = doc(
        "<div id='p'><span id='c'></span><span id='medium'></span><span id='thick'></span><span id='color'></span><span id='width'></span><span id='reset'></span></div>",
        "#p {font-size:48px;color:blue;-webkit-text-stroke:thin currentcolor}
         #c {font-size:12px;color:red} #medium {-webkit-text-stroke-width:medium}
         #thick {-webkit-text-stroke-width:thick} #color {-webkit-text-stroke:green}
         #width {-webkit-text-stroke:2px} #reset {all:initial}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    for (id, width) in [
        ("p", 1.0),
        ("c", 1.0),
        ("medium", 3.0),
        ("thick", 5.0),
        ("color", 0.0),
        ("width", 2.0),
        ("reset", 0.0),
    ] {
        assert_eq!(d.by_id(id).text_stroke_width, width, "{id}");
    }
    assert_eq!(
        d.by_id("c").text_stroke_color.resolve(d.by_id("c").color),
        Color::from_hex(0xff0000)
    );
    assert_eq!(d.by_id("width").text_stroke_color, ColorValue::CurrentColor);
    assert_eq!(
        d.by_id("color").text_stroke_color.resolve(Color::BLACK),
        Color::from_hex(0x008000)
    );
}

#[test]
fn text_stroke_parsing_rejects_duplicates_negative_lengths_and_percentages() {
    for bad in [
        "-1px red",
        "1px 2px",
        "red blue",
        "red 1%",
        "calc(1px + 1%) red",
        "calc(10% - 10%)",
        "1",
        "none",
    ] {
        assert!(props::parse("-webkit-text-stroke", &tokenize(bad)).is_err(), "{bad}");
    }
    let d = doc(
        "<div id='p'><span id='c'></span><span id='reset'></span></div>",
        "#p {--stroke:0.1em red;font-size:30px;-webkit-text-stroke:var(--stroke)}
         #c {font-size:10px;-webkit-text-stroke-color:blue !important;-webkit-text-stroke-color:green}
         #reset {-webkit-text-stroke:4px blue;-webkit-text-stroke:revert}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").text_stroke_width, 3.0);
    assert_eq!(d.by_id("reset").text_stroke_width, 3.0);
    assert!(!d.by_id("reset").text_stroke_set);
    let blue = props::parse("-webkit-text-stroke-color", &tokenize("blue")).unwrap();
    assert!(d.by_id("c").important.blocks(&blue[0]));
}

#[test]
fn missing_discrete_width_animation_is_diagnosed_with_current_supported_families() {
    let d = doc(
        "<div></div>",
        "@keyframes width {to {-webkit-text-stroke-width:3px}} div {transition:-webkit-text-stroke-width 1s}",
    );
    assert_eq!(d.diags.iter().filter(|d| d.code == "not-animated").count(), 2);
    for diag in &d.diags {
        assert!(diag.help.as_deref().unwrap().contains("-webkit-text-stroke-color"));
        assert!(diag.help.as_deref().unwrap().contains("text-shadow"));
    }
}
