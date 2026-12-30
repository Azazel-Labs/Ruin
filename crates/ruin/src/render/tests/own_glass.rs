//! Glass on elements that draw in layers of their own: its passes are drawn before what reads them, in the middle of the
//! pass under those layers, and a patch or a splice leaves what a fresh core draws.

use super::*;

const VIEW: Viewport = Viewport {
    width: 400.0,
    height: 300.0,
    auto_height: false,
};

const PAGE: &str = r##"<html><head><style>
    body { margin: 0; background: #102030 }
    #under { position: absolute; width: 400px; height: 300px;
        background: repeating-linear-gradient(90deg, #e64 0px, #39e 9px, #e64 18px) }
    .g { position: absolute; width: 90px; height: 60px; backdrop-filter: blur(10px) brightness(0.8); background: #fff3 }
    .fade { mask: linear-gradient(#000, transparent) }
    i { display: block; width: 30px; height: 20px; background: #36c }
    i:hover { background: #c63 }
</style></head><body><div id="under"></div>
<div class="g fade" id="a" style="left: 10px; top: 10px"><i id="i"></i></div>
<div class="g" id="b" style="left: 110px; top: 10px; filter: hue-rotate(90deg)"><i></i></div>
<div class="g" id="c" style="left: 210px; top: 10px; filter: blur(3px) drop-shadow(2px 2px 2px #000)"><i></i></div>
<div class="g" id="d" style="left: 10px; top: 110px; mix-blend-mode: multiply"><i></i></div>
<div class="g fade" id="e" style="left: 110px; top: 110px; mix-blend-mode: difference; filter: blur(2px)"><i></i></div>
<div class="g fade" id="f" style="left: 210px; top: 110px"><i class="fade" style="backdrop-filter: blur(3px)"></i></div>
<div style="opacity: 0.5; filter: blur(1px); position: absolute; left: 10px; top: 200px">
    <div class="g fade" id="g"><i></i></div></div>
<div class="g fade" id="h" style="left: 210px; top: 210px"></div>
</body></html>"##;

/// Draws `core`'s passes as a backend does, noting which each texture holds, and fails when one is read before it's drawn.
/// Returns how many are drawn.
fn check_order(core: &RenderCore, step: &str) -> usize {
    struct Backend<'a> {
        core: &'a RenderCore,
        /// The passes drawn into each texture.
        holds: Vec<Vec<usize>>,
        drawn: usize,
        step: &'a str,
    }
    impl Backend<'_> {
        fn read(&self, by: usize, pass: usize) {
            let target = self.core.passes[pass].target;
            assert!(
                target > 0,
                "{}: pass {by} reads {pass}, which has no texture",
                self.step
            );
            assert_ne!(
                target, self.core.passes[by].target,
                "{}: pass {by} reads its own",
                self.step
            );
            let holds = &self.holds[target];
            assert!(
                holds.contains(&pass),
                "{}: pass {by} reads {pass} before it's drawn",
                self.step
            );
        }
        fn draw(&mut self, p: usize) {
            self.drawn += 1;
            for item in &self.core.passes[p].items {
                match *item {
                    PassItem::Layer(c, _) => self.read(p, c),
                    PassItem::Masked(c, m, _) => {
                        self.read(p, c);
                        m.into_iter().for_each(|m| self.read(p, m));
                    }
                    PassItem::Backdrop(k) => {
                        assert!(!self.core.passes[p].late, "{}: a late pass has a backdrop", self.step);
                        let BackdropPasses { copy, end, .. } = self.core.backdrops[k];
                        self.holds[self.core.passes[copy].target] = vec![copy];
                        for q in copy + 1..end {
                            let pass = &self.core.passes[q];
                            assert!(pass.late, "{}: pass {q} of backdrop {k} isn't late", self.step);
                            if pass.composited && pass.target > 0 {
                                self.draw(q);
                                self.holds[self.core.passes[q].target] = vec![q];
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    let mut backend = Backend {
        core,
        holds: vec![Vec::new(); core.targets.len() + 1],
        drawn: 0,
        step,
    };
    for t in (1..=core.targets.len()).rev() {
        for (p, pass) in core.passes.iter().enumerate().rev() {
            if p > 0 && pass.composited && !pass.late && pass.target == t {
                backend.draw(p);
                backend.holds[t].push(p);
            }
        }
    }
    backend.draw(0);
    let composited = core.passes.iter().skip(1).filter(|p| p.composited && p.target > 0);
    let copies = core.passes.iter().filter(|p| p.kind == PassKind::BackdropCopy).count();
    assert_eq!(
        backend.drawn + copies,
        composited.count() + 1,
        "{step}: every pass is drawn once"
    );
    backend.drawn
}

/// Asserts that `core` draws what a fresh core does.
fn check_fresh(core: &RenderCore, doc: &mut Document, list: &DisplayList, step: &str) {
    check_order(core, step);
    let mut fresh = RenderCore::new(8192);
    fresh.follow(core);
    fresh.prepare(list, doc.engine_mut());
    assert_eq!(drawn(core), drawn(&fresh), "{step}");
    let bounds = |c: &RenderCore| {
        (c.passes.iter().filter(|p| p.composited))
            .map(|p| (p.bounds, p.late))
            .collect::<Vec<_>>()
    };
    assert_eq!(bounds(core), bounds(&fresh), "{step}: the passes");
}

#[test]
fn glass_in_its_own_layers_is_drawn_before_what_reads_it() {
    let mut doc = Document::from_html("own-glass.html", PAGE);
    for scale in [1.0, 1.5] {
        let list = doc.frame(VIEW).display_list.scaled(scale);
        let mut core = RenderCore::new(8192);
        core.prepare(&list, doc.engine_mut());
        assert_eq!(
            core.backdrops.len(),
            9 + 2,
            "each glass reads once, and each blend mode"
        );
        check_order(&core, "a page");
    }
}

/// What's on the glass recolored, its layers' own values changed, and the glass moved: each leaves what a fresh core draws.
#[test]
fn glass_in_its_own_layers_patches_as_a_fresh_core_draws() {
    let mut doc = Document::from_html("own-glass.html", PAGE);
    doc.update(VIEW);
    let mut list = doc.current().unwrap().display_list.clone();
    let mut core = RenderCore::new(8192);
    core.prepare(&list, doc.engine_mut());
    let mut replay = Replay::default();
    replay.apply(&mut core, "first");
    let id = |d: &Document, id: &str| d.element_by_id(id).unwrap();
    let ids = ["a", "b", "c", "d", "e", "f", "g", "h"];
    type Step = (String, Box<dyn Fn(&mut Document)>);
    let mut steps: Vec<Step> = vec![(
        "hover".into(),
        Box::new(move |d| _ = d.set_hovered(User::FIRST, Some(id(d, "i")))),
    )];
    for name in ids {
        for (k, (x, y)) in [(0.37, 1.5), (13.2, 4.0), (-60.0, 7.7)].into_iter().enumerate() {
            steps.push((
                format!("{name} moved {k}"),
                Box::new(move |d| _ = d.set_translate(id(d, name), Some((x, y)))),
            ));
        }
        for opacity in ["0.5", "0.7", "1"] {
            steps.push((
                format!("{name} at opacity {opacity}"),
                Box::new(move |d| _ = d.set_style(id(d, name), "opacity", Some(opacity))),
            ));
        }
    }
    for (name, change) in steps {
        change(&mut doc);
        match doc.update(VIEW) {
            Damage::None => continue,
            Damage::Paint(ranges) => {
                list.patch_scaled(&doc.current().unwrap().display_list, &ranges, 1.0);
                core.patch(&list, &ranges, doc.engine_mut());
            }
            _ => {
                list = doc.current().unwrap().display_list.clone();
                core.prepare(&list, doc.engine_mut());
            }
        }
        replay.apply(&mut core, &name);
        check_fresh(&core, &mut doc, &list, &name);
    }
}
