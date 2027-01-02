using System.Collections.Generic;
using Ruin.Unity;

// Your first page: first_page.html, beside this script. It shows these fields and calls these methods, by their names.
public class FirstPage : RuinPage
{
    public int gold = 40;
    public List<string> bag = new List<string>();

    void Buy()
    {
        gold -= 12;
        bag.Add("Lamp");
    }
}
