//! Addresses: a link's `href` resolved against the page it's on, as RFC 3986 resolves a reference against a base.

/// `reference` (a link's `href`, an image's `src`) resolved against `base`, the address of the page it's on:
/// `../b.css` on `https://x.org/a/c.html` is `https://x.org/b.css`. An address with a scheme of its own is kept
/// as it is, less its `.` and `..` segments.
pub fn resolve(base: &str, reference: &str) -> String {
    let reference = reference.trim();
    let r = Parts::of(reference);
    if r.scheme.is_some() {
        // An opaque path (`data:`, `mailto:`) is kept as it is.
        if !r.path.starts_with('/') {
            return reference.to_string();
        }
        return r.with_path(&remove_dots(r.path));
    }
    let b = Parts::of(base);
    let (authority, path, query) = if r.authority.is_some() {
        (r.authority, remove_dots(r.path), r.query)
    } else if r.path.is_empty() {
        (b.authority, b.path.to_string(), r.query.or(b.query))
    } else if r.path.starts_with('/') {
        (b.authority, remove_dots(r.path), r.query)
    } else {
        (b.authority, remove_dots(&merge(&b, r.path)), r.query)
    };
    Parts {
        scheme: b.scheme,
        authority,
        path: "",
        query,
        fragment: r.fragment,
    }
    .with_path(&path)
}

/// `url` without its `#fragment`, and the fragment (without the `#`), if it has one.
pub fn split_fragment(url: &str) -> (&str, Option<&str>) {
    match url.split_once('#') {
        Some((page, fragment)) => (page, Some(fragment)),
        None => (url, None),
    }
}

/// The scheme of `url`, lowercase: `https`, `file`, `mailto`. `None` for a relative reference.
pub fn scheme(url: &str) -> Option<String> {
    Parts::of(url).scheme.map(str::to_ascii_lowercase)
}

/// The `file:` address of a path on this machine: `D:\site\a.html` is `file:///D:/site/a.html`.
pub fn file_url(path: &std::path::Path) -> String {
    let text = path.to_string_lossy().replace('\\', "/");
    let mut url = String::from("file://");
    if !text.starts_with('/') {
        url.push('/');
    }
    for c in text.chars() {
        match c {
            ' ' => url.push_str("%20"),
            '#' => url.push_str("%23"),
            '?' => url.push_str("%3F"),
            '%' => url.push_str("%25"),
            c => url.push(c),
        }
    }
    url
}

/// The path on this machine a `file:` address names, with `%` escapes decoded: `None` for another scheme.
pub fn file_path(url: &str) -> Option<std::path::PathBuf> {
    let p = Parts::of(url);
    if !p.scheme?.eq_ignore_ascii_case("file") {
        return None;
    }
    let mut path = decode(p.path);
    // `/D:/a` is the Windows path `D:/a`.
    if path.len() >= 3
        && path.as_bytes()[0] == b'/'
        && path.as_bytes()[2] == b':'
        && path.as_bytes()[1].is_ascii_alphabetic()
    {
        path.remove(0);
    }
    Some(path.into())
}

/// The bytes a `data:` address holds (`data:image/png;base64,iVBOR...`, `data:text/css,p%7Bcolor:red%7D`), or why
/// they can't be read: `None` for another scheme.
pub fn data(url: &str) -> Option<Result<Vec<u8>, String>> {
    let rest = url
        .get(..5)
        .filter(|s| s.eq_ignore_ascii_case("data:"))
        .map(|_| &url[5..])?;
    let Some((kind, payload)) = rest.split_once(',') else {
        return Some(Err("a `data:` address has a `,` before its data".into()));
    };
    let payload = decode_bytes(payload);
    if !kind.trim_end().to_ascii_lowercase().ends_with(";base64") {
        return Some(Ok(payload));
    }
    Some(base64(&payload))
}

/// Base64 (with `+` and `/`, or `-` and `_`), whitespace and padding skipped.
fn base64(text: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut bits, mut n) = (0u32, 0);
    for &c in text {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b' ' | b'\t' | b'\n' | b'\r' => continue,
            _ => return Err(format!("`{}` isn't base64", c as char)),
        };
        bits = bits << 6 | u32::from(v);
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((bits >> n) as u8);
        }
    }
    Ok(out)
}

