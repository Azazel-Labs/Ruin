// Ruin's paint and effect shaders as Unreal global shaders, and the render-graph backend that draws a RenderCore's frames
// with it. Plain C++: it loads at PostConfigInit, before the engine compiles its global shaders, which a module of
// Rust classes can't (Ferreal registers its classes with the engine's object system, which isn't up yet).

using System.IO;
using UnrealBuildTool;

public class RuinRender : ModuleRules
{
	public RuinRender(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicDependencyModuleNames.AddRange(new string[] { "Core", "RenderCore", "RHI" });
		PrivateDependencyModuleNames.AddRange(new string[] { "CoreUObject", "Projects" });
		// The plugin that this copy of the module is in, whose shaders it maps.
		string Plugin = Directory.GetFiles(Path.Combine(ModuleDirectory, "..", ".."), "*.uplugin")[0];
		PrivateDefinitions.Add("RUIN_PLUGIN=\"" + Path.GetFileNameWithoutExtension(Plugin) + "\"");
		CopyShaderMath("paint", "Paint");
		CopyShaderMath("world", "World");
		CopyShaderMath("fx", "Fx");
		CopyShaderMath("view3d", "View3D");
	}

	/// <summary>
	/// Copies generated math from crates/ruin-capi/shaders into RuinPaintMath.ush, RuinWorldMath.ush, RuinFxMath.ush or
	/// RuinView3DMath.ush.
	/// They come from the WGSL the wgpu renderer runs through ruin-capi-gen. Unreal compiles only
	/// .usf and .ush files from a mapped folder. The copy is rewritten only when the math changed. Outside Ruin's
	/// repository (the plugin copied elsewhere), the copy already there is used.
	/// </summary>
	private void CopyShaderMath(string SourceName, string CopyName)
	{
		string Source = Path.GetFullPath(Path.Combine(ModuleDirectory, "..", "..", "..", "..", "..", "..", "crates", "ruin-capi", "shaders", "ruin_" + SourceName + ".hlsl"));
		string Copy = Path.GetFullPath(Path.Combine(ModuleDirectory, "..", "..", "Shaders", "Private", "Ruin" + CopyName + "Math.ush"));
		if (!File.Exists(Source))
		{
			if (!File.Exists(Copy))
			{
				throw new BuildException("RuinRender: neither " + Source + " nor its copy " + Copy + " exists");
			}
			return;
		}
		ExternalDependencies.Add(Source);
		string Text = File.ReadAllText(Source);
		if (!File.Exists(Copy) || File.ReadAllText(Copy) != Text)
		{
			Directory.CreateDirectory(Path.GetDirectoryName(Copy));
			File.WriteAllText(Copy, Text);
		}
	}
}
