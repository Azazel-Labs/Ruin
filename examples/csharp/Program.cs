// A shop whose page follows a C# view model. With --check it buys the lamp by itself, checks what the page says and ends.

using System;
using System.IO;
using System.Linq;
using Ruin;

static class Program
{
    [STAThread]
    static void Main(string[] args)
    {
        Document.CheckVersion();
        var shop = new ShopModel();
        using var page = Document.Open(Path.Combine(AppContext.BaseDirectory, "shop.html"));
        // The page reads and calls what `shop` has: {{name}}, "item in shop", buy(i). The function is for {{money(gold)}}.
        using var model = Model.Follow(page, shop, m => m.Function("money", 1, gold => $"{gold[0]} g"));

        if (args.Contains("--check"))
        {
            Check(page, model, shop);
            return;
        }
#if WINDOWS
        System.Windows.Forms.Application.SetHighDpiMode(System.Windows.Forms.HighDpiMode.PerMonitorV2);
        System.Windows.Forms.Application.Run(new Window(page, model, "Shop", 400, 300));
#else
        Console.WriteLine("The window is for Windows: --check runs the shop without one.");
#endif
    }

    static void Check(Document page, Model model, ShopModel shop)
    {
        void Frame()
        {
            model.TakeEvents();
            model.Flush();
            page.Update(400, 300, 1);
        }
        void Says(string id, string wanted)
        {
            string said = page.TextContent(page.Element(id));
            if (said != wanted)
            {
                throw new Exception($"{id} says \"{said}\", not \"{wanted}\"");
            }
        }
        Frame();
        Says("title", "Ada's shop");
        Says("gold", "You have 25 g");

        // The first Buy button, from the keyboard.
        page.Key("Tab", "Tab", RuinPress.Down);
        page.Key("Enter", "Enter", RuinPress.Down);
        page.Key("Enter", "Enter", RuinPress.Up);
        Frame();
        Says("gold", "You have 13 g");
        if (shop.Shop.Count != 1 || shop.Gold != 13)
        {
            throw new Exception("the page bought nothing from the view model");
        }

        // The app changes what it likes, and the page shows it.
        shop.Gold = 100;
        shop.Shop.Add(new Item("Kite", 7));
        Frame();
        Says("gold", "You have 100 g");

        // The Map's button, the Kite's, then the field: what's typed is the view model's.
        for (int i = 0; i < 3; i++)
        {
            page.Key("Tab", "Tab", RuinPress.Down);
        }
        page.Key("End", "End", RuinPress.Down);
        page.Text("m");
        Frame();
        Says("title", "Adam's shop");
        if (shop.Name != "Adam")
        {
            throw new Exception($"the view model's name is {shop.Name}");
        }
        var pixels = page.RenderCpu(out uint width, out uint height);
        Console.WriteLine($"A page that follows a view model: passed, and drawn at {width} by {height} ({pixels.Length} bytes)");
    }
}
