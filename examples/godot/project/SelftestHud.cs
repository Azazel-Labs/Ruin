using System.Collections.Generic;
using Godot;
using Ruin;

/// <summary>A game's own page: each callback is overridden with no base call.</summary>
public partial class SelftestHud : RuinPage
{
    [Signal] public delegate void MineEventHandler(int value);

    public readonly HashSet<string> Calls = [];

    public override void _EnterTree() => Calls.Add("_EnterTree");
    public override void _Ready() => Calls.Add("_Ready");
    public override void _Process(double delta) => Calls.Add("_Process");
    public override void _Draw() => Calls.Add("_Draw");
    public override void _GuiInput(InputEvent @event) => Calls.Add("_GuiInput");
    public override void _Notification(int what) => Calls?.Add("_Notification");
    public override void _ExitTree() => Calls.Add("_ExitTree");
}
