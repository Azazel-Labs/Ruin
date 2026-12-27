using LuminaBuildTool.Configuration;

public class RuinDemoTarget : LuminaTargetRules
{
    public RuinDemoTarget(TargetInfo Target)
        : base(Target)
    {
        Type = Target.Type;
        LaunchModuleName = "RuinDemo";

        PreBuildTargetNames.Add("Reflector");

        bMonolithic = false;
        bBuildByDefault = false;
    }
}
