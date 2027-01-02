// The place Wickfall is played in, out of Lumina's own shapes and lights: a fire in a ring of standing stones, in a wood
// at night. Nothing of Ruin's is in here.

#include "Wickfall.h"

#include "Assets/AssetTypes/Material/Material.h"
#include "Assets/AssetTypes/Mesh/StaticMesh/StaticMesh.h"
#include "Core/Math/Random.h"
#include "Renderer/MaterialTypes.h"
#include "Tools/PrimitiveManager/PrimitiveManager.h"
#include "World/Entity/Components/CameraComponent.h"
#include "World/Entity/Components/EnvironmentComponent.h"
#include "World/Entity/Components/ExponentialHeightFogComponent.h"
#include "World/Entity/Components/LightComponent.h"
#include "World/Entity/Components/SkyLightComponent.h"
#include "World/Entity/Components/StaticMeshComponent.h"
#include "World/Subsystems/CameraSubsystem.h"
#include "World/World.h"

#include <algorithm>
#include <cmath>

namespace Lumina
{
    namespace
    {
        constexpr float kCircle = 6.2831853f;
        constexpr float kFirelight = 26.0f;
        const FVector3 kAside(1.0f, 0.0f, 0.0f);
        const FVector3 kUpward(0.0f, 1.0f, 0.0f);
        const FVector3 kAhead(0.0f, 0.0f, 1.0f);
        const FQuat kUnturned(1.0f, 0.0f, 0.0f, 0.0f);
        // Where things wait that aren't there.
        const FVector3 kAwayFromHere(0.0f, -60.0f, 0.0f);

        const FVector3 kWarm(1.0f, 0.56f, 0.22f);
        const FVector3 kCold(0.42f, 0.78f, 1.0f);

        // The parts of the gun: to the right, up and ahead of the eye, and their sizes.
        struct FPart
        {
            FVector3 At;
            FVector3 Size;
            bool     bBarrel;
        };
        const FPart kGun[] = {
            { FVector3(0.17f, -0.135f, 0.50f), FVector3(0.050f, 0.26f, 0.050f), true },
            { FVector3(0.17f, -0.135f, 0.62f), FVector3(0.064f, 0.03f, 0.064f), true },
            { FVector3(0.17f, -0.142f, 0.37f), FVector3(0.040f, 0.07f, 0.10f), false },
            { FVector3(0.17f, -0.205f, 0.34f), FVector3(0.034f, 0.12f, 0.05f), false },
        };

        SMaterialParameter MaterialValue(const char* Name, EMaterialParameterType Type, uint16 Index)
        {
            SMaterialParameter Out;
            Out.ParameterName = Name;
            Out.Type = Type;
            Out.Index = Index;
            return Out;
        }

        FVector3 Around(float Turns, float Away)
        {
            return FVector3(std::sin(Turns * kCircle), 0.0f, std::cos(Turns * kCircle)) * Away;
        }

        // The rotation that stands a shape's height along a direction.
        FQuat Along(const FVector3& Direction)
        {
            const FVector3 Axis = Math::Cross(kUpward, Direction);
            const float Length = Math::Length(Axis);
            if (Length < 0.0001f)
            {
                return kUnturned;
            }
            return Math::AngleAxis(std::atan2(Length, Math::Dot(kUpward, Direction)), Axis / Length);
        }

        FQuat Looking(float Yaw, float Pitch)
        {
            return Math::AngleAxis(Yaw / 57.29578f, kUpward) * Math::AngleAxis(-Pitch / 57.29578f, kAside);
        }
    }

    TStrongObjectPtr<CMaterialInstance> CWickfall::Surface(const FVector3& Color, float Metallic, float Roughness,
                                                           const FVector3& Light)
    {
        TStrongObjectPtr<CMaterialInstance> Out = CMaterialInstance::CreateDynamic(Parent);
        Out->SetVectorValue("Color", FVector4(Color, 1.0f));
        Out->SetVectorValue("Light", FVector4(Light, 0.0f));
        Out->SetScalarValue("Metallic", Metallic);
        Out->SetScalarValue("Roughness", Roughness);
        return Out;
    }

