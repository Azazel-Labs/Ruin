//! A page's letters, boxes and lines as shapes, through the C API.

#![allow(unsafe_code)]

use ruin_capi::document::*;
use ruin_capi::ffi::*;
use ruin_capi::shapes::*;

const PAGE: &str = "<body style='margin: 0'><div id='list' style='height: 50px; overflow: hidden'>\
    <p id='box' style='margin: 0; width: 100px; height: 60px; background: #f00'></p></div><h1 id='title'>I</h1></body>";

const EMPTY: RuinShapeOutline = RuinShapeOutline {
    contours: std::ptr::null(),
    contour_count: 0,
    points: std::ptr::null(),
    point_count: 0,
    stroke: 0.0,
    even_odd: false,
};

#[test]
fn a_page_tells_its_shapes_in_target_pixels() {
    // SAFETY: the HTML and names are as long as given, `doc` is live until freed once at the end, and each array is read
    // before the call that ends it.
    unsafe {
        let doc = ruin_document_from_html(PAGE.as_ptr().cast(), PAGE.len());
        assert!(!doc.is_null());
        let mut outline = EMPTY;
        assert_eq!(ruin_document_shape_outline(doc, 0, &mut outline), RUIN_ERROR_STATE);
        ruin_document_update(doc, 400, 300, 2.0);
        let mut count = 0;
        let shapes = ruin_document_shapes(doc, &mut count);
        let shapes = std::slice::from_raw_parts(shapes, count).to_vec();
        let [back, letter] = shapes[..] else {
            panic!("{shapes:?}")
        };
        assert_eq!((back.kind, letter.kind), (RUIN_SHAPE_BOX, RUIN_SHAPE_LETTER));
        assert_eq!(back.element, ruin_document_element(doc, c"box".as_ptr(), RUIN_NUL));
        assert_eq!(letter.element, ruin_document_element(doc, c"title".as_ptr(), RUIN_NUL));
        assert_eq!(
            (back.color, back.to_target),
            ([1.0, 0.0, 0.0, 1.0], [2.0, 0.0, 0.0, 2.0, 0.0, 0.0])
        );
        assert!(back.clipped && !letter.clipped);
        assert_eq!((back.clip.width, back.clip.height), (400.0, 100.0));

        assert_eq!(ruin_document_shape_outline(doc, 0, &mut outline), RUIN_OK);
        let contours = std::slice::from_raw_parts(outline.contours, outline.contour_count);
        let points = std::slice::from_raw_parts(outline.points, outline.point_count);
        let four = RuinContour {
            first: 0,
            count: 13,
            closed: true,
        };
        assert_eq!((contours, points.len(), outline.stroke), (&[four][..], 13, 0.0));
        let corner = |x: f32, y: f32| points.iter().step_by(3).any(|p| (p.x, p.y) == (x, y));
        assert!(corner(0.0, 0.0) && corner(100.0, 0.0) && corner(100.0, 60.0) && corner(0.0, 60.0));

        assert_eq!(ruin_document_shape_outline(doc, 1, &mut outline), RUIN_OK);
        assert!(outline.point_count > 0 && !outline.even_odd);
        let mut solid = RuinSolid {
            corners: std::ptr::null_mut(),
            corner_count: 0,
            indices: std::ptr::null_mut(),
            index_count: 0,
        };
        assert_eq!(ruin_shape_outline_solid(&outline, 0.02, &mut solid), RUIN_OK);
        let corners = std::slice::from_raw_parts(solid.corners, solid.corner_count);
        let indices = std::slice::from_raw_parts(solid.indices, solid.index_count);
        assert!(!indices.is_empty() && indices.len() % 3 == 0);
        assert!(indices.iter().all(|&i| (i as usize) < corners.len()));
        assert!(corners.iter().any(|c| c.place[2] == 1.0 && c.normal == [0.0, 0.0, 1.0]));
        ruin_solid_free(&mut solid);
        assert!(solid.corners.is_null() && solid.index_count == 0);
        ruin_solid_free(&mut solid);
        ruin_solid_free(std::ptr::null_mut());
        let short = RuinShapeOutline {
            point_count: 1,
            ..outline
        };
        assert_eq!(ruin_shape_outline_solid(&short, 0.0, &mut solid), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_shape_outline_solid(std::ptr::null(), 0.0, &mut solid),
            RUIN_ERROR_NULL
        );

        assert_eq!(ruin_document_shape_outline(doc, 2, &mut outline), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_shape_outline(doc, 0, std::ptr::null_mut()),
            RUIN_ERROR_NULL
        );
        ruin_document_free(doc);

        count = 7;
        assert!(ruin_document_shapes(std::ptr::null_mut(), &mut count).is_null());
        assert_eq!(count, 0);
    }
}
