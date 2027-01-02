#include "RuinPointerComponent.h"

#include "Engine/World.h"
#include "GameFramework/InputDeviceSubsystem.h"
#include "GameFramework/Pawn.h"
#include "GameFramework/PlayerController.h"
#include "UObject/UObjectIterator.h"

#include "RuinControlComponent.h"
#include "RuinPanelComponent.h"

URuinPointerComponent::URuinPointerComponent()
{
	PrimaryComponentTick.bCanEverTick = true;
	// Before the panels, which show in the same frame what it hovers.
	PrimaryComponentTick.TickGroup = TG_PrePhysics;
}

void URuinPointerComponent::SetRay(const FVector& Start, const FVector& Direction)
{
	RayStart = Start;
	RayDirection = Direction.GetSafeNormal();
}

void URuinPointerComponent::FollowDevice()
{
	const APawn* Pawn = Cast<APawn>(GetOwner());
	const APlayerController* Player = Cast<APlayerController>(Pawn ? Pawn->GetController() : GetOwner());
	if (!Player || !bAwayForGamepad || From != ERuinPointerFrom::Cursor)
	{
		bAway = false;
		return;
	}
	FVector2D Mouse;
	if (Player->GetMousePosition(Mouse.X, Mouse.Y) && !Mouse.Equals(MouseAt, 1))
	{
		MouseAt = Mouse;
		bAway = false;
	}
	const UInputDeviceSubsystem* Devices = UInputDeviceSubsystem::Get();
	if (GamepadInputs != URuinPanelComponent::GetGamepadInputs()
		|| (Devices && Devices->GetMostRecentlyUsedHardwareDevice(Player->GetPlatformUserId()).PrimaryDeviceType == EHardwareDevicePrimaryType::Gamepad))
	{
		GamepadInputs = URuinPanelComponent::GetGamepadInputs();
		bAway = true;
	}
}

bool URuinPointerComponent::FindRay(FVector& OutStart, FVector& OutDirection) const
{
	if (From == ERuinPointerFrom::Ray)
	{
		OutStart = RayStart;
		OutDirection = RayDirection;
		return true;
	}
	const APawn* Pawn = Cast<APawn>(GetOwner());
	const APlayerController* Player = Cast<APlayerController>(Pawn ? Pawn->GetController() : GetOwner());
	if (!Player || !Player->IsLocalController())
	{
		return false;
	}
	if (From == ERuinPointerFrom::Cursor)
	{
		return Player->DeprojectMousePositionToWorld(OutStart, OutDirection);
	}
	int32 Width = 0, Height = 0;
	Player->GetViewportSize(Width, Height);
	return Width > 0 && Player->DeprojectScreenPositionToWorld(Width * 0.5f, Height * 0.5f, OutStart, OutDirection);
}

bool URuinPointerComponent::TraceTo(const FVector& Start, const FVector& Direction, float Distance, FHitResult& Hit) const
{
	FCollisionQueryParams Except(SCENE_QUERY_STAT(RuinPointer), false, GetOwner());
	if (const AController* Controller = Cast<AController>(GetOwner()))
	{
		Except.AddIgnoredActor(Controller->GetPawn());
	}
	return GetWorld()->LineTraceSingleByChannel(Hit, Start, Start + Direction * FMath::Max(Distance, 0.f), Blocking, Except);
}

void URuinPointerComponent::TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction)
{
	Super::TickComponent(DeltaTime, TickType, ThisTickFunction);
	FollowDevice();
	Follow();
}

