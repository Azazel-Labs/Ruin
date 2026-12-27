using System;
using System.IO;
using LuminaBuildTool.Configuration;

/// <summary>
/// Ruin, the HTML/CSS UI system, drawn by Lumina's own renderer: Ruin's C API supplies the draw data, this host
/// uploads it with RHI::Malloc and draws it with a Slang port of Ruin's paint shader. No wgpu.
/// </summary>
public class RuinDemo : LuminaModuleRules
{
    public RuinDemo(TargetInfo Target)
        : base(Target)
    {
        BinaryType = ModuleBinaryType.ConsoleApplication;
        HostType = ModuleHostType.Developer;
        bEnableReflection = false;
        // Omit the sample adapter as well as the Rust inspector implementation for shipping.
        bool Inspector = Environment.GetEnvironmentVariable("RUIN_INSPECTOR") != "0";
        PrivateDefinitions.Add("RUIN_DEVELOPMENT_INSPECTOR=" + (Inspector ? "1" : "0"));

        PrivateIncludePaths.Add("Source");

        // Ruin's C API, as it lies in a checkout of Ruin with `cargo build --release -p ruin-capi` run in it: RUIN_ROOT,
        // the folder Ruin here, which the bundle's setup makes, or a checkout beside this engine's.
        string RuinRoot = Environment.GetEnvironmentVariable("RUIN_ROOT") ?? ModulePath("Ruin");
        if (!Directory.Exists(RuinRoot))
        {
            RuinRoot = ModulePath("../../../../../Ruin");
        }
        string Profile = Environment.GetEnvironmentVariable("RUIN_PROFILE") ?? "release";
        string Library = Path.Combine(RuinRoot, "target", Profile);

        PublicSystemIncludePaths.Add(Path.Combine(RuinRoot, "crates", "ruin-capi", "include"));
        PublicAdditionalLibraries.Add(Path.Combine(Library, "ruin_capi.dll.lib"));
        AddRuntimeDependency(Path.Combine(Library, "ruin_capi.dll"));

        // The shader is compiled at startup from beside the executable.
        AddRuntimeDependency("Source/RuinPaint.slang");
        AddRuntimeDependency("Source/RuinFx.slang");
        AddRuntimeDependency("Source/Scene.slang");

        PublicSystemLibraries.Add("gdi32");

        PrivateDependencyModuleNames.AddRange(new[]
        {
            "Runtime",
            "RPMalloc",
        });
    }
}
