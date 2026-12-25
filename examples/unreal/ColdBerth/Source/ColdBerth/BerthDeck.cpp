#include "BerthDeck.h"

#include "Components/ExponentialHeightFogComponent.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/RectLightComponent.h"
#include "Engine/StaticMesh.h"
#include "Materials/MaterialInterface.h"

#include "BerthLook.h"

static const FLinearColor Cold(0.55f, 0.8f, 1);
static const FLinearColor Warm(1, 0.55f, 0.2f);

ABerthDeck::ABerthDeck()
{
	PrimaryActorTick.bCanEverTick = true;
	RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
	UExponentialHeightFogComponent* Fog = CreateDefaultSubobject<UExponentialHeightFogComponent>(TEXT("Fog"));
	Fog->SetupAttachment(RootComponent);
	Fog->SetFogDensity(0.06f);
	Fog->SetFogHeightFalloff(0.3f);
	Fog->SetVolumetricFog(true);
	Fog->SetVolumetricFogScatteringDistribution(0.35f);
	Fog->SetVolumetricFogExtinctionScale(2.2f);
	Fog->SetFogInscatteringColor(FLinearColor(0.002f, 0.004f, 0.006f));
}

FTransform ABerthDeck::KioskPlace()
{
	// At the end, facing back down the corridor.
	return FTransform(FRotator(0, 180, 0), FVector(Bays * Bay + 250, 40, 0));
}

void ABerthDeck::Put(const TCHAR* Shape, UMaterialInterface* Material, const FVector& At, const FVector& Size, const FRotator& Turn)
{
	TObjectPtr<UInstancedStaticMeshComponent>& Set = Sets.FindOrAdd(FString(Shape) + GetNameSafe(Material));
	if (!Set)
	{
		Set = NewObject<UInstancedStaticMeshComponent>(this);
		Set->SetMobility(EComponentMobility::Movable);
		Set->SetStaticMesh(Berth::Shape(Shape));
		Set->SetMaterial(0, Material);
		Set->SetCollisionProfileName(TEXT("BlockAll"));
		Set->SetupAttachment(RootComponent);
		Set->RegisterComponent();
	}
	Set->AddInstance(FTransform(Turn, At, Size / 100));
}

void ABerthDeck::Lamp(const FVector& At, const FRotator& Turn, const FLinearColor& Color, float Strength, FVector2D Size, bool bBad)
{
	URectLightComponent* Light = NewObject<URectLightComponent>(this);
	Light->SetMobility(EComponentMobility::Movable);
	Light->SetupAttachment(RootComponent);
	Light->SetRelativeTransform(FTransform(Turn, At));
	Light->SetSourceWidth(Size.X);
	Light->SetSourceHeight(Size.Y);
	Light->SetLightColor(Color);
	Light->SetIntensityUnits(ELightUnits::Candelas);
	Light->SetIntensity(Strength);
	Light->SetAttenuationRadius(700);
	Light->SetVolumetricScatteringIntensity(1.5f);
	Light->RegisterComponent();
	if (bBad)
	{
		Bad.Add(Light);
	}
}

void ABerthDeck::BeginPlay()
{
	Super::BeginPlay();
	for (int32 I = -1; I < Bays; ++I)
	{
		BuildBay(I * Bay, I);
	}
	BuildBerth(Bays * Bay);
	// The bulkhead behind the start.
	Box(Berth::Hull(), FVector(-Bay - 10, 0, Height / 2), FVector(20, Width + 80, Height));
}

