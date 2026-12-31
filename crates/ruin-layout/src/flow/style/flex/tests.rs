
mod test_flex_direction {
    use crate::flow::style::*;

    #[test]
    fn flex_direction_is_row() {
        assert!(FlexDirection::Row.is_row());
        assert!(FlexDirection::RowReverse.is_row());
        assert!(!FlexDirection::Column.is_row());
        assert!(!FlexDirection::ColumnReverse.is_row());
    }

    #[test]
    fn flex_direction_is_column() {
        assert!(!FlexDirection::Row.is_column());
        assert!(!FlexDirection::RowReverse.is_column());
        assert!(FlexDirection::Column.is_column());
        assert!(FlexDirection::ColumnReverse.is_column());
    }

    #[test]
    fn flex_direction_is_reverse() {
        assert!(!FlexDirection::Row.is_reverse());
        assert!(FlexDirection::RowReverse.is_reverse());
        assert!(!FlexDirection::Column.is_reverse());
        assert!(FlexDirection::ColumnReverse.is_reverse());
    }
}
