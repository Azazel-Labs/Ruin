
use super::Names;

#[test]
fn finds_the_first_of_each_name_and_nothing_else() {
    const NAMES: [&str; 5] = ["color", "width", "", "color", "widths"];
    static INDEX: Names<8> = Names::new(&NAMES);
    let find = |name| INDEX.find(name, |i| NAMES[i]);
    assert_eq!(
        [find("color"), find("width"), find(""), find("widths")],
        [Some(0), Some(1), Some(2), Some(4)]
    );
    assert_eq!([find("colo"), find("height"), find("Color")], [None; 3]);
}
