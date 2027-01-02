//! A change works out the rows and components that read it, and no others, and the page is still what a new one would be.

use super::super::blocks::RUNS;
use super::*;
use crate::bind::Var;

fn record(id: usize, name: &str, price: f64) -> Data {
    let tags = Data::List(vec![name.into(), "new".into()]);
    Data::map([
        ("id", Data::Num(id as f64)),
        ("name", name.into()),
        ("price", Data::Num(price)),
        ("done", false.into()),
        ("tags", tags),
    ])
}

fn hundred() -> Data {
    Data::List((0..100).map(|i| record(i, &format!("item {i}"), i as f64)).collect())
}

/// How many texts, classes and attributes `change` has worked out again.
fn runs(binds: &mut Bindings, doc: &mut Document, change: impl FnOnce()) -> usize {
    binds.flush(doc);
    RUNS.set(0);
    change();
    binds.flush(doc);
    RUNS.get()
}

fn set(list: &Var<Data>, i: usize, field: &str, to: impl Into<Data>) {
    let to = to.into();
    list.update(|d| {
        let Data::List(l) = d else { unreachable!() };
        put(&mut l[i], field, to);
    });
}

fn put(record: &mut Data, field: &str, to: Data) {
    let Data::Map(m) = record else { unreachable!() };
    m.iter_mut().find(|(name, _)| name == field).unwrap().1 = to;
}

fn opened(html: &str, give: impl FnOnce(&mut Bindings, &Model)) -> (Document, Bindings, Model) {
    let (mut doc, mut binds) = (open(html), Bindings::new());
    let model = Model::new(&binds);
    give(&mut binds, &model);
    bind(&model, &mut binds, &mut doc);
    (doc, binds, model)
}

#[test]
fn only_the_row_whose_record_changed_is_worked_out() {
    for key in ["", " key item.id"] {
        let html = format!(
            "<ul>{{{{for item, i in shop{key}}}}}<li class:low='{{{{item.price < 2}}}}'>{{{{i}}}} <b>{{{{item.name}}}}</b></li>{{{{/for}}}}</ul>"
        );
        let mut shop = None;
        let (mut doc, mut binds, _model) = opened(&html, |b, m| {
            let list = b.var(hundred());
            m.data("shop", &list);
            shop = Some(list);
        });
        let shop = shop.unwrap();
        // A row is its class and two texts.
        let n = runs(&mut binds, &mut doc, || set(&shop, 50, "name", "sword"));
        assert_eq!(n, 3, "{key}");
        assert!(doc.text_content(doc.tree().root()).contains("50 sword"));
        // Nothing shows this field, or the change is none.
        assert_eq!(runs(&mut binds, &mut doc, || set(&shop, 50, "done", true)), 0);
        assert_eq!(runs(&mut binds, &mut doc, || shop.update(|_| ())), 0);
        // One more at the end leaves the others.
        let more = || {
            shop.update(|d| {
                let Data::List(l) = d else { unreachable!() };
                l.push(record(100, "last", 1.0));
            })
        };
        assert_eq!(runs(&mut binds, &mut doc, more), 3);
        // The first gone: each row has another number, so each is worked out.
        let gone = || {
            shop.update(|d| {
                let Data::List(l) = d else { unreachable!() };
                l.remove(0);
            })
        };
        assert_eq!(runs(&mut binds, &mut doc, gone), 300);
    }
}

#[test]
fn a_row_that_reads_no_index_only_moves() {
    let mut shop = None;
    let (mut doc, mut binds, _model) = opened(
        "{{for item in shop key item.id}}<p>{{item.name}}</p>{{/for}}",
        |b, m| {
            let list = b.var(hundred());
            m.data("shop", &list);
            shop = Some(list);
        },
    );
    let shop = shop.unwrap();
    let turn = || {
        shop.update(|d| {
            let Data::List(l) = d else { unreachable!() };
            l.reverse();
        })
    };
    assert_eq!(runs(&mut binds, &mut doc, turn), 0);
    let html: String = (0..100)
        .rev()
        .map(|i| format!("<p data-key={i}>item {i}</p>"))
        .collect();
    assert_fresh(&mut doc, &html);
}

