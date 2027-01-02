//! What SVG has no command for: each is written with what it does have, or as a picture of that part alone.

use super::*;
use paint::RRect;

/// Whether the two show the same at each point, give or take `off` of 255.
#[track_caller]
fn alike(svg: &str, original: &crate::Image, points: &[(u32, u32)], off: u8) {
    let back = again(svg);
    for &(x, y) in points {
        let (a, b) = (original.pixel(x, y), back.pixel(x, y));
        assert!(
            a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= off),
            "at {x} {y} the page has {a:?} and its SVG {b:?}"
        );
    }
}

/// A picture in an SVG, and where on the page it goes.
struct Placed {
    at: [f32; 4],
    image: crate::image::Image,
}

/// The pictures in `svg`, whose places have no transform around them.
fn pictures(svg: &str) -> Vec<Placed> {
    svg.split("<image ")
        .skip(1)
        .map(|rest| {
            let attr = |name: &str| rest.split_once(name).unwrap().1.split('"').next().unwrap();
            let number = |name: &str| attr(name).parse::<f32>().unwrap();
            let png = crate::document::data_address(attr(" href=\"")).unwrap().unwrap();
            Placed {
                at: [
                    number("x=\""),
                    number(" y=\""),
                    number(" width=\""),
                    number(" height=\""),
                ],
                image: crate::image::Image::decode(&png).unwrap(),
            }
        })
        .collect()
}

impl Placed {
    /// Its color in the middle of a pixel of the page.
    fn on(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        let [left, top, w, h] = self.at;
        let (across, down) = self.image.size();
        let px = (x as f32 + 0.5 - left) / w * across as f32;
        let py = (y as f32 + 0.5 - top) / h * down as f32;
        let inside = px >= 0. && py >= 0. && px < across as f32 && py < down as f32;
        let i = (py as usize * across as usize + px as usize) * 4;
        inside.then(|| self.image.rgba(0)[i..i + 4].try_into().unwrap())
    }
}

fn list(cmds: Vec<Cmd>) -> DisplayList {
    DisplayList {
        size: (100., 50.),
        cmds,
        ..Default::default()
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32, color: Color) -> Cmd {
    Cmd::Fill {
        shape: RRect::new(Rect::new(x, y, w, h), [0.; 4]),
        paint: paint::Paint::Solid(color),
        joins: Default::default(),
    }
}

const RED: Color = Color {
    r: 1.,
    g: 0.,
    b: 0.,
    a: 1.,
};

fn written(list: &DisplayList) -> Result<String, Error> {
    render(list, Document::new().engine_mut())
}

#[test]
fn conic_gradients_are_wedges() {
    let (svg, original) = export(
        "<style>body{margin:0;display:flex}div{width:100px;height:100px}
        div{background:conic-gradient(red,yellow,lime,aqua,blue,magenta,red)}
        b{width:100px;height:100px;background:conic-gradient(from 90deg at 50% 50%,red 0 25%,blue 25% 50%,lime 0)}
        </style><body><div></div><b></b></body>",
    );
    assert!(!svg.contains("<image"));
    let around = [
        (50, 5),
        (80, 20),
        (95, 50),
        (80, 80),
        (50, 95),
        (20, 80),
        (5, 50),
        (20, 20),
    ];
    alike(&svg, &original, &around, 12);
    alike(&svg, &original, &[(175, 75), (125, 75), (125, 25), (175, 25)], 0);
}

#[test]
fn round_boxes_cut_a_conic_gradient_out_of_a_pattern() {
    let (svg, original) = export(
        "<style>body{margin:0}div{width:100px;height:100px;border-radius:50%;background:conic-gradient(red 50%,blue 0)}
        </style><body><div></div></body>",
    );
    assert!(svg.contains("<pattern"), "{svg}");
    alike(&svg, &original, &[(75, 30), (25, 30), (2, 2), (97, 97)], 0);
}

#[test]
fn clear_stops_fade_without_a_line_of_their_own_color() {
    let (svg, original) = export(
        "<style>body{margin:0;background:#fff}div{width:100px;height:100px}
        div{background:conic-gradient(red 0 25%,rgba(0,255,0,.5) 25% 50%,transparent)}
        </style><body><div></div></body>",
    );
    assert!(!svg.contains("<image"));
    alike(&svg, &original, &[(75, 25), (75, 75), (25, 75), (20, 20), (40, 5)], 8);
    // Just before the top, where the clear end meets the red start, nothing is green.
    let [r, g, b, _] = again(&svg).pixel(49, 10);
    assert!(g <= r && g.abs_diff(b) <= 8, "{r} {g} {b}");
}

#[test]
fn radial_gradients_may_start_inside_the_center() {
    let (svg, original) = export(
        "<style>body{margin:0;display:flex}div,b{width:100px;height:100px}
        div{background:radial-gradient(circle at 50% 50%,red -20px,blue 60px)}
        b{background:repeating-radial-gradient(circle at 50% 50%,red -10px,yellow 25px)}
        </style><body><div></div><b></b></body>",
    );
    assert!(svg.contains("radialGradient") && !svg.contains("<image"));
    let points = [(50, 50), (70, 50), (95, 50), (150, 50), (165, 50), (190, 50), (150, 85)];
    alike(&svg, &original, &points, 6);
}

#[test]
fn masks_combine_as_the_page_says() {
    let (svg, original) = export(
        "<style>body{margin:0;display:flex;background:#fff}div{width:60px;height:60px;background:red}
        #a{mask-image:linear-gradient(90deg,#000 50%,transparent 50%),linear-gradient(#000,#000);mask-composite:exclude}
        #b{mask-image:linear-gradient(90deg,#000 50%,transparent 50%),linear-gradient(#000 50%,transparent 50%);
        mask-composite:intersect}
        #c{mask-image:linear-gradient(90deg,#000 50%,transparent 50%),linear-gradient(#000 50%,transparent 50%);
        mask-composite:subtract}
        </style><body><div id='a'></div><div id='b'></div><div id='c'></div></body>",
    );
    assert!(svg.contains("<mask") && !svg.contains("<image"));
    let mut reds = 0;
    for x in [10, 50, 70, 110, 130, 170] {
        for y in [10, 50] {
            reds += u32::from(original.pixel(x, y) == [255, 0, 0, 255]);
        }
    }
    // Half of the first, a quarter of the second and of the third.
    assert_eq!(reds, 4);
}

