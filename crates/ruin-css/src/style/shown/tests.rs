
use super::*;

#[test]
fn every_display_reads_as_it_is_written() {
    use Display::*;
    for d in [
        None,
        Contents,
        Block,
        FlowRoot,
        Flex,
        Grid,
        Inline,
        InlineBlock,
        InlineFlex,
        InlineGrid,
        GridLanes,
        InlineGridLanes,
        ListItem,
        ListItemFlowRoot,
        InlineListItem,
        InlineListItemFlowRoot,
        Ruby,
        RubyText,
        Math,
        InlineMath,
        Table,
        InlineTable,
        TableRow,
        TableCell,
        TableRowGroup,
        TableHeaderGroup,
        TableFooterGroup,
        TableColumn,
        TableColumnGroup,
        TableCaption,
    ] {
        assert_eq!(super::super::props::display_named(d.text()), Some(d), "{}", d.text());
    }
}
