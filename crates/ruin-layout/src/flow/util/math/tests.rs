
mod lhs_option_f32_rhs_option_f32 {
    use crate::flow::util::MaybeMath;

    #[test]
    fn test_maybe_min() {
        assert_eq!(Some(3.0).maybe_min(Some(5.0)), Some(3.0));
        assert_eq!(Some(5.0).maybe_min(Some(3.0)), Some(3.0));
        assert_eq!(Some(3.0).maybe_min(None), Some(3.0));
        assert_eq!(None.maybe_min(Some(3.0)), None);
        assert_eq!(None.maybe_min(None), None);
    }

    #[test]
    fn test_maybe_max() {
        assert_eq!(Some(3.0).maybe_max(Some(5.0)), Some(5.0));
        assert_eq!(Some(5.0).maybe_max(Some(3.0)), Some(5.0));
        assert_eq!(Some(3.0).maybe_max(None), Some(3.0));
        assert_eq!(None.maybe_max(Some(3.0)), None);
        assert_eq!(None.maybe_max(None), None);
    }

    #[test]
    fn test_maybe_add() {
        assert_eq!(Some(3.0).maybe_add(Some(5.0)), Some(8.0));
        assert_eq!(Some(5.0).maybe_add(Some(3.0)), Some(8.0));
        assert_eq!(Some(3.0).maybe_add(None), Some(3.0));
        assert_eq!(None.maybe_add(Some(3.0)), None);
        assert_eq!(None.maybe_add(None), None);
    }

    #[test]
    fn test_maybe_sub() {
        assert_eq!(Some(3.0).maybe_sub(Some(5.0)), Some(-2.0));
        assert_eq!(Some(5.0).maybe_sub(Some(3.0)), Some(2.0));
        assert_eq!(Some(3.0).maybe_sub(None), Some(3.0));
        assert_eq!(None.maybe_sub(Some(3.0)), None);
        assert_eq!(None.maybe_sub(None), None);
    }
}

mod lhs_option_f32_rhs_f32 {
    use crate::flow::util::MaybeMath;

    #[test]
    fn test_maybe_min() {
        assert_eq!(Some(3.0).maybe_min(5.0), Some(3.0));
        assert_eq!(Some(5.0).maybe_min(3.0), Some(3.0));
        assert_eq!(None.maybe_min(3.0), None);
    }

    #[test]
    fn test_maybe_max() {
        assert_eq!(Some(3.0).maybe_max(5.0), Some(5.0));
        assert_eq!(Some(5.0).maybe_max(3.0), Some(5.0));
        assert_eq!(None.maybe_max(3.0), None);
    }

    #[test]
    fn test_maybe_add() {
        assert_eq!(Some(3.0).maybe_add(5.0), Some(8.0));
        assert_eq!(Some(5.0).maybe_add(3.0), Some(8.0));
        assert_eq!(None.maybe_add(3.0), None);
    }

    #[test]
    fn test_maybe_sub() {
        assert_eq!(Some(3.0).maybe_sub(5.0), Some(-2.0));
        assert_eq!(Some(5.0).maybe_sub(3.0), Some(2.0));
        assert_eq!(None.maybe_sub(3.0), None);
    }
}

mod lhs_f32_rhs_option_f32 {
    use crate::flow::util::MaybeMath;

    #[test]
    fn test_maybe_min() {
        assert_eq!(3.0.maybe_min(Some(5.0)), 3.0);
        assert_eq!(5.0.maybe_min(Some(3.0)), 3.0);
        assert_eq!(3.0.maybe_min(None), 3.0);
    }

    #[test]
    fn test_maybe_max() {
        assert_eq!(3.0.maybe_max(Some(5.0)), 5.0);
        assert_eq!(5.0.maybe_max(Some(3.0)), 5.0);
        assert_eq!(3.0.maybe_max(None), 3.0);
    }

    #[test]
    fn test_maybe_add() {
        assert_eq!(3.0.maybe_add(Some(5.0)), 8.0);
        assert_eq!(5.0.maybe_add(Some(3.0)), 8.0);
        assert_eq!(3.0.maybe_add(None), 3.0);
    }

    #[test]
    fn test_maybe_sub() {
        assert_eq!(3.0.maybe_sub(Some(5.0)), -2.0);
        assert_eq!(5.0.maybe_sub(Some(3.0)), 2.0);
        assert_eq!(3.0.maybe_sub(None), 3.0);
    }
}
