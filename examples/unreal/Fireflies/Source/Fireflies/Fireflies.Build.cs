using UnrealBuildTool;

public class Fireflies : ModuleRules
{
	public Fireflies(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicIncludePaths.Add(ModuleDirectory);
		PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "GeometryCore", "InputCore", "Json", "MeshDescription",
			"ClonerEffector", "Niagara", "RenderCore", "RHI", "RuinUnreal", "RuinRender", "StaticMeshDescription" });
	}
}
