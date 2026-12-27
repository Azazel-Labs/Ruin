# Ruin in a C# app

[The shop](../binding/shop.html) in a window, following a C# view model. The app says what it needs of Ruin in
[ruin.toml](ruin.toml), and gets a library with that and nothing else, and the C# to call it:

```toml
features = ["bind"]

[csharp]
extras = ["mvvm"]
```

From the repository's root, with the .NET SDK 8 or newer:

```sh
cargo xtask wrappers examples/csharp/ruin.toml
dotnet run --project examples/csharp
```

Click Buy, or press Tab and Enter. Type in the field, and the title follows.

- [ShopModel.cs](ShopModel.cs) is the view model. It knows nothing of Ruin, and would do as well for WPF.
- [Program.cs](Program.cs) opens the page and has it follow the view model, in one line: `Model.Follow(page, shop, …)`.
- [Window.cs](Window.cs) is a Windows Forms window around the page, drawn on the CPU. Elsewhere than on Windows,
  `dotnet run --project examples/csharp -- --check` runs the shop without a window: it buys the lamp, types a name and
  checks both sides. CI does that on Linux.

[docs/wrappers.md](../../docs/wrappers.md) has the other features and extras, and
[docs/csharp.md](../../docs/csharp.md) the rest of Ruin's C#.
