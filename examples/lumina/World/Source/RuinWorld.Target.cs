using LuminaBuildTool.Configuration;

public class RuinWorldTarget : LuminaGameTargetRules
{
    public RuinWorldTarget(TargetInfo Target)
        : base(Target)
    {
        LaunchModuleName = "RuinWorld";
        SetProjectFileToOpen("../RuinWorld.lproject");
    }
}
