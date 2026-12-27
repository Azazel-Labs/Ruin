#include "Making.h"

#include "Async/Async.h"
#include "Camera/CameraActor.h"
#include "Camera/CameraComponent.h"
#include "Camera/PlayerCameraManager.h"
#include "Components/InstancedStaticMeshComponent.h"
#include "Components/PointLightComponent.h"
#include "Components/SkyLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/GameViewportClient.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "HAL/FileManager.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/App.h"
#include "Misc/CommandLine.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "NiagaraComponent.h"
#include "FireflyTimes.h"
#include "UnrealClient.h"

#include "Ferreal/RuinView.h"
#include "FireflyMeadow.h"
#include "FireflyMenu.h"
#include "FireflyPlayer.h"
#include "MakingMesh.h"
#include "RuinControlComponent.h"
#include "RuinPanelComponent.h"

static constexpr int32 Rate = 30;

AMaking::AMaking()
{
	PrimaryActorTick.bCanEverTick = true;
	// Before the panels and the menu, so that what a scene sets is on this frame.
	PrimaryActorTick.TickGroup = TG_PrePhysics;
	RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
}

float AMaking::Warm(const FString& Scene)
{
	return Scene.StartsWith(TEXT("01")) ? 1.5f : 6;
}

float AMaking::Ease(double From, double To) const
{
	return FMath::SmoothStep(0.f, 1.f, (float)((Clock - From) / FMath::Max(To - From, 0.001)));
}

UMaterialInstanceDynamic* AMaking::Look(const TCHAR* Name)
{
	UMaterialInstanceDynamic* Made = UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr, *FString::Printf(TEXT("/Game/Making/%s.%s"), Name, Name)), this);
	if (UTexture* Page = Cast<UTexture>(Menu->GetPanel()->GetView()->GetTarget()))
	{
		Made->SetTextureParameterValue(TEXT("Page"), Page);
	}
	Kept.Add(Made);
	return Made;
}

UMaterialInstanceDynamic* AMaking::Solid(const FLinearColor& Color, float Rough, float Metal, float Glow)
{
	UMaterialInstanceDynamic* Made = Look(TEXT("M_Solid"));
	Made->SetVectorParameterValue(TEXT("Color"), Color);
	Made->SetVectorParameterValue(TEXT("Shine"), Color);
	Made->SetScalarParameterValue(TEXT("Rough"), Rough);
	Made->SetScalarParameterValue(TEXT("Metal"), Metal);
	Made->SetScalarParameterValue(TEXT("Glow"), Glow);
	return Made;
}

UStaticMeshComponent* AMaking::Put(const TCHAR* Shape, UMaterialInstanceDynamic* With, const FVector& Place, const FVector& Scale, const FRotator& Turn, USceneComponent* On)
{
	UStaticMeshComponent* Made = NewObject<UStaticMeshComponent>(this);
	Made->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, *FString::Printf(TEXT("/Engine/BasicShapes/%s.%s"), Shape, Shape)));
	Made->SetMaterial(0, With);
	Made->SetCollisionEnabled(ECollisionEnabled::NoCollision);
	Made->SetupAttachment(On ? On : RootComponent.Get());
	Made->SetRelativeTransform(FTransform(Turn, Place, Scale));
	Made->RegisterComponent();
	Kept.Add(Made);
	return Made;
}

URuinPanelComponent* AMaking::Panel(const TCHAR* Page, FIntPoint Size, float Width, const FVector& Place, const FRotator& Turn)
{
	URuinPanelComponent* Made = NewObject<URuinPanelComponent>(this);
	Made->Page = FString(TEXT("Pages/Making/")) + Page;
	Made->PageSize = Size;
	Made->Resolution = 2;
	Made->Width = Width;
	Made->Brightness = 1;
	Made->ScanLines = Made->Flicker = Made->Fringe = Made->Behind = Made->Ghost = 0;
	Made->bShowPointer = false;
	Made->Opacity = 0;
	Made->SetupAttachment(RootComponent);
	Made->SetRelativeLocationAndRotation(Place, Turn);
	Made->RegisterComponent();
	Panels.Add(Made);
	return Made;
}

URuinPanelComponent* AMaking::Label(const FString& Text, float Width, const FVector& Place, const FRotator& Turn)
{
	URuinPanelComponent* Made = Panel(TEXT("label.html"), FIntPoint(720, 90), Width, Place, Turn);
	Made->GetView()->SetText(TEXT("text"), Text);
	return Made;
}

