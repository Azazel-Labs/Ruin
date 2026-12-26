using UnrealBuildTool;

public class ColdBerth : ModuleRules
{
	public ColdBerth(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine", "InputCore", "Json", "RuinUnreal", "RuinRender" });
	}
}
