use super::*;

fn crate_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn features() -> Features {
    Features::of(&crate_dir()).unwrap()
}

fn app(text: &str) -> Result<App, String> {
    App::read(text, &features())
}

fn files(text: &str) -> Vec<(String, String)> {
    let modules = crate::modules(&crate_dir().join("src")).unwrap();
    app(text).unwrap().files(&crate_dir(), modules, "ruin.toml").unwrap()
}

fn file<'a>(files: &'a [(String, String)], name: &str) -> &'a str {
    &files
        .iter()
        .find(|(f, _)| f == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .1
}

#[test]
fn an_app_gets_what_its_features_have_and_no_more() {
    let files = files("features = [\"bind\", \"math\"]\n[csharp]\nextras = [\"mvvm\"]\n[lua]\n[swift]\n");
    let names: Vec<_> = files.iter().map(|(f, _)| f.as_str()).collect();
    assert_eq!(
        names,
        [
            "include/ruin.h",
            "include/ruin_element.hpp",
            "ruin.abi.json",
            "csharp/Ruin.g.cs",
            "csharp/Element.g.cs",
            "csharp/Ruin.cs",
            "csharp/Element.cs",
            "csharp/Model.cs",
            "csharp/ByName.cs",
            "csharp/Narrator.cs",
            "csharp/Follow.cs",
            "csharp/Ruin.csproj",
            "lua/ruin_native.lua",
            "lua/ruin.lua",
            "swift/Sources/Ruin/RuinElement.swift",
            "swift/Package.swift",
            "swift/Sources/CRuin/module.modulemap",
        ]
    );
    let header = crate::functions(file(&files, "include/ruin.h"));
    for (function, there) in [
        ("ruin_document_update", true),
        ("ruin_model_set", true),
        ("ruin_core_new", false),
        ("ruin_ui_button", false),
        ("ruin_ui_site", false),
        ("ruin_view3d_begin", false),
        ("ruin_browser_new", false),
        ("ruin_code_extensions_new", false),
        ("ruin_document_set_theme", false),
    ] {
        assert_eq!(header.iter().any(|f| f == function), there, "{function} in ruin.h");
        for name in ["ruin.abi.json", "csharp/Ruin.g.cs", "lua/ruin_native.lua"] {
            let text = file(&files, name);
            // The library's own docs, in the description, show calls too.
            let declares = if name == "ruin.abi.json" {
                text.contains(&format!("\"name\": \"{function}\""))
            } else {
                text.contains(&format!(" {function}(")) || text.contains(&format!("*{function}("))
            };
            assert_eq!(declares, there, "{function} in {name}");
        }
    }
    for (name, text) in &files {
        assert!(!text.contains("RUIN_FEATURE_"), "{name} is only for one library");
    }
    assert!(!file(&files, "include/ruin.h").contains("RUIN_UI_SITE"));
    assert!(file(&files, "include/ruin.h").contains("with its features bind, math."));
    assert!(file(&files, "ruin.abi.json").contains("\"built_with\": [\"bind\", \"math\"]"));
    assert!(file(&files, "csharp/Ruin.csproj").contains("<Compile Include=\"Follow.cs\" />"));
    assert!(!file(&files, "csharp/Ruin.csproj").contains("View3D.cs"));
}

/// What a feature's modules use of another's isn't declared without that one, which fails here.
#[test]
fn every_feature_stands_by_itself() {
    let functions = |on: &str| -> BTreeSet<_> {
        let files = files(&format!("features = [{on}]\n[csharp]\n[lua]\n"));
        crate::functions(file(&files, "include/ruin.h")).into_iter().collect()
    };
    let none = functions("");
    let mut all = none.clone();
    assert!(none.contains("ruin_document_render_cpu"));
    for on in ["bind", "browser", "code-editor", "components", "gpu", "im", "views3d"] {
        let with = functions(&format!("{on:?}"));
        assert!(with.is_superset(&none) && with.len() > none.len(), "{on}");
        all.extend(with);
    }
    assert_eq!(all, functions("\"api\", \"browser\", \"code-editor\""));
}

/// The hand-written C# goes by whole files: one that's always there can't use a class from one that isn't.
#[test]
fn the_csharp_of_no_features_has_every_class_it_uses() {
    let classes = |text: &str| -> BTreeSet<String> {
        text.split("class ")
            .skip(1)
            .filter(|rest| rest.starts_with(char::is_uppercase))
            .map(|rest| rest.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_owned())
            .collect()
    };
    let made = files("features = []\n[csharp]\n");
    let written: String = made
        .iter()
        .filter(|(name, _)| name.ends_with(".cs"))
        .map(|(_, text)| text.as_str())
        .collect();
    let there = classes(&written);
    for part in LANGUAGES[0].parts {
        let text = std::fs::read_to_string(crate_dir().join("bindings/csharp").join(part.file)).unwrap();
        for class in classes(&text).difference(&there) {
            for used in [format!("{class}."), format!("new {class}(")] {
                let bare = |at: usize| !written[..at].ends_with(|c: char| c.is_alphanumeric() || ".\"_".contains(c));
                let found = written.match_indices(&used).any(|(at, _)| bare(at));
                assert!(!found, "{class} is in {}, which isn't always there", part.file);
            }
        }
    }
}

