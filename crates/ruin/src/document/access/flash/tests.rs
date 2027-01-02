use super::*;

const VIEW: Viewport = Viewport {
    width: 800.0,
    height: 600.0,
    auto_height: false,
};

/// The lints of a page with `css` and `html`, played for two seconds.
fn lints(css: &str, html: &str) -> Vec<String> {
    let page = format!("<style>body {{ margin: 0; background: black }} {css}</style><body>{html}</body>");
    let mut doc = Document::from_html("page.html", &page);
    let found = doc.flash_lints(VIEW, 2.0);
    assert!(found.iter().all(|d| d.code == "access-flashes"));
    found
        .iter()
        .map(|d| page[d.span.start as usize..].split_once('>').unwrap().0.to_string() + ">")
        .collect()
}

/// A page whose `.lamp` is `size` pixels each way and goes from `from` to `to` and back `times` a second.
fn lamp(from: &str, to: &str, times: f64, size: u32, easing: &str) -> Vec<String> {
    lints(
        &format!(
            ".lamp {{ width: {size}px; height: {size}px; animation: flash {}s {easing} infinite }}
            @keyframes flash {{ 0%, 100% {{ background: {from} }} 50% {{ background: {to} }} }}",
            1.0 / times
        ),
        "<p>Still</p><div class=lamp><b>hi</b></div>",
    )
}

#[test]
fn more_than_three_flashes_a_second_are_named() {
    assert_eq!(lamp("black", "white", 4.0, 300, "steps(1)"), ["<div class=lamp>"]);
    assert_eq!(
        lamp("black", "white", 4.0, 300, "linear"),
        ["<div class=lamp>"],
        "a fade there and back"
    );
    assert_eq!(lamp("black", "white", 10.0, 300, "steps(1)"), ["<div class=lamp>"]);
    assert!(
        lamp("black", "white", 3.0, 300, "steps(1)").is_empty(),
        "three are fine"
    );
    assert!(lamp("black", "white", 1.0, 300, "steps(1)").is_empty());
}

#[test]
fn small_and_faint_flashes_are_fine() {
    assert!(
        lamp("black", "white", 5.0, 120, "steps(1)").is_empty(),
        "a quarter of a glance is 147 by 147"
    );
    assert_eq!(lamp("black", "white", 5.0, 180, "steps(1)"), ["<div class=lamp>"]);
    // 0 to 0.09 of white's light, and 0.86 to 1.
    assert!(lamp("black", "rgb(84 84 84)", 5.0, 300, "steps(1)").is_empty());
    assert!(lamp("rgb(238 238 238)", "white", 5.0, 300, "steps(1)").is_empty());
}

#[test]
fn red_flashes_count_when_as_bright() {
    // As bright as each other, to within a tenth: only the red is a flash.
    assert_eq!(
        lamp("rgb(255 0 0)", "rgb(127 127 127)", 5.0, 300, "steps(1)"),
        ["<div class=lamp>"]
    );
    assert!(lamp("rgb(0 146 0)", "rgb(127 127 127)", 5.0, 300, "steps(1)").is_empty());
}

#[test]
fn what_scrolls_by_or_plays_once_does_not_flash() {
    let rows = "<p>".to_string() + &"Credits roll by, line after line. ".repeat(400);
    let css = "p { color: white; font-size: 20px; margin: 0; animation: up 12s linear infinite }
        @keyframes up { to { transform: translateY(-1200px) } }";
    assert!(lints(css, &rows).is_empty());
    let css = "div { height: 400px; animation: hit .2s 3 steps(1) } @keyframes hit { 50% { background: white } }";
    assert!(lints(css, "<div></div>").is_empty(), "three flashes and no more");
}

#[test]
fn pseudo_elements_and_boxes_that_go_are_found() {
    let blink = "@keyframes blink { 50% { opacity: 0 } }";
    let css = format!(
        "div::before {{ content: ''; display: block; height: 400px; background: white;
        animation: blink .2s steps(1) infinite }} {blink}"
    );
    assert_eq!(lints(&css, "<div></div>"), ["<div>"]);
    let css = format!(
        "i {{ display: block; height: 400px; background: white; animation: blink .2s steps(1) infinite }} {blink}"
    );
    assert_eq!(lints(&css, "<div><i></i></div>"), ["<i>"]);
}

#[test]
fn a_still_page_is_looked_at_once() {
    let mut doc = Document::from_html("page.html", "<p>Still</p>");
    assert!(doc.flash_lints(VIEW, 5.0).is_empty());
    assert_eq!(doc.time(), 0.0);
}
