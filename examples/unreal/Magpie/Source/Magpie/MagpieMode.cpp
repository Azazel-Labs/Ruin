#include "MagpieMode.h"

#include "Camera/CameraActor.h"
#include "Camera/CameraComponent.h"
#include "Components/PostProcessComponent.h"
#include "Components/RectLightComponent.h"
#include "Components/SkyLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/StaticMeshActor.h"
#include "Engine/TextureCube.h"
#include "Engine/World.h"
#include "MagpieMenu.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/App.h"
#include "Misc/CommandLine.h"
#include "Modules/ModuleManager.h"
#include "UnrealClient.h"

IMPLEMENT_PRIMARY_GAME_MODULE(FDefaultGameModuleImpl, Magpie, "Magpie");

AMagpieMode::AMagpieMode()
{
	PrimaryActorTick.bCanEverTick = true;
	DefaultPawnClass = nullptr;
	PlayerControllerClass = AMagpiePlayer::StaticClass();
}

AMagpiePlayer::AMagpiePlayer()
{
	bShowMouseCursor = true;
	bAutoManageActiveCameraTarget = false;
}

void AMagpiePlayer::BeginPlay()
{
	Super::BeginPlay();
	FInputModeGameAndUI Mode;
	Mode.SetHideCursorDuringCapture(false);
	SetInputMode(Mode);
}

void AMagpiePlayer::PlayerTick(float DeltaTime)
{
	Super::PlayerTick(DeltaTime);
	FVector2D Now;
	if (!bHands || !Menu || !GetMousePosition(Now.X, Now.Y)) { return; }
	// A mouse that moves takes the menu back from a gamepad.
	bMouse |= Mouse.X >= 0 && !Now.Equals(Mouse, 1);
	Mouse = Now;
	FVector From, Way;
	// Each frame, since the pieces move too.
	if (bMouse && DeprojectScreenPositionToWorld(Now.X, Now.Y, From, Way)) { Menu->Point(From, Way); }
}

bool AMagpiePlayer::InputKey(const FInputKeyEventArgs& Args)
{
	const bool bTaken = Super::InputKey(Args);
	if (!Menu || !bHands) { return bTaken; }
	const bool bDown = Args.Event == IE_Pressed;
	if (Args.Key.IsAnalog())
	{
		if (Args.Key.IsGamepadKey() && !bMouse) { Menu->Axis(Args.Key, Args.AmountDepressed); }
		return bTaken;
	}
	if (!bDown && Args.Event != IE_Released) { return bTaken; }
	if (Args.Key == EKeys::LeftMouseButton)
	{
		if (bDown && !bMouse)
		{
			bMouse = true;
			PlayerTick(0);
		}
		Menu->Press(bDown);
		return true;
	}
	if (Args.Key.IsMouseButton()) { return bTaken; }
	// Typing leaves the pointer where it is.
	if (bDown && !Menu->IsNaming() && !Menu->IsStyling()) { bMouse = false; }
	if (Menu->Key(Args.Key, bDown)) { return true; }
	if (Args.Key == EKeys::Escape && bDown) { ConsoleCommand(TEXT("quit")); }
	return bTaken;
}

bool UMagpieViewport::InputChar(FViewport* On, int32 Controller, TCHAR Letter)
{
	const AMagpiePlayer* Player = GetWorld() ? Cast<AMagpiePlayer>(GetWorld()->GetFirstPlayerController()) : nullptr;
	if (Letter < 32 || Letter == 127 || !Player || !Player->Menu || !Player->Menu->IsStyling()) { return Super::InputChar(On, Controller, Letter); }
	Player->Menu->Type(FString(1, &Letter));
	return true;
}

