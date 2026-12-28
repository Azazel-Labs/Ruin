using System;
using System.IO;
using LuminaBuildTool.Configuration;

/// <summary>A page of Ruin's standing in a Lumina world, drawn straight into its frame.</summary>
public class RuinWorld : LuminaGameModuleRules
{
    public RuinWorld(TargetInfo Target)
        : base(Target)
    {
        // The backend the other sample uses, and what draws a page into a world: ../../Source.
        PrivateIncludePaths.Add("../../Source");

        // The Ruin checkout this is in, with `cargo build --release -p ruin-capi` run in it, or RUIN_ROOT.
        string RuinRoot = Environment.GetEnvironmentVariable("RUIN_ROOT") ?? ModulePath("../../../..");
        string Profile = Environment.GetEnvironmentVariable("RUIN_PROFILE") ?? "release";
        string Library = Path.Combine(RuinRoot, "target", Profile);

        PublicSystemIncludePaths.Add(Path.Combine(RuinRoot, "crates", "ruin-capi", "include"));
        PublicAdditionalLibraries.Add(Path.Combine(Library, "ruin_capi.dll.lib"));
        AddRuntimeDependency(Path.Combine(Library, "ruin_capi.dll"));
    }
}
