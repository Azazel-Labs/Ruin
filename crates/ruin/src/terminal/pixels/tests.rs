use super::*;

/// Reads a picture back as a terminal does.
fn drawn(sixel: &[u8], w: usize, h: usize) -> Vec<Option<[u8; 3]>> {
    let text = std::str::from_utf8(sixel).unwrap();
    let text = text.strip_prefix(&format!("\x1bP0;1;0q\"1;1;{w};{h}")).unwrap();
    let mut chars = text.strip_suffix("\x1b\\").unwrap().chars().peekable();
    let mut out = vec![None; w * h];
    let (mut colors, mut color, mut x, mut y) = (HashMap::new(), [0; 3], 0, 0);
    while let Some(c) = chars.next() {
        let mut numbers = || {
            let mut all = vec![0u32];
            while let Some(c) = chars.next_if(|c| c.is_ascii_digit() || *c == ';') {
                match c.to_digit(10) {
                    Some(d) => *all.last_mut().unwrap() = all.last().unwrap() * 10 + d,
                    None => all.push(0),
                }
            }
            all
        };
        let mut count = 1;
        let c = match c {
            '#' => {
                match numbers()[..] {
                    [n] => color = colors[&n],
                    [n, 2, r, g, b] => _ = colors.insert(n, [r as u8, g as u8, b as u8]),
                    ref other => panic!("{other:?}"),
                }
                continue;
            }
            '$' => {
                x = 0;
                continue;
            }
            '-' => {
                (x, y) = (0, y + 6);
                continue;
            }
            '!' => {
                count = numbers()[0] as usize;
                chars.next().unwrap()
            }
            c => c,
        };
        let bits = c as u8 - b'?';
        for _ in 0..count {
            for bit in (0..6).filter(|b| bits >> b & 1 == 1) {
                out[(y + bit) * w + x] = Some(color);
            }
            x += 1;
        }
    }
    out
}

#[test]
fn a_sixel_picture_is_the_picture() {
    let (w, h) = (31, 20);
    let few: Vec<[u8; 3]> = (0..w * h)
        .map(|i| [(i % 7 * 40) as u8, 0, (i / w * 12) as u8])
        .collect();
    let mut out = Vec::new();
    sixel(&few, w, &mut out);
    for (at, (a, b)) in drawn(&out, w, h).iter().zip(&few).enumerate() {
        let b = b.map(|c| ((u32::from(c) * 100 + 127) / 255) as u8);
        assert_eq!(*a, Some(b), "{at}");
    }
    // With more colors than it has, each is near its own.
    let many: Vec<[u8; 3]> = (0..w * h)
        .map(|i| [(i % w * 8) as u8, (i / w * 12) as u8, (i % 5 * 9) as u8])
        .collect();
    out.clear();
    sixel(&many, w, &mut out);
    for (a, b) in drawn(&out, w, h).iter().zip(&many) {
        let a = a.unwrap();
        for c in 0..3 {
            let far = (i32::from(a[c]) * 255 / 100 - i32::from(b[c])).abs();
            assert!(far < 30, "{a:?} {b:?}");
        }
    }
}

/// One of Kitty's pictures: its number, its place, its width and its pixels.
type Picture = (usize, (usize, usize), usize, Vec<[u8; 3]>);

/// What a terminal that shows pictures has on it, in pixels: sixels go on what's there, Kitty's pictures over each
/// other until they're deleted.
struct Shown {
    grid: Grid,
    pixels: Vec<[u8; 3]>,
    /// The color it erases to, in hundredths.
    behind: [u8; 3],
    pictures: Vec<Picture>,
}

impl Shown {
    fn put(&mut self, (x, y): (usize, usize), w: usize, picture: impl Iterator<Item = Option<[u8; 3]>>) {
        let wide = self.grid.pixels().0 as usize;
        for (i, p) in picture.enumerate() {
            if let Some(p) = p {
                self.pixels[(y + i / w) * wide + x + i % w] = p;
            }
        }
    }

    fn write(&mut self, out: &[u8]) {
        let text = std::str::from_utf8(out).unwrap();
        let cell = self.grid.cell;
        let (mut at, mut sent) = ((0, 0), String::new());
        for part in text.split_inclusive(['H', '\\', 'h', 'l', 'm', 'K']) {
            // The letters inside a picture's text aren't ends: they're joined again.
            sent.push_str(part);
            let done = match () {
                () if sent.starts_with("\x1b[") => true,
                () => sent.ends_with("\x1b\\"),
            };
            if !done {
                continue;
            }
            let one = std::mem::take(&mut sent);
            if let Some(place) = one.strip_prefix("\x1b[").and_then(|p| p.strip_suffix('H')) {
                let (row, column) = place.split_once(';').unwrap();
                let n = |s: &str| s.parse::<usize>().unwrap() - 1;
                at = (n(column) * cell.0 as usize, n(row) * cell.1 as usize);
            } else if let Some(color) = one.strip_prefix("\x1b[48;2;").and_then(|p| p.strip_suffix('m')) {
                let mut color = color.split(';').map(|c| c.parse::<u32>().unwrap());
                self.behind = [(); 3].map(|()| ((color.next().unwrap() * 100 + 127) / 255) as u8);
            } else if one == "\x1b[2K" {
                let wide = self.grid.pixels().0 as usize;
                let behind = self.behind;
                for p in self.pixels.iter_mut().skip(at.1 * wide).take(wide * cell.1 as usize) {
                    *p = behind;
                }
            } else if one.starts_with("\x1bP") {
                let size = one.split('#').next().unwrap().rsplit(';').take(2).collect::<Vec<_>>();
                let (h, w): (usize, usize) = (size[0].parse().unwrap(), size[1].parse().unwrap());
                assert!(h % 6 == 0, "the terminal would scroll, at the bottom");
                let picture = drawn(one.as_bytes(), w, h);
                self.put(at, w, picture.into_iter());
            } else if let Some(said) = one.strip_prefix("\x1b_G") {
                self.kitty(said.strip_suffix("\x1b\\").unwrap(), at);
            }
        }
        assert!(sent.is_empty(), "{sent:?}");
    }