void AMagpieMode::Light()
{
	AActor* On = GetWorld()->SpawnActor<AActor>();
	USceneComponent* Root = NewObject<USceneComponent>(On);
	On->SetRootComponent(Root);
	Root->RegisterComponent();
	const auto Add = [&](const FVector& At, const FVector& To, float Wide, float High, float Much)
	{
		URectLightComponent* Lamp = NewObject<URectLightComponent>(On);
		Lamp->SetMobility(EComponentMobility::Movable);
		Lamp->SetupAttachment(Root);
		Lamp->SetIntensityUnits(ELightUnits::Candelas);
		Lamp->SetSourceWidth(Wide);
		Lamp->SetSourceHeight(High);
		Lamp->SetBarnDoorAngle(88);
		Lamp->SetAttenuationRadius(3500);
		Lamp->RegisterComponent();
		Lamp->SetWorldLocationAndRotation(At, (To - At).Rotation());
		Lamps.Add(Lamp);
		Bright.Add(Much);
	};
	Add(FVector(150, -290, 400), FVector(0, 0, 60), 260, 140, 74);
	Add(FVector(-190, 290, 270), FVector(0, 40, 60), 70, 260, 38);
	Sky = NewObject<USkyLightComponent>(On);
	Sky->SetMobility(EComponentMobility::Movable);
	Sky->SourceType = SLS_SpecifiedCubemap;
	Sky->Cubemap = LoadObject<UTextureCube>(nullptr, TEXT("/Engine/MapTemplates/Sky/DaylightAmbientCubemap.DaylightAmbientCubemap"));
	Sky->SetIntensity(0.35f);
	Sky->SetupAttachment(Root);
	Sky->RegisterComponent();
	UPostProcessComponent* Set = NewObject<UPostProcessComponent>(On);
	Set->bUnbound = true;
	Set->Settings.bOverride_AutoExposureMethod = true;
	Set->Settings.AutoExposureMethod = AEM_Manual;
	Set->Settings.bOverride_AutoExposureApplyPhysicalCameraExposure = true;
	Set->Settings.AutoExposureApplyPhysicalCameraExposure = false;
	Set->Settings.bOverride_AutoExposureBias = true;
	float Bias = 0.7f;
	FParse::Value(FCommandLine::Get(), TEXT("MagpieBias="), Bias);
	Set->Settings.AutoExposureBias = Bias;
	// The edge of the bay is a mirror at a slant, where what's on the screen of the tape under it comes and goes from frame to frame.
	Set->Settings.bOverride_LumenReflectionsScreenTraces = true;
	Set->Settings.LumenReflectionsScreenTraces = false;
	Set->SetupAttachment(Root);
	Set->RegisterComponent();
	const FTransform Flat(FRotator::ZeroRotator, FVector(0, 0, 0), FVector(30, 30, 1));
	AStaticMeshActor* Table = GetWorld()->SpawnActorDeferred<AStaticMeshActor>(AStaticMeshActor::StaticClass(), Flat);
	Table->SetMobility(EComponentMobility::Movable);
	Table->GetStaticMeshComponent()->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Plane.Plane")));
	Table->FinishSpawning(Flat);
	UMaterialInstanceDynamic* Wood = UMaterialInstanceDynamic::Create(LoadObject<UMaterialInterface>(nullptr, TEXT("/Game/Magpie/M_Solid.M_Solid")), this);
	Wood->SetVectorParameterValue(TEXT("Color"), FLinearColor(0.045f, 0.075f, 0.085f));
	Wood->SetScalarParameterValue(TEXT("Rough"), 0.42f);
	Table->GetStaticMeshComponent()->SetMaterial(0, Wood);
}

