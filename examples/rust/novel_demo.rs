//! Plays the visual novel (examples/visual-novel.html): types each line out, has the cast react as the typing
//! reaches their cues, offers the answers and keeps the log.
//!
//! Each letter is an element that shows at an `animation-delay` of its own, so a line that's typing costs nothing a
//! frame but the clock: this app makes the letters once, and then only plays the cues. A switch of language makes
//! them again, as far along as the line was. What a face, a move or a word looks like is the page's CSS; the app
//! turns classes on, and off again when their animation ends.

use std::cell::Cell;

use ruin::{AnimationEventKind, Document, EventCursor, EventKind, FocusFrom, NodeId, User};

#[path = "novel_story.rs"]
mod story;

use story::{Cue, Line, Script, Step, Story, Typed, elements, plain, script, tag};

/// Seconds a finished line stays before the next with Auto on, and more for each letter in it.
const AUTO: f64 = 1.1;
const AUTO_LETTER: f64 = 0.022;
/// The longest a reaction stays on when nothing says it ended (with reduced motion, nothing plays).
const LONGEST: f64 = 2.5;
/// The longest the story waits for pictures still on their way (the web playground fetches them) before it begins.
const PATIENCE: f64 = 10.0;

/// Pictures of which one shows at a time, by name: an actor's faces, or the places.
struct Pictures {
    all: Vec<(String, NodeId)>,
    /// When another was last shown.
    changed: Cell<f64>,
}

struct Actor {
    id: String,
    node: NodeId,
    pose: NodeId,
    faces: Pictures,
    /// What can pop up over their head.
    emotes: Vec<(String, NodeId)>,
}

/// The page's parts the app changes.
struct Parts {
    world: NodeId,
    places: Pictures,
    desk: NodeId,
    tag: NodeId,
    name: NodeId,
    line: NodeId,
    next: NodeId,
    choices: NodeId,
    auto: NodeId,
    log: NodeId,
    ledger: NodeId,
    shut: NodeId,
    said: NodeId,
}

struct Language {
    name: String,
    button: NodeId,
    rtl: bool,
}

/// The line on the tag, while it's typing.
struct Typing {
    began: f64,
    end: f64,
    cues: Vec<(f64, Cue)>,
    /// How many of `cues` have played.
    played: usize,
}

pub struct NovelDemo {
    parts: Option<Parts>,
    cast: Vec<Actor>,
    story: Story,
    langs: Vec<Language>,
    lang: usize,
    /// When the page was first drawn: the story begins once its pictures are here.
    opened: Option<f64>,
    /// The step of the line on the tag, once there's one.
    at: Option<usize>,
    typing: Option<Typing>,
    /// When the line on the tag was done.
    done: f64,
    /// The answers offered, and the step each goes to.
    answers: Vec<(NodeId, Option<usize>)>,
    /// The step offering them.
    asking: Option<usize>,
    auto: bool,
    /// The lines said so far.
    said: Vec<usize>,
    /// The classes turned on until their animation ends, and since when.
    playing: Vec<(NodeId, String, f64)>,
    /// The log was opened or written, and goes to its end once it's laid out.
    to_end: bool,
    events: EventCursor,
}

/// The elements under `root` with attribute `data-<key>`, by its value.
fn keyed(doc: &Document, root: NodeId, key: &str) -> Vec<(String, NodeId)> {
    doc.tree()
        .descendants(root)
        .filter_map(|n| Some((doc.attr(n, key)?.to_owned(), n)))
        .collect()
}

impl Parts {
    fn find(doc: &Document) -> Option<Parts> {
        let id = |id: &str| doc.element_by_id(id);
        Some(Parts {
            world: id("world")?,
            places: Pictures::new(keyed(doc, id("places")?, "data-place")),
            desk: id("desk")?,
            tag: id("tag")?,
            name: id("name")?,
            line: id("line")?,
            next: id("next")?,
            choices: id("choices")?,
            auto: id("auto")?,
            log: id("log")?,
            ledger: id("ledger")?,
            shut: id("shut")?,
            said: id("said")?,
        })
    }
}

