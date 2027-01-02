// `items` is an array of maps, which {{for …}} in the page copies its <li> for. `name` is what's typed in the field, both
// ways: the field writes it, and emptying it here empties the field.
state.name = state.name ?? "";
state.items = state.items ?? [
    #{ name: "Rope", count: 1 },
    #{ name: "Lamp oil", count: 3 },
];

// What {{total(items)}} shows. The page asks again when the items differ.
fn total(items) {
    let n = 0;
    for item in items {
        n += item.count;
    }
    switch n {
        0 => "Nothing to buy",
        1 => "1 thing to buy",
        _ => `${n} things to buy`,
    }
}

// What the page's buttons do: on:activated="{{add(name)}}".
on("add", |name| {{
    for (item, i) in state.items {
        if item.name == name {
            // `item` is a copy.
            state.items[i].count += 1;
            state.name = "";
            return;
        }
    }
    state.items.push(#{ name: name, count: 1 });
    state.name = "";
}});
on("remove", |i| { state.items.remove(i); });
on("clear", || { state.items = []; });
