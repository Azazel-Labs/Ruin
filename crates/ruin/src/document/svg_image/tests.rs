
use super::*;

#[test]
fn svg_files_are_told_apart() {
    assert!(is_svg(b"<svg xmlns='http://www.w3.org/2000/svg'/>"));
    assert!(is_svg(
            b"\xEF\xBB\xBF<?xml version=\"1.0\"?>\n<!-- made by hand -->\n<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x\">\n<svg>"
        ));
    assert!(is_svg(b"<!DOCTYPE svg [ <!ENTITY a \"b\"> ]><svg>"));
    assert!(!is_svg(b"<html><svg>"));
    assert!(!is_svg(b"\x89PNG\r\n"));
}

#[test]
fn sizes_come_from_attributes_or_the_view_box() {
    assert_eq!(length("24"), Some(24.0));
    assert_eq!(length("12pt"), Some(16.0));
    assert_eq!(length("1in"), Some(96.0));
    assert_eq!(length("2em"), Some(32.0));
    assert_eq!(length("1e1px"), Some(10.0));
    assert_eq!(length("100%"), None);
    assert_eq!(view_box("0 0 20,10"), Some((20.0, 10.0)));
    assert_eq!(view_box("0 0 0 10"), None);
    assert_eq!(natural_size(Some(40.0), None, Some((20.0, 10.0))), (40.0, 20.0));
    assert_eq!(natural_size(None, None, Some((10.0, 10.0))), (150.0, 150.0));
    assert_eq!(natural_size(None, None, None), (300.0, 150.0));
}
