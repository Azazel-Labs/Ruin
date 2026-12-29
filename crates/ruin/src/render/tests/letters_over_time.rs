//! Words over things in a 3D scene, in five scripts, that change at every step for a long time: a core that has drawn them
//! all along draws what one that has never seen them does, with room for every letter it meets and with too little.

use super::*;
use crate::document::{FallbackFont, NodeId};

const VIEW: Viewport = Viewport {
    width: 900.0,
    height: 700.0,
    auto_height: false,
};

/// The film about Ruin's fonts, each of which has the letters of the words beside it.
const SCRIPTS: [&str; 5] = ["zh-Hans", "ja", "ko", "zh-Hant", "ru"];

/// The words on screen at once, and the most letters in each.
const LABELS: usize = 24;
const LONGEST: usize = 6;

/// The same numbers every time.
struct Dice(u32);

impl Dice {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as usize % n
    }
}

/// A scene's words, what changes them, and the core that draws them.
struct Session {
    doc: Document,
    /// Each script's letters.
    letters: Vec<Vec<char>>,
    /// The words on screen, and each one's script.
    labels: Vec<(NodeId, usize)>,
    dice: Dice,
    list: DisplayList,
    core: RenderCore,
    budget: u64,
    replay: Replay,
    atlas: AtlasReplay,
    /// How many steps were taken in in place, how many were compared with a fresh core, and in how many fields were coarser.
    patched: usize,
    compared: usize,
    coarser: usize,
}

