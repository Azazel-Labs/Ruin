//! Links the app against the parts of HarmonyOS that the window calls.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "ohos") {
        napi_build_ohos::setup();
    }
}
