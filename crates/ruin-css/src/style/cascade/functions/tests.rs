
use super::*;
use crate::style::media::{EdgeInsets, EnvRect};

fn variables() -> Variables {
    Variables {
        safe_area_inset: EdgeInsets {
            top: 44.0,
            right: 0.0,
            bottom: 34.0,
            left: 0.5,
        },
        keyboard: EnvRect {
            x: 0.0,
            y: 500.0,
            width: 400.0,
            height: 300.0,
        },
        ..Variables::default()
    }
}

#[test]
fn env_substitutes_variables_and_fallbacks() {
    let v = variables();
    let a = Against {
        variables: &v,
        dark: false,
        accent: SystemAccent::default(),
    };
    let s = |t| substitute(t, a).map(|c| c.into_owned());
    assert_eq!(s("env(safe-area-inset-top)").as_deref(), Some("44px"));
    assert_eq!(
        s("calc(1px + ENV(safe-area-inset-left, 9px))").as_deref(),
        Some("calc(1px + 0.5px)")
    );
    assert_eq!(s("env(keyboard-inset-bottom)").as_deref(), Some("800px"));
    assert_eq!(s("env(titlebar-area-height, 2px 3px)").as_deref(), Some("2px 3px"));
    assert_eq!(
        s("env(unknown-thing, env(safe-area-inset-bottom))").as_deref(),
        Some("34px")
    );
    assert_eq!(
        s("env(titlebar-area-x)"),
        None,
        "an undefined variable without a fallback"
    );
    assert_eq!(
        s("env(safe-area-inset-top 0)"),
        None,
        "Ruin's variables take no indices"
    );
    assert_eq!(s("1px solid red").as_deref(), Some("1px solid red"));
}

#[test]
fn light_dark_picks_the_used_scheme() {
    let v = Variables::default();
    let light = Against {
        variables: &v,
        dark: false,
        accent: SystemAccent::default(),
    };
    let dark = Against { dark: true, ..light };
    let text = "0 0 2px light-dark(rgb(1, 2, 3), light-dark(blue, #000))";
    assert_eq!(substitute(text, light).as_deref(), Some("0 0 2px rgb(1, 2, 3)"));
    assert_eq!(substitute(text, dark).as_deref(), Some("0 0 2px #000"));
    assert_eq!(substitute("light-dark(red)", light), None);
    assert_eq!(substitute("light-dark(red, blue, green)", light), None);
}