void AMaking::Fade(URuinPanelComponent* Which, float To)
{
	Which->Opacity = To;
	Which->SetVisibility(To > 0.001f);
}

UStaticMesh* AMaking::TileMesh()
{
	FMakingMesh Shape;
	const float Half = 0.355f, Deep = -9;
	const auto Side = [&](const FVector& Normal, const FVector& Along)
	{
		const FVector Out = Normal * Half, Way = Along * Half;
		Shape.Quad({ Out - Way + FVector(Deep, 0, 0), Normal }, { Out + Way + FVector(Deep, 0, 0), Normal }, { Out + Way, Normal }, { Out - Way, Normal });
	};
	Side(FVector::RightVector, FVector::UpVector);
	Side(-FVector::RightVector, FVector::UpVector);
	Side(FVector::UpVector, FVector::RightVector);
	Side(-FVector::UpVector, FVector::RightVector);
	const FVector Top = FVector::ForwardVector;
	Shape.Quad({ FVector(0, -Half, -Half), Top }, { FVector(0, Half, -Half), Top }, { FVector(0, Half, Half), Top }, { FVector(0, -Half, Half), Top });
	return Shape.Build(this);
}

UStaticMesh* AMaking::FlowerMesh()
{
	FMakingMesh Shape;
	// The field lies on its back: a flower's up is the grid's X, and the world's X is its -Z.
	const auto Lay = [](const FVector& W) { return FVector(W.Z, W.Y, -W.X); };
	const auto Head = [&](float Turn, float Radius, float High, float ShutRadius, float ShutHigh, float Along)
	{
		const FVector Out(FMath::Cos(Turn), FMath::Sin(Turn), 0);
		const FVector Open = Out * Radius + FVector(0, 0, High), Shut = Out * ShutRadius + FVector(0, 0, ShutHigh);
		const FVector Closing = Shut - Open;
		return FMakingCorner{ Lay(Open), Lay((FVector::UpVector + Out * 0.35f).GetSafeNormal()), FVector2D(Along, 1), FVector2D(Closing.X, Closing.Y), FVector2D(Closing.Z, 1) };
	};
	const int32 Petals = 6;
	for (int32 Petal = 0; Petal < Petals; ++Petal)
	{
		const float Mid = UE_TWO_PI * (Petal + 0.13f * (Petal % 2)) / Petals, Wide = UE_TWO_PI / Petals * 0.46f;
		const FMakingCorner Base = Head(Mid, 0.05f, 0, 0.05f, 0, 0);
		const FMakingCorner Left = Head(Mid - Wide, 2.2f, 0.7f, 0.75f, 1.9f, 0.65f), Right = Head(Mid + Wide, 2.2f, 0.7f, 0.75f, 1.9f, 0.65f);
		const FMakingCorner Tip = Head(Mid, 3.3f, 0.45f, 0.25f, 3.3f, 1);
		Shape.Tri(Base, Left, Right);
		Shape.Tri(Left, Tip, Right);
	}
	for (int32 Side = 0; Side < 3; ++Side)
	{
		const auto Stem = [&](int32 S, float High, float Share)
		{
			const FVector Out(FMath::Cos(UE_TWO_PI * S / 3), FMath::Sin(UE_TWO_PI * S / 3), 0);
			return FMakingCorner{ Lay(Out * 0.16f + FVector(0, 0, High)), Lay(Out), FVector2D(0.5, 0), FVector2D::ZeroVector, FVector2D(0, Share) };
		};
		Shape.Quad(Stem(Side, -50, 0), Stem(Side + 1, -50, 0), Stem(Side + 1, 0, 1), Stem(Side, 0, 1));
	}
	return Shape.Build(this);
}

