//! What tells one WGSL source from another, for the build script and the crate alike.

/// `wgsl`'s key: FNV-1a, 128 bits.
pub const fn key(wgsl: &str) -> u128 {
    let bytes = wgsl.as_bytes();
    let mut hash = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d_u128;
    let mut i = 0;
    while i < bytes.len() {
        hash = (hash ^ bytes[i] as u128).wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_013b);
        i += 1;
    }
    hash
}
