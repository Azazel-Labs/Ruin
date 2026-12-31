
use super::*;

#[test]
fn a_driver_without_storage_buffers_is_turned_down() {
    use wgpu::DownlevelFlags as Has;
    assert_eq!(missing(Has::all()), None);
    assert_eq!(missing(Has::VERTEX_STORAGE | Has::FRAGMENT_STORAGE), None);
    // An OpenGL ES driver that has them for fragments alone.
    let without = missing(Has::all() - Has::VERTEX_STORAGE).unwrap();
    assert!(without.contains("vertex"), "{without}");
    let without = missing(Has::all() - Has::FRAGMENT_STORAGE).unwrap();
    assert!(without.contains("fragment"), "{without}");
}
