using System.Collections.Generic;
using Ruin.Unity;
using UnityEngine;

/// <summary>What boundpage.html shows, for OwnPageTests. Its callbacks are its own: RuinPage has none to hide.</summary>
public sealed class BoundPage : RuinPage
{
    public sealed class Item
    {
        public string Name { get; set; }
        public int price;
    }

    [SerializeField] int gold;
    public string player = "Ada";
    public float Health { get; set; } = 0.5f;
    public List<Item> Items = new List<Item>();
    public Item near;
    public string bought = "";
    // The page is bound after Start.
    string greeting;

    void Awake() => gold = 40;

    void Start() => greeting = "Hello".ToUpperInvariant();

    int Letters => greeting.Length;

    public int Gold => gold;

    void Buy(Item item)
    {
        gold -= item.price;
        bought += item.Name;
        Items.Remove(item);
    }

    public int limit = 100;

    // It goes by the limit, which the page doesn't give it.
    bool CanBuy(int price) => price <= limit;

    string Money(int amount) => $"{amount}g";
}