UInstancedStaticMeshComponent* AMaking::Grid(UStaticMesh* Mesh, const TCHAR* Material, const FTransform& On, FVector2D Size, float Wild)
{
	const int32 Wide = 320, High = 180;
	UInstancedStaticMeshComponent* Made = NewObject<UInstancedStaticMeshComponent>(this);
	Made->SetStaticMesh(Mesh);
	Made->SetMaterial(0, Look(Material));
	Made->SetCollisionEnabled(ECollisionEnabled::NoCollision);
	Made->SetNumCustomDataFloats(3);
	Made->SetupAttachment(RootComponent);
	Made->SetRelativeTransform(On);
	Made->RegisterComponent();
	FRandomStream Dice(5);
	TArray<FTransform> Places;
	TArray<float> Own;
	for (int32 Y = 0; Y < High; ++Y)
	{
		for (int32 X = 0; X < Wide; ++X)
		{
			const double U = (X + 0.5) / Wide, V = (Y + 0.5) / High;
			const FVector2D Off(Dice.FRandRange(-Wild, Wild) * Size.X / Wide, Dice.FRandRange(-Wild, Wild) * Size.Y / High);
			Places.Add(FTransform(FVector(0, (0.5 - U) * Size.X + Off.X, (0.5 - V) * Size.Y + Off.Y)));
			Own.Append({ (float)U, (float)V, Dice.FRand() });
		}
	}
	Made->AddInstances(Places, false);
	for (int32 I = 0; I < Places.Num(); ++I)
	{
		Made->SetCustomData(I, TConstArrayView<float>(&Own[I * 3], 3), false);
	}
	Made->MarkRenderStateDirty();
	Grids.Add(Made);
	return Made;
}

void AMaking::Studio(bool bOn)
{
	Menu->Meadow->SetActorHiddenInGame(bOn);
	if (bOn && !Room)
	{
		Room = Put(TEXT("Sphere"), Look(TEXT("M_Studio")), FVector::ZeroVector, FVector(60));
		Room->SetCastShadow(false);
		Floor = Put(TEXT("Plane"), Solid(FLinearColor(0.012f, 0.014f, 0.016f), 0.32f, 0), FVector::ZeroVector, FVector(60, 60, 1));
		Fill = NewObject<USkyLightComponent>(this);
		Fill->SetMobility(EComponentMobility::Movable);
		Fill->SourceType = SLS_CapturedScene;
		Fill->SkyDistanceThreshold = 1500;
		Fill->bLowerHemisphereIsBlack = false;
		Fill->SetupAttachment(RootComponent);
		Fill->SetRelativeLocation(FVector(0, 0, 150));
		Fill->RegisterComponent();
		Fill->SetIntensity(1);
		const struct { FVector Place; FLinearColor Color; float Power; } All[] = {
			{ FVector(170, 230, 330), FLinearColor(1, 0.84f, 0.62f), 260 },
			{ FVector(120, -260, 210), FLinearColor(0.5f, 0.72f, 1), 95 },
		};
		for (const auto& Each : All)
		{
			UPointLightComponent* Lamp = NewObject<UPointLightComponent>(this);
			Lamp->SetMobility(EComponentMobility::Movable);
			Lamp->SetIntensityUnits(ELightUnits::Candelas);
			Lamp->SetupAttachment(RootComponent);
			Lamp->SetRelativeLocation(Each.Place);
			Lamp->SetLightColor(Each.Color);
			Lamp->SetIntensity(Each.Power);
			Lamp->SetSourceRadius(26);
			Lamp->SetAttenuationRadius(1600);
			Lamp->RegisterComponent();
			Lamps.Add(Lamp);
		}
	}
	if (Room)
	{
		Room->SetVisibility(bOn);
		Floor->SetVisibility(bOn);
		Fill->SetVisibility(bOn);
		for (UPointLightComponent* Lamp : Lamps) { Lamp->SetVisibility(bOn); }
		if (bOn) { Fill->RecaptureSky(); }
	}
}

void AMaking::ShowPage(float Opacity, float Brightness)
{
	URuinPanelComponent* Page = Menu->GetPanel();
	Page->Opacity = Opacity;
	Page->Brightness = Brightness;
	Page->SetVisibility(Opacity > 0.001f);
}

void AMaking::PlaceSwarm(const FVector& Origin, const FVector& AcrossPage, const FVector& UpPage, float Size)
{
	Swarm->SetVariableVec3(TEXT("Origin"), Origin);
	Swarm->SetVariableVec3(TEXT("AxisX"), AcrossPage);
	Swarm->SetVariableVec3(TEXT("AxisY"), UpPage);
	Swarm->SetVariableFloat(TEXT("Size"), Size);
}

void AMaking::SwarmOnPage(float Off)
{
	const URuinPanelComponent* Page = Menu->GetPanel();
	const FVector Out = Page->GetForwardVector();
	PlaceSwarm(Page->GetComponentLocation() + Out * Off, Page->PointInWorld(FVector2D(1280, 360)) - Page->PointInWorld(FVector2D(0, 360)),
		Page->PointInWorld(FVector2D(640, 0)) - Page->PointInWorld(FVector2D(640, 720)));
}