void ABerthDeck::BuildBay(float X, int32 Index)
{
	UMaterialInterface* Hull = Berth::Hull();
	UMaterialInterface* Trim = Berth::Trim();
	const float Mid = X + Bay / 2;

	// The floor: plates with gaps, over a dark tray, and a gutter with a light in it along each side.
	Box(Trim, FVector(Mid, 0, -16), FVector(Bay, Width + 60, 8));
	for (int32 Row = 0; Row < 2; ++Row)
	{
		for (int32 Plate = -1; Plate <= 1; ++Plate)
		{
			Box(Berth::Floor(), FVector(X + (Row + 0.5f) * Bay / 2, Plate * 98, -5), FVector(Bay / 2 - 3, 95, 10));
		}
	}
	for (const float Side : { -1.f, 1.f })
	{
		Box(Berth::LightWarm(), FVector(Mid, Side * 158, -11), FVector(Bay * 0.7f, 2.5f, 1.5f));
		for (int32 Bar = 0; Bar < 13; ++Bar)
		{
			Box(Trim, FVector(X + 10 + Bar * 20, Side * 168, -3), FVector(4, 38, 5));
		}

		// The wall leans out as it goes up to a rail, then in to the ceiling.
		Box(Hull, FVector(Mid, Side * 196, 44), FVector(Bay - 26, 14, 88), FRotator(0, 0, Side * 6));
		Box(Trim, FVector(Mid, Side * 200, 96), FVector(Bay, 20, 10));
		Box(Hull, FVector(Mid, Side * 205, 152), FVector(Bay - 26, 10, 98));
		for (int32 Groove = 0; Groove < 3; ++Groove)
		{
			Box(Trim, FVector(Mid, Side * 199, 122 + Groove * 30), FVector(Bay - 60, 5, 5));
		}
		Box(Hull, FVector(Mid, Side * 182, 238), FVector(Bay - 26, 12, 96), FRotator(0, 0, -Side * 34));
		Box(Trim, FVector(Mid, Side * 214, Height / 2), FVector(Bay, 8, Height + 40));

		// A rib between bays.
		Box(Trim, FVector(X, Side * 190, 104), FVector(26, 34, 208));
		Box(Trim, FVector(X, Side * 172, 236), FVector(26, 26, 96), FRotator(0, 0, -Side * 34));
		Box(Hull, FVector(X, Side * 171, 60), FVector(14, 8, 90));
		Box(Index % 2 == 0 ? Berth::LightWarm() : Trim, FVector(X, Side * 171, 128), FVector(5, 6, 22));

		// Pipes.
		const FRotator Along(90, 0, 0);
		Put(TEXT("Cylinder"), Trim, FVector(Mid, Side * 150, 268), FVector(16, 16, Bay), Along);
		Put(TEXT("Cylinder"), Hull, FVector(Mid, Side * 128, 276), FVector(9, 9, Bay), Along);
		Put(TEXT("Cylinder"), Trim, FVector(X + 60, Side * 150, 268), FVector(21, 21, 8), Along);
	}

	// The ceiling, with a lamp down the middle.
	Box(Trim, FVector(Mid, 0, Height + 14), FVector(Bay, Width, 12));
	Box(Trim, FVector(X, 0, Height - 8), FVector(26, 300, 26));
	for (const float Side : { -1.f, 1.f })
	{
		Box(Hull, FVector(Mid, Side * 62, Height - 1), FVector(Bay - 30, 74, 12));
	}
	const bool bWarm = Index == 1 || Index == 4;
	const bool bDead = Index == 3;
	Box(bDead ? Trim : bWarm ? Berth::LightWarm() : Berth::Light(), FVector(Mid, 0, Height - 2), FVector(130, 14, 3));
	if (!bDead)
	{
		Lamp(FVector(Mid, 0, Height - 6), FRotator(-90, 0, 0), bWarm ? Warm : Cold, bWarm ? 16 : 22, FVector2D(14, 130), Index == 2);
	}

	// What's been left about.
	if (Index == 0)
	{
		Box(Hull, FVector(Mid + 30, 138, 27), FVector(70, 56, 54), FRotator(0, 8, 0));
		Box(Berth::Hazard(), FVector(Mid + 30, 138, 44), FVector(72, 58, 7), FRotator(0, 8, 0));
	}
	if (Index == 2)
	{
		Put(TEXT("Cylinder"), Berth::Hazard(), FVector(Mid - 20, -146, 34), FVector(46, 46, 68));
		Put(TEXT("Cylinder"), Trim, FVector(Mid - 20, -146, 34), FVector(48, 48, 6));
		Put(TEXT("Cylinder"), Hull, FVector(Mid + 36, -150, 30), FVector(42, 42, 60));
	}
	if (Index == 4)
	{
		Box(Hull, FVector(Mid - 30, 140, 22), FVector(90, 52, 44), FRotator(0, -5, 0));
		Box(Trim, FVector(Mid - 40, 144, 60), FVector(52, 40, 32), FRotator(0, 14, 0));
	}
}

