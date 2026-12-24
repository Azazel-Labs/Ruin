//! A boot menu in HTML and CSS, drawn by the whole of Ruin inside a PC's firmware, before any operating system.
#![cfg_attr(target_os = "uefi", no_main)]

mod menu;

#[cfg(target_os = "uefi")]
mod firmware;

/// On a computer, the menu's picture, to look at: `cargo run --release -- menu.png 1920 1080`.
#[cfg(not(target_os = "uefi"))]
fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "menu.png".to_owned());
    let mut number = |or| args.next().and_then(|a| a.parse().ok()).unwrap_or(or);
    let size = (number(1280), number(720));
    let entry = |name: &str, place: &str| menu::Entry {
        name: name.to_owned(),
        place: place.to_owned(),
    };
    let entries = [
        entry("Windows", "Disk 1"),
        entry("Ubuntu", "Disk 1"),
        entry("Fedora", "Disk 2"),
    ];
    let mut menu = menu::Menu::new(&entries.each_ref(), "Example firmware, UEFI 2.10", size);
    print!("{}", menu.problems());
    menu.draw(0.0);
    menu.key(ruin::Key::Right);
    menu.draw(0.1);
    menu.draw(2.0);
    let file = std::fs::File::create(&out).expect("a file to write");
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), size.0, size.1);
    png.set_color(png::ColorType::Rgba);
    png.write_header()
        .and_then(|mut w| w.write_image_data(menu.pixels()))
        .expect("written");
}
