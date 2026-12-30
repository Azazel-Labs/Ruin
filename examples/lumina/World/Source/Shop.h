#pragma once

#include "RuinPage.h"

#include "World/Subsystems/WorldSubsystem.h"

#include "Shop.generated.h"

namespace Lumina
{
    REFLECT()
    struct RUINWORLD_API SShopItem
    {
        GENERATED_BODY()

        PROPERTY()
        FString Name;

        PROPERTY()
        int32 Price = 0;
    };

    // A shop as a page over the game, shop.html, which finds all it shows and calls here by name. Run with -shop.
    REFLECT()
    class RUINWORLD_API CShop : public CWorldSubsystem
    {
        GENERATED_BODY()

    public:

        PROPERTY()
        int32 Gold = 25;

        PROPERTY()
        TVector<SShopItem> Items;

        FUNCTION()
        void Buy(int32 Row);

        FUNCTION()
        void Leave();

        bool ShouldCreate() override;
        void OnWorldReady() override;

    private:

        RuinLumina::FRuinPage Page;
    };
}
