#pragma once

#include "Assets/AssetTypes/Material/MaterialInstance.h"
#include "Containers/Vector.h"
#include "Core/Object/ObjectHandleTyped.h"
#include "World/ECS/Entity.h"
#include "World/Scene/RenderScene/RenderCallbacks.h"
#include "World/Subsystems/WorldSubsystem.h"

#include <memory>

#include "Orrery.generated.h"

struct RuinCore;
struct RuinDocument;

namespace RuinLumina
{
    class FRuinWorldPanel;
}

namespace Lumina
{
    class CMaterial;
    class CMaterialInterface;
    class CStaticMesh;

    // A brass orrery in a dark room, and behind it the page that follows it: almanac.html, which Ruin lays out and
    // Lumina draws straight into its frame.
    REFLECT()
    class RUINWORLD_API COrrery : public CWorldSubsystem
    {
        GENERATED_BODY()

    public:

        COrrery();
        ~COrrery();

        bool ShouldCreate() override;
        void OnWorldReady() override;
        void OnUpdate(float DeltaTime) override;
        void OnTeardown() override;

    private:

        struct FPlanet
        {
            const char*  Name;
            const char*  Id;
            double       Year;
            float        Orbit;
            float        Radius;
            float        ArmY;
            double       Start;
            FVector3     Color;
            ECS::FEntity Ball;
            ECS::FEntity Ring;
            ECS::FEntity Arm;
            ECS::FEntity Stem;
            TStrongObjectPtr<CMaterialInstance> StemSurface;
            uint64       Button = 0;
            uint64       Hand = 0;
            uint64       Bar = 0;
        };

        TStrongObjectPtr<CMaterialInstance> Surface(const FVector3& Color, float Metallic, float Roughness,
                                                    const FVector3& Glow = FVector3(0.0f));
        ECS::FEntity Mesh(const char* Name, CStaticMesh* Shape, const FVector3& Place, const FVector3& Size,
                          CMaterialInterface* Material, const FQuat& Turn = FQuat(1.0f, 0.0f, 0.0f, 0.0f));
        void BuildRoom();
        void BuildOrrery();
        void OpenPage();
        void MovePlanets();
        void Flicker(double Time);
        void MoveCamera(double Time);
        void ReadMouse();
        void UpdatePage(double Time);
        void DrawPage(FRenderContext& Context);

        CMaterial*           Parent = nullptr;
        TVector<FPlanet>     Planets;
        ECS::FEntity         Camera;
        ECS::FEntity         Sunlight;
        ECS::FEntity         PageLight;
        double               Days = 0.0;
        // Which planet the page's reader keeps an eye on, if any.
        int32                Kept = -1;

        std::unique_ptr<RuinLumina::FRuinWorldPanel> Panel;
        FRenderCallbackHandle Callback;
        RuinDocument*         Page = nullptr;
        RuinCore*             Core = nullptr;
        uint64                DayText = 0;
        uint64                SaysText = 0;
        float                 Curve = 0.0f;
        uint32                Bend = RUIN_BEND_Y;
        bool                  bOverPage = false;
    };
}
