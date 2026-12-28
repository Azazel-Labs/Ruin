//! Writes this crate's bindings, from the library it was built into: `cargo run -p ruin-app --features bindgen --bin
//! ruin-app-bindgen -- generate target/debug/libruin_app.so --language python --out-dir out`.

fn main() {
    uniffi::uniffi_bindgen_main();
}
