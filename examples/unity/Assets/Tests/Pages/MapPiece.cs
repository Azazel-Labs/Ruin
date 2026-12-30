using Ruin.Unity;

/// <summary>One of a HUD's pages in PagesTests: a corner of the screen, and the rest of it is the game's.</summary>
public sealed class MapPiece : RuinPage
{
    public int opened;

    void OpenMap() => opened++;
}
