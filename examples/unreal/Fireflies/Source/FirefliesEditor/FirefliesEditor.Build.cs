using UnrealBuildTool;

public class FirefliesEditor : ModuleRules
{
	public FirefliesEditor(ReadOnlyTargetRules Target) : base(Target)
	{
		PCHUsage = PCHUsageMode.UseExplicitOrSharedPCHs;
		PrivateDependencyModuleNames.AddRange(new string[] { "AssetRegistry", "Core", "CoreUObject", "EditorSubsystem", "Engine", "Fireflies", "InputCore", "Json",
			"JsonUtilities", "LevelEditor", "MainFrame", "RenderCore", "Niagara", "NiagaraCore", "NiagaraEditor", "RuinUnreal", "Slate", "SlateCore", "UnrealEd" });
	}
}