impl Actor {
    /// The actor `node`, given a copy of each of `emotes`.
    fn new(doc: &mut Document, node: NodeId, emotes: &[(String, NodeId)]) -> Option<Actor> {
        let [pose, over, ..] = elements(doc, node)[..] else {
            return None;
        };
        let copies = emotes
            .iter()
            .filter_map(|(name, e)| Some((name.clone(), doc.insert_clone(over, None, *e).ok()?)))
            .collect();
        Some(Actor {
            id: doc.attr(node, "id")?.to_owned(),
            node,
            pose,
            faces: Pictures::new(keyed(doc, pose, "data-face")),
            emotes: copies,
        })
    }
}

impl Pictures {
    fn new(all: Vec<(String, NodeId)>) -> Pictures {
        Pictures {
            all,
            changed: Cell::new(f64::NEG_INFINITY),
        }
    }

    /// Shows the one called `name` over the one shown before it, which the page's CSS fades out.
    fn show(&self, doc: &mut Document, name: &str, time: f64) {
        let has = |doc: &Document, n: NodeId, class: &str| {
            doc.attr(n, "class")
                .is_some_and(|c| c.split_ascii_whitespace().any(|c| c == class))
        };
        let Some(new) = self.all.iter().position(|(n, _)| n == name) else {
            return;
        };
        if has(doc, self.all[new].1, "on") {
            return;
        }
        // A second change in one frame goes over the picture the reader still sees, not the one that never showed.
        let seen = if self.changed.replace(time) == time {
            "was"
        } else {
            "on"
        };
        for (i, &(_, picture)) in self.all.iter().enumerate() {
            let was = i != new && has(doc, picture, seen);
            doc.set_class(picture, "was", was);
            doc.set_class(picture, "on", i == new);
        }
    }
}

fn hide(doc: &mut Document, node: NodeId, hidden: bool) {
    doc.set_attr(node, "hidden", hidden.then_some(""));
}

fn clear(doc: &mut Document, node: NodeId) {
    let children: Vec<NodeId> = doc.tree().children(node).collect();
    for child in children {
        // One of the element's own children, so it can be removed.
        let _ = doc.remove(child);
    }
}

impl NovelDemo {
    pub fn new(doc: &mut Document) -> NovelDemo {
        doc.set_event_log(true);
        let root = doc.tree().root();
        // The languages are the buttons that pick them.
        let langs: Vec<Language> = keyed(doc, root, "data-lang")
            .into_iter()
            .map(|(name, button)| Language {
                rtl: doc.attr(button, "dir") == Some("rtl"),
                name,
                button,
            })
            .collect();
        let names: Vec<String> = langs.iter().map(|l| l.name.clone()).collect();
        let story = match doc.element_by_id("story") {
            Some(story) => Story::read(doc, story, &names),
            None => Story::read(doc, root, &[]),
        };
        let emotes = doc.element_by_id("emotes");
        let emotes = emotes.map_or_else(Vec::new, |e| keyed(doc, e, "data-emote"));
        let actors: Vec<NodeId> = ["wren", "ottoline", "biscuit"]
            .iter()
            .filter_map(|id| doc.element_by_id(id))
            .collect();
        let cast = actors.into_iter().filter_map(|n| Actor::new(doc, n, &emotes)).collect();
        let parts = Parts::find(doc).filter(|_| !langs.is_empty() && !story.steps.is_empty());
        if let Some(p) = &parts {
            clear(doc, p.line);
        }
        NovelDemo {
            parts,
            cast,
            story,
            langs,
            lang: 0,
            opened: None,
            at: None,
            typing: None,
            done: 0.0,
            answers: Vec::new(),
            asking: None,
            auto: false,
            said: Vec::new(),
            playing: Vec::new(),
            to_end: false,
            events: EventCursor::default(),
        }
    }

    /// The line on the tag.
    fn line(&self) -> Option<&Line> {
        match self.at.and_then(|at| self.story.steps.get(at)) {
            Some(Step::Line(line)) => Some(line),
            _ => None,
        }
    }

    fn name(&self, doc: &Document, who: &str) -> String {
        let actor = self.cast.iter().find(|a| a.id == who);
        let key = format!("data-{}", self.langs[self.lang].name);
        let name = actor.and_then(|a| doc.attr(a.node, &key));
        name.unwrap_or(who).to_owned()
    }

