using UnrealBuildTool;

public class ColdBerthEditorTarget : TargetRules
{
	public ColdBerthEditorTarget(TargetInfo Target) : base(Target)
	{
		Type = TargetType.Editor;
		DefaultBuildSettings = BuildSettingsVersion.V7;
		IncludeOrderVersion = EngineIncludeOrderVersion.Unreal5_8;
		ExtraModuleNames.Add("ColdBerth");
	}
}
