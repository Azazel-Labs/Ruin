using System;
using System.IO;
using LuminaBuildTool.Configuration;

/// <summary>
/// Sprig, the HTML/CSS UI system, drawn by Lumina's own renderer: Sprig's C API supplies the draw data, this host
/// uploads it with RHI::Malloc and draws it with a Slang port of Sprig's paint shader. No wgpu.
/// </summary>
public class SprigDemo : LuminaModuleRules
{
    public SprigDemo(TargetInfo Target)
        : base(Target)
    {
        BinaryType = ModuleBinaryType.ConsoleApplication;
        HostType = ModuleHostType.Developer;
        bEnableReflection = false;
        // Omit the sample adapter as well as the Rust inspector implementation for shipping.
        bool Inspector = Environment.GetEnvironmentVariable("SPRIG_INSPECTOR") != "0";
        PrivateDefinitions.Add("SPRIG_DEVELOPMENT_INSPECTOR=" + (Inspector ? "1" : "0"));

        PrivateIncludePaths.Add("Source");

        // A Sprig checkout with `cargo build --release -p sprig-capi` run in it: SPRIG_ROOT, or beside this engine's.
        string SprigRoot = Environment.GetEnvironmentVariable("SPRIG_ROOT") ?? ModulePath("../../../../../Sprig");
        string Profile = Environment.GetEnvironmentVariable("SPRIG_PROFILE") ?? "release";
        string Library = Path.Combine(SprigRoot, "target", Profile);

        PublicSystemIncludePaths.Add(Path.Combine(SprigRoot, "crates", "sprig-capi", "include"));
        PublicAdditionalLibraries.Add(Path.Combine(Library, "sprig_capi.dll.lib"));
        AddRuntimeDependency(Path.Combine(Library, "sprig_capi.dll"));

        // The shader is compiled at startup from beside the executable.
        AddRuntimeDependency("Source/SprigPaint.slang");
        AddRuntimeDependency("Source/SprigFx.slang");
        AddRuntimeDependency("Source/Scene.slang");

        PublicSystemLibraries.Add("gdi32");

        PrivateDependencyModuleNames.AddRange(new[]
        {
            "Runtime",
            "RPMalloc",
        });
    }
}
