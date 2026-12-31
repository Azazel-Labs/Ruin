
use super::*;

#[test]
fn numbers_as_html_reads_them() {
    assert_eq!(whole(" 12px"), Some(12.0));
    assert_eq!(whole("+3"), Some(3.0));
    assert_eq!(whole("-3"), None);
    assert_eq!(whole(""), None);
    assert_eq!(dimension("50%"), Some(Length::Percent(50.0)));
    assert_eq!(dimension(" 7.5em"), Some(Length::Px(7.5)));
    assert_eq!(dimension("12."), Some(Length::Px(12.0)));
    assert_eq!(dimension("0"), None);
    assert_eq!(size_of("0"), Some(Length::Px(0.0)));
    assert_eq!(dimension("auto"), None);
}
