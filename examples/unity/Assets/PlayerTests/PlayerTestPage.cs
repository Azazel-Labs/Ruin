using System;
using System.Collections.Generic;
using Ruin.Unity;

public abstract class PlayerTestBase : RuinPage
{
    // Only the page reads it, from a base class.
    string Title => "from the base";
}

/// <summary>What the page reads and calls here, no C# does, so a build strips what RuinPageBuild doesn't keep.</summary>
public sealed class PlayerTestPage : PlayerTestBase
{
    public enum Mood { Calm, Angry }

    public sealed class Item
    {
        public string Name { get; set; }
        public int price;
    }

    public struct Point
    {
        public int X { get; set; }
        public int y;
    }

    public struct Slot
    {
        public string label;
        public int Count { get; set; }
    }

    public abstract class Thing
    {
        public string Name { get; set; }
    }

    // No member of the page names this type, only its base.
    public sealed class Sword : Thing
    {
        public int Damage { get; set; }
    }

    public interface IMark { }

    public sealed class Star : IMark
    {
        public int Points { get; set; }
    }

    public class Box<T>
    {
        public T Inside { get; set; }
    }

    public sealed class Gem : Box<int>
    {
        public int Shine { get; set; }
    }

    int gold = 40;
    public string player = "Ada";
    public float Health { get; set; } = 0.5f;
    Mood mood = Mood.Angry;
    int? bonus = null;
    List<int> numbers = new List<int> { 3, 5, 8 };
    Point at = new Point { X = 7, y = 9 };
    Slot[] slots = { new Slot { label = "a", Count = 1 }, new Slot { label = "b", Count = 2 } };
    List<IMark> marks = new List<IMark> { new Star { Points = 5 } };
    List<Box<int>> boxes = new List<Box<int>> { new Gem { Inside = 2, Shine = 9 } };
    List<Thing> things = new List<Thing> { new Sword { Name = "Sting", Damage = 12 } };
    Dictionary<string, int> prices = new Dictionary<string, int> { ["lamp"] = 12, ["rope"] = 3 };
    Dictionary<string, Item> stock = new Dictionary<string, Item> { ["bell"] = new Item { Name = "Bell", price = 7 } };
    public List<string> tools = new List<string> { "saw", "awl", "file" };
    public List<Item> Items = new List<Item>
    {
        new Item { Name = "Lamp", price = 12 },
        new Item { Name = "Rope", price = 3 },
    };
    public string bought = "";

    int Letters => player.Length;

    string Money(int amount, string unit = "g") => amount + unit;

    string Fail() => throw new InvalidOperationException("test function");

    void SetMood(Mood to) => mood = to;

    void Drop(int row) => tools.RemoveAt(row);

    void Boom() => throw new InvalidOperationException("test handler");

    void Buy(Item item)
    {
        gold -= item.price;
        bought += item.Name;
        Items.Remove(item);
    }
}
