//! What a change of state restyles: what a selector that tests it can style from such an element, and no more.
use super::*;

/// The elements whose whole subtree the next update matches again, after `change`.
fn whole(d: &mut Document, change: impl FnOnce(&mut Document)) -> Vec<String> {
    d.update(viewport());
    change(d);
    let all: Vec<_> = d.restyle.iter().filter(|r| r.deep).map(|r| r.node).collect();
    let mut all: Vec<_> = all.into_iter().map(|n| d.selector(n)).collect();
    all.sort();
    d.update(viewport());
    all
}

/// Ruin's own sheets test states of form controls, and so do most pages' of something: neither makes the pointer on a
/// plain element match all it holds again.
#[test]
fn hovering_matches_again_only_what_a_selector_styles_from_there() {
    let html = |css: &str| {
        format!(
            "<style>{css}</style><body><main id='m'><div id='card' class='card'><p id='p'><b id='b'>One</b></p></div>\
             <div id='other'><i>Two</i></div></main></body>"
        )
    };
    let hover = |css: &str| {
        let mut d = Document::from_html("p.html", &html(css));
        let b = d.element_by_id("b").unwrap();
        let all = whole(&mut d, |d| _ = d.set_hovered(User::FIRST, Some(b)));
        assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
        all
    };
    assert_eq!(hover("p { color: red }"), [""; 0]);
    // Of the element itself, of another kind of element, and of another state.
    assert_eq!(
        hover("b:hover, p:hover { color: red } a:hover b { color: red }"),
        [""; 0]
    );
    assert_eq!(hover(".card:focus-within b, .card:active b { color: red }"), [""; 0]);
    assert_eq!(hover("main:has(:focus) b { color: red }"), [""; 0]);
    // However it's written.
    for css in [
        ".card:hover b { color: red }",
        ".card { &:hover b { color: red } }",
        ".card { &:is(:hover, :focus) b { color: red } }",
        ":is(.card, .tile):hover > p { color: red }",
        ".card:not(:not(:hover)) b { color: red }",
        "#card:hover-by(1) b { color: red }",
        "@scope (.card:hover) { b { color: red } }",
    ] {
        assert_eq!(hover(css), ["div#card.card"], "{css}");
    }
    assert_eq!(hover("#card:hover + div i { color: red }"), ["div#other"]);
    assert_eq!(hover(".card:has(b:hover) b { color: red }"), ["div#card.card"]);
    assert_eq!(hover(":hover > b { color: red }").len(), 5);
}

/// States going on and off all over a page that styles by them in every way there is, with classes, ids and attributes
/// that those selectors ask for too: each frame is the one a fresh document draws.
#[test]
fn states_restyle_all_that_selectors_style_by_them() {
    const HTML: &str = r#"<style>
        div, p, b, i, a, button { display: block; padding: 1px; background: #eee }
        .row:hover b { color: red }
        .row:hover + .row i { width: 20px }
        .row:active ~ .row > p { height: 9px }
        .row { &:focus-within p { background: #dfd } &:not(:hover) a { color: #888 } }
        :is(#one, [data-on]):hover p { border: 1px solid }
        [data-on]:focus-within ~ div b { padding: 3px }
        .box:has(button:focus) > .row { background: #ddf }
        .box:has(> .row:hover) + i { height: 5px }
        .row:nth-child(2 of :hover) b { width: 33px }
        .row:hover-by(2) b { background: #fdd }
        div:focus-visible-by(1) b { width: 44px }
        p:checked b, .row:is(:target, .lit:active) b { height: 7px }
        :hover > i { padding-left: 4px }
        :focus-visible i { padding-left: 6px }
        @scope (.row:hover) to (p:active) { b { margin: 2px } }
        .row:state(open) b { margin-left: 9px }
      </style><body><div class='box' id='box'>
        <div class='row' id='one'><p><b>1</b></p><i>1</i><a href="/">1</a><button>1</button></div>
        <div class='row' id='two'><p><b>2</b><i>2</i></p><button>2</button></div>
        <div class="row lit" id='three' data-on><p><b>3</b></p><div><b>3</b><i>3</i></div><button>3</button></div>
        <div class='row'><p><b>4</b></p><i>4</i></div>
      </div><i>After</i></body>"#;
    let mut d = Document::from_html("p.html", HTML);
    let all: Vec<NodeId> = (d.tree().descendants(d.tree().root()))
        .filter(|&n| d.tree().element(n).is_some())
        .collect();
    let states = [
        ElementState::HOVER,
        ElementState::ACTIVE,
        ElementState::FOCUS,
        ElementState::FOCUS_VISIBLE,
        ElementState::FOCUS_WITHIN,
        ElementState::CHECKED,
        ElementState::TARGET,
    ];
    step(&mut d, |_| {});
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let mut seed = 7u32;
    let mut next = |n: usize| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        (seed >> 16) as usize % n
    };
    for _ in 0..250 {
        let (what, node, user) = (next(10), all[next(all.len())], User::new(next(2) as u8 + 1).unwrap());
        let (state, class, on) = (states[next(states.len())], next(3), next(2) == 0);
        step(&mut d, |d| match what {
            0..=2 => _ = d.set_hovered(user, Some(node)),
            3 => _ = d.set_pressed(user, on.then_some(node)),
            4 => {
                _ = d.focus(
                    user,
                    Some(node),
                    [FocusFrom::Keyboard, FocusFrom::Pointer][usize::from(on)],
                )
            }
            5 => _ = d.set_class(node, ["row", "lit", "box"][class], on),
            6 => _ = d.set_attr(node, "data-on", on.then_some("")),
            7 => _ = d.set_custom_state(node, "open", on),
            _ => _ = d.set_state(node, state, on),
        });
    }
}