    fn kitty(&mut self, said: &str, at: (usize, usize)) {
        let (keys, data) = said.split_once(';').unwrap_or((said, ""));
        let key = |k: &str| keys.split(',').find_map(|p| p.strip_prefix(k)?.strip_prefix('='));
        if key("a") == Some("d") {
            let id: usize = key("i").unwrap().parse().unwrap();
            let before = self.pictures.len();
            self.pictures.retain(|p| p.0 != id);
            assert_eq!(self.pictures.len() + 1, before, "one that was there");
            return;
        }
        assert_eq!(key("m"), Some("0"), "these are small");
        let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut bytes = Vec::new();
        for four in data.as_bytes().chunks(4) {
            let n = four.iter().fold(0u32, |n, c| {
                n << 6 | letters.iter().position(|l| l == c).unwrap_or(0) as u32
            });
            let pads = four.iter().filter(|c| **c == b'=').count();
            bytes.extend_from_slice(&n.to_be_bytes()[1..4 - pads]);
        }
        let mut png = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        let mut pixels = vec![0; png.output_buffer_size().unwrap()];
        let info = png.next_frame(&mut pixels).unwrap();
        let cells = |k: &str, cell: u32| key(k).unwrap().parse::<u32>().unwrap() * cell;
        assert_eq!(
            (info.width, info.height),
            (cells("c", self.grid.cell.0), cells("r", self.grid.cell.1))
        );
        let id = key("i").unwrap().parse().unwrap();
        assert!(self.pictures.iter().all(|p| p.0 != id), "over one it had");
        self.pictures
            .push((id, at, info.width as usize, pixels.as_chunks::<3>().0.to_vec()));
    }

    fn all(&mut self) -> Vec<[u8; 3]> {
        for (_, at, w, picture) in self.pictures.clone() {
            self.put(at, w, picture.into_iter().map(Some));
        }
        self.pixels.clone()
    }
}

#[test]
fn what_changed_is_sent_and_shows_as_the_page_does() {
    let page = "<html><head><style>body { margin: 0; background: #203040 }
        #a { width: 60px; height: 40px; background: #ff8000 } p { color: #fff }
      </style></head><body><div id='a'></div><p id='p'>words</p></body></html>";
    // Cells that aren't whole sixels, and rows that aren't whole tiles.
    for (kind, rows) in [(Kind::Sixel, 12), (Kind::Kitty, 11)] {
        let grid = Grid::new(kind, (31, rows), (9, 19));
        assert_eq!(grid.rows, 11);
        let mut doc = crate::Document::from_html("test", page);
        let viewport = crate::layout::Viewport {
            width: 31.0 * 9.0 / grid.scale,
            height: 11.0 * 19.0 / grid.scale,
            auto_height: false,
        };
        doc.update(viewport);
        let mut pixels = Pixels::new(kind, grid);
        let mut shown = Shown {
            grid,
            pixels: vec![[0; 3]; 31 * 9 * 11 * 19],
            behind: [0; 3],
            pictures: Vec::new(),
        };
        let mut whole = 0;
        let changes: [&dyn Fn(&mut crate::Document); 6] = [
            &|_| {},
            &|d| {
                let p = d.element_by_id("p").unwrap();
                d.set_text(p, "wards");
            },
            &|d| {
                let a = d.element_by_id("a").unwrap();
                d.set_attr(a, "style", Some("margin-left: 150px; background: #00c040"));
            },
            &|d| {
                let a = d.element_by_id("a").unwrap();
                d.set_attr(a, "style", Some("display: none"));
            },
            &|_| {},
            // The row under the page follows its color.
            &|d| {
                let body = d.body().unwrap();
                d.set_attr(body, "style", Some("background: #402030"));
            },
        ];
        for (i, change) in changes.iter().enumerate() {
            change(&mut doc);
            let damage = doc.update(viewport).clone();
            let (frame, engine) = doc.current_with_engine().unwrap();
            let mut out = Vec::new();
            pixels.show((&frame.display_list, &damage), engine, 0.0, [0; 3], &mut out);
            shown.write(&out);
            let near = |a: &[u8; 3], b: &[u8]| (0..3).all(|c| a[c].abs_diff(b[c]) < 12);
            let image = &pixels.renderer.image().pixels;
            for (at, (a, b)) in shown.all().iter().zip(image.as_chunks::<4>().0).enumerate() {
                let a = match kind {
                    Kind::Sixel => a.map(|c| (u32::from(c) * 255 / 100) as u8),
                    Kind::Kitty => *a,
                };
                assert!(near(&a, b), "{kind:?} {i}: {} {}: {a:?} {b:?}", at % 279, at / 279);
            }
            match i {
                0 => whole = out.len(),
                4 => assert_eq!(out.len(), 0, "nothing changed"),
                5 => {}
                _ => assert!(out.len() < whole, "{kind:?} {i}: {} of {whole}", out.len()),
            }
        }
    }
}