void URuinPointerComponent::Follow()
{
	FVector Start, Direction;
	URuinPanelComponent* Found = nullptr;
	URuinControlComponent* Control = nullptr;
	FVector2D Point = FVector2D::ZeroVector;
	const bool bRay = !bAway && FindRay(Start, Direction);
	if (URuinControlComponent* Pressed = Held > 0 ? On.Get() : nullptr)
	{
		// A press keeps its control until it's let go, too. A slider's goes on along its track off the control.
		if (bRay)
		{
			FHitResult Hit;
			const bool bMeets = TraceTo(Start, Direction, Reach, Hit) && URuinControlComponent::Find(Hit.GetComponent(), Hit.BoneName) == Pressed;
			Pressed->PointerMove(Start, Direction, bMeets ? ERuinAim::On : ERuinAim::Off);
		}
		return;
	}
	if (bRay)
	{
		struct FMet { URuinPanelComponent* Panel; FVector2D Point; float Distance; };
		TArray<FMet> Met;
		// A press keeps its panel until it's let go, as a button does on a screen.
		URuinPanelComponent* Kept = Held > 0 ? Over.Get() : nullptr;
		for (TObjectIterator<URuinPanelComponent> It; It; ++It)
		{
			FVector2D There;
			float Distance = 0;
			if (It->IsRegistered() && It->GetWorld() == GetWorld() && It->IsVisible() && (Kept ? Kept == *It : It->bTakesPointer)
				&& It->Trace(Start, Direction, There, Distance) && Distance < Reach)
			{
				Met.Add({ *It, There, Distance });
			}
		}
		Met.Sort([](const FMet& A, const FMet& B) { return A.Distance < B.Distance; });
		FHitResult Hit;
		const bool bHit = !Kept && TraceTo(Start, Direction, Reach, Hit);
		// The first panel that isn't behind anything and has something there. Where a page is see-through, what's behind
		// it is next: another page, or a control.
		const FMet* Clear = nullptr;
		for (const FMet& Each : Met)
		{
			if (bHit && Hit.Distance < Each.Distance - 0.5f)
			{
				break;
			}
			if (Kept || Each.Panel->HasAt(Each.Point))
			{
				Found = Each.Panel;
				Point = Each.Point;
				break;
			}
			Clear = Clear ? Clear : &Each;
		}
		if (!Found && bHit)
		{
			Control = URuinControlComponent::Find(Hit.GetComponent(), Hit.BoneName);
			Control = Control && Control->IsOnPage() ? Control : nullptr;
		}
		if (!Found && !Control && Clear)
		{
			// Nothing behind it wants the pointer, so it's still over this page, which scrolls by its wheel, say.
			Found = Clear->Panel;
			Point = Clear->Point;
		}
	}
	if (Held > 0 && !Found)
	{
		return;
	}
	if (URuinPanelComponent* Last = Over.Get(); Last && Last != Found)
	{
		Last->PointerLeave();
	}
	if (URuinControlComponent* Last = On.Get(); Last && Last != Control)
	{
		Last->PointerLeave();
	}
	Over = Found;
	On = Control;
	if (Control)
	{
		Control->PointerMove(Start, Direction);
	}
	if (Found)
	{
		At = Point;
		Found->PointerMove(Point);
	}
}

bool URuinPointerComponent::Press(int32 Button, ERuinPress Press)
{
	if (Press == ERuinPress::Held) { return false; }
	const bool bDown = Press == ERuinPress::Down;
	if (bAway && bDown)
	{
		// The mouse is used again.
		bAway = false;
		Follow();
	}
	URuinPanelComponent* Panel = Over.Get();
	URuinControlComponent* Control = On.Get();
	if (!Panel && !Control)
	{
		Held = 0;
		return false;
	}
	Held = FMath::Max(Held + (bDown ? 1 : -1), 0);
	return Control ? Control->PointerButton(Button, Press) : Panel->PointerButton(At, Button, Press);
}

bool URuinPointerComponent::Wheel(float Notches)
{
	URuinPanelComponent* Panel = Over.Get();
	return Panel && Panel->PointerWheel(0, Notches);
}

void URuinPointerComponent::EndPlay(const EEndPlayReason::Type Reason)
{
	if (URuinPanelComponent* Panel = Over.Get())
	{
		Panel->PointerLeave();
	}
	if (URuinControlComponent* Control = On.Get())
	{
		Control->PointerLeave();
	}
	Over = nullptr;
	On = nullptr;
	Super::EndPlay(Reason);
}
