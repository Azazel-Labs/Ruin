
use super::{Pool, Scratch};

thread_local! { static NUMBERS: Pool<u32> = const { Pool::new() }; }

#[test]
fn a_vector_given_back_is_taken_again_with_its_buffer() {
    let mut a = Scratch::take(&NUMBERS);
    a.extend(0..100);
    let ptr = a.as_ptr();
    // Nested layouts each take their own.
    let mut b = Scratch::take(&NUMBERS);
    b.push(1);
    assert_ne!(b.as_ptr(), ptr);
    drop(b);
    drop(a);
    let c = Scratch::take(&NUMBERS);
    assert!(c.is_empty());
    assert_eq!(c.as_ptr(), ptr, "the last given back is the first taken");
    assert!(c.capacity() >= 100);
}

#[test]
fn a_vector_too_big_to_keep_is_let_go_of() {
    let mut a = Scratch::take(&NUMBERS);
    a.resize(super::KEPT_BYTES / size_of::<u32>() + 1, 0);
    drop(a);
    let b = Scratch::take(&NUMBERS);
    assert_eq!(b.capacity(), 0, "nothing kept");
    drop(b);
    // One that fits is kept.
    let mut c = Scratch::take(&NUMBERS);
    c.resize(super::KEPT_BYTES / size_of::<u32>(), 0);
    let ptr = c.as_ptr();
    drop(c);
    assert_eq!(Scratch::take(&NUMBERS).as_ptr(), ptr);
    NUMBERS.with(Pool::empty);
    assert_eq!(Scratch::take(&NUMBERS).capacity(), 0, "all let go of");
}
