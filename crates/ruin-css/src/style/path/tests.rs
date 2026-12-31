
use super::*;

#[test]
fn relative_and_absolute_commands_come_to_the_same_numbers() {
    let parse = |d| PathNumbers::parse(d).unwrap();
    let p = parse("M10 20L30 40H5V6Z");
    assert_eq!(p.commands, b"MLHVZ");
    assert_eq!(p.numbers, [10.0, 20.0, 30.0, 40.0, 5.0, 6.0]);
    assert_eq!(parse("m10 20l20 20h-25v-34z"), p);
    // Repeats without a letter, one after a close from where the subpath started, and packed numbers.
    let p = parse("m1,1 2,2zl.5.5-1-1");
    assert_eq!(p.commands, b"MLZLL");
    assert_eq!(p.numbers, [1.0, 1.0, 3.0, 3.0, 1.5, 1.5, 0.5, 0.5]);
    let p = parse("M0 0a5 6 7 0110 20c1 2 3 4 5 6");
    assert_eq!(p.numbers[2..9], [5.0, 6.0, 7.0, 0.0, 1.0, 10.0, 20.0]);
    assert_eq!(p.numbers[9..], [11.0, 22.0, 13.0, 24.0, 15.0, 26.0]);
    assert_eq!(parse(&PathNumbers::text(&p.commands, &p.numbers)), p);
    assert_eq!(PathNumbers::parse("M0 0 L1"), None);
    assert_eq!(PathNumbers::parse("0 0"), None);
}
