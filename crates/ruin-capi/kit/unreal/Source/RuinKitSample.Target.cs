using UnrealBuildTool;

public class RuinKitSampleTarget : TargetRules
{
	public RuinKitSampleTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Game;
		DefaultBuildSettings = BuildSettingsVersion.Latest;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.Add("RuinKitSample");
	}
}