impl Session {
    /// Words drawn with `budget` bytes for pictures and letters.
    fn new(budget: u64) -> Session {
        let words = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/film/words");
        let mut doc = Document::from_html(
            "scene.html",
            "<style>body { margin: 0 } p { position: absolute; margin: 0; font-size: 30px; white-space: nowrap }
             .turned { transform: rotate(-7deg) scale(1.3) } .heavy { font-weight: 900 }
             .hurt { font-size: 52px; -webkit-text-stroke: 2px #300 }</style><body></body>",
        );
        let mut letters = Vec::new();
        for script in SCRIPTS {
            let font = FallbackFont::new(std::fs::read(words.join(format!("{script}.ttf"))).unwrap());
            assert!(doc.add_font(script, font.data.to_vec(), font.info));
            let said = std::fs::read_to_string(words.join(format!("{script}.txt"))).unwrap();
            let own: std::collections::BTreeSet<char> =
                said.chars().filter(|c| c.is_alphabetic() && !c.is_ascii()).collect();
            letters.push(own.into_iter().collect());
        }
        doc.set_in_world(true);
        let mut out = Session {
            doc,
            letters,
            labels: Vec::new(),
            dice: Dice(7),
            list: DisplayList::default(),
            core: RenderCore::new(8192),
            budget,
            replay: Replay::default(),
            atlas: AtlasReplay::default(),
            patched: 0,
            compared: 0,
            coarser: 0,
        };
        out.core.set_image_budget(budget);
        for at in 0..LABELS {
            out.label(at);
        }
        out
    }

    /// Some letters of a script, any of them.
    fn word(&mut self, script: usize) -> String {
        let n = 1 + self.dice.below(LONGEST);
        (0..n)
            .map(|_| self.letters[script][self.dice.below(self.letters[script].len())])
            .collect()
    }

    /// Puts a word at place `at`, instead of the one there, if there is one.
    fn label(&mut self, at: usize) {
        let script = self.dice.below(SCRIPTS.len());
        let word = self.word(script);
        let class = ["", "turned", "heavy", "hurt", "turned heavy"][self.dice.below(5)];
        let html = format!(
            "<p class='{class}' style='left: {}px; top: {}px; font-family: {}'>{word}</p>",
            20 + at % 4 * 220,
            20 + at / 4 * 110,
            SCRIPTS[script]
        );
        let body = self.doc.body().unwrap();
        if let Some(&(old, _)) = self.labels.get(at) {
            self.doc.remove(old).unwrap();
        }
        let new = (self.doc.insert_html(body, None, &html).unwrap()[0], script);
        match self.labels.get_mut(at) {
            Some(label) => *label = new,
            None => self.labels.push(new),
        }
    }

    /// Changes what a moment of a game does: most often a few words say something else, and now and then one goes and
    /// another comes, or one turns or grows.
    fn change(&mut self, step: usize) {
        for _ in 0..3 {
            let at = self.dice.below(LABELS);
            let (label, script) = self.labels[at];
            let word = self.word(script);
            let text = self.doc.tree().children(label).next().unwrap();
            self.doc.set_text(text, &word);
        }
        let at = self.dice.below(LABELS);
        match step % 5 {
            1 => self.label(at),
            3 => {
                let (label, on) = (self.labels[at].0, self.dice.below(2) == 0);
                self.doc.set_class(label, "turned", on);
            }
            _ => {}
        }
    }

    /// Draws what changed. With `compare`, checks it against what a fresh core draws.
    fn draw(&mut self, step: usize, compare: bool) {
        let damage = self.doc.update(VIEW);
        let now = self.doc.current().unwrap().display_list.clone();
        let engine = self.doc.engine_mut();
        match damage {
            Damage::None => {
                self.core.set_time(now.time);
            }
            Damage::Paint(ranges) => {
                self.list.patch_scaled(&now, &ranges, 1.0);
                self.patched += usize::from(self.core.patch(&self.list, &ranges, engine));
            }
            Damage::Splice(edit) => {
                self.list.splice_scaled(&now, &edit, 1.0);
                self.core.splice(&self.list, &edit, engine);
            }
            Damage::Full => {
                self.list = now;
                self.core.prepare(&self.list, engine);
            }
        }
        assert!(!self.core.left_out(), "step {step}: every letter is drawn");
        self.atlas.apply(&self.core);
        self.replay.apply(&mut self.core, &format!("step {step}"));
        self.coarser += usize::from(self.core.atlas.coarser > 0);
        if !compare {
            return;
        }
        let mut fresh = RenderCore::new(8192);
        fresh.set_image_budget(self.budget);
        fresh.follow(&self.core);
        let mut fresh_atlas = AtlasReplay::default();
        fresh.prepare(&self.list, self.doc.engine_mut());
        assert!(!fresh.left_out());
        fresh_atlas.apply(&fresh);
        // One that has had less room than it needed keeps letters softer until they'd fit with some to spare.
        if fresh.atlas.coarser != self.core.atlas.coarser {
            assert!(
                fresh.atlas.coarser < self.core.atlas.coarser,
                "step {step}: never finer than afresh"
            );
            return;
        }
        self.compared += 1;
        let got = drawn_with(&self.core, Some(&self.atlas));
        let want = drawn_with(&fresh, Some(&fresh_atlas));
        if got != want {
            panic!(
                "step {step}, {:?}: {} drawn, not as the {} a fresh core draws, from {:?} on",
                self.core.last_update(),
                got.len(),
                want.len(),
                got.iter().zip(&want).position(|(a, b)| a != b)
            );
        }
    }

    fn run(&mut self, steps: usize, every: usize) {
        self.draw(0, true);
        for step in 1..=steps {
            self.change(step);
            self.draw(step, step % every == 0);
        }
    }
}

#[test]
fn words_that_change_all_the_time_draw_what_a_fresh_core_does() {
    let mut s = Session::new(IMAGE_BUDGET);
    s.run(200, 25);
    assert_eq!((s.compared, s.coarser), (9, 0));
    assert!(s.patched > 100, "{} steps were taken in in place", s.patched);
    assert!(
        s.core.atlas.fields.len() > 1000,
        "{} letters met",
        s.core.atlas.fields.len()
    );
}

#[test]
fn words_that_change_all_the_time_in_too_little_room_are_all_drawn() {
    // A quarter of what these words' letters take as fine as they're asked for, a megabyte at 512 texels a side.
    let mut s = Session::new(2 << 20);
    s.run(200, 20);
    assert!(s.compared >= 5, "{} compared", s.compared);
    assert!(s.coarser > 150, "softer in {} steps", s.coarser);
    assert!(s.core.image_atlas_size() <= 512);
    assert!(s.core.image_atlas_stats().evicted_pages > 0, "it let letters go");
}
