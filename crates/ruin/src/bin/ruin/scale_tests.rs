//! `ruin render` and `ruin record` tell a page how many pixels it's drawn at.

use ruin::image::Image;

/// What the command draws in the page's corner.
fn corner(command: &str, scale: &str) -> [u8; 4] {
    let dir = std::env::temp_dir().join(format!("ruin-scale-{command}-{scale}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (page, out) = (dir.join("page.html"), dir.join("out"));
    let css = "body { background: #ff0000 } @media (min-resolution: 2dppx) { body { background: #00ff00 } }";
    std::fs::write(
        &page,
        format!("<html><head><style>{css}</style></head><body>x</body></html>"),
    )
    .unwrap();
    let to = match command {
        "render" => out.with_extension("png"),
        _ => out,
    };
    let words = [
        command,
        page.to_str().unwrap(),
        "-o",
        to.to_str().unwrap(),
        "--size",
        "40x30",
        "--scale",
        scale,
    ];
    let more: &[&str] = if command == "record" {
        &["--seconds", "0.1"]
    } else {
        &[]
    };
    let args = crate::parse_args(words.iter().chain(more).map(ToString::to_string)).unwrap();
    let run = if command == "record" {
        crate::record
    } else {
        crate::draw
    };
    let done = run(&args).unwrap();
    assert_eq!(done, std::process::ExitCode::SUCCESS);
    let png = match command {
        "render" => to,
        _ => std::fs::read_dir(&to).unwrap().next().unwrap().unwrap().path(),
    };
    let image = Image::decode(&std::fs::read(png).unwrap()).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    image.rgba(0)[..4].try_into().unwrap()
}

#[test]
fn a_page_knows_the_scale_its_drawn_at() {
    for command in ["render", "record"] {
        assert_eq!(corner(command, "1"), [255, 0, 0, 255], "{command}");
        assert_eq!(corner(command, "2"), [0, 255, 0, 255], "{command}");
    }
}
