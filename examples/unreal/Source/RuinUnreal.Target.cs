using UnrealBuildTool;

public class RuinUnrealTarget : TargetRules
{
	public RuinUnrealTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Game;
		DefaultBuildSettings = BuildSettingsVersion.Latest;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.Add("RuinUnrealGame");
	}
}
