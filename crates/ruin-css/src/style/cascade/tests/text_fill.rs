use super::*;

#[test]
fn text_fill_inherits_color_tokens_and_resets_without_changing_color() {
    let d = doc(
        "<div id='p'><span id='c'></span><span id='fixed'><span id='grandchild'></span></span><span id='reset'></span></div>",
        "#p {color:blue;-webkit-text-fill-color:currentcolor} #c,#grandchild {color:red}
         #fixed {-webkit-text-fill-color:green} #reset {color:purple;-webkit-text-fill-color:initial}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    for (id, rgb) in [
        ("p", 0x0000ff),
        ("c", 0xff0000),
        ("fixed", 0x008000),
        ("grandchild", 0x008000),
        ("reset", 0x800080),
    ] {
        assert_eq!(d.by_id(id).text_color(), Color::from_hex(rgb), "{id}");
    }
    assert_eq!(d.by_id("grandchild").color, Color::from_hex(0xff0000));
}

#[test]
fn text_fill_participates_in_variables_importance_rollback_and_all() {
    let d = doc(
        "<div id='p'><span id='c'></span><span id='reset'></span></div>",
        "#p {--fill:blue;-webkit-text-fill-color:var(--fill)}
         #c {color:red;-webkit-text-fill-color:green !important;-webkit-text-fill-color:transparent}
         #reset {-webkit-text-fill-color:red;all:revert}",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!(d.by_id("c").text_color(), Color::from_hex(0x008000));
    assert_eq!(d.by_id("reset").text_color(), Color::from_hex(0x0000ff));
    let fill = props::parse("-webkit-text-fill-color", &tokenize("red")).unwrap();
    assert!(d.by_id("c").important.blocks(&fill[0]));
    assert!(!d.by_id("reset").text_fill_set);
    assert!(props::parse("-webkit-text-fill-color", &tokenize("1px")).is_err());
}
