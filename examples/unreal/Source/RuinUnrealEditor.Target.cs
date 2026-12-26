using UnrealBuildTool;

public class RuinUnrealEditorTarget : TargetRules
{
	public RuinUnrealEditorTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Editor;
		DefaultBuildSettings = BuildSettingsVersion.Latest;
		IncludeOrderVersion = EngineIncludeOrderVersion.Latest;
		ExtraModuleNames.Add("RuinUnrealGame");
	}
}