void AMagpieMode::StartPlay()
{
	Light();
	Menu = GetWorld()->SpawnActor<AMagpieMenu>();
	Super::StartPlay();
	Eye = GetWorld()->SpawnActor<ACameraActor>();
	Eye->GetCameraComponent()->SetFieldOfView(38);
	Eye->GetCameraComponent()->bConstrainAspectRatio = false;
	AMagpiePlayer* Player = Cast<AMagpiePlayer>(GetWorld()->GetFirstPlayerController());
	Player->Menu = Menu;
	Player->SetViewTarget(Eye);
	FString At;
	FParse::Value(FCommandLine::Get(), TEXT("MagpieOut="), Folder);
	if (FParse::Value(FCommandLine::Get(), TEXT("MagpieShots="), At, false))
	{
		TArray<FString> Each;
		At.ParseIntoArray(Each, TEXT(","));
		for (const FString& T : Each) { Shots.Add(FCString::Atof(*T)); }
	}
	else if (double Seconds = 0; FParse::Value(FCommandLine::Get(), TEXT("MagpieSeconds="), Seconds)) { for (int32 I = 0; I < Seconds * 30; ++I) { Shots.Add(I / 30.0); } }
	bDry = FParse::Param(FCommandLine::Get(), TEXT("MagpieDry"));
	if (bDry) { Folder = TEXT("none"); Shots = { 61 }; }
	if (!Folder.IsEmpty())
	{
		FApp::SetUseFixedTimeStep(true);
		FApp::SetFixedDeltaTime(1.0 / 30);
		Player->bHands = false;
	}
}

void AMagpieMode::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	// The settings on side B.
	const float Much = (float)FMath::Pow(2.0, (Menu->Light - 0.55) * 5), Warm = (float)(Menu->Warm - 0.5) * 2;
	const FLinearColor Key(1, 0.93f - 0.28f * Warm, 0.82f - 0.6f * Warm), Fill(0.6f + 0.3f * Warm, 0.78f, 1 - 0.4f * Warm);
	for (int32 I = 0; I < Lamps.Num(); ++I)
	{
		Lamps[I]->SetIntensity(Bright[I] * Much);
		Lamps[I]->SetLightColor(I == 0 ? Key.GetClamped() : Fill.GetClamped());
	}
	Sky->SetIntensity(0.35f * FMath::Min(Much, 1.6f));

	// Where a player sits: in front of the shelf and the deck, and nearer the label maker while a tape gets its name.
	FView To{ FVector(330, 48, 335), FVector(0, 48, 34) };
	if (Menu->IsNaming()) { To = { FVector(290, -108, 305), FVector(0, -108, 34) }; }
	else if (Menu->IsStyling()) { To = { FVector(262, 4, 262), FVector(0, 4, 46) }; }
	else if (Menu->IsServiced()) { To = { FVector(265, 5, 210), FVector(8, 5, 26) }; }
	if (Folder.IsEmpty())
	{
		if (Seen.Stand.IsZero()) { Seen = To; }
		Seen.Stand = FMath::VInterpTo(Seen.Stand, To.Stand, DeltaTime, 3.5f);
		Seen.Look = FMath::VInterpTo(Seen.Look, To.Look, DeltaTime, 3.5f);
	}
	else { Film(DeltaTime); }
	Eye->SetActorLocationAndRotation(Seen.Stand, (Seen.Look - Seen.Stand).Rotation());
}