void AMaking::Strut(UStaticMeshComponent* Part, const FVector& From, const FVector& To, float Thick)
{
	const FVector Way = To - From;
	const float Long = Way.Size();
	Part->SetVisibility(Long > 0.01f);
	if (Long > 0.01f)
	{
		Part->SetWorldTransform(FTransform(FQuat::FindBetweenNormals(FVector::UpVector, Way / Long), (From + To) / 2, FVector(Thick / 100, Thick / 100, Long / 100)));
	}
}

void AMaking::MakeFirefly()
{
	Bug = NewObject<USceneComponent>(this);
	Bug->SetupAttachment(RootComponent);
	Bug->RegisterComponent();
	UMaterialInstanceDynamic* Shell = Solid(FLinearColor(0.045f, 0.022f, 0.012f), 0.28f, 0), *Neck = Solid(FLinearColor(0.5f, 0.09f, 0.03f), 0.35f, 0);
	UMaterialInstanceDynamic* Dark = Solid(FLinearColor(0.008f, 0.007f, 0.007f), 0.2f, 0), *Wing = Look(TEXT("M_Wing"));
	TailLook = Look(TEXT("M_Glow"));
	const auto Lump = [&](UMaterialInstanceDynamic* With, const FVector& Place, const FVector& Half, const FRotator& Turn = FRotator::ZeroRotator, USceneComponent* On = nullptr)
	{
		return Put(TEXT("Sphere"), With, Place, Half / 50, Turn, On ? On : Bug.Get());
	};
	Lump(Shell, FVector(-0.35f, 0, 0), FVector(0.85f, 0.38f, 0.32f));
	Lump(TailLook, FVector(-1.12f, 0, -0.03f), FVector(0.55f, 0.34f, 0.29f));
	Lump(Neck, FVector(0.55f, 0, 0.05f), FVector(0.42f, 0.42f, 0.24f));
	Lump(Dark, FVector(0.6f, 0, 0.17f), FVector(0.24f, 0.17f, 0.14f));
	Lump(Dark, FVector(0.98f, 0, -0.02f), FVector(0.2f, 0.21f, 0.17f));
	for (const float Side : { 1.f, -1.f })
	{
		Lump(Dark, FVector(1.06f, 0.15f * Side, 0.03f), FVector(0.11f));
		// Its wing cases are held up and out in flight, and the wings behind them do the work.
		USceneComponent* Hinge = NewObject<USceneComponent>(this);
		Hinge->SetupAttachment(Bug);
		Hinge->SetRelativeLocation(FVector(0.2f, 0.16f * Side, 0.24f));
		Hinge->RegisterComponent();
		Wings.Add(Hinge);
		Lump(Wing, FVector(-0.35f, 1.0f * Side, 0), FVector(0.5f, 1.05f, 0.006f), FRotator(0, -14 * Side, 0), Hinge);
		Lump(Shell, FVector(-0.05f, 0.62f * Side, 0.5f), FVector(0.24f, 0.74f, 0.045f), FRotator(0, 12 * Side, 38 * -Side));
		UStaticMeshComponent* Feeler = Put(TEXT("Cylinder"), Dark, FVector::ZeroVector, FVector(0.01f), FRotator::ZeroRotator, Bug);
		Feeler->SetRelativeTransform(FTransform(FQuat::FindBetweenNormals(FVector::UpVector, FVector(0.8f, 0.5f * Side, 0.4f).GetSafeNormal()), FVector(1.4f, 0.32f * Side, 0.2f), FVector(0.0005f, 0.0005f, 0.0072f)));
		for (int32 Leg = 0; Leg < 3; ++Leg)
		{
			const FVector Way = FVector(0.35f - 0.4f * Leg, 0.55f * Side, -0.75f).GetSafeNormal();
			UStaticMeshComponent* Made = Put(TEXT("Cylinder"), Dark, FVector::ZeroVector, FVector(0.01f), FRotator::ZeroRotator, Bug);
			Made->SetRelativeTransform(FTransform(FQuat::FindBetweenNormals(FVector::UpVector, Way), FVector(0.45f - 0.3f * Leg, 0.2f * Side, -0.15f) + Way * 0.38f, FVector(0.0006f, 0.0006f, 0.0078f)));
		}
	}
	Tail = NewObject<UPointLightComponent>(this);
	Tail->SetMobility(EComponentMobility::Movable);
	Tail->SetIntensityUnits(ELightUnits::Candelas);
	Tail->SetAttenuationRadius(90);
	Tail->SetSourceRadius(0.4f);
	Tail->SetCastShadows(false);
	Tail->SetupAttachment(Bug);
	Tail->SetRelativeLocation(FVector(-1.5f, 0, -0.5f));
	Tail->RegisterComponent();
}

