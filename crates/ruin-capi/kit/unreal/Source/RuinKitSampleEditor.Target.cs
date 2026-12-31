using UnrealBuildTool;

public class RuinKitSampleEditorTarget : TargetRules
{
	public RuinKitSampleEditorTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Editor;
		DefaultBuildSettings = BuildSettingsVersion.Latest;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.Add("RuinKitSample");
	}
}
