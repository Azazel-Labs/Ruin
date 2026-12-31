
use super::*;

#[test]
fn a_code_is_read_however_its_typed() {
    let code = new_code();
    assert_eq!(code.len(), LENGTH + 1);
    assert_ne!(code, new_code());
    assert!(same_code(&code, &code));
    assert!(same_code("K7P-4QX", " k7p4qx "));
    for wrong in ["K7P-4QY", "K7P-4Q", "K7P-4QXX", ""] {
        assert!(!same_code("K7P-4QX", wrong), "{wrong}");
    }
}
