using System.Collections.Generic;
using Ruin;

public record Item(string Name, int Price);

/// <summary>shop.html's side of the game. The page reads what it names here, and calls Buy.</summary>
public partial class Shop : RuinPage
{
    public int Gold { get; set; } = 25;
    public List<Item> Items { get; } = [new("Lamp", 12), new("Rope", 3), new("Map", 40)];

    private void Buy(Item item)
    {
        Gold -= item.Price;
        Items.Remove(item);
    }
}