void AMaking::MoveFirefly(const FVector& Place, const FRotator& Turn, float Flap, const FLinearColor& Light, float Glow)
{
	Bug->SetWorldLocationAndRotation(Place, Turn);
	for (int32 I = 0; I < Wings.Num(); ++I)
	{
		Wings[I]->SetRelativeRotation(FRotator(0, 0, (I ? 1 : -1) * (12 + 48 * Flap)));
	}
	TailLook->SetVectorParameterValue(TEXT("Color"), Light);
	TailLook->SetScalarParameterValue(TEXT("Glow"), 5 * Glow);
	Tail->SetLightColor(Light);
	Tail->SetIntensity(0.35f * Glow);
}

void AMaking::MakeLever()
{
	UMaterialInstanceDynamic* Brass = Solid(FLinearColor(0.85f, 0.55f, 0.2f), 0.2f, 1), *Iron = Solid(FLinearColor(0.05f, 0.055f, 0.06f), 0.45f, 1);
	UMaterialInstanceDynamic* Wood = Solid(FLinearColor(0.16f, 0.055f, 0.02f), 0.35f, 0);
	const FVector Hinge(20, -46, 108);
	Put(TEXT("Cube"), Iron, Hinge + FVector(0, 0, -9), FVector(0.3f, 0.62f, 0.1f));
	Put(TEXT("Cube"), Brass, Hinge + FVector(0, 0, -3.4f), FVector(0.26f, 0.56f, 0.012f));
	Put(TEXT("Cylinder"), Brass, Hinge, FVector(0.11f, 0.11f, 0.12f), FRotator(90, 0, 0));
	Lever = NewObject<URuinControlComponent>(this);
	Lever->Element = TEXT("moon");
	Lever->Panel = Panels.Last();
	Lever->SetupAttachment(RootComponent);
	Lever->SetRelativeLocation(Hinge);
	const FVector Start = FVector(0, FMath::Sin(UE_PI / 4), FMath::Cos(UE_PI / 4));
	Lever->Track = FRuinTrack::Arc(Start * 38, FVector::ZeroVector, FVector::ForwardVector, 90);
	Lever->RegisterComponent();
	const FRotator Lean = FQuat::FindBetweenNormals(FVector::UpVector, Start).Rotator();
	UStaticMeshComponent* Handle = Put(TEXT("Cylinder"), Brass, Start * 17, FVector(0.028f, 0.028f, 0.34f), Lean, Lever);
	UStaticMeshComponent* Grip = Put(TEXT("Cylinder"), Wood, Start * 37, FVector(0.058f, 0.058f, 0.13f), Lean, Lever);
	UStaticMeshComponent* Knob = Put(TEXT("Sphere"), Brass, Start * 45, FVector(0.075f), Lean, Lever);
	for (UStaticMeshComponent* Each : { Handle, Grip, Knob }) { Lever->Carry(Each); }
	MoonLook = Solid(FLinearColor(0.75f, 0.83f, 1), 0.8f, 0, 0.1f);
	Put(TEXT("Sphere"), MoonLook, FVector(-45, -48, 205), FVector(0.42f));
	Tail = NewObject<UPointLightComponent>(this);
	Tail->SetMobility(EComponentMobility::Movable);
	Tail->SetIntensityUnits(ELightUnits::Candelas);
	Tail->SetAttenuationRadius(500);
	Tail->SetSourceRadius(20);
	Tail->SetLightColor(FLinearColor(0.7f, 0.82f, 1));
	Tail->SetCastShadows(false);
	Tail->SetupAttachment(RootComponent);
	Tail->SetRelativeLocation(FVector(-10, -48, 200));
	Tail->RegisterComponent();
	Lever->Drive(TEXT("value"), [this](float To)
	{
		MoonLook->SetScalarParameterValue(TEXT("Glow"), 0.03f + 2.4f * To * To);
		Tail->SetIntensity(1 + 65 * To * To);
	});
}

