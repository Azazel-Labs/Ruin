#include "Orrery.h"

#include "RuinWorldPanel.h"

#include "Assets/AssetTypes/Material/Material.h"
#include "Assets/AssetTypes/Mesh/StaticMesh/StaticMesh.h"
#include "Core/CommandLine/CommandLine.h"
#include "Core/Engine/Engine.h"
#include "Log/Log.h"
#include "Renderer/MaterialTypes.h"
#include "Tools/PrimitiveManager/PrimitiveManager.h"
#include "World/Entity/Components/CameraComponent.h"
#include "World/Entity/Components/EnvironmentComponent.h"
#include "World/Entity/Components/LightComponent.h"
#include "World/Entity/Components/SkyLightComponent.h"
#include "World/Entity/Components/StaticMeshComponent.h"
#include "World/Subsystems/CameraSubsystem.h"
#include "World/Subsystems/InputSubsystem.h"
#include "World/World.h"

#include <cmath>
#include <cstdio>

namespace Lumina
{
    namespace
    {
        constexpr double kDaysASecond = 5.0;
        constexpr double kTurn = 6.283185307179586;
        // How far to each side of the sun a planet still crosses it, in turns.
        constexpr double kCrossing = 0.055;

        constexpr float kSunY = 1.25f;
        constexpr float kSunlight = 14.0f;
        constexpr float kPageLight = 0.8f;
        constexpr float kColumnBase = 0.62f;

        // The page's size in CSS pixels, and its place in the room, in meters: it faces along z, toward its reader.
        constexpr float kPageWidth = 1400.0f;
        constexpr float kPageHeight = 620.0f;
        constexpr float kPanelWidth = 4.4f;
        const FVector3 kPanelPlace(0.0f, 1.36f, -1.95f);

        const FVector3 kBrass(0.95f, 0.66f, 0.30f);
        const FQuat kUpright(1.0f, 0.0f, 0.0f, 0.0f);
        const FVector3 kUp(0.0f, 1.0f, 0.0f);

        FQuat Around(double Angle, const FVector3& Axis)
        {
            return Math::AngleAxis(float(Angle), Axis);
        }

        SMaterialParameter Parameter(const char* Name, EMaterialParameterType Type, uint16 Index)
        {
            SMaterialParameter Out;
            Out.ParameterName = Name;
            Out.Type = Type;
            Out.Index = Index;
            return Out;
        }

        void SetText(RuinDocument* Page, RuinNode Node, const char* Text)
        {
            RuinLumina::CheckStatus(ruin_document_set_text(Page, Node, Text, RUIN_NUL), "set a text");
        }

        void SetStyle(RuinDocument* Page, RuinNode Node, const char* Style)
        {
            RuinLumina::CheckStatus(ruin_document_set_attr(Page, Node, "style", RUIN_NUL, Style, RUIN_NUL), "set a style");
        }

        RuinNode Element(RuinDocument* Page, const std::string& Id)
        {
            const RuinNode Node = ruin_document_element(Page, Id.c_str(), Id.size());
            RuinLumina::Check(Node != RUIN_NO_NODE, Id.c_str());
            return Node;
        }
    }

    // Here, as the panel's class is only named in the header.
    COrrery::COrrery() = default;
    COrrery::~COrrery() = default;

    bool COrrery::ShouldCreate()
    {
        // Wickfall is another place.
        return Global::GShaderCompiler != nullptr && !Global::GCommandLine->Has("wickfall");
    }

    void COrrery::OnWorldReady()
    {
        if (!GetWorld()->IsGameWorld())
        {
            return;
        }
        BuildRoom();
        BuildOrrery();
        OpenPage();
        MovePlanets();
        MoveCamera(0.0);
    }

