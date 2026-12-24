//! CSS Motion Path and `transform-box`, as drawn.

use super::*;

const RED: [u8; 4] = [255, 0, 0, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

fn red_at(image: &cpu::Image, points: &[(u32, u32)], red: bool) {
    for &(x, y) in points {
        let want = if red { RED } else { WHITE };
        assert_eq!(image.pixel(x, y), want, "({x}, {y})");
    }
}

#[test]
fn a_path_places_the_box_its_distance_along() {
    // The box's center (its transform-origin) goes to 50px along, from its own corner at (20, 20): (70, 20).
    let (_, image) = draw(
        r#"<div class="d"></div>"#,
        "body{margin:0} .d{position:absolute;left:20px;top:20px;width:10px;height:10px;background:#f00;
         offset-path:path('M0 0 H100');offset-distance:50%}",
        120.0,
        60.0,
    );
    red_at(&image, &[(66, 16), (73, 23)], true);
    red_at(&image, &[(25, 25), (78, 20)], false);
}

#[test]
fn closed_paths_wrap_and_open_ones_stop_at_their_ends() {
    let draw_at = |path: &str, distance: &str| {
        draw(
            r#"<div class="d"></div>"#,
            &format!(
                "body{{margin:0}} .d{{position:absolute;left:10px;top:10px;width:4px;height:4px;background:#f00;
                 offset-path:path('{path}');offset-distance:{distance}}}"
            ),
            80.0,
            40.0,
        )
        .1
    };
    // 150% of an open line of 40px is its end, at x = 50.
    red_at(&draw_at("M0 0 H40", "150%"), &[(50, 10)], true);
    // A closed one goes round again: 25% past the whole of a 40px square is its first corner.
    red_at(&draw_at("M0 0 H10 V10 H0 Z", "125%"), &[(20, 10)], true);
}

#[test]
fn a_ray_starts_at_the_containing_blocks_center() {
    // From (50, 50), 30px to the right (90deg), the box's center lands at (80, 50).
    let (_, image) = draw(
        r#"<div class="cb"><div class="d"></div></div>"#,
        "body{margin:0} .cb{position:relative;width:100px;height:100px}
         .d{width:10px;height:10px;background:#f00;offset-path:ray(90deg);offset-distance:30px}",
        100.0,
        100.0,
    );
    red_at(&image, &[(76, 46), (83, 53)], true);
    red_at(&image, &[(5, 5), (50, 50)], false);
    // `closest-side` from the center is 50px: 100% of it reaches the edge.
    let (_, image) = draw(
        r#"<div class="cb"><div class="d"></div></div>"#,
        "body{margin:0} .cb{position:relative;width:100px;height:100px}
         .d{width:10px;height:10px;background:#f00;offset-path:ray(180deg closest-side);offset-distance:100%}",
        100.0,
        100.0,
    );
    red_at(&image, &[(50, 97)], true);
    red_at(&image, &[(50, 50)], false);
}

#[test]
fn offset_rotate_turns_the_box_with_the_path() {
    let at = |rotate: &str| {
        draw(
            r#"<div class="d"></div>"#,
            &format!(
                "body{{margin:0}} .d{{position:absolute;left:40px;top:10px;width:20px;height:4px;background:#f00;
                 offset-path:path('M0 0 V40');offset-distance:20px;offset-anchor:center;offset-rotate:{rotate}}}"
            ),
            100.0,
            60.0,
        )
        .1
    };
    // Going down, `auto` turns the 20 by 4 box upright about (40, 30).
    let auto = at("auto");
    red_at(&auto, &[(40, 22), (40, 38)], true);
    red_at(&auto, &[(32, 30), (48, 30)], false);
    // `0deg` keeps it flat.
    let flat = at("0deg");
    red_at(&flat, &[(32, 30), (48, 30)], true);
    red_at(&flat, &[(40, 22)], false);
}

#[test]
fn transform_box_picks_what_the_origin_is_of() {
    let at = |b: &str| {
        draw(
            r#"<div class="d"><div class="in"></div></div>"#,
            &format!(
                "body{{margin:0}} .d{{position:absolute;left:0;top:0;padding:10px;width:10px;height:10px;
                 transform-box:{b};transform-origin:0 0;transform:scale(2)}}
                 .in{{width:10px;height:10px;background:#f00}}"
            ),
            60.0,
            60.0,
        )
        .1
    };
    // Scaled from the border box's corner, the content (10 to 20) lands at 20 to 40.
    let border = at("border-box");
    red_at(&border, &[(22, 22), (38, 38)], true);
    red_at(&border, &[(12, 12)], false);
    // From the content box's, it stays at 10 and reaches 30.
    let content = at("content-box");
    red_at(&content, &[(12, 12), (28, 28)], true);
    red_at(&content, &[(35, 35)], false);
}

#[test]
fn the_motion_path_goes_after_translate_rotate_and_scale() {
    // `scale` comes first, so it doubles the motion's move too: from (25, 25), (5, -5) on becomes (10, -10), and
    // the box covers 25 to 45 by 15 to 25.
    let (_, image) = draw(
        r#"<div class="d"></div>"#,
        "body{margin:0} .d{position:absolute;left:20px;top:20px;width:10px;height:10px;background:#f00;
         scale:2;offset-path:path('M0 0 H100');offset-distance:10px}",
        80.0,
        60.0,
    );
    red_at(&image, &[(27, 17), (43, 23)], true);
    red_at(&image, &[(22, 12), (22, 28)], false);
}

#[test]
fn svg_transform_box_turns_a_shape_about_its_own_box() {
    let at = |b: &str| {
        draw(
            &format!(
                r##"<svg width="100" height="100"><rect x="40" y="40" width="20" height="10" fill="#f00"
                 style="transform-box:{b};transform-origin:center;transform:rotate(90deg)"/></svg>"##
            ),
            "body{margin:0} svg{display:block}",
            100.0,
            100.0,
        )
        .1
    };
    // About its own center (50, 45) it stands from 35 to 55; about the viewport's (50, 50), from 40 to 60.
    let fill = at("fill-box");
    red_at(&fill, &[(50, 37), (47, 53)], true);
    red_at(&fill, &[(50, 58)], false);
    let view = at("view-box");
    red_at(&view, &[(55, 58)], true);
    red_at(&view, &[(50, 37)], false);
}