    ECS::FEntity CWickfall::Mesh(const char* Name, CStaticMesh* Shape, const FVector3& Place, const FVector3& Size,
                                 CMaterialInterface* Material, const FQuat& Turn, bool bShadow)
    {
        FTransform At(Place, FVector3(0.0f), Size);
        At.SetRotation(Turn);
        const ECS::FEntity Entity = GetWorld()->ConstructEntity(Name, At);
        SStaticMeshComponent& Component = GetWorld()->EmplaceComponent<SStaticMeshComponent>(Entity);
        Component.SetStaticMesh(Shape);
        Component.SetMaterialAtSlot(Material, 0);
        Component.bCastShadow = bShadow;
        return Entity;
    }

    ECS::FEntity CWickfall::Light(const char* Name, const FVector3& Place, const FVector3& Color, float Reach, bool bShadows)
    {
        const ECS::FEntity Entity = GetWorld()->ConstructEntity(Name, FTransform(Place));
        SPointLightComponent& Lamp = GetWorld()->EmplaceComponent<SPointLightComponent>(Entity);
        Lamp.LightColor = Color;
        Lamp.Intensity = 0.0f;
        Lamp.Attenuation = Reach;
        Lamp.bCastShadows = bShadows;
        return Entity;
    }

    void CWickfall::BuildPlace()
    {
        const SMaterialParameter Parameters[] = {
            MaterialValue("Color", EMaterialParameterType::Vector, 0),
            MaterialValue("Light", EMaterialParameterType::Vector, 1),
            MaterialValue("Metallic", EMaterialParameterType::Scalar, 0),
            MaterialValue("Roughness", EMaterialParameterType::Scalar, 1),
        };
        Parent = CMaterial::CreateBuiltinMaterial("Wickfall",
            "\tFMaterialPixelInputs Material = DefaultMaterialInputs();\n"
            "\tMaterial.Diffuse   = GetMaterialVec4(MaterialIndex, 0).rgb;\n"
            "\tMaterial.Emissive  = GetMaterialVec4(MaterialIndex, 1).rgb;\n"
            "\tMaterial.Metallic  = GetMaterialScalar(MaterialIndex, 0);\n"
            "\tMaterial.Roughness = GetMaterialScalar(MaterialIndex, 1);\n",
            Parameters);

        CWorld* World = GetWorld();
        CStaticMesh* Cube = CPrimitiveManager::Get().CubeMesh.Get();
        CStaticMesh* Sphere = CPrimitiveManager::Get().SphereMesh.Get();
        CStaticMesh* Cylinder = CPrimitiveManager::Get().CylinderMesh.Get();
        CStaticMesh* Cone = CPrimitiveManager::Get().ConeMesh.Get();
        // The same wood each time.
        FRandomStream Chance(20);

        //~ The night, its mist and the moon.
        Sky = World->ConstructEntity("Night");
        SEnvironmentComponent& Air = World->EmplaceComponent<SEnvironmentComponent>(Sky);
        Air.SkyMode = ESkyMode::Gradient;
        Air.ZenithColor = FVector3(0.006f, 0.011f, 0.026f);
        Air.HorizonColor = FVector3(0.030f, 0.046f, 0.078f);
        Air.GroundColor = FVector3(0.004f, 0.006f, 0.010f);
        Air.SunIntensity = 0.0f;
        World->EmplaceComponent<SSkyLightComponent>(World->ConstructEntity("Night's light")).Intensity = 2.6f;
        SExponentialHeightFogComponent& Mist = World->EmplaceComponent<SExponentialHeightFogComponent>(World->ConstructEntity("Mist"));
        Mist.FogVisibilityDistance = 110.0f;
        Mist.FogHeightFalloff = 0.22f;
        Mist.FogMaxOpacity = 0.92f;
        Mist.FogInscatteringColor = FVector3(0.030f, 0.050f, 0.085f);
        Mist.DirectionalInscatteringColor = FVector3(0.10f, 0.15f, 0.24f);
        Mist.VolumetricMaxDistance = 60.0f;
        SDirectionalLightComponent& Moon = World->EmplaceComponent<SDirectionalLightComponent>(World->ConstructEntity("Moon"));
        Moon.Color = FVector3(0.50f, 0.68f, 1.0f);
        Moon.Direction = FVector3(-0.80f, 0.55f, -0.25f);
        Moon.Intensity = 1.7f;

        //~ The ground, and the wood on it.
        const auto Earth = Surface(FVector3(0.085f, 0.100f, 0.080f), 0.0f, 0.95f);
        const auto Path = Surface(FVector3(0.120f, 0.108f, 0.090f), 0.0f, 0.90f);
        const auto Stone = Surface(FVector3(0.200f, 0.205f, 0.215f), 0.0f, 0.82f);
        const auto Needles = Surface(FVector3(0.040f, 0.075f, 0.066f), 0.0f, 0.95f);
        const auto Bark = Surface(FVector3(0.045f, 0.034f, 0.026f), 0.0f, 0.95f);
        const auto Iron = Surface(FVector3(0.060f, 0.056f, 0.054f), 0.9f, 0.45f);
        Mesh("Ground", Cylinder, FVector3(0.0f, -0.5f, 0.0f), FVector3(160.0f, 1.0f, 160.0f), Earth.Get());
        Mesh("Floor", Cylinder, FVector3(0.0f, -0.48f, 0.0f), FVector3(17.6f, 1.0f, 17.6f), Path.Get());
        for (int32 I = 0; I < 90; ++I)
        {
            const FVector3 At = Around((float(I) + Chance.RandRange(-0.4f, 0.4f)) / 90.0f * 3.0f, Chance.RandRange(16.0f, 46.0f));
            const float Tall = Chance.RandRange(6.0f, 12.0f);
            Mesh("Trunk", Cylinder, At + kUpward * (Tall * 0.15f), FVector3(0.32f, Tall * 0.3f, 0.32f), Bark.Get());
            for (int32 Tier = 0; Tier < 3; ++Tier)
            {
                const float Wide = Tall * (0.42f - 0.10f * float(Tier));
                Mesh("Needles", Cone, At + kUpward * (Tall * (0.34f + 0.22f * float(Tier))), FVector3(Wide, Tall * 0.40f, Wide), Needles.Get());
            }
        }

        //~ The ring of stones, some with another across two of them.
        constexpr int32 Stones = 12;
        for (int32 I = 0; I < Stones; ++I)
        {
            const float At = (float(I) + 0.5f) / float(Stones);
            const float Tall = Chance.RandRange(2.9f, 3.5f);
            const bool bLintel = I % 4 == 0;
            const float Lean = bLintel || I % 4 == 1 ? 0.0f : Chance.RandRange(-0.09f, 0.09f);
            const FQuat Turn = Math::AngleAxis(At * kCircle, kUpward) * Math::AngleAxis(Lean, kAhead);
            const float High = bLintel || I % 4 == 1 ? 3.3f : Tall;
            Mesh("Stone", Cube, Around(At, 8.6f) + kUpward * (High * 0.5f - 0.1f),
                 FVector3(Chance.RandRange(0.95f, 1.25f), High, Chance.RandRange(0.55f, 0.75f)), Stone.Get(), Turn);
            if (bLintel)
            {
                const float Middle = At + 0.5f / float(Stones);
                Mesh("Lintel", Cube, Around(Middle, 8.3f) + kUpward * 3.45f, FVector3(5.6f, 0.55f, 0.80f), Stone.Get(),
                     Math::AngleAxis(Middle * kCircle, kUpward));
            }
        }
        for (int32 I = 0; I < 26; ++I)
        {
            const float Wide = Chance.RandRange(0.12f, 0.5f);
            Mesh("Rock", Sphere, Around(Chance.RandRange(0.0f, 1.0f), Chance.RandRange(6.8f, 15.0f)) + kUpward * (Wide * 0.1f),
                 FVector3(Wide * 1.3f, Wide * 0.7f, Wide), Stone.Get(), Math::AngleAxis(Chance.RandRange(0.0f, 6.0f), kUpward));
        }

        //~ The fire, in an iron bowl on a stone foot.
        const float Steps[][3] = { { 0.0f, 2.3f, 0.16f }, { 0.16f, 1.7f, 0.16f }, { 0.32f, 0.72f, 0.52f } };
        for (const auto& [Bottom, Wide, High] : Steps)
        {
            Mesh("Foot", Cylinder, kUpward * (Bottom + High * 0.5f), FVector3(Wide, High, Wide), Stone.Get());
        }
        Mesh("Bowl", Cylinder, kUpward * 0.95f, FVector3(1.12f, 0.22f, 1.12f), Iron.Get(), kUnturned, false);
        Mesh("Rim", Cylinder, kUpward * 1.05f, FVector3(1.24f, 0.05f, 1.24f), Iron.Get(), kUnturned, false);
        const auto Coals = Surface(FVector3(0.10f, 0.03f, 0.01f), 0.0f, 0.9f, FVector3(3.2f, 0.75f, 0.12f));
        Mesh("Coals", Cylinder, kUpward * 1.065f, FVector3(1.02f, 0.05f, 1.02f), Coals.Get(), kUnturned, false);
        for (int32 I = 0; I < 5; ++I)
        {
            const FVector3 At = Around(float(I) / 5.0f + 0.07f, 0.22f) + kUpward * 1.18f;
            Mesh("Log", Cylinder, At, FVector3(0.11f, 0.62f, 0.11f), Bark.Get(),
                 Along(Math::Normalize(kUpward * 0.8f - Around(float(I) / 5.0f + 0.07f, 1.0f))), false);
        }
        const auto Flame = Surface(FVector3(1.0f, 0.5f, 0.1f), 0.0f, 1.0f, FVector3(9.0f, 3.1f, 0.55f));
        const auto Core = Surface(FVector3(1.0f, 0.8f, 0.4f), 0.0f, 1.0f, FVector3(17.0f, 9.5f, 3.0f));
        for (int32 I = 0; I < 5; ++I)
        {
            Flames[I] = Mesh("Flame", Cone, kFire, FVector3(0.3f), I == 0 ? Core.Get() : Flame.Get(), kUnturned, false);
        }
        FireLight = Light("Firelight", kFire + kUpward * 0.55f, kWarm, 22.0f, true);

        //~ What moves: the wisps, their sparks, and what the gun sends.
        const auto Wisp = Surface(kCold, 0.0f, 1.0f, FVector3(0.75f, 2.7f, 5.2f));
        const auto Wake = Surface(kCold, 0.0f, 1.0f, FVector3(0.22f, 0.9f, 2.0f));
        for (int32 I = 0; I < 9; ++I)
        {
            FWisp One;
            One.Body = Mesh("Wisp", Sphere, kAwayFromHere, FVector3(0.4f), Wisp.Get(), kUnturned, false);
            for (ECS::FEntity& Trail : One.Trail)
            {
                Trail = Mesh("Wake", Sphere, kAwayFromHere, FVector3(0.2f), Wake.Get(), kUnturned, false);
            }
            One.Light = Light("Wisp's light", kAwayFromHere, kCold, 6.0f, false);
            Flock.Add(One);
        }
        const auto Ember = Surface(kWarm, 0.0f, 1.0f, FVector3(12.0f, 4.2f, 0.8f));
        for (int32 Kind = 0; Kind < 2; ++Kind)
        {
            for (int32 I = 0; I < 56; ++I)
            {
                FSpark One;
                One.Body = Mesh("Spark", Sphere, kAwayFromHere, FVector3(0.03f), Kind == 0 ? Ember.Get() : Wisp.Get(), kUnturned, false);
                Sparks[Kind].Add(One);
            }
        }
        const auto Bright = Surface(kWarm, 0.0f, 1.0f, FVector3(26.0f, 12.0f, 4.0f));
        for (int32 I = 0; I < 4; ++I)
        {
            FFlare One;
            One.Body = Mesh("Flare", Sphere, kAwayFromHere, FVector3(0.05f, 0.9f, 0.05f), Bright.Get(), kUnturned, false);
            Flares.Add(One);
        }

        //~ The eye, and the gun in front of it.
        const auto Grip = Surface(FVector3(0.170f, 0.085f, 0.045f), 0.0f, 0.55f, FVector3(0.010f, 0.006f, 0.004f));
        const auto Brass = Surface(FVector3(0.80f, 0.52f, 0.24f), 1.0f, 0.34f);
        for (int32 I = 0; I < 4; ++I)
        {
            Gun[I] = Mesh("Gun", kGun[I].bBarrel ? Cylinder : Cube, kAwayFromHere, kGun[I].Size,
                          I == 1 ? Brass.Get() : I == 3 ? Grip.Get() : Iron.Get(), kUnturned, false);
        }
        GunLight = Light("Flash", kAwayFromHere, kWarm, 9.0f, false);
        Camera = World->ConstructEntity("Camera");
        SCameraComponent& Lens = World->EmplaceComponent<SCameraComponent>(Camera);
        Lens.PostProcess.VignetteIntensity = 0.25f;
        World->GetCamera()->SetActiveCamera(Camera);
    }

