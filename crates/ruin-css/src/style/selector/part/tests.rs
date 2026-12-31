
use super::*;

#[test]
fn every_pseudo_element_is_in_the_list_of_them() {
    for (at, one) in PseudoElement::ALL.iter().enumerate() {
        assert_eq!(*one as usize, at);
        // A new one goes in `ALL` too, which the C API's test goes by.
        match one {
            PseudoElement::None
            | PseudoElement::Before
            | PseudoElement::After
            | PseudoElement::Marker
            | PseudoElement::BeforeMarker
            | PseudoElement::AfterMarker
            | PseudoElement::Selection
            | PseudoElement::Placeholder
            | PseudoElement::ScrollMarkerGroup
            | PseudoElement::ScrollMarker
            | PseudoElement::ScrollButtonUp
            | PseudoElement::ScrollButtonRight
            | PseudoElement::ScrollButtonDown
            | PseudoElement::ScrollButtonLeft
            | PseudoElement::ScrollButtonBlockStart
            | PseudoElement::ScrollButtonInlineStart
            | PseudoElement::ScrollButtonInlineEnd
            | PseudoElement::ScrollButtonBlockEnd
            | PseudoElement::FirstLetter
            | PseudoElement::FirstLine
            | PseudoElement::TargetText
            | PseudoElement::SpellingError
            | PseudoElement::GrammarError
            | PseudoElement::Highlight
            | PseudoElement::ScrollButtons
            | PseudoElement::ControlPart
            | PseudoElement::Backdrop
            | PseudoElement::Scrollbar => {}
        }
    }
    assert_eq!(PseudoElement::ALL.len(), 28);
}