#[test]
fn a_blend_reaches_what_is_behind_the_clip_around_it() {
    let (svg, original) = export(
        "<style>body{margin:0;background:#ff8000}section{width:80px;height:80px;overflow:hidden}
        div{width:200px;height:80px;background:#80ff80;mix-blend-mode:multiply}
        </style><body><section><div></div></section></body>",
    );
    // The clip is closed around the blend, and opened again in it.
    let (before, blend) = svg.split_once("mix-blend-mode:multiply").unwrap();
    assert_eq!(
        before.matches("<g").count() - 1,
        before.matches("</g>").count(),
        "{svg}"
    );
    assert!(
        blend.find("clip-path").unwrap() < blend.find("#80ff80").unwrap(),
        "{svg}"
    );
    alike(&svg, &original, &[(40, 40), (90, 40)], 1);
    assert_eq!(original.pixel(40, 40), [128, 128, 0, 255]);
}

#[test]
fn a_layer_is_apart_even_when_it_is_opaque() {
    let layer = Cmd::PushLayer {
        opacity: 1.,
        blend: BlendMode::Normal,
    };
    let svg = written(&list(vec![layer, rect(0., 0., 9., 9., RED), Cmd::PopLayer])).unwrap();
    assert!(svg.contains("isolation:isolate"), "{svg}");
}

#[test]
fn a_backdrop_is_a_picture_of_what_is_behind_it() {
    let (svg, original) = export(
        "<style>body{margin:0;background:#fff}div{position:absolute;width:60px;height:60px}
        #a{left:0;top:0;background:red}#b{left:30px;top:20px;backdrop-filter:invert(1)}
        </style><body><div id='a'></div><div id='b'></div></body>",
    );
    let [picture] = &pictures(&svg)[..] else {
        panic!("{svg}")
    };
    for (x, y) in [(45, 40), (75, 40)] {
        assert_eq!(picture.on(x, y), Some(original.pixel(x, y)));
    }
    assert_eq!(original.pixel(45, 40), [0, 255, 255, 255]);
    assert_eq!(picture.on(10, 10), None);
}

#[test]
fn perspective_keeps_plain_shapes_and_letters_as_paths() {
    let (svg, original) = export(
        "<style>body{margin:0;perspective:200px;font:20px sans-serif}
        div{width:100px;height:80px;margin:10px;background:#36c;color:#fff;transform:rotateY(40deg)}
        </style><body><div>Hi</div></body>",
    );
    assert!(!svg.contains("<image") && svg.contains("<path"));
    let inside = [(40, 80), (60, 50), (80, 70)];
    alike(&svg, &original, &inside, 0);
    assert!(inside.iter().all(|&(x, y)| original.pixel(x, y)[3] == 255));
    alike(&svg, &original, &[(2, 50), (150, 50)], 0);
}

#[test]
fn a_gradient_in_perspective_is_a_picture() {
    let (svg, original) = export(
        "<style>body{margin:0;perspective:200px}
        div{width:100px;height:80px;margin:10px;background:linear-gradient(red,blue);transform:rotateX(40deg)}
        </style><body><div></div></body>",
    );
    let [picture] = &pictures(&svg)[..] else {
        panic!("{svg}")
    };
    for (x, y) in [(60, 30), (60, 50), (60, 70)] {
        let (a, b) = (original.pixel(x, y), picture.on(x, y).unwrap());
        assert!(a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= 4), "{a:?} {b:?}");
    }
}

#[test]
fn a_blurred_box_in_perspective_is_whole() {
    let (svg, original) = export(
        "<style>body{margin:0;perspective:300px;perspective-origin:0 50%}
        div{width:100px;height:80px;margin:10px;background:#36c;filter:blur(2px);transform:rotateY(-40deg)}
        </style><body><div></div></body>",
    );
    // Its right edge comes toward the eye, past where it would be if it were flat.
    let edge = (0..200).filter(|&x| original.pixel(x, 50)[3] > 0).max().unwrap();
    let [picture] = &pictures(&svg)[..] else {
        panic!("{svg}")
    };
    let [x, _, w, _] = picture.at;
    assert!((x + w - edge as f32).abs() <= 2., "{} {edge}", x + w);
}

const EMOJI: &[u8] = include_bytes!("../../../fonts/emoji/Emoji.ttf");

#[test]
fn color_emoji_are_drawn_once_and_fade_with_their_text() {
    let mut doc = Document::from_html(
        "emoji.html",
        "<style>@font-face{font-family:Emoji;src:url(emoji.ttf)}body{margin:0;font:40px/40px Emoji}
        p{margin:0;color:rgba(0,0,0,.5)}</style><body>🚀🚀<p>🚀</p></body>",
    );
    doc.load_fonts_with(|_| Ok(EMOJI.to_vec()));
    let frame = doc.frame(PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let original = doc.render(&frame, 1.);
    let svg = doc.render_svg(&frame).unwrap();
    assert!(!svg.contains("<image"));
    assert_eq!(svg.matches("#ff0000").count(), 1, "{svg}");
    assert_eq!(svg.matches("<use ").count(), 3, "{svg}");
    assert_eq!(original.pixel(20, 20), [255, 0, 0, 255]);
    alike(&svg, &original, &[(20, 20), (60, 20), (20, 60)], 1);
}

const CANVAS: &str = "<style>body{margin:0}canvas{display:block;width:50px;height:40px;border-radius:10px}</style>
    <body><canvas></canvas></body>";

#[test]
fn a_canvas_shows_what_its_host_draws() {
    let mut doc = Document::from_html("canvas", CANVAS);
    let frame = doc.frame(PAGE);
    let mut asked = Vec::new();
    let svg = render_with(&frame.display_list, doc.engine_mut(), &mut |slot| {
        asked.push(slot.region);
        let (_, _, width, height) = slot.region;
        Some(cpu::Image {
            width,
            height,
            pixels: [0, 128, 255, 255].repeat((width * height) as usize),
        })
    })
    .unwrap();
    assert_eq!(asked, [(0, 0, 50, 40)]);
    let [picture] = &pictures(&svg)[..] else {
        panic!("{svg}")
    };
    assert_eq!(picture.at, [0., 0., 50., 40.]);
    assert_eq!(picture.on(25, 20), Some([0, 128, 255, 255]));
    assert!(
        svg.contains("clip-path") && svg.contains(r#"rx="10""#),
        "its corners are round: {svg}"
    );
}

#[test]
fn a_host_that_draws_a_canvas_at_another_size_is_an_error() {
    let mut doc = Document::from_html("canvas", CANVAS);
    let frame = doc.frame(PAGE);
    let small = &mut |_: &cpu::HostSlot| {
        Some(cpu::Image {
            width: 1,
            height: 1,
            pixels: vec![0; 4],
        })
    };
    let error = render_with(&frame.display_list, doc.engine_mut(), small).unwrap_err();
    assert!(error.to_string().contains("canvas"));
}

fn lightning(css: &str, inside: &str) -> String {
    let html = format!(
        "<style>body{{margin:0;background:#204060}}section{{{css}}}
        div{{width:120px;height:50px;margin:25px;effect:lightning}}</style><body><section><div></div>{inside}</section></body>"
    );
    let mut doc = Document::from_html("effect.html", &html);
    doc.register_effect("lightning", crate::fx::lightning::Lightning::default());
    doc.update(PAGE);
    doc.set_time(0.5);
    let frame = doc.frame(PAGE);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc.render_svg(&frame).unwrap()
}

#[test]
fn light_an_effect_adds_is_added() {
    let svg = lightning("", "");
    assert!(svg.contains("plus-lighter") && !pictures(&svg).is_empty());
}

#[test]
fn light_in_a_faded_layer_is_added_to_what_is_behind_the_layer() {
    let svg = lightning(
        "opacity:.5;isolation:isolate",
        "<p style='background:red;width:150px;height:20px;margin:-60px 0 0'></p>",
    );
    let layer = svg.find(r#"<g opacity="0.5">"#).unwrap();
    let light = svg.find("plus-lighter").unwrap();
    let between = &svg[layer..light];
    assert_eq!(
        between.matches("<g").count() - 1,
        between.matches("</g>").count(),
        "{between}"
    );
    assert!(svg[light..].contains(r#"opacity="0.5""#));
}

#[test]
fn every_filter_is_written() {
    let shadow = FilterStep::ShadowOnly {
        offset: [3., 4.],
        sigma: 2.,
        color: RED,
    };
    let tones = FilterStep::Tritone {
        dark: Color { r: 0., ..RED },
        midtone: RED,
        bright: Color { g: 1., ..RED },
        blend: 1.,
    };
    for (step, element) in [(shadow, "feOffset"), (tones, "feFuncG")] {
        let steps = Cmd::PushFilter(vec![step].into());
        let svg = written(&list(vec![steps, rect(20., 10., 20., 20., RED), Cmd::PopFilter])).unwrap();
        assert!(svg.contains(element), "{svg}");
    }
}

#[test]
fn a_filter_with_no_steps_hides_nothing() {
    let none = Cmd::PushFilter(Vec::new().into());
    let svg = written(&list(vec![none, rect(0., 0., 9., 9., RED), Cmd::PopFilter])).unwrap();
    assert!(!svg.contains("filter") && svg.contains("#ff0000"));
}

#[test]
fn a_filter_svg_cannot_say_names_itself() {
    let mut m = [0.; 16];
    m[12] = 1.;
    let steps = Cmd::PushFilter(vec![FilterStep::Matrix(m)].into());
    let error = written(&list(vec![steps, rect(0., 0., 9., 9., RED), Cmd::PopFilter])).unwrap_err();
    assert_eq!(
        error,
        Error::Command {
            index: 0,
            reason: "filter with color-dependent alpha".into()
        }
    );
}

#[test]
fn a_border_on_some_sides_leaves_no_line_on_the_others() {
    let (svg, original) = export(
        "<style>body{margin:0}div{box-sizing:border-box;width:60px;height:60px;border:solid #000;border-width:0 6px 6px 0;
        transform:translate(10.5px,10.5px)}</style><body><div></div></body>",
    );
    let back = again(&svg);
    for at in [(30, 10), (10, 30), (30, 11), (11, 30)] {
        assert_eq!(back.pixel(at.0, at.1)[3], 0, "{at:?}");
    }
    alike(&svg, &original, &[(67, 30), (30, 67)], 0);
}

#[test]
fn dashes_go_around_round_corners() {
    let (svg, original) = export(
        "<style>body{margin:0}div{box-sizing:border-box;width:100px;height:90px;border:6px dashed #000;border-radius:30px}
        </style><body><div></div></body>",
    );
    let ink = |i: &crate::Image| {
        let corner = (0..30).flat_map(|y| (0..30).map(move |x| (x, y)));
        corner.map(|(x, y)| u32::from(i.pixel(x, y)[3])).sum::<u32>()
    };
    let (a, b) = (ink(&original), ink(&again(&svg)));
    assert!(a > 5000 && a.abs_diff(b) < a / 5, "{a} {b}");
}

#[test]
fn light_brighter_than_white_fades_as_it_is_drawn() {
    // A lone box fades with no layer, and the middle of a bolt is as bright as it was.
    let brightest = |svg: &str| {
        let light = svg.split_once("plus-lighter").unwrap().1;
        let pixels = &pictures(light)[0].image;
        pixels.rgba(0).as_chunks::<4>().0.iter().map(|p| p[3]).max().unwrap()
    };
    let (whole, faded) = (lightning("", ""), lightning("opacity:.5", ""));
    assert!(!faded.contains(r#"opacity="0.5""#));
    assert!(brightest(&faded) > brightest(&whole) / 2 + 20);
}
