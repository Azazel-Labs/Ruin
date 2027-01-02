using System;
using System.Collections.Generic;
using System.Collections.Immutable;
using System.Linq;
using Ruin;

public enum Mood { Calm, Angry }

/// <summary>What a page's values can be, for BindingSelftest. Its page is selftest_bound.html, found by its name.</summary>
public partial class SelftestBound : RuinPage
{
    public class Hero
    {
        public string Name { get; set; } = "Ada";
        public int Health = 7;
    }

    public class Thing(string name, int price)
    {
        public string Name { get; set; } = name;
        public int Price { get; set; } = price;
    }

    public int Health { get; set; } = 100;
    public int MaxHealth { get; set; } = 120;
    public float Speed { get; set; } = 0.1f;
    public Mood Mood { get; set; }
    public string PlayerName { get; set; } = "Nick";
    private int _volume = 5;
    public int Volume { get => _volume; set => _volume = Math.Clamp(value, 0, 8); }
    public bool Sound { get; set; }
    public bool Low => Health < 20;
    public Hero? Player { get; set; }
    public List<Thing> Shop { get; } = [new("Lamp", 12), new("Rope", 3)];
    public string[] Tags = ["a", "b"];
    public IEnumerable<string> Cheap => Shop.Where(t => t.Price < 10).Select(t => t.Name);
    private int _secret = 42;
    public Dictionary<string, Thing> Stock { get; } = new() { ["b"] = new("Axe", 7), ["a"] = new("Saw", 8) };
    public Dictionary<string, int> Prices { get; } = new() { ["Oil"] = 4, ["Ink"] = 9 };
    public Dictionary<string, int> Ages { get; } = new() { ["Ada"] = 36 };
    public Dictionary<string, int> Rope { get; } = new() { ["length"] = 12 };
    public ImmutableDictionary<int, string> Fixed { get; } = ImmutableDictionary<int, string>.Empty.Add(7, "a");
    public Godot.Collections.Dictionary Drawer { get; } = new() { ["a"] = 1, ["b"] = 2 };

    public struct Gem
    {
        public float Carats { get; set; }
    }

    public List<Gem> Gems { get; } = [new() { Carats = 1.5f }, new() { Carats = 2 }];
    public Godot.Collections.Array<Godot.Collections.Dictionary> Drawers { get; } = [new() { ["count"] = 3 }, new() { ["count"] = 4 }];
    public Godot.Collections.Array<int> Numbers { get; } = [1, 2];

    /// <summary>The game gives this one itself.</summary>
    public int Given { get; set; } = 1;

    public List<string> Calls { get; } = [];

    public override void _Ready() => SetData("given", "the game's");

    private void Buy(Thing thing)
    {
        Calls.Add($"buy {thing.Name} {Shop.IndexOf(thing)}");
        Shop.Remove(thing);
        Health -= _secret;
    }

    private void Drop(int row) => Calls.Add($"drop {row}");

    private void Keep(Thing thing, int row) => Calls.Add($"keep {thing.Name} {thing.Price} {row}");

    private void Take(string key, Thing thing, int price) => Calls.Add($"take {key} {thing.Name} {price}");

    private void Heal(Hero hero, int by = 5) => hero.Health += by;

    private string Priced(int n, string after = "g") => $"{n}{after}";
    private string Cost(int n) => $"{n}";
    private string Cost(int n, int count) => $"{n}x{count}";

    private void Hit(int i, int times) => Calls.Add($"hit {i} {times} times");

    private void Hit(int i) => Calls.Add($"hit {i}");

    private void NameTyped() => Calls.Add($"typed {PlayerName}");

    /// <summary>Goes by the health, which the page doesn't give it.</summary>
    private bool Bears(int hit) => hit < Health;

    public static int Percents;

    private static string Percent(int a, int b) {
        Percents++;
        return $"{100 * a / b}%";
    }
}
