#pragma once

#include "RuinPage.h"

#include "Assets/AssetTypes/Material/MaterialInstance.h"
#include "Containers/Vector.h"
#include "Core/Object/ObjectHandleTyped.h"
#include "World/ECS/Entity.h"
#include "World/Subsystems/WorldSubsystem.h"

#include "Wickfall.generated.h"

namespace Lumina
{
    class CMaterial;
    class CMaterialInterface;
    class CStaticMesh;

    // A wisp on the compass.
    REFLECT()
    struct RUINWORLD_API SWispMark
    {
        GENERATED_BODY()

        // Across the compass, in percent.
        PROPERTY()
        float Across = 0.0f;

        // From 0, as far as they come from, to 1, at the fire.
        PROPERTY()
        float Near = 0.0f;

        // Past the end of the compass, where its mark waits.
        PROPERTY()
        bool bPast = false;
    };

    // What a hit took, floating up from the wisp.
    REFLECT()
    struct RUINWORLD_API SHitNumber
    {
        GENERATED_BODY()

        PROPERTY()
        int32 Amount = 0;

        PROPERTY()
        bool bHeart = false;

        // On the screen, in percent of it.
        PROPERTY()
        float Across = 0.0f;

        PROPERTY()
        float Down = 0.0f;

        PROPERTY()
        float Strength = 1.0f;

        FVector3 Place;
        float    Age = 0.0f;
    };

    // A small game with ordinary UI over it: keep a fire burning until dawn. wickfall-hud.html is over the game while it's
    // played, and wickfall-menu.html opens over that and pauses it. Both find what they show and call here, by name. Run
    // with -wickfall.
    REFLECT()
    class RUINWORLD_API CWickfall : public CWorldSubsystem
    {
        GENERATED_BODY()

    public:

        //~ What the HUD shows.

        // What's left of the fire, in percent.
        PROPERTY()
        int32 Fire = 0;

        PROPERTY()
        int32 Logs = 0;

        // The flares in the gun, and those beside it.
        PROPERTY()
        int32 Loaded = 0;

        PROPERTY()
        int32 Spare = 0;

        // How far along reloading is, from 0 to 1, or 0 when it isn't.
        PROPERTY()
        float Reloading = 0.0f;

        // Where the player looks, in degrees from north through east.
        PROPERTY()
        float Heading = 0.0f;

        // How much of the night is over, from 0 to 1.
        PROPERTY()
        float Night = 0.0f;

        PROPERTY()
        int32 PutOut = 0;

        PROPERTY()
        TVector<SWispMark> Wisps;

        PROPERTY()
        TVector<SHitNumber> Hits;

        // The mark of a hit around the crosshair, fading from 1.
        PROPERTY()
        float HitMark = 0.0f;

        // How far apart the crosshair is, from 0 to 1.
        PROPERTY()
        float Spread = 0.0f;

        // What happened, for a moment.
        PROPERTY()
        FString News;

        // The player is by the fire with a log for it, and where the fire is on the screen, in percent of it.
        PROPERTY()
        bool bCanFeed = false;

        PROPERTY()
        float FireAcross = 0.0f;

        PROPERTY()
        float FireDown = 0.0f;

        // The time until dawn, as on a clock.
        FUNCTION()
        FString Dawn() const;

        //~ The menu.

        // It's open, and the HUD makes room for it.
        PROPERTY()
        bool bPaused = false;

        PROPERTY()
        bool bSettings = false;

        PROPERTY()
        bool bOver = false;

        PROPERTY()
        bool bWon = false;

        FUNCTION()
        void Resume();

        FUNCTION()
        void PlayAgain();

        FUNCTION()
        void OpenSettings();

        FUNCTION()
        void CloseSettings();

        FUNCTION()
        void Quit();

        //~ The settings, which the menu's controls change as they're moved.

        PROPERTY(Bind, Change = ApplySettings)
        float FieldOfView = 58.0f;

        PROPERTY(Bind, Change = ApplySettings)
        float Brightness = 50.0f;

        PROPERTY(Bind, Change = ApplySettings)
        float Glow = 40.0f;

