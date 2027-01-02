// The sample game: a menu for two players, and the selftest. It knows Ruin only by the plugin's own classes.

using UnrealBuildTool;

public class RuinKitSample : ModuleRules
{
	public RuinKitSample(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine" });
		PrivateDependencyModuleNames.AddRange(new string[] { "RuinKit", "InputCore", "Slate", "SlateCore", "RenderCore" });
	}
}
