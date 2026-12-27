#include "FireflyMeadow.h"

#include "Components/DirectionalLightComponent.h"
#include "Components/ExponentialHeightFogComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/PostProcessComponent.h"
#include "Components/SkyLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMesh.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "MeshDescription.h"
#include "StaticMeshAttributes.h"
#include "UObject/ConstructorHelpers.h"

namespace
{
	UMaterialInterface* Look(const TCHAR* Name)
	{
		return LoadObject<UMaterialInterface>(nullptr, *FString::Printf(TEXT("/Game/Fireflies/%s.%s"), Name, Name));
	}
}

AFireflyMeadow::AFireflyMeadow()
{
	PrimaryActorTick.bCanEverTick = true;
	RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
	static ConstructorHelpers::FObjectFinder<UStaticMesh> Plane(TEXT("/Engine/BasicShapes/Plane.Plane"));
	static ConstructorHelpers::FObjectFinder<UStaticMesh> Sphere(TEXT("/Engine/BasicShapes/Sphere.Sphere"));

	Ground = CreateDefaultSubobject<UStaticMeshComponent>(TEXT("Ground"));
	Ground->SetupAttachment(RootComponent);
	Ground->SetStaticMesh(Plane.Object);
	Ground->SetRelativeScale3D(FVector(300, 300, 1));

	Night = CreateDefaultSubobject<UStaticMeshComponent>(TEXT("Night"));
	Night->SetupAttachment(RootComponent);
	Night->SetStaticMesh(Sphere.Object);
	Night->SetRelativeScale3D(FVector(700));
	Night->SetCastShadow(false);
	Night->SetCollisionEnabled(ECollisionEnabled::NoCollision);

	// Low behind the menu and to the left, where the sky's moon is: it edges the grass.
	MoonLight = CreateDefaultSubobject<UDirectionalLightComponent>(TEXT("MoonLight"));
	MoonLight->SetupAttachment(RootComponent);
	MoonLight->SetRelativeRotation(FRotator(-21, -31, 0));
	MoonLight->SetLightColor(FLinearColor(0.55f, 0.72f, 1));
	MoonLight->SetVolumetricScatteringIntensity(0.7f);
	MoonLight->SetDynamicShadowDistanceMovableLight(2500);

	Sky = CreateDefaultSubobject<USkyLightComponent>(TEXT("Sky"));
	Sky->SetupAttachment(RootComponent);
	Sky->SourceType = SLS_CapturedScene;
	Sky->bLowerHemisphereIsBlack = false;

	Mist = CreateDefaultSubobject<UExponentialHeightFogComponent>(TEXT("Mist"));
	Mist->SetupAttachment(RootComponent);
	Mist->SetFogDensity(0.05f);
	Mist->SetFogHeightFalloff(0.6f);
	Mist->SetFogInscatteringColor(FLinearColor(0.004f, 0.009f, 0.016f));
	Mist->SetFogMaxOpacity(0.85f);
	Mist->SetFogCutoffDistance(15000);
	Mist->SetVolumetricFog(true);
	Mist->SetVolumetricFogDistance(1800);
	Mist->SetVolumetricFogExtinctionScale(1.2f);

	Eye = CreateDefaultSubobject<UPostProcessComponent>(TEXT("Eye"));
	Eye->SetupAttachment(RootComponent);
	Eye->bUnbound = true;
	FPostProcessSettings& Set = Eye->Settings;
	Set.bOverride_AutoExposureMethod = true;
	Set.AutoExposureMethod = AEM_Manual;
	Set.bOverride_AutoExposureApplyPhysicalCameraExposure = true;
	Set.AutoExposureApplyPhysicalCameraExposure = false;
	Set.bOverride_AutoExposureBias = true;
	Set.AutoExposureBias = 0;
	Set.bOverride_BloomIntensity = true;
	Set.BloomIntensity = 0.8f;
	Set.bOverride_BloomThreshold = true;
	Set.BloomThreshold = -1;
	Set.bOverride_VignetteIntensity = true;
	Set.VignetteIntensity = 0.55f;
	Set.bOverride_MotionBlurAmount = true;
	Set.MotionBlurAmount = 0;
}