/// `text` with its `%XX` escapes decoded; a `%` not followed by two hex digits is kept.
fn decode(text: &str) -> String {
    String::from_utf8_lossy(&decode_bytes(text)).into_owned()
}

fn decode_bytes(text: &str) -> Vec<u8> {
    let b = text.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && let (Some(h), Some(l)) = (b.get(i + 1).and_then(|&c| hex(c)), b.get(i + 2).and_then(|&c| hex(c)))
        {
            out.push((h * 16 + l) as u8);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    out
}

/// An address's parts, as RFC 3986 splits them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Parts<'a> {
    scheme: Option<&'a str>,
    authority: Option<&'a str>,
    path: &'a str,
    query: Option<&'a str>,
    fragment: Option<&'a str>,
}

impl<'a> Parts<'a> {
    fn of(url: &'a str) -> Parts<'a> {
        let (rest, fragment) = split_fragment(url);
        let (rest, query) = match rest.split_once('?') {
            Some((r, q)) => (r, Some(q)),
            None => (rest, None),
        };
        // A scheme is a letter then letters, digits, `+`, `-` or `.`, before the first `:`, which no `/` comes
        // before.
        let scheme_end = rest.find(':').filter(|&i| {
            let s = &rest[..i];
            s.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
        });
        let (scheme, rest) = match scheme_end {
            Some(i) => (Some(&rest[..i]), &rest[i + 1..]),
            None => (None, rest),
        };
        let (authority, path) = match rest.strip_prefix("//") {
            Some(r) => {
                let end = r.find('/').unwrap_or(r.len());
                (Some(&r[..end]), &r[end..])
            }
            None => (None, rest),
        };
        Parts {
            scheme,
            authority,
            path,
            query,
            fragment,
        }
    }

    fn with_path(&self, path: &str) -> String {
        let mut out = String::new();
        if let Some(s) = self.scheme {
            out.push_str(s);
            out.push(':');
        }
        if let Some(a) = self.authority {
            out.push_str("//");
            out.push_str(a);
        }
        out.push_str(path);
        if let Some(q) = self.query {
            out.push('?');
            out.push_str(q);
        }
        if let Some(f) = self.fragment {
            out.push('#');
            out.push_str(f);
        }
        out
    }
}

/// A relative path put after the base's directory (RFC 3986, 5.2.3).
fn merge(base: &Parts<'_>, path: &str) -> String {
    if base.authority.is_some() && base.path.is_empty() {
        return format!("/{path}");
    }
    match base.path.rfind('/') {
        Some(i) => format!("{}{path}", &base.path[..=i]),
        None => path.to_string(),
    }
}

/// `path` without its `.` and `..` segments (RFC 3986, 5.2.4).
fn remove_dots(path: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let segments: Vec<&str> = path.split('/').collect();
    let last = segments.len() - 1;
    for (i, &s) in segments.iter().enumerate() {
        match s {
            "." => {
                if i == last {
                    out.push("");
                }
            }
            ".." => {
                if out.len() > 1 || out.first().is_some_and(|f| !f.is_empty()) {
                    out.pop();
                }
                if i == last {
                    out.push("");
                }
            }
            s => out.push(s),
        }
    }
    let joined = out.join("/");
    if path.starts_with('/') && !joined.starts_with('/') {
        format!("/{joined}")
    } else {
        joined
    }
}

#[cfg(test)]
mod tests {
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
    fn data_addresses() {
        assert_eq!(data("data:text/plain,a%20b"), Some(Ok(b"a b".to_vec())));
        assert_eq!(data("DATA:;base64,aGk/Pz4+"), Some(Ok(b"hi??>>".to_vec())));
        assert_eq!(data("data:x;base64,aGk"), Some(Ok(b"hi".to_vec())));
        assert!(matches!(data("data:x;base64,a*"), Some(Err(_))));
        assert!(matches!(data("data:nocomma"), Some(Err(_))));
        assert_eq!(data("https://x.org"), None);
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
}
