// The script of docs/binding.md, for the page examples/binding/shop.html.

// The values, by their names in markup. `state` stays when this file is changed while the page runs.
state.name = state.name ?? "Ada";
state.gold = state.gold ?? 25;
state.shop = state.shop ?? [
    #{ name: "Lamp", price: 12 },
    #{ name: "Map", price: 40 },
];

// {{money(gold)}} shows what this returns.
fn money(n) {
    `${n} g`
}

// data-on-activated="buy(i)" calls this.
on("buy", |i| {
    let item = state.shop.remove(i);
    state.gold -= item.price;
});
