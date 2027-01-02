using Ruin.Unity;

/// <summary>Another of the HUD's in PagesTests, over the first one, with a field to type in.</summary>
public sealed class BagPiece : RuinPage
{
    public int opened;
    public string note = "";

    void OpenBag() => opened++;
}
