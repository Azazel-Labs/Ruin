
use super::*;

#[test]
fn a_folder_of_pages_is_cooked_and_opened_from_that() {
    let dir = std::env::temp_dir().join(format!("ruin-cook-{}", std::process::id()));
    let page = dir.join("ui/shop.html");
    std::fs::create_dir_all(dir.join("ui")).unwrap();
    std::fs::write(&page, "<link rel=stylesheet href=../all.css>\n<p>Shop</p>").unwrap();
    std::fs::write(dir.join("all.css"), "p { width: 40px;\n heigth: 1px }").unwrap();
    assert!(!Document::open(&page).unwrap().was_cooked());

    let made = folder(&dir, None).unwrap();
    assert_eq!((made.len(), made[0].has_errors), (1, true));
    assert_eq!(made[0].cooked, dir.join("ui/shop.html.cooked"));
    assert!(made[0].problems.contains("all.css:2:2"), "{}", made[0].problems);
    assert!(Document::open(&page).unwrap().was_cooked());

    let out = dir.join("out");
    let away = folder(&dir, Some(&out)).unwrap();
    assert_eq!(away[0].cooked, out.join("ui/shop.html.cooked"));
    assert_eq!(
        std::fs::read(&away[0].cooked).unwrap(),
        std::fs::read(&made[0].cooked).unwrap()
    );

    std::fs::write(&page, "<p>Sold out</p>").unwrap();
    assert!(!Document::open(&page).unwrap().was_cooked(), "it changed since");
    std::fs::remove_dir_all(&dir).unwrap();
}
