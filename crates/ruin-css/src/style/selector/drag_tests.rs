use super::*;
use crate::style::token::tokenize;

fn sel(css: &str, atoms: &mut Atoms) -> Result<Vec<Selector>, SelectorError> {
    parse_list(&tokenize(css), atoms)
}

/// `:-ruin-drag` and `:-ruin-drop` follow proposals for CSS; what they were called before still works.
#[test]
fn drag_and_drop_have_their_old_names_too() {
    let mut a = Atoms::default();
    for (new, old) in [
        (":-ruin-drag", ":dragging"),
        (":-ruin-drop", ":drop"),
        (":-ruin-drop(valid)", ":drop(valid)"),
        (":-ruin-drop(active)", ":drop( active )"),
    ] {
        assert_eq!(sel(new, &mut a).unwrap(), sel(old, &mut a).unwrap(), "{new}");
    }
    assert!(
        sel(":-ruin-drop(invalid)", &mut a)
            .unwrap_err()
            .message
            .contains(":-ruin-drop()")
    );
}