#[test]
fn a_component_is_worked_out_when_what_it_was_given_changes() {
    let html = "<template name='x-row'><b>{{name}}</b></template>\
                <template name='x-page'><h1>{{title}}</h1>\
                {{for item in shop key item.id}}<x-row name='{{item.name}}'></x-row><u>{{item.price}}</u>{{/for}}\
                <x-row name='{{title}}'></x-row></template>\
                <x-page shop='{{shop}}' title='{{title}}'></x-page>";
    let (mut shop, mut title) = (None, None);
    let (mut doc, mut binds, _model) = opened(html, |b, m| {
        let (list, t) = (b.var(hundred()), b.var("Shop".to_owned()));
        m.data("shop", &list).value("title", &t);
        (shop, title) = (Some(list), Some(t));
    });
    let (shop, title) = (shop.unwrap(), title.unwrap());
    // The price, and the page's own title and two attributes: not the component beside the price, nor another row.
    assert_eq!(runs(&mut binds, &mut doc, || set(&shop, 3, "price", 9.0)), 4);
    // The same three, and the row at the end that was given the title, with its attribute.
    assert_eq!(runs(&mut binds, &mut doc, || title.set("Store".into())), 5);
    assert!(doc.text_content(doc.tree().root()).ends_with("Store"));
}

#[test]
fn what_was_typed_in_a_row_is_set_back_when_the_list_is_written() {
    let mut shop = None;
    let (mut doc, mut binds, _model) = opened(
        "{{for item in shop key item.id}}<input id='f{{item.id}}' value='{{item.name}}'>{{/for}}",
        |b, m| {
            let list = b.var(hundred());
            m.data("shop", &list);
            shop = Some(list);
        },
    );
    let shop = shop.unwrap();
    let field = doc.element_by_id("f5").unwrap();
    doc.set_value(field, "typed");
    // The row of the change, and the one that was typed in.
    assert_eq!(runs(&mut binds, &mut doc, || set(&shop, 7, "name", "x")), 4);
    assert_eq!(doc.value(field), Some("item 5"));
    assert_eq!(runs(&mut binds, &mut doc, || set(&shop, 8, "name", "x")), 2);
}

#[test]
fn any_change_shows_what_a_new_page_does() {
    let html = "<template name='x-tag'><i class:low='{{of == text}}'>{{text}}{{n}}</i></template>\
         <main>{{for item, i in shop key item.id}}{{if item.done}}<s>{{item.name}}</s>{{/if}}\
         <p style:opacity='{{item.price / 100}}'>{{i + 1}}{{item.name ?? 'none'}} {{gold}}</p>\
         {{for tag in item.tags}}<x-tag text='{{tag}}' n='{{i}}' of='{{best}}'></x-tag>{{/for}}\
         <input value=\"{{item.name ?? 'x'}}\"><details open='{{item.done}}'><summary>{{double(item.price)}}</summary></details>{{/for}}</main>";
    let page = |shop: &Data, gold: f64, best: &str| {
        let mut vars = None;
        let (doc, mut binds, model) = opened(html, |b, m| {
            let (list, g, t) = (b.var(shop.clone()), b.var(gold), b.var(best.to_owned()));
            m.data("shop", &list).value("gold", &g).value("best", &t);
            m.function("double", |n: f64| n * 2.0);
            vars = Some((list, g, t));
        });
        let mut doc = doc;
        binds.flush(&mut doc);
        (doc, binds, model, vars.unwrap())
    };
    let shown = |doc: &Document| {
        let mut out = String::new();
        dump(doc, doc.tree().root(), &mut out);
        // What's left when a class is taken off.
        out.replace(" class=''", "")
    };
    let (mut doc, mut binds, model, (shop, gold, best)) = page(&Data::List(vec![]), 1.0, "a");
    let mut random = 11u32;
    let mut next = move |below: usize| {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (random >> 8) as usize % below
    };
    for round in 0..300 {
        let (a, b, c) = (next(8), next(8), next(100));
        shop.update(|d| {
            let Data::List(l) = d else { unreachable!() };
            let at = (!l.is_empty()).then(|| a % l.len());
            match (next(8), at) {
                (0 | 1, _) | (_, None) => {
                    let id = 100 + round;
                    l.insert(a % (l.len() + 1), record(id, ["a", "b"][b % 2], c as f64));
                }
                (2, Some(i)) => _ = l.remove(i),
                (3, Some(i)) => {
                    let to = b % l.len();
                    l.swap(i, to);
                }
                (4, Some(i)) => put(&mut l[i], "name", if b == 0 { Data::Null } else { "b".into() }),
                (5, Some(i)) => put(&mut l[i], "done", (b % 2 == 0).into()),
                (6, Some(i)) => {
                    let tags = (0..b % 4).map(|t| ["a", "b"][t % 2].into()).collect();
                    put(&mut l[i], "tags", Data::List(tags));
                }
                (_, Some(i)) => put(&mut l[i], "price", Data::Num(c as f64)),
            }
        });
        match next(6) {
            0 => gold.set(c as f64),
            1 => best.set(["a", "b", "new"][b % 3].into()),
            _ => {}
        }
        binds.flush(&mut doc);
        let (fresh, ..) = page(&shop.get(), gold.get(), &best.get());
        assert_eq!(shown(&doc), shown(&fresh), "round {round}");
    }
    assert_eq!(model.take_problems().len(), 0);
}

