using System.Collections.Generic;
using Ruin;

/// <summary>A class that doesn't match its page, for the warnings.</summary>
public partial class SelftestTypos : RuinPage
{
    public record Thing(string Name, int Price);

    public int Health { get; set; } = 100;
    public int Level { get; } = 3;
    public List<Thing> Shop { get; } = [new("Lamp", 12)];
    public List<(string Name, int Price)> Pairs { get; } = [("Lamp", 12)];

    private void Sell(int i) { }
}
