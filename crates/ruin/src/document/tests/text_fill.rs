use super::*;

const VP: Viewport = Viewport {
    width: 260.0,
    height: 180.0,
    auto_height: false,
};

#[test]
fn text_fill_recolors_live_runs_generated_content_and_controls() {
    let mut doc = Document::from_html(
        "fill",
        r#"<style>
        body {margin:0;color:red;font-size:20px} #p {border:2px solid currentColor}
        #p::before {content:'Before'} #p::after {content:'After'}
        </style><body><div id='p'>Text <span>inherited</span><button>button</button><input value='field'></div></body>"#,
    );
    let p = doc.element_by_id("p").unwrap();
    let mut cached = crate::paint::cpu::Renderer::new();
    for (color, expected) in [
        ("blue", 0x0000ff),
        ("green", 0x008000),
        ("currentColor", 0xff0000),
        ("transparent", 0),
    ] {
        doc.set_attr(p, "style", Some(&format!("-webkit-text-fill-color:{color}")));
        let damage = doc.update(VP);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(VP).display_list);
        let glyphs: Vec<_> = frame
            .display_list
            .cmds
            .iter()
            .filter_map(|cmd| match cmd {
                Cmd::Glyphs { color, .. } => Some(*color),
                _ => None,
            })
            .collect();
        if color == "transparent" {
            assert!(glyphs.is_empty());
        } else if color != "currentColor" {
            assert!(glyphs.len() >= 4);
            assert!(
                glyphs
                    .iter()
                    .all(|c| *c == crate::style::values::Color::from_hex(expected))
            );
        }
        let changed = match &damage {
            Damage::Paint(r) => Some(r.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        assert_eq!(
            *cached.render(&frame.display_list, doc.engine_mut(), changed),
            doc.render(&frame, 1.0)
        );
        assert_eq!(
            frame.styles.get(p).unwrap().color,
            crate::style::values::Color::from_hex(0xff0000)
        );
    }
}

const ANIMATED: &str = r#"<style>
body {margin:5px;background:white;font-size:20px}
#p {color:#00ff00;-webkit-text-fill-color:black;transition:color 1s linear, -webkit-text-fill-color 1s linear}
#p.on {color:blue;-webkit-text-fill-color:red}
#shadow {text-shadow:0 25px 0 black} #deco {text-decoration:underline}
#own {-webkit-text-fill-color:#008000} #current {color:#ffff00;-webkit-text-fill-color:currentcolor}
#inherit {-webkit-text-fill-color:inherit}
#cut {width:95px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis;text-shadow:0 25px black}
#cut::before {content:'Generated '}
</style><body><div id='p'><span id='shadow'>Shadow</span><span id='deco'>Line</span><br>
<span id='own'>Own</span><span id='current'>Current</span><span id='inherit'>Inherited</span>
<div id='cut'>Overflow text that is truncated</div></div></body>"#;

#[test]
fn fill_and_color_animate_independently_without_recoloring_shadows() {
    let mut doc = Document::from_html("fill animation", ANIMATED);
    doc.update(VP);
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "on", true);
    doc.update(VP);
    let mut cached = crate::paint::cpu::Renderer::new();
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        doc.set_time(t);
        let damage = doc.update(VP);
        if t > 0.0 && t < 1.0 {
            assert_eq!(damage, Damage::None);
        }
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(VP).display_list, "time {t}");
        let actual = doc.render(&live, 1.0);
        assert_eq!(*cached.render(&live.display_list, doc.engine_mut(), None), actual);
        let mut still = Document::from_html("reference", ANIMATED);
        still.set_attr(
            still.element_by_id("p").unwrap(),
            "style",
            Some(&format!(
                "transition:none;color:rgb(0,{},{});-webkit-text-fill-color:rgb({},0,0)",
                255.0 * (1.0 - t),
                255.0 * t,
                255.0 * t
            )),
        );
        let frame = still.frame(VP);
        let expected = still.render(&frame, 1.0);
        let worst = actual
            .pixels
            .iter()
            .zip(&expected.pixels)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        assert!(worst <= 2, "time {t}: {worst}");
    }
}

#[test]
fn fill_keyframes_keep_transparent_runs_and_honor_important_overrides() {
    let html = r#"<style>body {font-size:40px;background:white;color:blue}
      @keyframes fill {from {-webkit-text-fill-color:transparent} to {-webkit-text-fill-color:red}}
      #p {-webkit-text-fill-color:transparent;animation:fill 2s linear forwards}
      #p.blocked {-webkit-text-fill-color:green !important}
      </style><body><div id='p'>Visible halfway</div></body>"#;
    let mut doc = Document::from_html("fill frames", html);
    doc.update(VP);
    doc.set_time(1.0);
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    let actual = doc.render(&frame, 1.0);
    let mut still = Document::from_html("still", html);
    let p = still.element_by_id("p").unwrap();
    still.set_attr(
        p,
        "style",
        Some("animation:none;-webkit-text-fill-color:rgba(255,0,0,0.5)"),
    );
    let frame = still.frame(VP);
    assert_eq!(actual, still.render(&frame, 1.0));
    let p = doc.element_by_id("p").unwrap();
    doc.set_class(p, "blocked", true);
    doc.update(VP);
    assert!(doc.transitions().is_empty());
    doc.set_class(p, "blocked", false);
    doc.update(VP);
    assert_eq!(doc.transitions()[0].start, 0.0);
}

#[test]
fn color_animation_survives_a_fill_track_elsewhere_and_live_text_edits() {
    let html = r#"<style>
      @keyframes color {from {color:black} to {color:red}}
      @keyframes fill {from {-webkit-text-fill-color:black} to {-webkit-text-fill-color:blue}}
      #a {animation:color 2s linear forwards} #b {animation:fill 2s linear forwards}
      </style><body><div id='a'>One</div><div id='b'>Two</div></body>"#;
    let mut doc = Document::from_html("separate tracks", html);
    doc.update(VP);
    doc.set_time(1.0);
    doc.update(VP);
    let a = doc.element_by_id("a").unwrap();
    for text in ["New text", "I", "Many more letters again"] {
        doc.set_text(a, text);
        doc.update(VP);
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(VP).display_list);
        let mut still = Document::from_html("reference", html);
        let [a, b] = ["a", "b"].map(|id| still.element_by_id(id).unwrap());
        still.set_text(a, text);
        still.set_attr(a, "style", Some("animation:none;color:rgb(127.5,0,0)"));
        still.set_attr(
            b,
            "style",
            Some("animation:none;-webkit-text-fill-color:rgb(0,0,127.5)"),
        );
        let reference = still.frame(VP);
        assert_eq!(doc.render(&frame, 1.0), still.render(&reference, 1.0));
    }
}
