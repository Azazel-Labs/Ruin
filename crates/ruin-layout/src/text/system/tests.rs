
use super::*;

#[test]
fn describes_the_built_in_fonts() {
    let faces = describe(&mut &crate::text::INTER[..]);
    assert_eq!(faces.len(), 1);
    let (index, names, info) = &faces[0];
    assert_eq!(*index, 0);
    assert!(names.iter().any(|n| n.starts_with("inter")), "{names:?}");
    assert_eq!((info.italic, info.variable_weight), (false, Some((100, 900))));
    let italic = describe(&mut &crate::text::INTER_ITALIC[..]);
    assert!(italic[0].2.italic);
}

#[test]
fn turns_away_what_isnt_a_font() {
    assert!(describe(&mut &b"not a font at all"[..]).is_empty());
    assert!(describe(&mut &[0u8, 1, 0, 0, 0, 200][..]).is_empty());
    // A table directory that runs past the end.
    assert!(describe(&mut &crate::text::INTER[..40]).is_empty());
}

#[test]
fn a_font_file_in_use_is_read_once() {
    let path = std::env::temp_dir().join(format!("ruin-font-once-{}.ttf", std::process::id()));
    std::fs::write(&path, "as it was").unwrap();
    let first = read(&path).unwrap();
    assert!(Arc::ptr_eq(&first, &read(&path).unwrap()));
    // Nobody has it open any more, so it's read afresh.
    drop(first);
    std::fs::write(&path, "as it is").unwrap();
    assert_eq!(*read(&path).unwrap(), b"as it is");
    std::fs::remove_file(&path).unwrap();
    assert!(read(&path).is_none());
}

/// Android's DroidSans.ttf and DroidSans-Bold.ttf are links to its Roboto.
#[cfg(unix)]
#[test]
fn a_font_file_with_several_names_is_one_font() {
    let dir = std::env::temp_dir().join(format!("ruin-font-links-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("real")).unwrap();
    std::fs::write(dir.join("real/Inter.ttf"), crate::text::INTER).unwrap();
    for link in ["Old.ttf", "Old-Bold.ttf"] {
        std::os::unix::fs::symlink("real/Inter.ttf", dir.join(link)).unwrap();
    }
    // A link to nothing, and a folder under a second name.
    std::os::unix::fs::symlink("gone.ttf", dir.join("Gone.ttf")).unwrap();
    std::os::unix::fs::symlink("real", dir.join("again")).unwrap();
    // The system may keep its temporary files behind a link too.
    let fonts = Fonts::scan(&[dir.canonicalize().unwrap()]);
    let (_, names, _) = &describe(&mut &crate::text::INTER[..])[0];
    assert_eq!(fonts.faces(&names[0]).len(), 1, "{:?}", fonts.faces(&names[0]));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn finds_fonts_in_directories_by_family() {
    let dir = std::env::temp_dir().join(format!("ruin-fonts-{}", std::process::id()));
    let nested = dir.join("a").join("b");
    std::fs::create_dir_all(&nested).unwrap();
    std::fs::write(dir.join("Inter.TTF"), crate::text::INTER).unwrap();
    std::fs::write(nested.join("Inter-Italic.otf"), crate::text::INTER_ITALIC).unwrap();
    std::fs::write(dir.join("notes.txt"), "not a font").unwrap();
    std::fs::write(dir.join("broken.ttf"), "not a font").unwrap();
    let fonts = Fonts::scan(std::slice::from_ref(&dir));
    let (_, names, _) = &describe(&mut &crate::text::INTER[..])[0];
    let faces = fonts.faces(&names[0].to_uppercase());
    assert_eq!(faces.len(), 2, "{faces:?}");
    assert!(faces.iter().any(|f| f.info.italic) && faces.iter().any(|f| !f.info.italic));
    assert!(fonts.faces("no such family").is_empty());
    std::fs::remove_dir_all(&dir).unwrap();
}