    void COrrery::OnUpdate(float DeltaTime)
    {
        if (Page == nullptr)
        {
            return;
        }
        const double Time = GetWorld()->GetTimeSinceWorldCreation();
        Days += DeltaTime * kDaysASecond;
        MovePlanets();
        Flicker(Time);
        MoveCamera(Time);
        ReadMouse();
        UpdatePage(Time);
    }

    void COrrery::OnTeardown()
    {
        if (Page == nullptr)
        {
            return;
        }
        GetWorld()->RemoveRenderCallback(Callback);
        RHI::WaitDeviceIdle();
        Panel->Shutdown();
        Panel.reset();
        ruin_core_free(Core);
        ruin_document_free(Page);
        Core = nullptr;
        Page = nullptr;
    }

    TStrongObjectPtr<CMaterialInstance> COrrery::Surface(const FVector3& Color, float Metallic, float Roughness,
                                                         const FVector3& Glow)
    {
        TStrongObjectPtr<CMaterialInstance> Out = CMaterialInstance::CreateDynamic(Parent);
        Out->SetVectorValue("Color", FVector4(Color, 1.0f));
        Out->SetVectorValue("Glow", FVector4(Glow, 0.0f));
        Out->SetScalarValue("Metallic", Metallic);
        Out->SetScalarValue("Roughness", Roughness);
        return Out;
    }

    ECS::FEntity COrrery::Mesh(const char* Name, CStaticMesh* Shape, const FVector3& Place, const FVector3& Size,
                               CMaterialInterface* Material, const FQuat& Turn)
    {
        FTransform At(Place, FVector3(0.0f), Size);
        At.SetRotation(Turn);
        const ECS::FEntity Entity = GetWorld()->ConstructEntity(Name, At);
        SStaticMeshComponent& Component = GetWorld()->EmplaceComponent<SStaticMeshComponent>(Entity);
        Component.SetStaticMesh(Shape);
        Component.SetMaterialAtSlot(Material, 0);
        return Entity;
    }

    void COrrery::BuildRoom()
    {
        const SMaterialParameter Parameters[] = {
            Parameter("Color", EMaterialParameterType::Vector, 0),
            Parameter("Glow", EMaterialParameterType::Vector, 1),
            Parameter("Metallic", EMaterialParameterType::Scalar, 0),
            Parameter("Roughness", EMaterialParameterType::Scalar, 1),
        };
        Parent = CMaterial::CreateBuiltinMaterial("Orrery",
            "\tFMaterialPixelInputs Material = DefaultMaterialInputs();\n"
            "\tMaterial.Diffuse   = GetMaterialVec4(MaterialIndex, 0).rgb;\n"
            "\tMaterial.Emissive  = GetMaterialVec4(MaterialIndex, 1).rgb;\n"
            "\tMaterial.Metallic  = GetMaterialScalar(MaterialIndex, 0);\n"
            "\tMaterial.Roughness = GetMaterialScalar(MaterialIndex, 1);\n",
            Parameters);

        CWorld* World = GetWorld();
        SEnvironmentComponent& Sky = World->EmplaceComponent<SEnvironmentComponent>(World->ConstructEntity("Night"));
        Sky.SkyMode = ESkyMode::Gradient;
        Sky.ZenithColor = FVector3(0.010f, 0.016f, 0.034f);
        Sky.HorizonColor = FVector3(0.020f, 0.024f, 0.040f);
        Sky.GroundColor = FVector3(0.004f);
        Sky.SunIntensity = 0.0f;
        World->EmplaceComponent<SSkyLightComponent>(World->ConstructEntity("Night's light")).Intensity = 0.6f;

        SDirectionalLightComponent& Moon = World->EmplaceComponent<SDirectionalLightComponent>(World->ConstructEntity("Moon"));
        Moon.Color = FVector3(0.45f, 0.62f, 1.0f);
        Moon.Direction = FVector3(0.35f, 0.85f, 0.55f);
        Moon.Intensity = 0.10f;

        CStaticMesh* Cube = CPrimitiveManager::Get().CubeMesh.Get();
        CStaticMesh* Cylinder = CPrimitiveManager::Get().CylinderMesh.Get();
        const auto Boards = Surface(FVector3(0.100f, 0.068f, 0.050f), 0.0f, 0.38f);
        const auto Plaster = Surface(FVector3(0.150f, 0.260f, 0.290f), 0.0f, 0.70f);
        const auto Brass = Surface(kBrass, 1.0f, 0.30f);

        // Boards with two rings of brass let into them. Each disc is a little higher than the wider one under it.
        const float Rings[] = { 14.0f, 5.60f, 5.48f, 2.30f, 2.22f };
        for (int I = 0; I < 5; ++I)
        {
            Mesh("Floor", Cylinder, FVector3(0.0f, -0.1f + 0.002f * float(I), 0.0f), FVector3(Rings[I], 0.2f, Rings[I]),
                 I % 2 == 0 ? Boards.Get() : Brass.Get());
        }

        // Tall slabs around it, with a fin of brass between each two.
        constexpr int Slabs = 28;
        for (int I = 0; I < Slabs; ++I)
        {
            const double Angle = kTurn * I / Slabs;
            const double Between = kTurn * (I + 0.5) / Slabs;
            const FVector3 Out(float(std::sin(Angle)), 0.0f, float(std::cos(Angle)));
            const FVector3 Beside(float(std::sin(Between)), 0.0f, float(std::cos(Between)));
            Mesh("Slab", Cube, Out * 5.6f + kUp * 2.6f, FVector3(1.27f, 5.2f, 0.16f), Plaster.Get(), Around(Angle, kUp));
            Mesh("Fin", Cube, Beside * 5.5f + kUp * 2.6f, FVector3(0.035f, 5.2f, 0.10f), Brass.Get(), Around(Between, kUp));
        }
    }