void AMagpieMode::Film(float DeltaTime)
{
	if (!Menu->IsWhole()) { Clock = 0; }
	else
	{
		if (Clock == 0) { Menu->Clock = 0; UE_LOG(LogTemp, Display, TEXT("MAGPIE: whole")); }
		Clock += DeltaTime;
	}
	const auto At = [&](double When) { return Clock >= When && Clock - DeltaTime < When; };
	// The film's pointer is a ray from its camera, as the mouse is. It stays where it pressed: the key sinks away under it.
	const auto Hold = [&](double When, const TCHAR* Id, double Long)
	{
		if (Clock < When - 0.35 || Clock - DeltaTime >= When + Long) { return; }
		if (Clock - DeltaTime < When) { Menu->FrontOf(Id, Aim); }
		const FVector From = Eye->GetActorLocation();
		Menu->Point(From, (Aim - From).GetSafeNormal());
		if (At(When)) { Menu->Press(true); }
		if (At(When + Long)) { Menu->Press(false); }
	};
	const auto Push = [&](double When, const TCHAR* Id) { Hold(When, Id, 0.2); };
	const auto Drag = [&](double When, const TCHAR* Id, double By, double Long)
	{
		static FVector Took, Along;
		const FVector From = Eye->GetActorLocation();
		if (Clock < When - 0.3 || Clock - DeltaTime >= When + Long) { return; }
		if (Clock - DeltaTime < When) { Menu->FrontOf(Id, Took, true); Along = FVector(0, -By, 0); }
		const double T = FMath::SmoothStep(0.0, 1.0, (Clock - When) / (Long - 0.1));
		Menu->Point(From, (Took + Along * T - From).GetSafeNormal());
		if (At(When)) { Menu->Press(true); }
		if (At(When + Long)) { Menu->Press(false); }
	};
	// Over the shelf, into the bay, on with the game, back to an earlier save, and a new one.
	for (int32 I = 0; I < 4; ++I)
	{
		if (const double When = 1.2 + I * 0.32; Clock > When && Clock < When + 0.32) { Menu->FrontOf(FString::Printf(TEXT("tape%d"), 3 - I), Aim); Menu->Point(Eye->GetActorLocation(), (Aim - Eye->GetActorLocation()).GetSafeNormal()); }
	}
	Push(3.0, TEXT("tape0"));
	Push(5.2, TEXT("back"));
	Push(6.5, TEXT("play"));
	Push(8.4, TEXT("play"));
	Hold(9.6, TEXT("rec"), 1.5);
	// Side B.
	if (Clock > 12 && Clock - DeltaTime <= 12.1) { Menu->FrontOf(TEXT("tape0"), Aim); }
	Push(12.4, TEXT("tape0"));
	Drag(15.0, TEXT("light"), -16, 1.0);
	Drag(16.6, TEXT("warm"), 6, 0.9);
	Drag(18.0, TEXT("light"), 13, 0.8);
	// A new game, with a name.
	Push(19.6, TEXT("tape5"));
	const TCHAR* Letters[] = { TEXT("k-n"), TEXT("k-i"), TEXT("k-g"), TEXT("k-h"), TEXT("k-t"), TEXT("k-space"), TEXT("k-o"), TEXT("k-w"), TEXT("k-l") };
	for (int32 I = 0; I < UE_ARRAY_COUNT(Letters); ++I) { if (const double When = 23.4 + I * 0.42; Clock > When - 0.2 && Clock < When + 0.25) { if (Clock < When) { Menu->FrontOf(Letters[I], Aim); } Menu->Point(Eye->GetActorLocation(), (Aim - Eye->GetActorLocation()).GetSafeNormal()); if (At(When)) { Menu->Press(true); } if (At(When + 0.15)) { Menu->Press(false); } } }
	Push(27.8, TEXT("done"));
	// What it's all made of.
	Push(30.5, TEXT("service"));
	Push(38.5, TEXT("service"));
	// Its CSS, and what comes of changing it: thicker keys, rounder ones, and other ones altogether.
	struct FTyped { FKey Key; int32 Times; const TCHAR* Text; double Rest; };
	static const FTyped Typing[] = {
		{ EKeys::Up, 5, nullptr, 0 }, { EKeys::End, 1, nullptr, 0 }, { EKeys::Left, 1, nullptr, 0.3 }, { EKeys::BackSpace, 2, nullptr, 0.1 }, { FKey(), 0, TEXT("130"), 1.3 },
		{ EKeys::Down, 3, nullptr, 0 }, { EKeys::End, 1, nullptr, 0 }, { EKeys::Left, 3, nullptr, 0.2 }, { EKeys::BackSpace, 2, nullptr, 0.1 }, { FKey(), 0, TEXT("79"), 1.3 },
		{ EKeys::Down, 1, nullptr, 0 }, { EKeys::End, 1, nullptr, 0 }, { EKeys::Left, 1, nullptr, 0.2 }, { EKeys::BackSpace, 7, nullptr, 0.1 }, { FKey(), 0, TEXT("teal"), 1.1 },
		{ EKeys::Up, 2, nullptr, 0 }, { EKeys::End, 1, nullptr, 0 }, { EKeys::Left, 1, nullptr, 0.2 }, { EKeys::BackSpace, 1, nullptr, 0.1 }, { FKey(), 0, TEXT("1"), 0 } };
	double When = 41.4;
	for (const FTyped& Each : Typing)
	{
		const int32 Times = Each.Text ? FCString::Strlen(Each.Text) : Each.Times;
		for (int32 I = 0; I < Times; ++I, When += Each.Text ? 0.2 : 0.13)
		{
			if (!At(When)) { continue; }
			if (Each.Text) { Menu->Type(FString(1, &Each.Text[I])); }
			else { Menu->Key(Each.Key, true); Menu->Key(Each.Key, false); }
		}
		When += Each.Rest;
	}
	Push(54.6, TEXT("service"));
	if (bDry)
	{
		// And a gamepad: down the shelf, a tape in, and Play.
		const auto Tap = [&](double When, const FKey& Which) { if (At(When)) { Menu->Key(Which, true); } if (At(When + 0.1)) { Menu->Key(Which, false); } };
		Tap(56.6, EKeys::Gamepad_FaceButton_Right);
		Tap(58.0, EKeys::Gamepad_DPad_Up);
		Tap(58.3, EKeys::Gamepad_DPad_Up);
		Tap(58.6, EKeys::Gamepad_FaceButton_Bottom);
		Tap(60.2, EKeys::Gamepad_FaceButton_Bottom);
	}

	struct FAt { double When; FView View; };
	static const FAt Views[] = {
		{ 0, { FVector(330, 48, 335), FVector(0, 48, 34) } }, { 4.3, { FVector(318, 46, 322), FVector(0, 46, 34) } },
		{ 5.8, { FVector(246, 2, 260), FVector(0, 2, 41) } }, { 8.8, { FVector(240, 0, 250), FVector(0, 0, 42) } }, { 11.6, { FVector(248, 2, 262), FVector(0, 2, 42) } },
		{ 14.4, { FVector(232, -10, 246), FVector(0, -8, 45) } }, { 18.9, { FVector(238, -4, 252), FVector(0, -4, 44) } }, { 20.2, { FVector(330, 48, 335), FVector(0, 48, 34) } }, { 21.6, { FVector(326, 46, 331), FVector(0, 46, 34) } }, { 23.2, { FVector(305, -118, 312), FVector(0, -118, 34) } },
		{ 27.9, { FVector(292, -106, 294), FVector(0, -104, 34) } }, { 30.0, { FVector(245, 0, 240), FVector(2, 0, 34) } }, { 33.6, { FVector(215, 34, 150), FVector(12, 20, 27) } }, { 38.2, { FVector(212, -30, 150), FVector(12, -16, 27) } },
		{ 40.6, { FVector(262, 4, 262), FVector(0, 4, 46) } }, { 53.0, { FVector(244, 2, 236), FVector(2, 2, 44) } }, { 55.0, { FVector(262, 4, 262), FVector(0, 4, 46) } }, { 57.0, { FVector(330, 48, 335), FVector(0, 48, 34) } }, { 1e3, { FVector(330, 48, 335), FVector(0, 48, 34) } } };
	int32 Next = 1;
	while (Next < UE_ARRAY_COUNT(Views) - 1 && Views[Next].When < Clock) { ++Next; }
	const FAt &A = Views[Next - 1], &B = Views[Next];
	const float T = FMath::SmoothStep(0.f, 1.f, (float)((Clock - A.When) / (B.When - A.When)));
	Seen = { FMath::Lerp(A.View.Stand, B.View.Stand, T), FMath::Lerp(A.View.Look, B.View.Look, T) };
	if (Clock == 0) { return; }
	if (Frame >= Shots.Num())
	{
		if (!FScreenshotRequest::IsScreenshotRequested())
		{
			Menu->Report();
			FPlatformMisc::RequestExit(false);
		}
		return;
	}
	if (Clock >= Shots[Frame] && bDry) { ++Frame; return; }
	if (Clock >= Shots[Frame]) { FScreenshotRequest::RequestScreenshot(FString::Printf(TEXT("%s/%05d.png"), *Folder, Frame++), true, false); }
}
