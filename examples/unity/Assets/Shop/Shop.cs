using System.Collections.Generic;
using Ruin.Unity;

[System.Serializable]
public class Item
{
    public string name;
    public int price;
}

/// <summary>shop.html's side of the game. The page reads what it names here, and calls Buy.</summary>
public class Shop : RuinPage
{
    public int gold = 25;
    public List<Item> items = new List<Item>
    {
        new Item { name = "Lamp", price = 12 },
        new Item { name = "Rope", price = 3 },
        new Item { name = "Map", price = 40 },
    };

    void Buy(Item item)
    {
        gold -= item.price;
        items.Remove(item);
    }
}
