//! A table of 100,000 rows in immediate mode. Only the rows in view are built each frame, so scrolling,
//! sorting and filtering cost what a screenful does: click a heading to sort by it (again to turn it around),
//! drag a heading's edge to size its column, type in the box to filter, and click a row to pick it.

use std::cmp::Ordering;

use sprig::Document;
use sprig::im::{Column, Context, Sort, Ui};

const ROWS: u32 = 100_000;
const KINDS: [&str; 6] = ["Texture", "Mesh", "Sound", "Script", "Material", "Animation"];
const WORDS: [&str; 16] = [
    "amber", "basalt", "cedar", "dune", "ember", "fjord", "glacier", "harbor", "iris", "juniper", "kelp", "lumen",
    "moss", "nova", "orchid", "pine",
];
const PLACES: [&str; 8] = ["cave", "keep", "marsh", "peak", "port", "ruins", "shore", "vale"];

struct Row {
    id: u32,
    name: String,
    kind: &'static str,
    /// Kilobytes.
    size: u32,
    /// How many scenes use it.
    uses: u32,
}

pub struct TableDemo {
    im: Context,
    t: Table,
}

struct Table {
    rows: Vec<Row>,
    /// The rows shown, as indices into `rows`: those the filter lets through, in the sort's order.
    shown: Vec<u32>,
    columns: Vec<Column>,
    sort: Sort,
    query: String,
    /// The picked row, as an index into `shown`.
    picked: Option<usize>,
}

/// A number with its thousands grouped: 100,000.
fn grouped(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A well-mixed number for row `i` and `salt`, so the made-up rows look random but are the same every run.
fn mix(i: u32, salt: u32) -> u32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^ (x >> 12)
}

impl TableDemo {
    /// Takes over the page: an empty [`Document::new`] is all it needs.
    pub fn new(doc: &mut Document) -> TableDemo {
        let rows: Vec<Row> = (0..ROWS)
            .map(|i| Row {
                id: i + 1,
                name: format!(
                    "{}_{}_{:02}",
                    WORDS[(mix(i, 1) % 16) as usize],
                    PLACES[(mix(i, 2) % 8) as usize],
                    mix(i, 3) % 100
                ),
                kind: KINDS[(mix(i, 4) % 6) as usize],
                size: 1 + mix(i, 5) % 65_536,
                uses: mix(i, 6) % 240,
            })
            .collect();
        let t = Table {
            shown: (0..ROWS).collect(),
            rows,
            columns: vec![
                Column::new("#", 80.0),
                Column::new("Name", 220.0),
                Column::new("Kind", 120.0),
                Column::new("Size", 110.0),
                Column::new("Used by", 110.0),
            ],
            sort: Sort::default(),
            query: String::new(),
            picked: None,
        };
        TableDemo {
            im: Context::new(doc),
            t,
        }
    }

    /// Builds the frame: called once per frame, before the page's update.
    pub fn frame(&mut self, doc: &mut Document, _time: f64) {
        self.im.frame(doc, |ui| self.t.build(ui));
    }
}

impl Table {
    fn build(&mut self, ui: &mut Ui<'_>) {
        ui.app(|ui| {
            ui.toolbar(|ui| {
                if ui.search("Filter by name or kind", &mut self.query).changed() {
                    self.refresh();
                }
            });
            ui.pane(|ui| {
                ui.panel("Assets", |ui| {
                    let sort = self.sort;
                    let (rows, shown) = (&self.rows, &self.shown);
                    ui.table(
                        "assets",
                        &mut self.columns,
                        &mut self.sort,
                        shown.len(),
                        &mut self.picked,
                        |ui, r, column| {
                            let row = &rows[shown[r] as usize];
                            match column {
                                0 => ui.text(format_args!("{}", row.id)),
                                1 => ui.text(&row.name),
                                2 => ui.text(row.kind),
                                3 => ui.text(format_args!("{} KB", grouped(row.size as usize))),
                                _ => ui.text(format_args!("{} scenes", row.uses)),
                            };
                        },
                    );
                    if self.sort != sort {
                        self.refresh();
                    }
                });
            });
            ui.status_bar(|ui| {
                ui.text(format_args!(
                    "{} of {} rows",
                    grouped(self.shown.len()),
                    grouped(ROWS as usize)
                ));
                match self.sort.column {
                    Some(c) => ui.text(format_args!(
                        "Sorted by {}, {}",
                        self.columns[c].name,
                        if self.sort.descending {
                            "descending"
                        } else {
                            "ascending"
                        }
                    )),
                    None => ui.text("Unsorted"),
                };
                match self.picked.and_then(|p| self.shown.get(p)) {
                    Some(&i) => ui.text(format_args!("Picked {}", self.rows[i as usize].name)),
                    None => ui.text("Nothing picked"),
                };
            });
        });
    }

    /// Filters and sorts the rows again, after the filter or the sort changed.
    fn refresh(&mut self) {
        let query = self.query.trim().to_lowercase();
        let rows = &self.rows;
        self.shown = (0..ROWS)
            .filter(|&i| {
                let row = &rows[i as usize];
                query.is_empty() || row.name.contains(&query) || row.kind.to_lowercase().contains(&query)
            })
            .collect();
        if let Some(c) = self.sort.column {
            let sort = self.sort;
            let by = |a: &Row, b: &Row| -> Ordering {
                match c {
                    0 => a.id.cmp(&b.id),
                    1 => a.name.cmp(&b.name),
                    2 => a.kind.cmp(b.kind),
                    3 => a.size.cmp(&b.size),
                    _ => a.uses.cmp(&b.uses),
                }
            };
            self.shown
                .sort_by(|&a, &b| sort.order(by(&rows[a as usize], &rows[b as usize])));
        }
        self.picked = None;
    }
}

impl super::App for TableDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        TableDemo::frame(self, doc, time);
    }
}
