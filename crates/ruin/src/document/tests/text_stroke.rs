use super::*;

const VP: Viewport = Viewport {
    width: 340.0,
    height: 240.0,
    auto_height: false,
};

#[test]
fn text_stroke_live_edits_match_fresh_frames_including_controls_and_generated_text() {
    let mut doc = Document::from_html(
        "stroke",
        r#"<style>
      body {margin:20px;font-size:20px;color:red} #p::before {content:'Before'}
      #cut {width:90px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
      </style><body><div id='p'>Text <span>child</span><button>Button</button><input value='Input'>
      <div id='cut'>Truncated words</div></div></body>"#,
    );
    let p = doc.element_by_id("p").unwrap();
    let mut cached = crate::paint::cpu::Renderer::new();
    for (width, color) in [
        (2.0, "blue"),
        (5.0, "currentColor"),
        (1.0, "transparent"),
        (0.0, "green"),
        (3.0, "green"),
    ] {
        doc.set_attr(
            p,
            "style",
            Some(&format!(
                "-webkit-text-fill-color:transparent;-webkit-text-stroke:{width}px {color}"
            )),
        );
        let damage = doc.update(VP);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(VP).display_list);
        let strokes: Vec<_> = frame
            .display_list
            .cmds
            .iter()
            .filter_map(|c| match c {
                Cmd::Glyphs { stroke, color, .. } if *stroke > 0.0 => Some((*stroke, *color)),
                _ => None,
            })
            .collect();
        if width == 0.0 {
            assert!(strokes.is_empty());
        } else {
            assert!(strokes.len() >= 5);
            assert!(strokes.iter().all(|(w, _)| *w == width));
        }
        let ranges = match &damage {
            Damage::Paint(r) => Some(r.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        assert_eq!(
            *cached.render(&frame.display_list, doc.engine_mut(), ranges),
            doc.render(&frame, 1.0)
        );
    }
}

const ANIMATED: &str = r#"<style>
 body {margin:15px;background:white;font-size:20px}
 #p {color:blue;-webkit-text-fill-color:transparent;-webkit-text-stroke:2px black;
     transition:-webkit-text-stroke-color 1s linear, -webkit-text-fill-color 1s linear, color 1s linear}
 #p.on {color:red;-webkit-text-fill-color:blue;-webkit-text-stroke-color:red}
 #shadow {text-shadow:0 22px black} #own {-webkit-text-stroke-color:green}
 #current {color:yellow;-webkit-text-stroke-color:currentcolor}
 #inherit {-webkit-text-stroke-color:inherit}
 #cut {width:100px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
 #cut::before {content:'Generated '}
 </style><body><div id='p'><span id='shadow'>Shadow</span><span id='own'>Own</span><br>
 <span id='current'>Current</span><span id='inherit'>Inherit</span><div id='cut'>Truncated text</div></div></body>"#;

#[test]
fn stroke_fill_and_color_animate_independently_without_changing_shadows() {
    let mut doc = Document::from_html("stroke animation", ANIMATED);
    doc.update(VP);
    doc.set_class(doc.element_by_id("p").unwrap(), "on", true);
    doc.update(VP);
    for t in [0.0, 0.25, 0.5, 1.0] {
        doc.set_time(t);
        let damage = doc.update(VP);
        if t > 0.0 && t < 1.0 {
            assert_eq!(damage, Damage::None);
        }
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(VP).display_list);
        let actual = doc.render(&live, 1.0);
        let mut still = Document::from_html("reference", ANIMATED);
        still.set_attr(still.element_by_id("p").unwrap(), "style", Some(&format!(
            "transition:none;color:rgb({},0,{});-webkit-text-fill-color:rgba(0,0,255,{t});-webkit-text-stroke-color:rgb({},0,0)",
            255.0*t, 255.0*(1.0-t), 255.0*t)));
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
fn stroke_keyframes_keep_transparent_runs_and_honor_important_overrides() {
    let html = r#"<style>body {margin:15px;background:white;font-size:24px}
      @keyframes stroke {from {-webkit-text-stroke-color:transparent} to {-webkit-text-stroke-color:red}}
      #p {-webkit-text-fill-color:transparent;-webkit-text-stroke:2px transparent;animation:stroke 2s linear forwards}
      #p.blocked {-webkit-text-stroke-color:green !important}
      </style><body><div id='p'>One</div></body>"#;
    let mut doc = Document::from_html("stroke frames", html);
    doc.update(VP);
    doc.set_time(1.0);
    let p = doc.element_by_id("p").unwrap();
    for text in ["Text edited", "I", "Many letters again"] {
        doc.set_text(p, text);
        doc.update(VP);
        let frame = doc.current().unwrap().clone();
        assert_eq!(frame.display_list, doc.frame(VP).display_list);
        let mut still = Document::from_html("reference", html);
        still.set_text(still.element_by_id("p").unwrap(), text);
        still.set_attr(
            still.element_by_id("p").unwrap(),
            "style",
            Some("animation:none;-webkit-text-stroke-color:rgba(255,0,0,0.5)"),
        );
        let reference = still.frame(VP);
        assert_eq!(doc.render(&frame, 1.0), still.render(&reference, 1.0));
    }
    doc.set_class(p, "blocked", true);
    doc.update(VP);
    assert!(doc.transitions().is_empty());
    doc.set_class(p, "blocked", false);
    doc.update(VP);
    assert_eq!(doc.transitions()[0].start, 0.0);
}