    void COrrery::BuildOrrery()
    {
        CWorld* World = GetWorld();
        CStaticMesh* Sphere = CPrimitiveManager::Get().SphereMesh.Get();
        CStaticMesh* Cylinder = CPrimitiveManager::Get().CylinderMesh.Get();
        const auto Brass = Surface(kBrass, 1.0f, 0.22f);
        const auto Dark = Surface(FVector3(0.045f, 0.030f, 0.026f), 0.0f, 0.30f);
        auto Disc = [&](float Y, float Width, float Height, CMaterialInterface* Material)
        {
            Mesh("Stand", Cylinder, FVector3(0.0f, Y + Height * 0.5f, 0.0f), FVector3(Width, Height, Width), Material);
        };
        Disc(0.0f, 0.96f, 0.05f, Brass.Get());
        Disc(0.05f, 0.88f, 0.08f, Dark.Get());
        Disc(0.13f, 0.62f, 0.40f, Dark.Get());
        Disc(0.53f, 0.72f, 0.025f, Brass.Get());
        Disc(0.555f, 0.66f, 0.05f, Dark.Get());
        Disc(0.60f, 0.045f, kSunY - 0.62f, Brass.Get());

        // The sun is a lamp, whose light the planets stand in: their shadows go around the room.
        const auto Lamp = Surface(FVector3(1.0f, 0.75f, 0.4f), 0.0f, 0.6f, FVector3(9.0f, 5.2f, 2.1f));
        const ECS::FEntity Sun = Mesh("Sun", Sphere, FVector3(0.0f, kSunY, 0.0f), FVector3(0.24f), Lamp.Get());
        World->GetComponent<SStaticMeshComponent>(Sun).bCastShadow = false;
        Sunlight = World->ConstructEntity("Sunlight", FTransform(FVector3(0.0f, kSunY, 0.0f)));
        SPointLightComponent& Light = World->EmplaceComponent<SPointLightComponent>(Sunlight);
        Light.LightColor = FVector3(1.0f, 0.78f, 0.54f);
        Light.Intensity = kSunlight;
        Light.Attenuation = 16.0f;
        Light.bCastShadows = true;

        // The page is bright too, and lights the backs of things.
        PageLight = World->ConstructEntity("Page's light", FTransform(kPanelPlace));
        SAreaLightComponent& Glow = World->EmplaceComponent<SAreaLightComponent>(PageLight);
        Glow.LightColor = FVector3(1.0f, 0.80f, 0.55f);
        Glow.Intensity = kPageLight;
        Glow.Width = kPanelWidth * 0.8f;
        Glow.Height = 1.4f;
        Glow.Attenuation = 5.0f;

        Planets.Reset();
        Planets.Add(FPlanet{ "Ember", "ember", 41.0, 0.36f, 0.045f, 0.0f, 0.10, FVector3(1.00f, 0.20f, 0.08f) });
        Planets.Add(FPlanet{ "Tamsin", "tamsin", 97.0, 0.54f, 0.062f, 0.0f, 0.47, FVector3(1.00f, 0.64f, 0.20f) });
        Planets.Add(FPlanet{ "Oriel", "oriel", 188.0, 0.75f, 0.072f, 0.0f, 0.09, FVector3(0.21f, 0.66f, 0.54f) });
        Planets.Add(FPlanet{ "Bract", "bract", 402.0, 0.99f, 0.088f, 0.0f, 0.34, FVector3(0.27f, 0.43f, 1.00f) });
        Planets.Add(FPlanet{ "Low Marrow", "marrow", 911.0, 1.25f, 0.110f, 0.0f, 0.08, FVector3(0.68f, 0.32f, 1.00f) });

        for (int32 I = 0; I < Planets.Num(); ++I)
        {
            FPlanet& P = Planets[I];
            P.ArmY = kColumnBase + 0.034f * float(Planets.Num() - I);
            Disc(P.ArmY - 0.011f, 0.13f + 0.05f * float(I), 0.022f, Brass.Get());
            P.StemSurface = Surface(kBrass, 1.0f, 0.22f);
            P.Ball = Mesh(P.Name, Sphere, FVector3(0.0f), FVector3(P.Radius * 2.0f), Surface(P.Color, 0.0f, 0.45f).Get());
            P.Arm = Mesh("Arm", Cylinder, FVector3(0.0f), FVector3(0.014f, P.Orbit, 0.014f), P.StemSurface.Get());
            P.Stem = Mesh("Stem", Cylinder, FVector3(0.0f), FVector3(0.010f, kSunY - P.ArmY, 0.010f), P.StemSurface.Get());
            P.Ring = I == 2 ? Mesh("Ring", Cylinder, FVector3(0.0f), FVector3(0.30f, 0.004f, 0.30f), Brass.Get())
                            : ECS::NullEntity;
        }
    }

