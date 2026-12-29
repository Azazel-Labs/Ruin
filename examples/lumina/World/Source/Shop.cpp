#include "Shop.h"

#include "Core/CommandLine/CommandLine.h"

namespace Lumina
{
    bool CShop::ShouldCreate()
    {
        return !Global::GIsHeadless && Global::GCommandLine->Has("shop");
    }

    void CShop::OnWorldReady()
    {
        Items = { { "Lamp", 12 }, { "Map", 40 }, { "Rope", 5 } };
        Page.Open(this, "Source/shop.html", RuinLumina::ERuinPage::Menu);
    }

    void CShop::Buy(int32 Row)
    {
        Gold -= Items[Row].Price;
        Items.RemoveAt(Row);
    }

    void CShop::Leave()
    {
        Page.Close();
    }
}