    void CWickfall::Burst(const FVector3& Place, bool bCold, int32 Count, float Speed)
    {
        const int32 Kind = bCold ? 1 : 0;
        for (int32 I = 0; I < Count; ++I)
        {
            FSpark& One = Sparks[Kind][NextSpark[Kind]];
            NextSpark[Kind] = (NextSpark[Kind] + 1) % Sparks[Kind].Num();
            const FVector3 Way(Math::RandRange(-1.0f, 1.0f), Math::RandRange(bCold ? -0.7f : 0.3f, 1.0f), Math::RandRange(-1.0f, 1.0f));
            One.Place = Place;
            One.Going = Way * (Speed * Math::RandRange(0.4f, 1.0f));
            One.Life = Math::RandRange(0.45f, 1.0f);
            One.Left = One.Life;
            One.Falls = bCold ? 3.0f : 1.5f;
            One.Size = Math::RandRange(0.03f, 0.07f);
        }
    }

    // Every light changes each frame, if only a little: Lumina sends one to the GPU when it changes, but drops what the
    // first frames were to send, as materials still compile then. One that never changes can stay dark for good.
    void CWickfall::MovePlace(float DeltaTime)
    {
        CWorld* World = GetWorld();
        const float Strong = std::clamp(Burning / 100.0f, 0.0f, 1.0f);
        const float Flicker = 1.0f + 0.07f * float(std::sin(Seconds * 11.3f) * std::sin(Seconds * 7.1f)) + 0.04f * float(std::sin(Seconds * 23.0f));
        World->GetComponent<SPointLightComponent>(FireLight).Intensity = kFirelight * (0.12f + 0.88f * Strong) * Flicker;
        for (int32 I = 0; I < 5; ++I)
        {
            const float Beat = float(std::sin(Seconds * (7.0f + float(I) * 1.7f) + float(I) * 2.1f));
            const float Tall = (I == 0 ? 0.75f : 0.55f + 0.10f * float(I % 3)) * (0.25f + Strong) * (1.0f + 0.16f * Beat);
            const float Wide = (I == 0 ? 0.24f : 0.30f) * (0.45f + 0.65f * Strong) * (1.0f - 0.08f * Beat);
            const FVector3 At = I == 0 ? FVector3(0.0f) : Around(float(I) / 4.0f + 0.03f * Beat, 0.20f * (0.5f + 0.5f * Strong));
            FTransform Place(At + kUpward * (1.10f + Tall * 0.5f), FVector3(0.0f), FVector3(Wide, Tall, Wide));
            Place.SetRotation(Math::AngleAxis(0.10f * Beat, kAhead) * Math::AngleAxis(0.10f * float(std::cos(Seconds * 5.0f + float(I))), kAside));
            World->SetEntityTransform(Flames[I], Place);
        }
        UntilEmber -= DeltaTime;
        if (UntilEmber <= 0.0f)
        {
            UntilEmber = 0.11f - 0.07f * Strong;
            FSpark& One = Sparks[0][NextSpark[0]];
            NextSpark[0] = (NextSpark[0] + 1) % Sparks[0].Num();
            One.Place = kFire + Around(Math::RandRange(0.0f, 1.0f), 0.3f);
            One.Going = FVector3(Math::RandRange(-0.35f, 0.35f), Math::RandRange(0.9f, 1.9f), Math::RandRange(-0.35f, 0.35f));
            One.Life = Math::RandRange(0.9f, 2.0f);
            One.Left = One.Life;
            One.Falls = -0.3f;
            One.Size = Math::RandRange(0.012f, 0.030f);
        }

        // The sky pales as morning comes.
        const float Morning = Math::SmoothStep(0.55f, 1.0f, Night);
        SEnvironmentComponent& Air = World->GetComponent<SEnvironmentComponent>(Sky);
        Air.HorizonColor = Math::Lerp(FVector3(0.030f, 0.046f, 0.078f), FVector3(0.34f, 0.20f, 0.16f), Morning);
        Air.ZenithColor = Math::Lerp(FVector3(0.006f, 0.011f, 0.026f), FVector3(0.050f, 0.075f, 0.140f), Morning);

        for (FWisp& Wisp : Flock)
        {
            const bool bHere = Wisp.Health > 0;
            const float Beat = 1.0f + 0.12f * float(std::sin(Seconds * 6.0f + Wisp.Sway));
            FTransform At(bHere ? Wisp.Place : kAwayFromHere, FVector3(0.0f), FVector3(Wisp.Size * Beat));
            World->SetEntityTransform(Wisp.Body, At);
            FVector3 Before = Wisp.Place;
            for (int32 I = 0; I < 3; ++I)
            {
                Wisp.Trailing[I] = Math::Lerp(Wisp.Trailing[I], Before, std::min(DeltaTime * 7.0f, 1.0f));
                Before = Wisp.Trailing[I];
                const float Size = Wisp.Size * (0.62f - 0.17f * float(I));
                World->SetEntityTransform(Wisp.Trail[I], FTransform(bHere ? Before : kAwayFromHere, FVector3(0.0f), FVector3(Size)));
            }
            World->SetEntityLocation(Wisp.Light, bHere ? Wisp.Place : kAwayFromHere);
            World->GetComponent<SPointLightComponent>(Wisp.Light).Intensity = bHere ? 5.0f * Beat * (Wisp.Size + 0.5f) : 0.001f * Beat;
        }

        for (TVector<FSpark>& Kind : Sparks)
        {
            for (FSpark& One : Kind)
            {
                if (One.Left <= 0.0f)
                {
                    continue;
                }
                One.Left -= DeltaTime;
                One.Going = One.Going * (1.0f - 1.2f * DeltaTime) - kUpward * (One.Falls * DeltaTime);
                One.Place = One.Place + One.Going * DeltaTime;
                const float Size = One.Size * std::max(One.Left / One.Life, 0.0f);
                World->SetEntityTransform(One.Body, FTransform(One.Left > 0.0f ? One.Place : kAwayFromHere, FVector3(0.0f), FVector3(Size)));
            }
        }

        for (FFlare& One : Flares)
        {
            if (One.Reach <= 0.0f)
            {
                continue;
            }
            One.Gone += 75.0f * DeltaTime;
            const bool bThere = One.Gone >= One.Reach;
            FTransform At(bThere ? kAwayFromHere : One.From + One.Going * One.Gone, FVector3(0.0f), FVector3(0.05f, 0.9f, 0.05f));
            At.SetRotation(Along(One.Going));
            World->SetEntityTransform(One.Body, At);
            One.Reach = bThere ? 0.0f : One.Reach;
        }
    }