    void COrrery::OpenPage()
    {
        using namespace RuinLumina;

        // The page and the shaders are read from the sources, so that an edit shows on the next start.
        const std::string Project(Global::GEngine->GetProjectPath().GetData(), size_t(Global::GEngine->GetProjectPath().Len()));
        const std::string Html = Project + "/Source/almanac.html";
        Page = ruin_document_open(Html.c_str(), Html.size());
        Check(Page != nullptr, "open almanac.html");
        CheckStatus(ruin_document_set_in_world(Page, true), "say that the page is in a world");
        const RuinStr Problems = ruin_document_diagnostics(Page);
        if (Problems.len != 0)
        {
            LOG_WARN("almanac.html:\n{}", Problems.ptr);
        }
        Core = ruin_core_new(4096);

        Panel = std::make_unique<FRuinWorldPanel>();
        Check(Panel->Compile(ReadText(Project + "/../Source/RuinPaint.slang"), ReadText(Project + "/../Source/RuinWorld.slang")),
              "compile Ruin's shaders");

        DayText = Element(Page, "day");
        SaysText = Element(Page, "says");
        for (FPlanet& P : Planets)
        {
            const std::string Id = P.Id;
            P.Button = Element(Page, Id);
            P.Hand = Element(Page, "arm-" + Id);
            P.Bar = Element(Page, "year-" + Id);
        }
        Callback = GetWorld()->AddRenderCallback(ERenderStage::AfterTranslucency,
                                                 [this](FRenderContext& Context) { DrawPage(Context); }, "Ruin");
    }

