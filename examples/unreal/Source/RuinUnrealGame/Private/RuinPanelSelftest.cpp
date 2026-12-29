#include "RuinPanelSelftest.h"

#include "Dom/JsonValue.h"
#include "Engine/World.h"
#include "HAL/FileManager.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"

#include "Ferreal/RuinView.h"
#include "RuinPanelComponent.h"
#include "RuinPointerComponent.h"

/** A see-through page in front of another: the pointer is on whichever has something where it points. */
static FString CheckSeeThrough(UWorld* World)
{
	const auto Write = [](const TCHAR* Name, const TCHAR* Html)
	{
		const FString Page = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / Name);
		FFileHelper::SaveStringToFile(Html, *Page);
		return Page;
	};
	const FString Pages[] = {
		Write(TEXT("panel-front.html"), TEXT("<style>body{margin:0}button{position:absolute;left:0;top:0;width:200px;height:300px}</style><button id=go>Go</button>")),
		Write(TEXT("panel-back.html"), TEXT("<body style='background: #123'></body>")) };
	AActor* Owner = World->SpawnActor<AActor>();
	TArray<URuinPanelComponent*> Panels;
	for (int32 I = 0; I < 2; ++I)
	{
		URuinPanelComponent* Panel = NewObject<URuinPanelComponent>(Owner);
		Panel->Page = Pages[I];
		Panel->PageSize = FIntPoint(400, 300);
		Panel->Width = 80;
		Panel->SetWorldLocation(FVector(-20 * I, 0, 12000));
		Panel->RegisterComponent();
		Panel->GetView();
		Panel->TickComponent(1 / 60.f, LEVELTICK_All, nullptr);
		Panels.Add(Panel);
	}
	URuinPointerComponent* Pointer = NewObject<URuinPointerComponent>(Owner);
	Pointer->From = ERuinPointerFrom::Ray;
	Pointer->RegisterComponent();
	const auto PanelAt = [&](const FVector2D& Point)
	{
		Pointer->SetRay(Panels[0]->PointInWorld(Point) + FVector(100, 0, 0), FVector(-1, 0, 0));
		Pointer->TickComponent(1 / 60.f, LEVELTICK_All, nullptr);
		return Pointer->GetPanel();
	};
	FString Wrong;
	const auto Need = [&](bool bRight, const TCHAR* What) { if (!bRight) { Wrong += FString::Printf(TEXT("see-through panel: %s; "), What); } };
	const FVector2D Button(100, 150), Clear(300, 150);
	Need(PanelAt(Button) == Panels[0], TEXT("its button doesn't get the pointer"));
	Need(PanelAt(Clear) == Panels[1], TEXT("it keeps the pointer from the page behind it"));
	// A press that began on it is its own until it ends.
	PanelAt(Button);
	Pointer->Press(0, ERuinPress::Down);
	Need(PanelAt(Clear) == Panels[0], TEXT("a press goes on to the page behind it"));
	Pointer->Press(0, ERuinPress::Up);
	Panels[0]->bTakesPointer = false;
	Need(PanelAt(Button) == Panels[1], TEXT("the pointer finds it when it shouldn't"));
	Panels[0]->bTakesPointer = true;
	Panels[1]->bTakesPointer = false;
	Need(PanelAt(Clear) == Panels[0], TEXT("with nothing behind it, the pointer isn't over it"));
	Owner->Destroy();
	for (const FString& Page : Pages) { IFileManager::Get().Delete(*Page); }
	return Wrong;
}

