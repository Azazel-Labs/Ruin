
use super::*;

#[test]
fn numbers_emails_and_urls_read_as_html_reads_them() {
    for (s, v) in [
        ("1", Some(1.0)),
        ("-2.5", Some(-2.5)),
        (".5", Some(0.5)),
        ("1e3", Some(1000.0)),
    ] {
        assert_eq!(parse_number(s), v, "{s}");
    }
    for s in ["", "+1", "1.", "e3", "1e", "inf", "NaN", "0x10", "1,5", "--1"] {
        assert_eq!(parse_number(s), None, "{s}");
    }
    for s in ["a@b", "first.last+tag@mail.example.com", "x@a-b.c"] {
        assert!(valid_email(s), "{s}");
    }
    for s in ["", "a", "@b.c", "a@", "a@-b.c", "a@b..c", "a b@c.d", "a@b_c.d"] {
        assert!(!valid_email(s), "{s}");
    }
    for s in [
        "https://example.com",
        "http://a:8080/x?y#z",
        "mailto:me",
        "file:///x",
        "HTTP://h",
    ] {
        assert!(valid_url(s), "{s}");
    }
    for s in [
        "",
        "example.com",
        "http://",
        "https://?q",
        "1http://x",
        "http://a b",
        "http://h:x",
    ] {
        assert!(!valid_url(s), "{s}");
    }
}
