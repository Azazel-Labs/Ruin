
// Whether the target blends in linear light: a constant, so the compiler drops the branch that isn't taken. The
// bindings define it, and are given this or blend_linear.wgsl; it isn't an `override`, which shaders compiled
// ahead ignore.
fn ruin_linear_blend() -> bool {
    return false;
}