    void COrrery::MovePlanets()
    {
        CWorld* World = GetWorld();
        for (const FPlanet& P : Planets)
        {
            const double Angle = (P.Start + Days / P.Year) * kTurn;
            // From the page's reader's right, which is -x, around by where they stand.
            const FVector3 Along(-float(std::cos(Angle)), 0.0f, float(std::sin(Angle)));
            const FQuat Turn = Around(Angle + kTurn * 0.5, kUp);
            const FVector3 Ball = Along * P.Orbit + kUp * kSunY;
            World->SetEntityLocationAndRotation(P.Ball, Ball, Turn);
            World->SetEntityLocationAndRotation(P.Arm, Along * (P.Orbit * 0.5f) + kUp * P.ArmY,
                                                Turn * Around(kTurn * 0.25, FVector3(0.0f, 0.0f, 1.0f)));
            World->SetEntityLocationAndRotation(P.Stem, Along * P.Orbit + kUp * ((P.ArmY + kSunY) * 0.5f), kUpright);
            if (P.Ring != ECS::NullEntity)
            {
                World->SetEntityLocationAndRotation(P.Ring, Ball, Around(0.42, FVector3(0.0f, 0.0f, 1.0f)));
            }
        }
    }

    // A small sun burns a little unevenly. This is also what keeps the room lit: Lumina sends a light to the GPU when it
    // changes, but drops what a frame with nothing to draw yet was to send, as the first ones are while the materials
    // compile. A light that never changes can stay dark for good.
    void COrrery::Flicker(double Time)
    {
        const float Burn = 1.0f + 0.02f * float(std::sin(Time * 7.3) + std::sin(Time * 11.9));
        GetWorld()->GetComponent<SPointLightComponent>(Sunlight).Intensity = kSunlight * Burn;
        GetWorld()->GetComponent<SAreaLightComponent>(PageLight).Intensity = kPageLight * Burn;
    }

    void COrrery::MoveCamera(double Time)
    {
        const float Side = float(std::sin(Time * 0.21 + 2.2));
        const FVector3 From(Side * 0.95f, 1.80f + 0.10f * float(std::cos(Time * 0.17)), 2.75f - 0.25f * Side * Side);
        FTransform At(From);
        At.SetRotation(Math::FindLookAtRotation(FVector3(Side * 0.10f, 1.14f, -0.6f), From));
        if (Camera == ECS::NullEntity)
        {
            Camera = GetWorld()->ConstructEntity("Camera", At);
            SCameraComponent& Lens = GetWorld()->EmplaceComponent<SCameraComponent>(Camera);
            Lens.SetFOV(46.0f);
            Lens.PostProcess.ExposureCompensation = 0.0f;
            Lens.PostProcess.BloomIntensity = 0.06f;
            GetWorld()->GetCamera()->SetActiveCamera(Camera);
        }
        GetWorld()->SetEntityTransform(Camera, At);
    }