    /// Goes to step `at`, and on through the steps that need no answer from the reader.
    fn go(&mut self, doc: &mut Document, p: &Parts, mut at: usize, time: f64) {
        if at == 0 {
            // From the top: an empty stage, and nothing said.
            for actor in &self.cast {
                doc.set_class(actor.node, "in", false);
            }
            self.said.clear();
        }
        self.ask(doc, p, None);
        while let Some(step) = self.story.steps.get(at).cloned() {
            match step {
                Step::Place(name) => p.places.show(doc, &name, time),
                Step::Line(line) => {
                    self.at = Some(at);
                    self.said.push(at);
                    self.say(doc, p, &line, time);
                    return;
                }
                Step::Choice(_) => {
                    self.ask(doc, p, Some(at));
                    return;
                }
            }
            at += 1;
        }
    }

    fn say(&mut self, doc: &mut Document, p: &Parts, line: &Line, time: f64) {
        let who = &line.start.who;
        for actor in &self.cast {
            if line.enter.contains(&actor.id) {
                doc.set_class(actor.node, "in", true);
            } else if line.leave.contains(&actor.id) {
                doc.set_class(actor.node, "in", false);
            }
            let speaking = actor.id == *who;
            doc.set_class(actor.node, "speaking", speaking);
            doc.set_class(actor.node, "talking", speaking);
            if speaking {
                let right = doc.attr(actor.node, "data-side") == Some("right");
                doc.set_class(p.desk, "right", right);
            }
        }
        doc.set_attr(p.desk, "data-who", Some(who));
        doc.set_class(p.next, "ready", false);
        self.act(doc, p, &line.start, time);
        self.write(doc, p, time, 0.0);
        if doc.attr(p.ledger, "hidden").is_none() {
            self.tell(doc, p);
        }
    }

    /// Puts the line on the tag in the language it's read in, typed as far as `part` of it (0 to 1).
    fn write(&mut self, doc: &mut Document, p: &Parts, time: f64, part: f64) {
        let Some(line) = self.line().cloned() else { return };
        let lang = &self.langs[self.lang];
        let said = &line.said[self.lang];
        let Script { typed, cues, end } = script(said, lang.rtl);
        let gone = end * part;
        doc.set_attr(p.tag, "dir", Some(if lang.rtl { "rtl" } else { "ltr" }));
        doc.set_attr(p.tag, "lang", Some(&lang.name));
        let name = self.name(doc, &line.start.who);
        doc.set_text(p.name, &name);
        doc.set_attr(p.line, "aria-label", Some(&plain(said)));
        doc.set_class(p.line, "done", part >= 1.0);
        clear(doc, p.line);
        // The document takes everything made here: each goes in the line, or in what was last made in it.
        let _ = compose(doc, p.line, &typed, gone);
        // The cues already played stay played, wherever this language has them.
        let played = self.typing.take().filter(|_| part > 0.0).map_or(0, |t| t.played);
        if part < 1.0 {
            self.typing = Some(Typing {
                began: time - gone,
                end,
                cues,
                played,
            });
        }
    }

    /// Has a cue's actor do what it says.
    fn act(&mut self, doc: &mut Document, p: &Parts, cue: &Cue, time: f64) {
        if let Some(fx) = &cue.fx {
            self.play(doc, p.world, &format!("fx-{fx}"), time);
        }
        let Some(actor) = self.cast.iter().find(|a| a.id == cue.who) else {
            return;
        };
        if let Some(face) = &cue.face {
            actor.faces.show(doc, face, time);
        }
        let emote = cue.emote.as_ref();
        let emote = emote.and_then(|e| actor.emotes.iter().find(|(name, _)| name == e));
        let (pose, emote) = (actor.pose, emote.map(|e| e.1));
        if let Some(motion) = &cue.motion {
            self.play(doc, pose, &format!("move-{motion}"), time);
        }
        if let Some(emote) = emote {
            self.play(doc, emote, "on", time);
        }
    }

    /// Turns `class` on until the animation it starts ends, in place of what `node` was playing.
    fn play(&mut self, doc: &mut Document, node: NodeId, class: &str, time: f64) {
        self.playing.retain(|(n, c, _)| {
            if *n == node {
                doc.set_class(node, c, false);
            }
            *n != node
        });
        doc.set_class(node, class, true);
        self.playing.push((node, class.to_owned(), time));
    }

    /// Turns off what has played to its end.
    fn rest(&mut self, doc: &mut Document, time: f64) {
        let ended: Vec<NodeId> = doc
            .animation_events()
            .iter()
            .filter(|e| e.kind == AnimationEventKind::End)
            .map(|e| e.node)
            .collect();
        self.playing.retain(|(node, class, since)| {
            // What started this frame hasn't had an animation to end yet: the end is of the one before it.
            let over = time > *since && (ended.contains(node) || time - since > LONGEST);
            if over {
                doc.set_class(*node, class, false);
            }
            !over
        });
    }

