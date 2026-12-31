#pragma once

#include "Containers/HashTable.h"
#include "Containers/Optional.h"
#include "Containers/String.h"
#include "Containers/Vector.h"
#include "Core/Object/Object.h"
#include "Core/Object/ObjectHandleTyped.h"

#include "BindingCheck.generated.h"

namespace Lumina
{
    REFLECT()
    enum class ECheckMood : uint8
    {
        Calm,
        Cross,
    };

    REFLECT()
    struct RUINWORLD_API SCheckThing
    {
        GENERATED_BODY()

        PROPERTY()
        FString Name;

        PROPERTY()
        int32 Price = 0;
    };

    REFLECT()
    class RUINWORLD_API CCheckBird : public CObject
    {
        GENERATED_BODY()

    public:

        PROPERTY()
        FString Song = "coo";
    };

    // A member of every kind that a page can show, and a function of every kind that it can call.
    REFLECT()
    class RUINWORLD_API CBindingCheck : public CObject
    {
        GENERATED_BODY()

    public:

        PROPERTY()
        int32 MaxHealth = 60;

        PROPERTY()
        float Speed = 0.1f;

        PROPERTY()
        bool bOpen = true;

        PROPERTY()
        uint8 Volume = 40;

        PROPERTY(Bind = "title")
        FString LongName = "Ada";

        PROPERTY()
        FName Place = "Quay";

        PROPERTY()
        ECheckMood Mood = ECheckMood::Cross;

        PROPERTY()
        SCheckThing Best;

        PROPERTY()
        TOptional<int32> Maybe;

        PROPERTY()
        TStrongObjectPtr<CCheckBird> Chosen;

        PROPERTY()
        TVector<SCheckThing> Things;

        PROPERTY()
        TVector<int32> Numbers;

        PROPERTY()
        TVector<TStrongObjectPtr<CCheckBird>> Birds;

        PROPERTY()
        THashMap<FName, int32> Prices;

        PROPERTY()
        THashMap<int32, SCheckThing> Stock;

        PROPERTY(Bind, Change = NameChanged)
        FString Nick = "Al";

        FUNCTION()
        int32 Total() const { return MaxHealth + Things.Num(); }

        FUNCTION()
        FString Coins(int32 Count) const;

        // It goes by MaxHealth, which the page doesn't give it.
        FUNCTION()
        bool Bears(int32 Hit) const { return Hit < MaxHealth; }

        FUNCTION()
        static int32 Twice(int32 Number) { ++Asked; return Number * 2; }

        static inline int Asked = 0;

        FUNCTION()
        void Drop(int32 Row);

        FUNCTION()
        void Look(SCheckThing Thing);

        FUNCTION()
        void Hear(CCheckBird* Bird);

        FUNCTION()
        void Pick(int32 Number, ECheckMood How, bool bSure);

        FUNCTION()
        void Take(FName Key, SCheckThing Thing);

        FUNCTION()
        void NameChanged(FString Was, FString Now);

        std::string Did;
    };
}

// Checks how a page finds an object's members, with no window or graphics card, and says how many went wrong.
int CheckBinding();
