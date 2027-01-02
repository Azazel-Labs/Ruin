//! What `{{if}}` and `{{for}}` add, take away and move animates as what a program adds, removes and moves itself does:
//! `@starting-style`, `@-ruin-exit-style` and a transition of `-ruin-move`.
use super::*;
use crate::bind::Var;

const STYLE: &str = "<style>body{margin:0}.t{width:100px;height:20px;transition:opacity 1s linear,-ruin-move 1s linear;\
    @starting-style{opacity:0}@-ruin-exit-style{opacity:0}}</style>";

fn list(names: &str) -> Data {
    let row = |n: &str| Data::map([("name", Data::from(n))]);
    Data::List(names.split_whitespace().map(row).collect())
}

struct Page {
    doc: Document,
    binds: Bindings,
    items: Var<Data>,
    on: Var<bool>,
    _model: Model,
}

impl Page {
    /// A page at rest, one second after it opened, so that what came in with it is in.
    fn new(markup: &str) -> Page {
        let mut doc = open(&format!("{STYLE}{markup}"));
        let mut binds = Bindings::new();
        let (items, on) = (binds.var(list("a b c")), binds.var(false));
        let model = Model::new(&binds);
        model.data("items", &items).value("on", &on);
        bind(&model, &mut binds, &mut doc);
        doc.update(viewport());
        let mut page = Page {
            doc,
            binds,
            items,
            on,
            _model: model,
        };
        page.at(1.0);
        page
    }

    fn at(&mut self, time: f64) {
        self.doc.set_time(time);
        self.draw();
    }

    fn draw(&mut self) {
        self.binds.flush(&mut self.doc);
        self.doc.update(viewport());
    }

    fn y(&self, id: &str) -> f32 {
        self.doc.drawn_rect(self.doc.element_by_id(id).unwrap()).unwrap().y
    }

    /// How many are on their way in, out and to where they are now.
    fn moving(&self) -> (usize, usize, usize) {
        use crate::style::transition::Animatable;
        let left: Vec<_> = self.doc.leaving.iter().map(|l| l.node).collect();
        let runs = |of: Animatable| {
            (self.doc.transitions().iter()).filter(move |t| t.property == of && !left.contains(&t.node))
        };
        let moves = self
            .doc
            .transitions()
            .iter()
            .filter(|t| t.property == Animatable::Place)
            .count();
        (runs(Animatable::Opacity).count(), self.doc.leaving.len(), moves)
    }
}

const ROWS: &str = "{{for item in items key item.name}}<div class=t id='{{item.name}}'>{{item.name}}</div>{{/for}}";

#[test]
fn a_keyed_row_that_is_added_removed_or_moved_animates() {
    let mut page = Page::new(ROWS);
    assert_eq!(page.moving(), (0, 0, 0));

    page.items.set(list("a b c d"));
    page.draw();
    assert_eq!(page.moving(), (1, 0, 0), "the new one comes in");
    page.at(2.0);

    page.items.set(list("a c d"));
    page.draw();
    assert_eq!(page.moving(), (0, 1, 2), "one goes, and those under it close up");
    page.at(2.5);
    assert_eq!((page.y("a"), page.y("c"), page.y("d")), (0.0, 30.0, 50.0));
    page.at(3.0);
    assert_eq!(page.moving(), (0, 0, 0));

    page.items.set(list("d a c"));
    page.draw();
    assert_eq!(page.moving(), (0, 0, 3), "all three move, and none comes or goes");
    page.at(3.5);
    assert_eq!((page.y("a"), page.y("c"), page.y("d")), (10.0, 30.0, 20.0));
}

#[test]
fn what_an_if_shows_and_hides_animates() {
    for markup in [
        "{{if on}}<div class=t id=x>new</div>{{/if}}<div class=t id=under></div>",
        "<b>{{for item in items key item.name}}{{if on && item.name == 'b'}}<div class=t id=x></div>{{/if}}{{/for}}</b><div class=t id=under></div>",
    ] {
        let mut page = Page::new(markup);
        page.on.set(true);
        page.draw();
        assert_eq!(page.moving(), (1, 0, 1), "{markup}");
        page.at(2.0);
        page.on.set(false);
        page.draw();
        assert_eq!(page.moving(), (0, 1, 1), "{markup}");
        page.at(3.0);
        assert_eq!(page.moving(), (0, 0, 0), "{markup}");
    }
}

/// One goes while the other comes, as they're different elements.
#[test]
fn an_else_goes_as_the_other_comes() {
    let mut page = Page::new("{{if on}}<div class=t id=x></div>{{else}}<div class=t id=y></div>{{/if}}");
    page.on.set(true);
    page.draw();
    assert_eq!(page.moving(), (1, 1, 0));
}

/// A component's own root does too, in a list and by itself.
#[test]
fn a_component_that_is_added_or_removed_animates() {
    let mut page = Page::new(
        "<template name='a-row'><div class=t id='{{name}}'>{{name}}</div></template>\
         {{for item in items key item.name}}<a-row name='{{item.name}}'/>{{/for}}{{if on}}<a-row name='x'/>{{/if}}",
    );
    page.items.set(list("c a d"));
    page.on.set(true);
    page.draw();
    assert_eq!(page.moving(), (2, 1, 2));
    page.on.set(false);
    page.draw();
    assert_eq!(page.moving().1, 2);
}

/// With no key, a row is its place in the list: the rows stay, and what they say changes.
#[test]
fn rows_with_no_key_come_and_go_at_the_end() {
    let mut page = Page::new("{{for item, i in items}}<div class=t id='r{{i}}'>{{item.name}}</div>{{/for}}");
    page.items.set(list("b c"));
    page.draw();
    assert_eq!(page.moving(), (0, 1, 0));
}