    /// Plays the cues the typing has reached, and ends the line when it's all typed; with `all`, now.
    fn type_on(&mut self, doc: &mut Document, p: &Parts, time: f64, all: bool) {
        let Some(typing) = &mut self.typing else { return };
        let gone = time - typing.began;
        let due = typing.cues[typing.played.min(typing.cues.len())..]
            .iter()
            .take_while(|(at, _)| all || *at <= gone)
            .map(|(_, cue)| cue.clone())
            .collect::<Vec<Cue>>();
        typing.played += due.len();
        let over = all || gone >= typing.end;
        for cue in &due {
            self.act(doc, p, cue, time);
        }
        if !over {
            return;
        }
        self.typing = None;
        self.done = time;
        doc.set_class(p.line, "done", all);
        for actor in &self.cast {
            doc.set_class(actor.node, "talking", false);
        }
        // An answer is offered as soon as the question's asked.
        let next = self.at.map(|at| self.story.after(at));
        let asks = next.filter(|&n| matches!(self.story.steps.get(n), Some(Step::Choice(_))));
        doc.set_class(p.next, "ready", asks.is_none());
        if asks.is_some() {
            self.ask(doc, p, asks);
        }
    }

    /// Offers the answers of step `step`, or takes away those offered.
    fn ask(&mut self, doc: &mut Document, p: &Parts, step: Option<usize>) {
        clear(doc, p.choices);
        self.answers.clear();
        self.asking = step;
        hide(doc, p.choices, step.is_none());
        let Some(Step::Choice(answers)) = step.and_then(|s| self.story.steps.get(s)) else {
            return;
        };
        let lang = &self.langs[self.lang];
        doc.set_attr(p.choices, "dir", Some(if lang.rtl { "rtl" } else { "ltr" }));
        for answer in answers {
            let Ok(button) = doc.create_element(p.choices, None, "button", &[]) else {
                continue;
            };
            let _ = doc.create_text(button, None, &answer.words[self.lang]);
            self.answers.push((button, self.story.find(&answer.goto)));
        }
    }

    /// The reader asked for more: the rest of the line, or else the next one.
    fn next(&mut self, doc: &mut Document, p: &Parts, time: f64) {
        if self.typing.is_some() {
            self.type_on(doc, p, time, true);
        } else if self.asking.is_none()
            && let Some(at) = self.at
        {
            self.go(doc, p, self.story.after(at), time);
        }
    }

    fn pick_language(&mut self, doc: &mut Document, p: &Parts, lang: usize, time: f64) {
        self.lang = lang;
        for (i, l) in self.langs.iter().enumerate() {
            doc.set_attr(l.button, "aria-pressed", Some(if i == lang { "true" } else { "false" }));
        }
        let part = self
            .typing
            .as_ref()
            .map_or(1.0, |t| ((time - t.began) / t.end.max(0.001)).clamp(0.0, 0.999));
        self.write(doc, p, time, part);
        if self.asking.is_some() {
            self.ask(doc, p, self.asking);
        }
        self.tell(doc, p);
    }

    /// Writes the log: everything said so far.
    fn tell(&mut self, doc: &mut Document, p: &Parts) {
        clear(doc, p.said);
        let lang = &self.langs[self.lang];
        doc.set_attr(p.said, "dir", Some(if lang.rtl { "rtl" } else { "ltr" }));
        for &at in &self.said {
            let Step::Line(line) = &self.story.steps[at] else {
                continue;
            };
            let name = self.name(doc, &line.start.who);
            let words = plain(&line.said[self.lang]);
            let Ok(row) = doc.create_element(p.said, None, "div", &[]) else {
                continue;
            };
            for (tag, text) in [("b", &name), ("p", &words)] {
                if let Ok(cell) = doc.create_element(row, None, tag, &[]) {
                    let _ = doc.create_text(cell, None, text);
                }
            }
        }
        self.to_end = true;
    }

    fn open_log(&mut self, doc: &mut Document, p: &Parts, open: bool) {
        if open {
            self.tell(doc, p);
        }
        hide(doc, p.ledger, !open);
        doc.set_attr(p.log, "aria-pressed", Some(if open { "true" } else { "false" }));
        doc.focus(User::FIRST, open.then_some(p.shut), FocusFrom::Script);
    }

