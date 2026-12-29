#include "RuinControlSelftest.h"

#include "Components/PoseableMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/SkeletalMesh.h"
#include "Engine/StaticMesh.h"
#include "Engine/World.h"
#include "HAL/FileManager.h"
#include "LevelSequence.h"
#include "LevelSequenceActor.h"
#include "LevelSequencePlayer.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "MovieScene.h"

#include "Ferreal/RuinView.h"
#include "RuinControlComponent.h"
#include "RuinPanelComponent.h"
#include "RuinPointerComponent.h"

FString CheckRuinControls(UWorld* World)
{
	const FString Page = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / TEXT("control-selftest.html"));
	const FString Html = TEXT("<style>@property --lit { syntax: '<number>'; inherits: false; initial-value: 0; }")
		TEXT("body { margin: 0 } input, button, div { display: block; width: 100px; height: 40px }")
		TEXT("#lever { appearance: host(lever); --lit: 0; transition: --lit 100ms linear }")
		TEXT("#lever:hover, #lever:focus-visible { --lit: 1 }")
		TEXT("#go { appearance: host(big-button); --hue: #00ff00 } #go:active { --hue: #ff0000 }")
		TEXT("#gauge { appearance: host(gauge) } [hidden] { display: none }</style>")
		TEXT("<button id=top>Top</button>")
		TEXT("<input id=lever type=range min=0 max=10 step=1 aria-label=Power data-value=power>")
		TEXT("<button id=go data-if=\"!gone\" data-on-activated=\"go()\">Go</button>")
		TEXT("<div id=gauge role=meter aria-label=Charge data-attr-aria-valuenow=\"power * 10\"></div>");
	if (!FFileHelper::SaveStringToFile(Html, *Page))
	{
		return TEXT("can't write the controls' page");
	}
	FString Wrong;
	const auto Need = [&](bool bRight, const TCHAR* What) { if (!bRight) { Wrong += FString::Printf(TEXT("controls: %s; "), What); } };

	// Away from everything, and turned every way: what's worked out must not lean on the world's axes.
	AActor* Owner = World->SpawnActor<AActor>();
	USceneComponent* Root = NewObject<USceneComponent>(Owner);
	Owner->SetRootComponent(Root);
	Root->SetWorldTransform(FTransform(FRotator(20, 130, 15), FVector(0, 0, 9000)));
	Root->RegisterComponent();
	URuinPanelComponent* Panel = NewObject<URuinPanelComponent>(Owner);
	Panel->Page = Page;
	Panel->PageSize = FIntPoint(400, 200);
	Panel->Width = 80;
	Panel->SetupAttachment(Root);
	Panel->SetRelativeLocation(FVector(0, 0, 60));
	Panel->RegisterComponent();
	URuinView* View = Panel->GetView();
	int32 Went = 0;
	View->SetHandler(TEXT("go"), FRuinHandler::CreateLambda([&](const auto&) { ++Went; }));
	View->SetNumber(TEXT("power"), 2);
	View->SetBool(TEXT("gone"), false);

	const auto Control = [&](const TCHAR* Element, const FVector& At)
	{
		URuinControlComponent* Made = NewObject<URuinControlComponent>(Owner);
		Made->Element = Element;
		Made->SetupAttachment(Root);
		Made->SetRelativeLocation(At);
		Made->RegisterComponent();
		return Made;
	};
	const auto Cube = [&](URuinControlComponent* On, const FVector& At, const FVector& Size)
	{
		UStaticMeshComponent* Made = NewObject<UStaticMeshComponent>(Owner);
		Made->SetMobility(EComponentMobility::Movable);
		Made->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Cube.Cube")));
		Made->SetCollisionProfileName(TEXT("BlockAll"));
		Made->SetupAttachment(On);
		Made->SetRelativeTransform(FTransform(FQuat::Identity, At, Size / 100));
		Made->RegisterComponent();
		return Made;
	};
	// A lever whose knob swings a quarter turn, from straight up to straight ahead; a button; and a gauge.
	URuinControlComponent* Lever = Control(TEXT("lever"), FVector(0, 0, 0));
	Lever->Track = FRuinTrack::Arc(FVector(0, 0, 20), FVector::ZeroVector, FVector::RightVector, 90);
	UStaticMeshComponent* Knob = Cube(Lever, FVector(0, 0, 20), FVector(6));
	Lever->Carry(Knob);
	Lever->DriveMaterial(TEXT("--lit"), TEXT("Glow"), Knob);
	URuinControlComponent* Go = Control(TEXT("go"), FVector(0, -40, 0));
	UStaticMeshComponent* Cap = Cube(Go, FVector::ZeroVector, FVector(10));
	Go->DriveMaterial(TEXT("--hue"), TEXT("Color"));
	URuinControlComponent* Gauge = Control(TEXT("gauge"), FVector(0, 40, 0));
	Gauge->Track = FRuinTrack::Line(FVector::ZeroVector, FVector(0, 0, 50));
	UPoseableMeshComponent* Bones = NewObject<UPoseableMeshComponent>(Owner);
	// A packaged game has no such mesh, as nothing in it but this names it: there, "the bone doesn't follow the gauge" says that.
	Bones->SetSkinnedAssetAndUpdate(LoadObject<USkeletalMesh>(nullptr, TEXT("/Engine/EngineMeshes/SkeletalCube.SkeletalCube")));
	Bones->SetupAttachment(Gauge);
	Bones->RegisterComponent();
	const FName Bone = Bones->GetBoneName(0);
	Gauge->DriveBone(TEXT("value"), Bone, Bones);
	ULevelSequence* Sequence = NewObject<ULevelSequence>(Owner);
	Sequence->Initialize();
	Sequence->GetMovieScene()->SetPlaybackRange(0, Sequence->GetMovieScene()->GetTickResolution().AsFrameTime(4).FrameNumber.Value);
	ALevelSequenceActor* Stage = nullptr;
	ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(World, Sequence, FMovieSceneSequencePlaybackSettings(), Stage);
	Gauge->DriveSequence(TEXT("value"), Player);

	// Whoever points is somebody else: a pointer looks past its owner.
	AActor* Hand = World->SpawnActor<AActor>();
	URuinPointerComponent* Pointer = NewObject<URuinPointerComponent>(Hand);
	Pointer->From = ERuinPointerFrom::Ray;
	Pointer->RegisterComponent();
	const auto Tick = [&](int32 Frames = 1)
	{
		for (; Frames > 0; --Frames)
		{
			Pointer->TickComponent(1 / 60.f, LEVELTICK_All, nullptr);
			// Nothing here is on the screen.
			Panel->KeepUp();
			Panel->TickComponent(1 / 60.f, LEVELTICK_All, nullptr);
			for (URuinControlComponent* Each : { Lever, Go, Gauge }) { Each->TickComponent(1 / 60.f, LEVELTICK_All, nullptr); }
		}
	};
	const auto InWorld = [&](const FVector& At) { return Root->GetComponentTransform().TransformPosition(At); };
	const auto Aim = [&](const FVector& To, const FVector& From) { Pointer->SetRay(InWorld(From), InWorld(To) - InWorld(From)); };
	const auto KnobAt = [&](double Share)
	{
		const double Turn = FMath::DegreesToRadians(90 * Share);
		return FVector(20 * FMath::Sin(Turn), 0, 20 * FMath::Cos(Turn));
	};
	const auto Shown = [](UStaticMeshComponent* Of) { return Cast<UMaterialInstanceDynamic>(Of->GetMaterial(0)); };

	// Straight above, where nothing is hit.
	Aim(FVector(0, 0, 900), FVector(0, 0, 500));
	Tick(2);
	Need(Lever->IsOnPage() && FMath::IsNearlyEqual(Lever->GetValue(), 0.2f, 0.001f), TEXT("the lever hasn't the page's value"));
	Need(Knob->GetComponentLocation().Equals(InWorld(KnobAt(0.2)), 0.05), TEXT("the knob isn't where the value has it"));
	Need(FMath::IsNearlyEqual(Gauge->GetValue(), 0.2f, 0.001f), TEXT("the gauge hasn't the page's value"));
	Need(Bones->GetBoneTransformByName(Bone, EBoneSpaces::WorldSpace).GetLocation().Equals(InWorld(FVector(0, 40, 10)), 0.05), TEXT("the bone doesn't follow the gauge"));
	Need(Player && FMath::IsNearlyEqual(Player->GetCurrentTime().AsSeconds(), 0.8, 0.02), TEXT("the sequence doesn't follow the gauge"));
	Need(Pointer->GetControl() == nullptr && !Lever->IsHovered(), TEXT("something is pointed at with nothing there"));

	// A style sheet that the game adds wins over the page's own rule, and one with nothing in it gives that back.
	const auto CapIs = [&](const FLinearColor& Color)
	{
		FLinearColor Now;
		return Shown(Cap) && Shown(Cap)->GetVectorParameterValue(FHashedMaterialParameterInfo(TEXT("Color")), Now) && Now.Equals(Color, 0.01f);
	};
	Need(View->SetStylesheet(TEXT("more"), TEXT("#go { --hue: #0000ff }")), TEXT("no page took the style sheet"));
	Need(!View->SetStylesheet(TEXT("wrong"), TEXT("#go { colour: red }")), TEXT("a style sheet with an error in it is said to be fine"));
	Tick(2);
	Need(CapIs(FLinearColor(0, 0, 1, 1)), TEXT("the button hasn't the added style sheet's color"));
	View->SetStylesheet(TEXT("more"), FString());
	Tick(2);
	Need(CapIs(FLinearColor(0, 1, 0, 1)), TEXT("the added style sheet's color stays after it's gone"));

	// Drag the knob from the side: it's held at the edge it's taken by, so it doesn't jump, and it follows off its own mesh.
	const FVector Side(60, -120, 60);
	Aim(KnobAt(0.2) + FVector(1.5, 0, 0), Side);
	Tick(3);
	Need(Pointer->GetControl() == Lever && Lever->IsHovered(), TEXT("the pointer doesn't find the lever"));
	const float Lit = Lever->GetNumber(TEXT("--lit"));
	float Glow = -1;
	Need(Lit > 0 && Lit < 1, TEXT("--lit isn't on its way"));
	Need(Shown(Knob) && Shown(Knob)->GetScalarParameterValue(FHashedMaterialParameterInfo(TEXT("Glow")), Glow) && Glow == Lit, TEXT("the material isn't given --lit"));
	Pointer->Press(0, ERuinPress::Down);
	Tick();
	Need(FMath::IsNearlyEqual(Lever->GetValue(), 0.2f, 0.001f), TEXT("the lever jumps when it's taken"));
	Aim(KnobAt(0.7), Side);
	Tick();
	Need(FMath::IsNearlyEqual(Lever->GetValue(), 0.7f, 0.101f) && Lever->GetValue() > 0.5f, TEXT("the lever doesn't follow the pointer"));
	Aim(FVector(300, 0, 0), Side);
	Tick();
	Need(Lever->GetValue() == 1 && Pointer->GetControl() == Lever, TEXT("the lever stops at its mesh's edge"));
	Need(View->GetData(TEXT("power")) == TEXT("10") || View->GetData(TEXT("power")) == TEXT("10.0"), TEXT("the game's value didn't follow the lever"));
	Need(Gauge->GetValue() == 1, TEXT("the gauge didn't follow the lever"));
	Pointer->Press(0, ERuinPress::Up);

	// A click on the button: its color changes while it's held, letting go off it isn't a click, and on it is.
	FLinearColor Hue;
	Aim(FVector(0, -40, 0), Side);
	Tick();
	Pointer->Press(0, ERuinPress::Down);
	Tick();
	Need(Go->IsPressed() && Shown(Cap) && Shown(Cap)->GetVectorParameterValue(FHashedMaterialParameterInfo(TEXT("Color")), Hue) && Hue.Equals(FLinearColor(1, 0, 0, 1), 0.01f), TEXT("the button isn't red while it's held"));
	Aim(FVector(0, 0, 900), Side);
	Tick();
	Pointer->Press(0, ERuinPress::Up);
	Tick();
	Need(Went == 0 && !Go->IsPressed(), TEXT("letting go off the button is a click"));
	Aim(FVector(0, -40, 0), Side);
	Tick();
	Pointer->Press(0, ERuinPress::Down);
	Pointer->Press(0, ERuinPress::Up);
	Tick();
	Need(Went == 1, TEXT("a click doesn't work the button"));

	// The d-pad goes from the page's own button down to the lever under the panel, and across to the button beside it.
	Aim(FVector(0, 0, 900), FVector(0, 0, 500));
	Tick();
	const auto Pad = [&](const FKey& Key)
	{
		Panel->KeyInput(Key, ERuinPress::Down);
		Panel->KeyInput(Key, ERuinPress::Up);
		Tick();
	};
	View->FocusElement(TEXT("top"));
	Pad(EKeys::Gamepad_DPad_Down);
	Need(Lever->IsFocusShown() || Go->IsFocusShown() || Gauge->IsFocusShown(), TEXT("the d-pad doesn't get to what's under the panel"));
	View->FocusElement(TEXT("lever"));
	Tick();
	Pad(EKeys::Gamepad_DPad_Right);
	Need(Go->IsFocusShown() && Lever->GetValue() == 1, TEXT("the d-pad doesn't go from the lever to the button beside it"));
	Pad(EKeys::Gamepad_DPad_Left);
	Need(Lever->IsFocusShown() && Lever->GetValue() == 1, TEXT("the d-pad doesn't go back to the lever"));

	// The left stick pulls the lever along its track, by how far it's pushed: this one's comes down to the player.
	const auto Push = [&](float X, float Y, int32 Frames)
	{
		Panel->AxisInput(EKeys::Gamepad_LeftX, X);
		Panel->AxisInput(EKeys::Gamepad_LeftY, Y);
		Tick(Frames);
	};
	Lever->Slide(0.2f);
	Tick();
	Need(FMath::IsNearlyEqual(Lever->GetValue(), 0.2f, 0.001f) && View->GetData(TEXT("power")).StartsWith(TEXT("2")), TEXT("the game's own input doesn't move the lever"));
	Push(0, -1, 31);
	const float Pulled = Lever->GetValue();
	Need(Pulled > 0.59f && Pulled < 0.81f && Lever->IsFocusShown(), TEXT("the stick doesn't pull the lever"));
	Push(0.9f, -0.4f, 4);
	Need(Lever->IsFocusShown(), TEXT("the focus leaves the lever while the stick pulls it"));
	Push(0, 0, 10);
	Push(0, 0.6f, 31);
	Need(Lever->GetValue() < Pulled && Lever->GetValue() > Pulled - 0.31f, TEXT("the stick doesn't push the lever back, slower"));
	Push(0, 0, 1);
	// Any other way it moves the focus, and what it gets to isn't pulled by the same push.
	const float Stays = Lever->GetValue();
	Push(1, 0, 2);
	Need(Go->IsFocusShown() && Lever->GetValue() == Stays, TEXT("the stick doesn't leave the lever"));
	Push(0, 0, 1);

	View->FocusElement(TEXT("go"));
	Pad(EKeys::Gamepad_FaceButton_Bottom);
	Need(Went == 2, TEXT("the gamepad doesn't press the button"));

	// One that leaves the page is hidden, and is back with it.
	View->SetBool(TEXT("gone"), true);
	Tick(2);
	Need(!Go->IsOnPage() && !Cap->IsVisible(), TEXT("the button is still there without its element"));
	View->SetBool(TEXT("gone"), false);
	Tick(2);
	Need(Go->IsOnPage() && Cap->IsVisible(), TEXT("the button isn't back with its element"));

	if (Stage) { Stage->Destroy(); }
	Hand->Destroy();
	Owner->Destroy();
	IFileManager::Get().Delete(*Page);
	return Wrong;
}