FString CheckRuinPanels(UWorld* World)
{
	const FString Page = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / TEXT("panel-selftest.html"));
	const FString Html = TEXT("<style>body{margin:0}button{display:block;width:200px;height:60px;margin:20px}</style>")
		TEXT("<button data-for=\"n in all\" data-attr-id=\"'b' + n\" data-on-activated=\"press(n)\">{{n}}</button>");
	if (!FFileHelper::SaveStringToFile(Html, *Page))
	{
		return TEXT("can't write the panel's page");
	}
	AActor* Owner = World->SpawnActor<AActor>();
	FString Wrong = CheckSeeThrough(World);
	const TPair<ERuinBend, float> Bends[] = { { ERuinBend::SideToSide, 0 }, { ERuinBend::SideToSide, 40 },
		{ ERuinBend::SideToSide, -30 }, { ERuinBend::SideToSide, 200 }, { ERuinBend::TopToBottom, 40 },
		{ ERuinBend::TopToBottom, -30 }, { ERuinBend::Dome, 40 }, { ERuinBend::Dome, -30 }, { ERuinBend::Dome, 170 } };
	for (const TPair<ERuinBend, float>& Bent : Bends)
	{
		const float Curve = Bent.Value;
		URuinPanelComponent* Panel = NewObject<URuinPanelComponent>(Owner);
		Panel->Page = Page;
		Panel->PageSize = FIntPoint(400, 300);
		Panel->Width = 80;
		Panel->Curve = Curve;
		Panel->Bend = Bent.Key;
		// Away from everything, and turned every way: what's worked out must not lean on the world's axes.
		Panel->SetWorldTransform(FTransform(FRotator(20, 130, 15), FVector(0, 0, 5000 + Curve * 10)));
		Panel->RegisterComponent();
		URuinView* View = Panel->GetView();
		TArray<int32> Pressed;
		View->SetHandler(TEXT("press"), FRuinHandler::CreateLambda([&](const TArray<TSharedPtr<FJsonValue>>& Args)
		{
			Pressed.Add((int32)Args[0]->AsNumber());
		}));
		View->SetNumbers(TEXT("all"), { 1, 2, 3 });
		const auto Tick = [&] { Panel->TickComponent(1 / 60.f, LEVELTICK_All, nullptr); };
		const auto Fail = [&](const TCHAR* What) { Wrong += FString::Printf(TEXT("panel curved %.0f (%s): %s; "), Curve, *UEnum::GetValueAsString(Bent.Key), What); };
		Tick();

		// From the middle of its curve or in front of it, each point of the page is where it's drawn.
		const FVector Eye = Panel->GetComponentTransform().TransformPosition(FVector(Curve > 90 ? 20 : 90, 0, 3));
		for (const FVector2D Point : { FVector2D(200, 150), FVector2D(12, 9), FVector2D(388, 20), FVector2D(30, 290) })
		{
			FVector2D Met;
			float Distance = 0;
			const FVector There = Panel->PointInWorld(Point);
			if (!Panel->Trace(Eye, There - Eye, Met, Distance) || !Met.Equals(Point, 0.05) || !FMath::IsNearlyEqual(Distance, FVector::Dist(Eye, There), 0.05))
			{
				Fail(TEXT("a ray misses the point it's aimed at"));
			}
		}
		FVector2D Met;
		float Distance = 0;
		if (Curve == 0 && Panel->Trace(Eye - (Eye - Panel->GetComponentLocation()) * 2, Eye - Panel->GetComponentLocation(), Met, Distance))
		{
			Fail(TEXT("a ray from behind meets it"));
		}

		// The pointer presses the second button.
		FBox2D Where;
		if (!View->GetElementRect(TEXT("b2"), Where))
		{
			Fail(TEXT("the list's second row isn't drawn"));
			continue;
		}
		URuinPointerComponent* Pointer = NewObject<URuinPointerComponent>(Owner);
		Pointer->From = ERuinPointerFrom::Ray;
		Pointer->RegisterComponent();
		Pointer->SetRay(Eye, Panel->PointInWorld(Where.GetCenter()) - Eye);
		Pointer->TickComponent(1 / 60.f, LEVELTICK_All, nullptr);
		Pointer->Press(0, ERuinPress::Down);
		Pointer->Press(0, ERuinPress::Up);
		Tick();
		if (Pointer->GetPanel() != Panel || Pressed != TArray<int32>{ 2 })
		{
			Fail(TEXT("the pointer didn't press its button"));
		}

		// A gamepad goes down from there and presses the third, by Unreal's names for its buttons.
		Pressed.Reset();
		View->FocusElement(TEXT("b2"));
		for (const FKey& Key : { EKeys::Gamepad_DPad_Down, EKeys::Gamepad_FaceButton_Bottom })
		{
			Panel->KeyInput(Key, ERuinPress::Down);
			Panel->KeyInput(Key, ERuinPress::Up);
			Tick();
		}
		if (Pressed != TArray<int32>{ 3 })
		{
			Fail(TEXT("the gamepad didn't press its button"));
		}

		// The focus goes on by itself from the first to the second, and Y, which does A's job, presses that.
		Pressed.Reset();
		View->FocusElement(TEXT("b1"));
		const FKey Top = EKeys::Gamepad_FaceButton_Top;
		if (View->SetPadButton(Top, EKeys::Gamepad_FaceButton_Bottom) != ERuinChange::Changed
			|| View->SetPadButton(Top, EKeys::Gamepad_FaceButton_Bottom) != ERuinChange::Unchanged
			|| View->SetPadButton(EKeys::A, EKeys::Gamepad_FaceButton_Bottom) != ERuinChange::Failed
			|| View->SetInputTime(ERuinInputTime::Scan, 0.015) != ERuinChange::Changed
			|| View->GetInputTime(ERuinInputTime::Scan) != 0.015)
		{
			Fail(TEXT("it doesn't keep how long input waits, or what a button does"));
		}
		for (int32 Step = 0; Step < 2; ++Step)
		{
			// With no graphics card nobody sees the panel, and only one that's used goes on: a stick at rest will do.
			Panel->AxisInput(EKeys::Gamepad_LeftX, 0);
			Tick();
		}
		Panel->KeyInput(Top, ERuinPress::Down);
		Panel->KeyInput(Top, ERuinPress::Up);
		Tick();
		if (Pressed != TArray<int32>{ 2 })
		{
			Fail(TEXT("one switch didn't press the button that the focus went on to"));
		}
		Pointer->DestroyComponent();
		Panel->DestroyComponent();
	}
	Owner->Destroy();
	IFileManager::Get().Delete(*Page);
	return Wrong;
}