#[test]
fn a_file_that_says_nothing_is_the_default_library_in_c() {
    let app = app("").unwrap();
    assert_eq!(app.on, features().default().unwrap());
    assert!(app.languages.is_empty());
    let names: Vec<_> = files("").into_iter().map(|(f, _)| f).collect();
    assert_eq!(names, ["include/ruin.h", "include/ruin_element.hpp", "ruin.abi.json"]);
}

#[test]
fn a_mistake_says_what_to_write() {
    for (text, says) in [
        ("features = [\"physics\"]", "no feature \"physics\", only default, api"),
        ("features = \"bind\"", "line 1: features is a list"),
        (
            "feature = [\"bind\"]",
            "line 1: there's no feature, only features and to",
        ),
        ("to = \"\"", "line 1: to is a folder"),
        (
            "[kotlin]",
            "line 1: there are no wrappers for kotlin, only csharp, lua and swift",
        ),
        ("[python]", "crates/ruin-app/bindings/python"),
        (
            "[csharp]\nextra = [\"mvvm\"]",
            "line 2: [csharp] has no extra, only extras",
        ),
        (
            "[csharp]\nextras = [\"async\"]",
            "line 2: C# has no extra \"async\", only mvvm",
        ),
        ("[lua]\nextras = [\"mvvm\"]", "line 2: Lua has no extra \"mvvm\", none"),
        (
            "features = [\"gpu\"]\n[csharp]\nextras = [\"mvvm\"]",
            "line 3: mvvm needs the feature bind: add it to features",
        ),
    ] {
        let said = app(text).map(|_| ()).unwrap_err();
        assert!(said.contains(says), "{text} says {said}");
    }
}

#[test]
fn every_part_is_a_file_and_needs_a_feature_there_is() {
    let features = features();
    for l in &LANGUAGES {
        let folder = crate_dir().join("bindings").join(l.key);
        assert!(l.made.iter().all(|f| folder.join(f).is_file()));
        for p in l.parts {
            assert!(folder.join(p.file).is_file(), "{}", p.file);
            assert!(p.needs.is_none_or(|f| features.on([f]).is_ok()), "{}", p.file);
        }
        // A new one goes in the list, so that an app gets it.
        for there in std::fs::read_dir(folder).unwrap() {
            let name = there.unwrap().file_name().into_string().unwrap();
            let code = name.ends_with(".cs") || name.ends_with(".lua");
            assert!(
                !code || ever_written().contains(&format!("{}/{name}", l.key)),
                "{name} isn't in LANGUAGES"
            );
        }
    }
}

/// `--check` asks a library for its features, so it has to say each one.
#[test]
fn the_library_says_every_feature() {
    let source = std::fs::read_to_string(crate_dir().join("src/ffi.rs")).unwrap();
    for f in features().iter().filter(|f| !f.group) {
        assert!(
            source.contains(&format!("feature!(\"{}\")", f.name)),
            "ruin_build doesn't say {}",
            f.name
        );
    }
    let said = b"MZ\0ruin-build version=1.2.3 target=x panic=unwind feature=bind feature=math\0more";
    let want = BTreeSet::from(["bind".to_owned(), "math".to_owned()]);
    assert_eq!(built_with(said), Some(want));
    assert_eq!(built_with(b"MZ"), None);
}

#[test]
fn what_other_features_had_goes_and_check_says_whats_old() {
    let dir = std::env::temp_dir().join(format!("ruin-wrappers-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let config = dir.join("ruin.toml");
    let wrappers = |more: &[&str]| {
        let args: Vec<_> = [config.to_str().unwrap()]
            .iter()
            .chain(more)
            .map(|a| (*a).to_owned())
            .collect();
        run(&crate_dir(), &args)
    };
    std::fs::write(
        &config,
        "features = [\"bind\"]\nto = \"made/ruin\"\n[csharp]\nextras = [\"mvvm\"]\n",
    )
    .unwrap();
    assert!(wrappers(&["--check"]).unwrap_err().contains("Follow.cs isn't current"));
    wrappers(&["--no-library"]).unwrap();
    wrappers(&["--check"]).unwrap();
    let made = dir.join("made/ruin");
    std::fs::write(made.join("csharp/Mine.cs"), "// the app's own").unwrap();

    std::fs::write(&config, "features = [\"gpu\"]\nto = \"made/ruin\"\n[csharp]\n").unwrap();
    let old = wrappers(&["--check"]).unwrap_err();
    assert!(
        old.contains("Follow.cs is from other features") && old.contains("ruin.h isn't current"),
        "{old}"
    );
    wrappers(&["--no-library"]).unwrap();
    wrappers(&["--check"]).unwrap();
    assert!(!made.join("csharp/Follow.cs").exists() && !made.join("csharp/Model.cs").exists());
    assert!(made.join("csharp/Mine.cs").is_file(), "an app's own file stays");

    std::fs::create_dir_all(made.join("lib")).unwrap();
    std::fs::write(
        made.join("lib").join(library()[0]),
        b"ruin-build version=1 feature=bind\0",
    )
    .unwrap();
    assert!(
        wrappers(&["--check"])
            .unwrap_err()
            .contains("was built with other features")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_help_says_what_there_is_to_choose() {
    let help = help(&features());
    for part in [
        "* bind\n",
        "  browser\n",
        "  code-editor\n",
        "  api\n",
        "[csharp] is C#",
        "extra mvvm, which needs bind",
    ] {
        assert!(help.contains(part), "{part} in {help}");
    }
}