void ABerthDeck::BuildBerth(float X)
{
	UMaterialInterface* Hull = Berth::Hull();
	UMaterialInterface* Trim = Berth::Trim();
	const float Long = 340, Wide = 640, High = 380;
	const float Mid = X + Long / 2;
	for (int32 Row = 0; Row < 3; ++Row)
	{
		for (int32 Plate = -3; Plate <= 3; ++Plate)
		{
			Box(Berth::Floor(), FVector(X + (Row + 0.5f) * Long / 3, Plate * 98, -5), FVector(Long / 3 - 3, 95, 10));
		}
	}
	Box(Trim, FVector(Mid, 0, -16), FVector(Long, Wide + 60, 8));
	// Where the corridor opens into it.
	for (const float Side : { -1.f, 1.f })
	{
		Box(Hull, FVector(X + 8, Side * 275, High / 2), FVector(30, 170, High));
		Box(Berth::Hazard(), FVector(X - 8, Side * 196, 100), FVector(4, 12, 180));
		Box(Hull, FVector(Mid, Side * (Wide / 2 + 20), High / 2), FVector(Long, 20, High));
		for (int32 Post = 0; Post < 4; ++Post)
		{
			Box(Trim, FVector(X + 50 + Post * 90, Side * (Wide / 2 + 4), High / 2), FVector(16, 20, High));
		}
		Box(Berth::Light(), FVector(Mid + 20, Side * (Wide / 2 + 8), 210), FVector(220, 3, 5));
	}
	Box(Hull, FVector(X + 8, 0, High - 32), FVector(30, 400, 100));
	Box(Trim, FVector(Mid, 0, High + 6), FVector(Long, Wide + 40, 12));
	// The back wall, behind the kiosk: louvres.
	Box(Trim, FVector(X + Long + 10, 0, High / 2), FVector(20, Wide + 40, High));
	for (int32 Row = 0; Row < 9; ++Row)
	{
		Box(Hull, FVector(X + Long - 6, 0, 30 + Row * 42), FVector(14, Wide - 40, 26), FRotator(18, 0, 0));
	}
	for (const float Side : { -1.f, 1.f })
	{
		Put(TEXT("Cylinder"), Trim, FVector(X + Long - 24, Side * 210, High / 2), FVector(34, 34, High));
		Put(TEXT("Cylinder"), Hull, FVector(X + Long - 24, Side * 250, High / 2), FVector(20, 20, High));
	}
	Lamp(FVector(Mid - 40, -190, High - 10), FRotator(-72, 40, 0), Cold, 20, FVector2D(30, 90));
	Lamp(FVector(Mid + 40, 250, High - 10), FRotator(-70, -120, 0), Warm, 14, FVector2D(30, 60));
}

void ABerthDeck::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Clock += DeltaTime;
	for (URectLightComponent* Light : Bad)
	{
		// Mostly on, and now and then not.
		const float Wave = FMath::PerlinNoise1D(Clock * 5.3f) + 0.6f * FMath::PerlinNoise1D(Clock * 17);
		Light->SetIntensity(Wave < -0.25f ? 3 : 22);
	}
}