    // The mouse points at the page where it meets it in the room, however the page bends.
    void COrrery::ReadMouse()
    {
        CInputSubsystem* Input = GetWorld()->GetInput();
        const SWorldRay Ray = GetWorld()->GetCamera()->ScreenToWorldRay(Input->GetMousePosition());
        const RuinWorldPanel At = { { kPageWidth, kPageHeight }, kPanelWidth, Curve };
        float Point[2];
        if (!RuinLumina::PanelPoint(FTransform(kPanelPlace).GetMatrix(), At, Ray, Point))
        {
            if (bOverPage)
            {
                ruin_document_pointer_leave(Page);
                bOverPage = false;
            }
            return;
        }
        bOverPage = true;
        ruin_document_pointer_move(Page, Point[0], Point[1]);
        if (Input->WasMouseButtonPressed(EMouseKey::ButtonLeft))
        {
            ruin_document_pointer_down(Page, Point[0], Point[1], RUIN_BUTTON_PRIMARY);
        }
        if (Input->WasMouseButtonReleased(EMouseKey::ButtonLeft))
        {
            const RuinResponse Did = ruin_document_pointer_up(Page, Point[0], Point[1], RUIN_BUTTON_PRIMARY);
            for (int32 I = 0; I < Planets.Num(); ++I)
            {
                if (Did.outcome == RUIN_OUTCOME_ACTIVATED && Did.node == Planets[I].Button)
                {
                    Kept = Kept == I ? -1 : I;
                }
            }
        }
    }

    void COrrery::UpdatePage(double Time)
    {
        using namespace RuinLumina;

        char Text[128];
        std::snprintf(Text, sizeof(Text), "%.1f", Days);
        SetText(Page, DayText, Text);

        int32 Crossing = -1;
        double Next = 1e9;
        int32 NextOne = 0;
        for (int32 I = 0; I < Planets.Num(); ++I)
        {
            FPlanet& P = Planets[I];
            const double Years = P.Start + Days / P.Year;
            const double Part = Years - std::floor(Years);
            std::snprintf(Text, sizeof(Text), "--at: %.2fdeg", Part * 360.0);
            SetStyle(Page, P.Hand, Text);
            std::snprintf(Text, sizeof(Text), "width: %.2f%%", Part * 100.0);
            SetStyle(Page, P.Bar, Text);

            // A quarter of a turn around, it's between the sun and the page's reader.
            const bool bCrosses = std::abs(Part - 0.25) < kCrossing;
            CheckStatus(ruin_document_set_class(Page, P.Button, "now", RUIN_NUL, bCrosses), "mark a planet");
            CheckStatus(ruin_document_set_class(Page, P.Button, "kept", RUIN_NUL, I == Kept), "keep a planet");
            P.StemSurface->SetVectorValue("Glow", I == Kept ? FVector4(P.Color * 2.5f, 0.0f) : FVector4(0.0f));
            const double Wait = (Part < 0.25 ? 0.25 - Part : 1.25 - Part) * P.Year;
            if (bCrosses && Crossing < 0)
            {
                Crossing = I;
            }
            if (Kept < 0 ? Wait < Next : I == Kept)
            {
                Next = Wait;
                NextOne = I;
            }
        }
        if (Crossing >= 0 && (Kept < 0 || Kept == Crossing))
        {
            std::snprintf(Text, sizeof(Text), "%s crosses the sun", Planets[Crossing].Name);
        }
        else
        {
            std::snprintf(Text, sizeof(Text), "%s crosses the sun in %.0f %s", Planets[NextOne].Name, std::ceil(Next),
                          std::ceil(Next) == 1.0 ? "day" : "days");
        }
        SetText(Page, SaysText, Text);

        CheckStatus(ruin_document_set_time(Page, Time), "set the time");
        ruin_document_update(Page, uint32(kPageWidth), uint32(kPageHeight), 1.0f);
        CheckStatus(ruin_core_update(Core, Page), "read the page");
        ruin_document_curve(Page, &Curve);
    }

    void COrrery::DrawPage(FRenderContext& Context)
    {
        FTransform Place(kPanelPlace);
        RuinWorldView View = RuinLumina::PanelView(Context, Place.GetMatrix(), kPanelWidth, kPageWidth, kPageHeight);
        View.curve = Curve;
        View.brightness = 1.4f;
        Panel->DrawInWorld(Context, Core, Page, View);
    }
}