#[test]
fn what_is_written_as_json_changes_with_any_part_of_it() {
    let html = "<template name='as-json'><p data-all='{{json(it)}}'></p></template>
        <ul>{{for item in shop key item.id}}<li data-it='{{json(item)}}' data-in='{{json([item.tags, {n: item.name}])}}'>
        <as-json it='{{item}}'/><as-json it='{{ {tags: item.tags} }}'/></li>{{/for}}</ul>";
    let mut shop = None;
    let (mut doc, mut binds, _model) = opened(html, |b, m| {
        let list = b.var(Data::List(vec![record(1, "a", 2.0), record(2, "b", 3.0)]));
        m.data("shop", &list);
        shop = Some(list);
    });
    let shop = shop.unwrap();
    let text = |doc: &Document| {
        let mut out = String::new();
        dump(doc, doc.tree().root(), &mut out);
        out
    };
    let times = |doc: &Document, what: &str| text(doc).matches(what).count();
    binds.flush(&mut doc);
    assert_eq!(times(&doc, "glass"), 0);
    set(&shop, 1, "tags", Data::List(vec!["glass".into()]));
    binds.flush(&mut doc);
    assert_eq!(times(&doc, "glass"), 4, "{}", text(&doc));
    set(&shop, 1, "name", "crate");
    binds.flush(&mut doc);
    assert_eq!(times(&doc, "crate"), 3, "{}", text(&doc));
}

/// Each loop looks for what's shown in it. That took the square of how many things there are.
#[test]
fn many_fields_in_loops_in_each_other_are_found_once() {
    let fields: String = (0..8000).map(|i| format!("{{{{r.a{i} ?? ''}}}}")).collect();
    let open = |i: usize| format!("{{{{for q{i} in one}}}}");
    let html = format!(
        "<p id='p'>{{{{for r in rows}}}}{}{fields}{}{{{{/for}}}}</p>",
        (0..40).map(open).collect::<String>(),
        "{{/for}}".repeat(40)
    );
    let mut rows = None;
    let (mut doc, mut binds, _model) = opened(&html, |b, m| {
        let list = b.var(Data::List(vec![Data::map([("a7999", 1.into())])]));
        m.data("rows", &list).data("one", &b.var(Data::List(vec![1.into()])));
        rows = Some(list);
    });
    let text = |doc: &Document| doc.text_content(doc.element_by_id("p").unwrap());
    binds.flush(&mut doc);
    assert_eq!(text(&doc), "1");
    rows.unwrap().set(Data::List(vec![Data::map([("a7999", 2.into())])]));
    binds.flush(&mut doc);
    assert_eq!(text(&doc), "2");
}
