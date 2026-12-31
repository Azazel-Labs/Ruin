
use super::*;

/// RFC 3986's own examples (5.4.1 and 5.4.2).
#[test]
fn resolves_as_rfc_3986_does() {
    let base = "http://a/b/c/d;p?q";
    for (r, want) in [
        ("g:h", "g:h"),
        ("g", "http://a/b/c/g"),
        ("./g", "http://a/b/c/g"),
        ("g/", "http://a/b/c/g/"),
        ("/g", "http://a/g"),
        ("//g", "http://g"),
        ("?y", "http://a/b/c/d;p?y"),
        ("g?y", "http://a/b/c/g?y"),
        ("#s", "http://a/b/c/d;p?q#s"),
        ("g#s", "http://a/b/c/g#s"),
        ("g?y#s", "http://a/b/c/g?y#s"),
        (";x", "http://a/b/c/;x"),
        ("g;x", "http://a/b/c/g;x"),
        ("", "http://a/b/c/d;p?q"),
        (".", "http://a/b/c/"),
        ("./", "http://a/b/c/"),
        ("..", "http://a/b/"),
        ("../", "http://a/b/"),
        ("../g", "http://a/b/g"),
        ("../..", "http://a/"),
        ("../../", "http://a/"),
        ("../../g", "http://a/g"),
        ("../../../g", "http://a/g"),
        ("../../../../g", "http://a/g"),
        ("/./g", "http://a/g"),
        ("/../g", "http://a/g"),
        ("g.", "http://a/b/c/g."),
        (".g", "http://a/b/c/.g"),
        ("g..", "http://a/b/c/g.."),
        ("..g", "http://a/b/c/..g"),
        ("./../g", "http://a/b/g"),
        ("./g/.", "http://a/b/c/g/"),
        ("g/./h", "http://a/b/c/g/h"),
        ("g/../h", "http://a/b/c/h"),
        ("g;x=1/./y", "http://a/b/c/g;x=1/y"),
        ("g;x=1/../y", "http://a/b/c/y"),
    ] {
        assert_eq!(resolve(base, r), want, "{r}");
    }
}

#[test]
fn files_on_this_machine() {
    let url = file_url(std::path::Path::new("D:\\my site\\index.html"));
    assert_eq!(url, "file:///D:/my%20site/index.html");
    assert_eq!(resolve(&url, "css/a.css"), "file:///D:/my%20site/css/a.css");
    assert_eq!(
        file_path("file:///D:/my%20site/css/a.css"),
        Some("D:/my site/css/a.css".into())
    );
    assert_eq!(file_path("file:///srv/www/a.html"), Some("/srv/www/a.html".into()));
    assert_eq!(file_path("https://x.org/a"), None);
    assert_eq!(
        file_url(std::path::Path::new("/srv/a b.html")),
        "file:///srv/a%20b.html"
    );
}

#[test]
fn data_addresses_stay_as_they_are() {
    let svg = "data:image/svg+xml,%3csvg/../a%3e";
    assert_eq!(resolve("https://x.org/a/b", svg), svg);
}

#[test]
fn schemes_and_fragments() {
    assert_eq!(scheme("HTTPS://x.org"), Some("https".into()));
    assert_eq!(scheme("mailto:a@b"), Some("mailto".into()));
    assert_eq!(scheme("a/b:c"), None);
    assert_eq!(split_fragment("a.html#top"), ("a.html", Some("top")));
    assert_eq!(split_fragment("a.html"), ("a.html", None));
}