void AMaking::Shoot(TConstArrayView<FView> Views)
{
	int32 Next = 1;
	while (Next < Views.Num() - 1 && Views[Next].When < Clock) { ++Next; }
	const FView& A = Views[Next - 1];
	const FView& B = Views[Next];
	const float Along = FMath::Clamp((float)((Clock - A.When) / FMath::Max(B.When - A.When, 0.001)), 0.f, 1.f);
	const float T = FMath::Lerp(Along, FMath::SmoothStep(0.f, 1.f, Along), 0.75f);
	Player->Stand = FMath::Lerp(A.Stand, B.Stand, T);
	Player->Look = FMath::Lerp(A.Look, B.Look, T);
	if (ACameraActor* Eye = Cast<ACameraActor>(Player->GetViewTarget()))
	{
		Eye->GetCameraComponent()->SetFieldOfView(FMath::Lerp(A.Fov, B.Fov, T));
	}
}

void AMaking::Tap(double When, const FKey& Key)
{
	if (At(When)) { Menu->Key(Key, true); }
	if (At(When + 0.12)) { Menu->Key(Key, false); }
}

void AMaking::PointTo(const FString& Id, float Speed)
{
	Hand = FMath::VInterpTo(Hand, Menu->Find(Id), Delta, Speed);
	const FVector Eye = Player->PlayerCameraManager->GetCameraLocation();
	Menu->Point(Eye, (Hand - Eye).GetSafeNormal());
}

void AMaking::Say()
{
	if (!Caption)
	{
		Caption = NewObject<URuinView>(this);
		Caption->OpenPage(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / TEXT("Pages/Making/caption.html")));
		Caption->SetText(TEXT("line"), FString());
		Caption->SetText(TEXT("title"), FString());
		Caption->SetBool(TEXT("end"), false);
		Caption->AddToViewport(GetWorld()->GetGameViewport());
	}
	FString Now;
	for (const FMakingLine& Line : Lines)
	{
		if (Clock >= Line.Start - 0.05 && Clock < Line.End + 0.35) { Now = Line.Words; }
	}
	Caption->SetText(TEXT("line"), Now);
}

void AMaking::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Delta = DeltaTime;
	Before = Clock;
	Clock += DeltaTime;
	if (!Menu || !Player)
	{
		return;
	}
	if (!bBegun)
	{
		bBegun = true;
		Begin();
	}
	Say();
	for (URuinPanelComponent* Each : Panels) { Each->KeepUp(); }
	static void (AMaking::*const Plays[])() = { &AMaking::Play01, &AMaking::Play02, &AMaking::Play03, &AMaking::Play04, &AMaking::Play05,
		&AMaking::Play06, &AMaking::Play07, &AMaking::Play08, &AMaking::Play09, &AMaking::Play10, &AMaking::Play11 };
	const int32 Which = FCString::Atoi(*Scene.Left(2)) - 1;
	if (Which >= 0 && Which < UE_ARRAY_COUNT(Plays))
	{
		(this->*Plays[Which])();
	}
}

void AMaking::Begin()
{
	Swarm = Menu->FindComponentByClass<UNiagaraComponent>();
	URuinPanelComponent* Page = Menu->GetPanel();
	Page->ScanLines = Page->Flicker = Page->Fringe = Page->Behind = 0;
	Page->bShowPointer = false;
	Page->GetView()->SetBool(TEXT("far"), false);
	Menu->bStays = true;
	Player->bHands = false;
}

bool UMakingFilm::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game;
}

bool UMakingFilm::ShouldCreateSubsystem(UObject* Outer) const
{
	FString Set;
	return Super::ShouldCreateSubsystem(Outer) && FParse::Value(FCommandLine::Get(), TEXT("Making="), Set);
}

TStatId UMakingFilm::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(UMakingFilm, STATGROUP_Tickables);
}

