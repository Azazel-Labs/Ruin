using Godot;
using Ruin;

/// <summary>
/// The demo page's game side in C#, as demo.gd is in GDScript: Ruin says which buttons are pressed, by id, and the
/// game writes back.
/// </summary>
public partial class Demo : RuinPage
{
    [Export] public MeshInstance3D Cube { get; set; } = null!;

    private int _presses;
    private bool _spinning = true;

    public override void _Ready()
    {
        Activated += OnActivated;
        ValueChanged += OnValueChanged;
    }

    public override void _Process(double delta)
    {
        if (_spinning)
        {
            Cube.RotateY((float)delta * 0.8f);
            Cube.RotateX((float)delta * 0.3f);
        }
    }

    private void OnActivated(string id)
    {
        switch (id)
        {
            case "press":
                _presses++;
                this["count"].Text = $"Pressed {_presses} {(_presses == 1 ? "time" : "times")}";
                break;
            case "spin":
                _spinning = !_spinning;
                this["spin"].SetClass("on", _spinning);
                break;
        }
    }

    private void OnValueChanged(string id, Variant value)
    {
        if (id == "name")
        {
            this["count"].Text = $"Hello, {value}";
        }
    }
}
