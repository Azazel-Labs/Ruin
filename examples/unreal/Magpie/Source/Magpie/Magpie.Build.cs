using UnrealBuildTool;

public class Magpie : ModuleRules
{
	public Magpie(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicIncludePaths.Add(ModuleDirectory);
		PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Json",
			"MeshDescription", "RenderCore", "RHI", "RuinUnreal", "RuinRender", "StaticMeshDescription" });
	}
}
