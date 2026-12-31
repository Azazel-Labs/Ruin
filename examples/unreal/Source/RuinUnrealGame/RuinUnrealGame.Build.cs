// The demo game: a world subsystem that puts a URuinView over a spinning cube, and runs the selftest when asked.

using UnrealBuildTool;

public class RuinUnrealGame : ModuleRules
{
	public RuinUnrealGame(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PublicDependencyModuleNames.AddRange(new string[] { "Core", "CoreUObject", "Engine" });
		PrivateDependencyModuleNames.AddRange(new string[] { "RuinUnreal", "RuinRender", "ApplicationCore", "Slate", "SlateCore", "RenderCore", "InputCore", "Json", "LevelSequence", "MovieScene" });
	}
}
