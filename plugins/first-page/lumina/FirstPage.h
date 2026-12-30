#pragma once

// Your first page: first_page.html over the game, which finds what it shows and what it calls here, by name.

#include "RuinPage.h"

#include "World/Subsystems/WorldSubsystem.h"

#include "FirstPage.generated.h"

namespace Lumina
{
    REFLECT()
    class CFirstPage : public CWorldSubsystem
    {
        GENERATED_BODY()

    public:

        PROPERTY()
        int32 Gold = 40;

        PROPERTY()
        TVector<FString> Bag;

        FUNCTION()
        void Buy()
        {
            Gold -= 12;
            Bag.Add("Lamp");
        }

        void OnWorldReady() override
        {
            // The editor makes worlds too: this is for the ones that are played.
            if (GetWorld()->IsGameWorld())
            {
                Page.Open(this, "Source/first_page.html");
            }
        }

    private:

        RuinLumina::FRuinPage Page;
    };
}