    FVector3 CWickfall::LookingAlong() const
    {
        return Looking(Yaw, Pitch) * kAhead;
    }

    void CWickfall::MoveView()
    {
        CWorld* World = GetWorld();
        const FQuat Turn = Looking(Yaw, Pitch + Kick * 0.7f);
        World->SetEntityLocationAndRotation(Camera, Standing, Turn);

        // The gun is held a little loosely, jumps as it's fired, and goes down to be filled.
        const float Filling = Reloading > 0.0f ? float(std::sin(Reloading * 3.14159f)) : 0.0f;
        const FQuat Tilt = Turn * Math::AngleAxis(-0.22f * Kick + 0.7f * Filling, kAside);
        const FVector3 Hold(0.004f * float(std::sin(Seconds * 1.3f)), 0.004f * float(std::sin(Seconds * 1.9f)) - 0.10f * Filling, -0.05f * Kick);
        for (int32 I = 0; I < 4; ++I)
        {
            const FQuat Lie = kGun[I].bBarrel ? Tilt * Math::AngleAxis(kCircle * 0.25f, kAside) : Tilt;
            World->SetEntityLocationAndRotation(Gun[I], Standing + Tilt * (kGun[I].At + Hold), Lie);
        }
        World->SetEntityLocation(GunLight, Standing + Turn * FVector3(0.17f, -0.05f, 0.95f));
        World->GetComponent<SPointLightComponent>(GunLight).Intensity = 14.0f * Flash + 0.001f * float(std::sin(Seconds * 9.0f) + 1.0f);
    }
}
