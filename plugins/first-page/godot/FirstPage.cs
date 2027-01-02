using System.Collections.Generic;
using Ruin;

// Your first page: first_page.html, beside this script. It shows these fields and calls these methods, by their names.
public partial class FirstPage : RuinPage
{
    private int gold = 40;
    private readonly List<string> bag = new();

    private void Buy()
    {
        gold -= 12;
        bag.Add("Lamp");
    }
}
