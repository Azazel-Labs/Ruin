use super::*;

const PAGE: &str = r#"<body style='margin:0'><style>
    #parent { font-size:20px; color:red; width:30vw; padding:4px; border:2px solid currentColor; background:white }
    #child { font-size:10px; width:inherit; color:inherit; border:inherit; padding:inherit; height:24px }
    #child::before { content:'before'; color:inherit; font-size:inherit }
    #parent.changed { font-size:24px; width:20vw; color:blue }
    #child.reset { color:initial; width:initial; border:initial; padding:initial }
    </style><div id='parent'><div id='child'>text</div></div></body>"#;

#[test]
fn css_wide_keywords_match_fresh_frames_after_parent_and_child_edits() {
    let mut doc = Document::from_html("wide", PAGE);
    let parent = doc.element_by_id("parent").unwrap();
    let child = doc.element_by_id("child").unwrap();
    let mut cpu = crate::paint::cpu::Renderer::new();
    for (p, c) in [("", ""), ("changed", ""), ("changed", "reset"), ("", "reset"), ("", "")] {
        let damage = step(&mut doc, |d| {
            d.set_attr(parent, "class", Some(p));
            d.set_attr(child, "class", Some(c));
        });
        let frame = doc.current().unwrap().clone();
        let changed = match &damage {
            Damage::Paint(ranges) => Some(ranges.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        let live = cpu.render(&frame.display_list, doc.engine_mut(), changed).clone();
        assert_eq!(live, doc.render(&frame, 1.0));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}

#[test]
fn explicit_inheritance_recomputes_viewport_lengths_on_resize() {
    let mut doc = Document::from_html("wide-resize", PAGE);
    let child = doc.element_by_id("child").unwrap();
    for width in [800.0, 500.0, 1000.0, 800.0] {
        let viewport = Viewport {
            width,
            height: 300.0,
            auto_height: false,
        };
        doc.update(viewport);
        let rect = doc.element_rect(child).unwrap();
        assert!((rect.w - (width * 0.3 + 12.0)).abs() < 0.01, "{width}: {rect:?}");
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport).display_list);
    }
}

#[test]
fn revert_rebuilds_controls_and_generated_content_incrementally() {
    let page = r#"<body style='margin:0'><style>
        #parent { --base:18px; --size:var(--base); color:blue }
        #child { display:flex; padding:12px; color:red; --base:80px; font-size:var(--size) }
        #child::before { content:'prefix'; color:gold }
        #child.reset { display:revert; padding:revert; color:revert; --size:revert }
        #child.reset::before { content:revert; color:revert }
        #parent.changed { --base:24px; color:green }
        #control { display:block; border:0; background:red; padding:20px }
        #control.reset { display:revert; border:revert; background:revert; padding:revert }
        </style><div id='parent'><div id='child'>content</div></div><button id='control'>button</button></body>"#;
    let mut doc = Document::from_html("revert", page);
    let parent = doc.element_by_id("parent").unwrap();
    let child = doc.element_by_id("child").unwrap();
    let control = doc.element_by_id("control").unwrap();
    let mut cpu = crate::paint::cpu::Renderer::new();
    for (p, reset) in [("", ""), ("", "reset"), ("changed", "reset"), ("changed", ""), ("", "")] {
        let damage = step(&mut doc, |d| {
            d.set_attr(parent, "class", Some(p));
            d.set_attr(child, "class", Some(reset));
            d.set_attr(control, "class", Some(reset));
        });
        let frame = doc.current().unwrap().clone();
        let changed = match &damage {
            Damage::Paint(ranges) => Some(ranges.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        let live = cpu.render(&frame.display_list, doc.engine_mut(), changed).clone();
        assert_eq!(live, doc.render(&frame, 1.0));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
}

#[test]
fn keyframe_revert_follows_user_agent_control_state_without_author_color_leaking() {
    let page = |rule: &str| {
        format!(
            r#"<style>
        body {{margin:0;background:white}}
        #control {{background-color:red; {rule}}}
        @keyframes ua {{from {{background-color:var(--missing,revert)}} to {{background-color:revert}}}}
        </style><input id='control' type='checkbox'>"#
        )
    };
    let mut animated = Document::from_html("animated", &page("animation:ua 1s linear infinite"));
    let mut reference = Document::from_html("reference", &page("background-color:revert"));
    let a = animated.element_by_id("control").unwrap();
    let b = reference.element_by_id("control").unwrap();
    let viewport = Viewport {
        width: 80.0,
        height: 60.0,
        auto_height: false,
    };
    let mut cpu = crate::paint::cpu::Renderer::new();
    for (time, checked) in [(0.0, false), (0.2, true), (0.6, false), (1.3, true)] {
        animated.set_time(time);
        animated.set_checked(a, checked);
        reference.set_checked(b, checked);
        let damage = animated.update(viewport);
        reference.update(viewport);
        let frame = animated.current().unwrap().clone();
        let expected = reference.current().unwrap().clone();
        let changed = match &damage {
            Damage::Paint(ranges) => Some(ranges.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        let pixels = cpu.render(&frame.display_list, animated.engine_mut(), changed).clone();
        assert_eq!(pixels, reference.render(&expected, 1.0));
        assert!(animated.diagnostics().is_empty(), "{:?}", animated.diagnostics());
        assert!(reference.diagnostics().is_empty(), "{:?}", reference.diagnostics());
    }
}

#[test]
fn all_resets_widgets_and_generated_content_incrementally() {
    let html = r#"<style>
      body {margin:0;background:white;color:blue}
      #c {width:150px;height:40px;padding:4px;background:red;color:white;direction:rtl;--label:'generated'}
      #c::before {content:var(--label);background:green}
      #c.reset {all:revert}
      #c.reset::before {all:initial}
      #control {display:block;padding:12px;border:0;background:red}
      #control.reset {all:revert}
      </style><div id='c'>text</div><button id='control'>button</button>"#;
    let mut doc = Document::from_html("all.html", html);
    let c = doc.element_by_id("c").unwrap();
    let control = doc.element_by_id("control").unwrap();
    let mut cpu = crate::paint::cpu::Renderer::new();
    for reset in [false, true, false, true] {
        let damage = step(&mut doc, |d| {
            d.set_class(c, "reset", reset);
            d.set_class(control, "reset", reset);
        });
        let frame = doc.current().unwrap().clone();
        let changed = match &damage {
            Damage::Paint(ranges) => Some(ranges.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        let live = cpu.render(&frame.display_list, doc.engine_mut(), changed).clone();
        assert_eq!(live, doc.render(&frame, 1.0));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(
            frame.styles.get(c).unwrap().direction,
            crate::style::computed::TextDirection::Rtl
        );
        assert_eq!(doc.tree.generated(c)[0].is_none(), reset);
    }
}
