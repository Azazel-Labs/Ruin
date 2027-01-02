//! Compiles the plugin's C++ that draws (Source/RuinRender) over the stand-in for Unreal.

use std::path::PathBuf;

/// The engine's headers the plugin names.
const HEADERS: &[&str] = &[
    "CommonRenderResources.h",
    "CoreMinimal.h",
    "GlobalRenderResources.h",
    "GlobalShader.h",
    "Interfaces/IPluginManager.h",
    "Misc/Paths.h",
    "Modules/ModuleManager.h",
    "PipelineStateCache.h",
    "RHIStaticStates.h",
    "RenderGraphBuilder.h",
    "RenderGraphDefinitions.h",
    "RenderGraphResources.h",
    "RenderGraphUtils.h",
    "RenderingThread.h",
    "ShaderCompilerCore.h",
    "ShaderCore.h",
    "ShaderParameterStruct.h",
];

fn main() {
    let source = PathBuf::from("../Plugins/RuinUnreal/Source");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets it")).join("engine");
    std::fs::create_dir_all(&out).expect("a folder for the headers");
    for name in HEADERS {
        let path = out.join(name);
        std::fs::create_dir_all(path.parent().expect("it's in a folder")).expect("a folder");
        std::fs::write(path, "#pragma once\n#include \"UnrealStandIn.h\"\n").expect("a header");
    }
    let render = source.join("RuinRender/Private");
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++20")
        // RuinRender.Build.cs gives it the plugin's name.
        .define("RUIN_PLUGIN", "\"RuinUnreal\"")
        // Unreal's own checks are in the stand-in.
        .flag_if_supported("-Wno-unused-parameter")
        .flag_if_supported("-Wno-missing-field-initializers")
        .include("standin")
        .include(&out)
        .include(source.join("RuinRender/Public"))
        .include(&render);
    for entry in std::fs::read_dir(&render).expect("the plugin's C++") {
        let path = entry.expect("a file").path();
        if path.extension().is_some_and(|e| e == "cpp") {
            build.file(path);
        }
    }
    build.file(source.join("RuinUnreal/Private/RuinSurfaceSelftest.cpp"));
    build.file("standin/Host.cpp");
    build.compile("ruin_unreal_standin");
    println!("cargo::rerun-if-changed=standin");
    println!("cargo::rerun-if-changed={}", source.join("RuinRender").display());
    println!(
        "cargo::rerun-if-changed={}",
        source.join("RuinUnreal/Private/RuinSurfaceSelftest.cpp").display()
    );
}