UStaticMesh* AFireflyMeadow::MakeTuft(int32 Blades, float Height, float Width, float Spread)
{
	FMeshDescription Shape;
	FStaticMeshAttributes Has(Shape);
	Has.Register();
	const TVertexAttributesRef<FVector3f> At = Has.GetVertexPositions();
	const TVertexInstanceAttributesRef<FVector3f> Normal = Has.GetVertexInstanceNormals();
	const TVertexInstanceAttributesRef<FVector2f> Uv = Has.GetVertexInstanceUVs();
	const FPolygonGroupID Group = Shape.CreatePolygonGroup();
	Has.GetPolygonGroupMaterialSlotNames()[Group] = TEXT("Grass");
	const int32 Parts = 5;
	for (int32 Blade = 0; Blade < Blades; ++Blade)
	{
		const float Turn = Dice.FRandRange(0, UE_TWO_PI);
		const FVector Side(FMath::Cos(Turn), FMath::Sin(Turn), 0), Lean(-Side.Y, Side.X, 0);
		const FVector Foot = FVector(Dice.FRandRange(-Spread, Spread), Dice.FRandRange(-Spread, Spread), 0);
		const float Tall = Height * Dice.FRandRange(0.55f, 1.15f), Bend = Tall * Dice.FRandRange(0.1f, 0.7f), Wide = Width * Dice.FRandRange(0.7f, 1.2f);
		const float Shade = Dice.FRand();
		TArray<FVertexInstanceID> Row;
		for (int32 Part = 0; Part <= Parts; ++Part)
		{
			const float T = (float)Part / Parts;
			const FVector Mid = Foot + FVector(0, 0, Tall * (T - 0.18f * T * T)) + Lean * Bend * T * T;
			const FVector Up = (FVector(0, 0, Tall) + Lean * Bend * 2 * T).GetSafeNormal();
			for (const float Hand : { -1.f, 1.f })
			{
				const FVertexID Vertex = Shape.CreateVertex();
				At[Vertex] = FVector3f(Mid + Side * Hand * Wide * 0.5f * FMath::Pow(1 - T, 0.7f));
				const FVertexInstanceID Corner = Shape.CreateVertexInstance(Vertex);
				// Rounded across the blade, so that light slides over it.
				Normal[Corner] = FVector3f((FVector::CrossProduct(Side, Up) + Side * Hand * 0.6f).GetSafeNormal());
				Uv.Set(Corner, 0, FVector2f(Shade, T));
				Row.Add(Corner);
			}
		}
		for (int32 Part = 0; Part < Parts; ++Part)
		{
			const int32 I = Part * 2;
			Shape.CreateTriangle(Group, { Row[I], Row[I + 1], Row[I + 2] });
			Shape.CreateTriangle(Group, { Row[I + 2], Row[I + 1], Row[I + 3] });
		}
	}
	UStaticMesh* Mesh = NewObject<UStaticMesh>(this);
	Mesh->GetStaticMaterials().Add(FStaticMaterial(Grass, TEXT("Grass")));
	UStaticMesh::FBuildMeshDescriptionsParams Build;
	Build.bFastBuild = true;
	Build.bBuildSimpleCollision = false;
	Mesh->BuildFromMeshDescriptions({ &Shape }, Build);
	return Mesh;
}

UInstancedStaticMeshComponent* AFireflyMeadow::Plant(UStaticMesh* Mesh)
{
	UInstancedStaticMeshComponent* Made = NewObject<UInstancedStaticMeshComponent>(this);
	Made->SetStaticMesh(Mesh);
	Made->SetMaterial(0, Grass);
	Made->SetCollisionEnabled(ECollisionEnabled::NoCollision);
	Made->SetupAttachment(RootComponent);
	Made->RegisterComponent();
	return Made;
}

void AFireflyMeadow::BeginPlay()
{
	Super::BeginPlay();
	Grass = UMaterialInstanceDynamic::Create(Look(TEXT("M_Grass")), this);
	Heaven = UMaterialInstanceDynamic::Create(Look(TEXT("M_Night")), this);
	Night->SetMaterial(0, Heaven);
	Floor = UMaterialInstanceDynamic::Create(Look(TEXT("M_Ground")), this);
	Ground->SetMaterial(0, Floor);

	UInstancedStaticMeshComponent* Kinds[] = { Plant(MakeTuft(14, 34, 1.1f, 11)), Plant(MakeTuft(12, 48, 1.3f, 12)), Plant(MakeTuft(9, 30, 1.5f, 10)) };
	TArray<FTransform> Tufts[3];
	for (int32 I = 0; I < 17000; ++I)
	{
		// Thickest near the eye and the menu, and thinner toward the trees.
		const float Far = FMath::Pow(Dice.FRand(), 1.7f);
		const float X = 330 - Far * 2700, Y = Dice.FRandRange(-1.f, 1.f) * (260 + Far * 2100);
		const float Rise = 0.75f + 0.5f * FMath::PerlinNoise2D(FVector2D(X, Y) * 0.006f) + Dice.FRandRange(-0.15f, 0.25f);
		// Lower under the menu, so that nothing stands in front of its last line.
		const float Low = 1 - 0.4f * FMath::Exp(-FMath::Square(Y / 130)) * FMath::Exp(-FMath::Square((X - 110) / 190));
		Tufts[Dice.RandHelper(3)].Add(FTransform(FRotator(0, Dice.FRandRange(0, 360), 0), FVector(X, Y, -1), FVector(1, 1, Rise * Low) * Dice.FRandRange(0.85f, 1.25f)));
	}
	for (int32 I = 0; I < 3; ++I)
	{
		Kinds[I]->AddInstances(Tufts[I], false);
	}
	// Reeds at the sides, taller than the menu's stalks.
	UInstancedStaticMeshComponent* Reeds = Plant(MakeTuft(7, 120, 1.6f, 14));
	TArray<FTransform> Tall;
	for (int32 I = 0; I < 90; ++I)
	{
		const float Side = I % 2 ? 1 : -1;
		Tall.Add(FTransform(FRotator(0, Dice.FRandRange(0, 360), 0), FVector(Dice.FRandRange(-420, 60), Side * Dice.FRandRange(165, 520), -1), FVector(1, 1, Dice.FRandRange(0.7f, 1.35f))));
	}
	Reeds->AddInstances(Tall, false);
}

void AFireflyMeadow::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Grass->SetScalarParameterValue(TEXT("Wind"), Wind);
	if (FMath::Abs(Moon - Shown) > 0.002f)
	{
		Shown = Shown < 0 ? Moon : FMath::FInterpTo(Shown, Moon, DeltaTime, 4);
		MoonLight->SetIntensity(0.2f + 5 * Shown);
		for (UMaterialInstanceDynamic* Each : { Heaven.Get(), Grass.Get(), Floor.Get() })
		{
			Each->SetScalarParameterValue(TEXT("Moon"), Shown);
		}
		Sky->SetIntensity(1 + 2.6f * Shown);
		Sky->RecaptureSky();
	}
}