void UMakingFilm::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	GAreScreenMessagesEnabled = false;
	FString Scene, Cues, At;
	FParse::Value(FCommandLine::Get(), TEXT("Making="), Folder);
	FParse::Value(FCommandLine::Get(), TEXT("MakingScene="), Scene);
	FParse::Value(FCommandLine::Get(), TEXT("MakingCues="), Cues);
	Making = InWorld.SpawnActor<AMaking>();
	Making->Scene = Scene;
	TArray<FString> Rows;
	FFileHelper::LoadFileToStringArray(Rows, *Cues);
	for (const FString& Row : Rows)
	{
		// The scene, then a line's start, end and words, or the scene's length alone.
		TArray<FString> Cells;
		Row.ParseIntoArray(Cells, TEXT("\t"));
		if (Cells.Num() < 2 || Cells[0] != Scene) { continue; }
		if (Cells.Num() < 4) { Making->Total = FCString::Atof(*Cells[1]); }
		else { Making->Lines.Add({ FCString::Atof(*Cells[1]), FCString::Atof(*Cells[2]), Cells[3] }); }
	}
	UE_LOG(LogTemp, Display, TEXT("Making: %s has %d lines in %.2f seconds"), *Scene, Making->Lines.Num(), Making->Total);
	if (FParse::Value(FCommandLine::Get(), TEXT("MakingShots="), At, false))
	{
		TArray<FString> Each;
		At.ParseIntoArray(Each, TEXT(","));
		for (const FString& Time : Each) { Shots.Add(FCString::Atof(*Time)); }
	}
	else { UGameViewportClient::OnScreenshotCaptured().AddUObject(this, &UMakingFilm::Keep); }
	Making->Clock = Making->Before = -AMaking::Warm(Scene);
	for (TActorIterator<AFireflyMenu> It(&InWorld); It; ++It)
	{
		// The same menu, and it can show its boxes.
		It->GetPanel()->Page = TEXT("Pages/menu-film.html");
		// The trick with a picture needs the page as one.
		if (Scene.StartsWith(TEXT("03"))) { It->GetPanel()->bDirect = false; }
	}
	if (FFireflyTimes::Wanted()) { return; }
	IFileManager::Get().MakeDirectory(*Folder, true);
	FApp::SetUseFixedTimeStep(true);
	FApp::SetFixedDeltaTime(1.0 / Rate);
	FMath::RandInit(7);
	FMath::SRandInit(7);
}

/** A whole film's pictures go to the disk as they are, on other threads: packing each as a PNG takes longer than drawing it. */
void UMakingFilm::Keep(int32 Width, int32 Height, const TArray<FColor>& Colors)
{
	while (Saving > 24) { FPlatformProcess::Sleep(0.002f); }
	++Saving;
	Async(EAsyncExecution::ThreadPool, [this, Width, Height, Colors, Name = FString::Printf(TEXT("%s/%05d.bmp"), *Folder, Frame - 1)]
	{
		const int32 Size = Width * Height * 4;
		TArray64<uint8> File;
		File.Reserve(54 + Size);
		const auto Add = [&File](uint32 Value, int32 Bytes) { for (int32 I = 0; I < Bytes; ++I) { File.Add(uint8(Value >> I * 8)); } };
		Add('B' | 'M' << 8, 2);
		for (const uint32 Value : { uint32(54 + Size), 0u, 54u, 40u, uint32(Width), uint32(-Height), 1u | 32u << 16, 0u, uint32(Size), 0u, 0u, 0u, 0u }) { Add(Value, 4); }
		File.Append(reinterpret_cast<const uint8*>(Colors.GetData()), Size);
		if (!FFileHelper::SaveArrayToFile(File, *Name)) { UE_LOG(LogTemp, Error, TEXT("Making: %s wasn't saved"), *Name); }
		--Saving;
	});
}

void UMakingFilm::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	if (!Making)
	{
		return;
	}
	if (!Making->Player)
	{
		Making->Player = Cast<AFireflyPlayer>(GetWorld()->GetFirstPlayerController());
		Making->Menu = Making->Player ? Making->Player->GetMenu() : nullptr;
	}
	if (FFireflyTimes::Wanted())
	{
		FFireflyTimes::Follow(Making->Clock, 0, Making->Total);
		return;
	}
	const bool bShots = !Shots.IsEmpty();
	if (Frame >= (bShots ? Shots.Num() : FMath::RoundToInt(Making->Total * Rate)))
	{
		// The last picture is saved a frame after it's asked for.
		if (!FScreenshotRequest::IsScreenshotRequested() && !Saving)
		{
			FPlatformMisc::RequestExit(false);
		}
		return;
	}
	if (Making->Clock >= (bShots ? Shots[Frame] : 0))
	{
		FScreenshotRequest::RequestScreenshot(FString::Printf(TEXT("%s/%05d.png"), *Folder, Frame++), true, false);
	}
}
