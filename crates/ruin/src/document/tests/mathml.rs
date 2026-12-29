//! MathML: changes to a formula's parts, its text, its attributes and its styles draw as a fresh frame does.

use super::*;

const PAGE: &str = r#"<html><head><style>
    body { margin: 0; font-size: 16px; line-height: 24px; color: #000 }
    .large math { font-size: 24px }
    .shown math { display: block math; math-style: normal }
    .red #top { color: #f00 }
    .slow { transition: color 1s linear }
    .spaced #under { padding: 6px }
    .ruled mfrac { border: 2px solid #00f }
    .plain mi { text-transform: none }
</style></head><body>
    <p id="p">Before <math id="m"><mi id="x">x</mi><mo id="eq">=</mo><mfrac id="f"><mrow id="top"><mo>−</mo><mi>b</mi><mo>±</mo>
        <msqrt id="root"><msup><mi>b</mi><mn id="two">2</mn></msup><mo>−</mo><mn>4</mn><mi>a</mi><mi>c</mi></msqrt></mrow>
        <mrow id="under"><mn>2</mn><mi>a</mi></mrow></mfrac></math> after</p>
    <p id="q"><math display="block"><mrow id="row"><mo id="open">(</mo><munderover id="sum"><mo id="sigma">∑</mo><mrow><mi>n</mi><mo>=</mo><mn>0</mn></mrow>
        <mi id="last">N</mi></munderover><mtable id="table"><mtr id="tr"><mtd>1</mtd><mtd id="cell">2</mtd></mtr></mtable><mo id="close">)</mo></mrow></math></p>
</body></html>"#;

fn page() -> Document {
    let mut doc = Document::from_html("mathml.html", PAGE);
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap()
}

fn rect(doc: &Document, n: NodeId) -> Rect {
    doc.current().unwrap().layout.box_of(n).unwrap().rect
}

#[test]
fn a_formulas_styles_change_in_place() {
    let mut doc = page();
    let p = id(&doc, "p");
    let m = id(&doc, "m");
    let was = rect(&doc, m);
    for name in ["large", "shown", "red", "spaced", "ruled", "plain"] {
        step(&mut doc, |d| assert!(d.set_class(p, name, true).changed()));
        if name == "large" {
            assert!(rect(&doc, m).w > was.w * 1.3, "{:?} from {was:?}", rect(&doc, m));
        }
        step(&mut doc, |d| assert!(d.set_class(p, name, false).changed()));
        assert_eq!(rect(&doc, m), was, "{name} off");
    }
}

#[test]
fn a_formulas_text_and_attributes_change_in_place() {
    let mut doc = page();
    let set = |doc: &mut Document, name: &str, text: &str| {
        let n = id(doc, name);
        step(doc, |d| _ = d.set_text(n, text));
    };
    let bar = rect(&doc, id(&doc, "f")).w;
    set(&mut doc, "two", "1000000");
    assert!(rect(&doc, id(&doc, "f")).w > bar);
    // One letter is slanted and more aren't, and a sign that stretches becomes one that doesn't.
    set(&mut doc, "x", "speed");
    set(&mut doc, "x", "y");
    set(&mut doc, "eq", "-");
    set(&mut doc, "open", "[");
    set(&mut doc, "close", "x");
    set(&mut doc, "sigma", "∫");
    set(&mut doc, "last", "∞");
    let attr = |doc: &mut Document, name: &str, attr: &str, value: Option<&str>| {
        let n = id(doc, name);
        step(doc, |d| _ = d.set_attr(n, attr, value));
    };
    attr(&mut doc, "f", "linethickness", Some("6px"));
    attr(&mut doc, "f", "linethickness", None);
    attr(&mut doc, "m", "display", Some("block"));
    attr(&mut doc, "m", "displaystyle", Some("false"));
    attr(&mut doc, "eq", "lspace", Some("2em"));
    attr(&mut doc, "open", "stretchy", Some("false"));
    attr(&mut doc, "sigma", "movablelimits", Some("false"));
    attr(&mut doc, "sum", "accentunder", Some("true"));
    attr(&mut doc, "top", "scriptlevel", Some("+1"));
    attr(&mut doc, "x", "mathvariant", Some("normal"));
    attr(&mut doc, "cell", "columnspan", Some("2"));
}

#[test]
fn a_formulas_parts_come_and_go() {
    let mut doc = page();
    let into = |doc: &mut Document, name: &str, html: &str| {
        let parent = id(doc, name);
        let mut made = Vec::new();
        step(doc, |d| made = d.insert_html(parent, None, html).unwrap());
        made
    };
    // What's put in a formula is MathML, laid out as if it had been there.
    let added = into(&mut doc, "root", "<mo>+</mo><mfrac><mn>1</mn><mn>2</mn></mfrac>");
    assert!(rect(&doc, added[1]).h > 0.0);
    for n in added {
        step(&mut doc, |d| d.remove(n).unwrap());
    }
    into(
        &mut doc,
        "table",
        "<mtr><mtd>3</mtd><mtd><msqrt><mn>4</mn></msqrt></mtd></mtr>",
    );
    into(&mut doc, "tr", "<mtd>5</mtd>");
    // A fraction with three parts isn't one, and is set as a row until it is again.
    let third = into(&mut doc, "f", "<mn>9</mn>");
    step(&mut doc, |d| d.remove(third[0]).unwrap());
    let sigma = id(&doc, "sigma");
    step(&mut doc, |d| d.remove(sigma).unwrap());
    let m = id(&doc, "m");
    step(&mut doc, |d| d.remove(m).unwrap());
}

#[test]
fn a_formulas_color_fades() {
    let mut doc = page();
    let (p, top) = (id(&doc, "p"), id(&doc, "top"));
    doc.set_time(0.0);
    step(&mut doc, |d| assert!(d.set_class(top, "slow", true).changed()));
    step(&mut doc, |d| assert!(d.set_class(p, "red", true).changed()));
    for t in [0.25, 0.5, 0.75, 1.5] {
        step(&mut doc, |d| d.set_time(t));
    }
}