        PROPERTY()
        float LookSpeed = 50.0f;

        PROPERTY()
        bool bInvertLook = false;

        PROPERTY()
        float HudSize = 100.0f;

        PROPERTY()
        bool bShowHits = true;

        // The crosshair's color: "white", "green" or "pink".
        PROPERTY()
        FString Aim = "white";

        FUNCTION()
        void SetAim(FString Color);

        FUNCTION()
        void ApplySettings();

        bool ShouldCreate() override;
        void OnWorldReady() override;
        void OnUpdate(float DeltaTime) override;

    private:

        // A cold light that drifts to the fire to put it out.
        struct FWisp
        {
            ECS::FEntity Body;
            ECS::FEntity Trail[3];
            ECS::FEntity Light;
            FVector3     Place;
            FVector3     Trailing[3];
            float        Around = 0.0f;
            float        Away = 0.0f;
            float        Sway = 0.0f;
            float        Speed = 0.0f;
            float        Size = 0.0f;
            int32        Health = 0;
        };

        // A bit of light that flies and falls, or rises off the fire.
        struct FSpark
        {
            ECS::FEntity Body;
            FVector3     Place;
            FVector3     Going;
            float        Left = 0.0f;
            float        Life = 1.0f;
            float        Falls = 0.0f;
            float        Size = 0.0f;
        };

        struct FFlare
        {
            ECS::FEntity Body;
            FVector3     From;
            FVector3     Going;
            float        Gone = 0.0f;
            float        Reach = 0.0f;
        };

        //~ The game, in Wickfall.cpp.
        void StartNight();
        void OpenMenu();
        void Look(float DeltaTime);
        void Walk(float DeltaTime);
        void UseGun(float DeltaTime);
        void Shoot();
        void MoveWisps(float DeltaTime);
        void SendWisp();
        void BurnFire(float DeltaTime);
        void EndNight(bool bFireLasted);
        void ShowOnScreen(float DeltaTime);
        void Say(const char* What);
        FVector2 OnScreen(const FVector3& Place) const;

        //~ The place, in WickfallScene.cpp.
        void BuildPlace();
        void MovePlace(float DeltaTime);
        void MoveView();
        void Burst(const FVector3& Place, bool bCold, int32 Count, float Speed);
        TStrongObjectPtr<CMaterialInstance> Surface(const FVector3& Color, float Metallic, float Roughness,
                                                    const FVector3& Light = FVector3(0.0f));
        ECS::FEntity Mesh(const char* Name, CStaticMesh* Shape, const FVector3& Place, const FVector3& Size,
                          CMaterialInterface* Material, const FQuat& Turn = FQuat(1.0f, 0.0f, 0.0f, 0.0f),
                          bool bShadow = true);
        ECS::FEntity Light(const char* Name, const FVector3& Place, const FVector3& Color, float Reach, bool bShadows);

        FVector3 LookingAlong() const;

        static inline const FVector3 kFire{ 0.0f, 1.35f, 0.0f };

        CMaterial*           Parent = nullptr;
        ECS::FEntity         Camera;
        ECS::FEntity         FireLight;
        ECS::FEntity         GunLight;
        ECS::FEntity         Sky;
        ECS::FEntity         Flames[5];
        ECS::FEntity         Gun[4];
        TVector<FWisp>       Flock;
        TVector<FSpark>      Sparks[2];
        TVector<FFlare>      Flares;
        int32                NextSpark[2] = {};
        int32                NextFlare = 0;

        FVector3             Standing;
        float                Yaw = 0.0f;
        float                Pitch = 0.0f;
        float                Kick = 0.0f;
        float                Flash = 0.0f;
        float                Burning = 0.0f;
        float                Seconds = 0.0f;
        float                UntilWisp = 0.0f;
        float                UntilShot = 0.0f;
        float                UntilEmber = 0.0f;
        float                NewsLeft = 0.0f;
        bool                 bJustResumed = false;

        RuinLumina::FRuinPage Hud;
        RuinLumina::FRuinPage Menu;
    };
}
