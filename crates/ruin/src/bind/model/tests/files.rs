use super::*;
use crate::PageFiles;
use crate::cook::Cooked;
use std::sync::Arc;

const PAGE: &str = include_str!("../../../../../../examples/binding/inventory.html");
const LIBRARY: &str = include_str!("../../../../../../examples/binding/components/inventory.html");

fn use_inventory(mut doc: Document) {
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    let gear = Data::map([
        ("id", "bow".into()),
        ("name", "Bow".into()),
        ("description", "Ash".into()),
    ]);
    let received = Rc::new(RefCell::new(Vec::new()));
    let log = received.clone();
    model
        .data("inventory", &binds.var(Data::List(vec![gear])))
        .handler("equip", move |id: String| log.borrow_mut().push(id));
    bind(&model, &mut binds, &mut doc);
    let button = doc.element_by_id("equip-bow").unwrap();
    let place = doc.written_at(button).unwrap().replace('\\', "/");
    assert!(place.contains("components/inventory.html:"), "{place}");
    calls::activate(&mut doc, &mut binds, "equip-bow");
    assert_eq!(received.take(), ["bow"]);
    assert!(
        doc.diagnostics().is_empty(),
        "{}",
        doc.render_diagnostics(&doc.diagnostics())
    );
}

/// A picture whose address comes from the model isn't asked for by its binding's text.
#[test]
fn a_bound_picture_is_asked_for_once_it_has_an_address() {
    let mut doc = Document::from_html(
        "page.html",
        r#"<head><link rel="components" href="x.html"></head><img src="{{logo}}"><img src="still.png"><lottie src="{{spin}}"></lottie><x-icon of="{{logo}}"/>"#,
    );
    let asked = |doc: &mut Document| {
        let mut asked = Vec::new();
        doc.load_links_with(|_| {
            Ok((
                "x.html".into(),
                r#"<template name="x-icon"><img src="{{of}}"><img src="gone.png"></template>"#.into(),
            ))
        });
        doc.load_images_with(|src| {
            asked.push(src.to_owned());
            Err("no such file".into())
        });
        asked
    };
    assert_eq!(asked(&mut doc), ["still.png", "gone.png"]);
    assert_eq!(doc.wanted_images(), ["still.png", "gone.png"]);
    assert_eq!(doc.wanted_animations(), Vec::<String>::new());
    // Where it's missing is the component's file.
    let said = doc.render_diagnostics(&doc.diagnostics());
    assert!(said.contains("x.html:1:") && !said.contains("`{of}`"), "{said}");
    let mut binds = Bindings::new();
    let model = Model::new(&binds);
    model.value("logo", &binds.var("logo.png"));
    model.value("spin", &binds.var("spin.json"));
    bind(&model, &mut binds, &mut doc);
    binds.flush(&mut doc);
    assert!(asked(&mut doc).contains(&"logo.png".to_owned()));
    assert_eq!(doc.wanted_animations(), ["spin.json"]);
}

/// Braces that ask for no value are part of the address, in a page that no model is bound to.
#[test]
fn a_picture_with_braces_in_its_address_is_drawn() {
    const RED: &str = "<svg xmlns='http://www.w3.org/2000/svg' width='80' height='80'><style>rect{fill:red}</style><rect width='80' height='80'/></svg>";
    const STYLE: &str = "<style>body{margin:0;background:white} img{display:block;width:80px;height:80px}</style>";
    let red = |html: &str| {
        let mut doc = open(&format!("{STYLE}{html}"));
        doc.load_images_with(|_| Ok(RED.as_bytes().to_vec()));
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        // It's drawn either way.
        assert_eq!(crate::bind::unbound(&doc).is_some(), html.contains("{{name}}"));
        let frame = doc.frame(viewport());
        let shot = doc.render(&frame, 1.0);
        shot.pixels.chunks(4).filter(|p| p[..3] == [255, 0, 0]).count()
    };
    let written = [
        "data:image/svg+xml,".to_owned() + RED,
        "data:image/svg+xml,".to_owned() + &RED.replace("rect{fill:red}", "@media all{rect{fill:red}}"),
        "data:image/svg+xml,".to_owned() + &RED.replace("<rect", "<rect id='{{name}}'"),
    ];
    for src in &written {
        assert_eq!(red(&format!("<img src=\"{src}\">")), 6400, "{src}");
    }
    let named = [
        "{3F2504E0-4F89-11D3-9A0C-0305E82C3301}.svg",
        "icon{1}.svg",
        "icon{{1}}.svg",
        "{{a b}}.svg",
    ];
    for pair in named.chunks(2) {
        let html = format!("<img src='{}'><img src='{}'>", pair[0], pair[1]);
        assert_eq!(open(&html).wanted_images(), pair);
        assert_eq!(red(&html), 12800, "{pair:?}");
        let html = format!("<lottie src='{}'></lottie>", pair[0]);
        assert_eq!(open(&html).wanted_animations(), pair[..1]);
    }
    // Without its file, it's said.
    let mut doc = open("<img src='icon{{1}}.svg'>");
    assert!(doc.lints().iter().any(|d| d.code == "file-not-loaded"));
    // One that waits for a value is told of.
    for src in [
        "{{icon}}",
        "icons/{{icon}}.svg",
        "{{file(1)}}",
        "data:image/png;base64,{{photo}}",
    ] {
        let doc = open(&format!("<img src='{src}'><lottie src='{src}'></lottie>"));
        assert!(
            doc.wanted_images().is_empty() && doc.wanted_animations().is_empty(),
            "{src}"
        );
        assert!(crate::bind::unbound(&doc).is_some(), "{src}");
    }
}