    /// Button `node` was pressed.
    fn pressed(&mut self, doc: &mut Document, p: &Parts, node: NodeId, time: f64) {
        let logging = doc.attr(p.ledger, "hidden").is_none();
        if node == p.next {
            self.next(doc, p, time);
        } else if node == p.auto {
            self.auto = !self.auto;
            self.done = time;
            doc.set_attr(p.auto, "aria-pressed", Some(if self.auto { "true" } else { "false" }));
        } else if node == p.log || node == p.shut {
            self.open_log(doc, p, !logging && node == p.log);
        } else if let Some(lang) = self.langs.iter().position(|l| l.button == node) {
            self.pick_language(doc, p, lang, time);
        } else if let Some(&(_, Some(step))) = self.answers.iter().find(|a| a.0 == node) {
            self.go(doc, p, step, time);
        }
    }

    fn run(&mut self, doc: &mut Document, p: &Parts, time: f64) {
        if self.at.is_none() {
            let opened = *self.opened.get_or_insert(time);
            if time - opened < PATIENCE && !doc.wanted_images().is_empty() {
                return;
            }
            self.go(doc, p, 0, time);
        }
        self.rest(doc, time);
        let events = self.events.read(doc).to_vec();
        for e in events {
            let logging = doc.attr(p.ledger, "hidden").is_none();
            match e.kind {
                EventKind::Activated => self.pressed(doc, p, e.node, time),
                // A press anywhere but on a button goes on, or shuts the log it's beside.
                EventKind::Press { .. } if !on_button(doc, e.node) => {
                    if !logging {
                        self.next(doc, p, time);
                    } else if e.node != p.ledger && !doc.tree().is_inside(e.node, p.ledger) {
                        self.open_log(doc, p, false);
                    }
                }
                _ => {}
            }
        }
        self.type_on(doc, p, time, false);
        let logging = doc.attr(p.ledger, "hidden").is_none();
        if self.auto && !logging && self.typing.is_none() && self.asking.is_none() {
            let said = self.line().map_or(0, |l| plain(&l.said[self.lang]).chars().count());
            if time - self.done > AUTO + AUTO_LETTER * said as f64 {
                self.next(doc, p, time);
            }
        }
        // The keys and the gamepad always have something to press: the first answer, or the next line.
        if !logging && doc.focused(User::FIRST).is_none() {
            let to = self.answers.first().map_or(p.next, |a| a.0);
            doc.focus(User::FIRST, Some(to), FocusFrom::Script);
        }
        if self.to_end
            && logging
            && let Some((_, end)) = doc.scroll_range(p.said).filter(|r| r.1 > 0.0)
        {
            doc.scroll_to(p.said, (0.0, end));
            self.to_end = false;
        }
    }
}

/// Whether `node` is a button, or in one.
fn on_button(doc: &Document, node: NodeId) -> bool {
    let mut at = Some(node);
    while let Some(n) = at {
        if tag(doc, n) == "button" {
            return true;
        }
        at = doc.tree().get(n).and_then(|n| n.parent());
    }
    false
}

/// Makes the elements of a typed line in `line`, `gone` seconds after it began.
fn compose(doc: &mut Document, line: NodeId, typed: &[Typed], gone: f64) -> Result<(), ruin::EditError> {
    let delay = |at: f64| format!("animation-delay: {:.3}s", at - gone);
    let mut inside = vec![line];
    for t in typed {
        let parent = inside[inside.len() - 1];
        match t {
            Typed::Open(classes, at) => {
                let style = at.map(delay);
                let mut attrs = vec![("class", classes.as_str())];
                attrs.extend(style.as_deref().map(|s| ("style", s)));
                inside.push(doc.create_element(parent, None, "em", &attrs)?);
            }
            Typed::Word => inside.push(doc.create_element(parent, None, "span", &[("class", "word")])?),
            Typed::Close => {
                inside.pop();
            }
            Typed::Letter(text, at) => {
                let letter = doc.create_element(parent, None, "i", &[("style", &delay(*at))])?;
                doc.create_text(letter, None, text)?;
            }
            Typed::Still(text) => {
                doc.create_text(parent, None, text)?;
            }
        }
    }
    Ok(())
}

impl super::App for NovelDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        // Lent out while the app changes the rest of itself.
        if let Some(parts) = self.parts.take() {
            self.run(doc, &parts, time);
            self.parts = Some(parts);
        }
    }
}