#[test]
fn definitions_load_beside_the_page_on_disk_and_from_an_archive() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/binding/inventory.html");
    let disk = Document::open(&path).unwrap();
    let cooked = Arc::new(Cooked::read(disk.cook()).unwrap());
    use_inventory(disk);
    let (doc, files) = PageFiles::open_cooked("ui/menu.html", Some(&cooked), |name| match name {
        "ui/menu.html" => Ok(PAGE.as_bytes().to_vec()),
        "ui/components/inventory.html" => Ok(LIBRARY.as_bytes().to_vec()),
        _ => Err(name.into()),
    })
    .unwrap();
    assert_eq!(
        files.texts().collect::<Vec<_>>(),
        ["ui/menu.html", "ui/components/inventory.html"]
    );
    // The page and the linked component file, each with its style sheet.
    assert_eq!(cooked.used(), (4, 4));
    use_inventory(doc);
}

#[cfg(feature = "components")]
#[test]
fn embedded_pages_include_their_component_files() {
    use_inventory(crate::page!("../../../../../../examples/binding/inventory.html"));
}

#[test]
fn a_library_can_use_another_loaded_in_either_order() {
    let html = "<link rel=components href='a.html'><link rel=components href='b.html'>\
                <link rel=components href='a.html'><x-a id='host'>OK</x-a>";
    let mut doc = open(html);
    assert_eq!(doc.wanted_components(), ["a.html", "b.html"]);
    doc.load_components("b.html", "<template name='x-b'><b><slot></slot></b></template>");
    doc.load_components("a.html", "<template name='x-a'><x-b><slot></slot></x-b></template>");
    assert!(doc.wanted_components().is_empty());
    let mut binds = Bindings::new();
    bind(&Model::new(&binds), &mut binds, &mut doc);
    assert_eq!(doc.text_content(doc.element_by_id("host").unwrap()), "OK");
}

#[test]
fn missing_and_invalid_libraries_explain_which_file_went_wrong() {
    let page = "<link rel=components href='ui.html'>";
    let mut doc = open(page);
    let mut binds = Bindings::new();
    let root = doc.tree().root();
    let problems = Model::new(&binds).bind(&mut binds, &mut doc, root).errors;
    assert!(problems.iter().any(|e| e.message.contains("ui.html")));
    doc.load_links_with(|_| Err("absent".to_string()));
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "missing-components" && d.message.contains("absent"))
    );
    assert!(doc.wanted_components().is_empty());
    assert!(
        open("<link rel=components>")
            .diagnostics()
            .iter()
            .any(|d| d.code == "component-link")
    );
    for file in [
        "",
        "<b>Oops</b>",
        "<template name='x-a'><script>oops</script></template>",
    ] {
        let mut doc = open(page);
        doc.load_components("ui.html", file);
        let diagnostics = doc.diagnostics();
        assert!(diagnostics.iter().any(|d| d.code == "component-file"), "{file}");
        assert!(doc.render_diagnostics(&diagnostics).contains("ui.html"));
    }
}
