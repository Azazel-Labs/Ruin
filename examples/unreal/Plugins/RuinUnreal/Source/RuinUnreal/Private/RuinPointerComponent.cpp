#include "RuinPointerComponent.h"

#include "Engine/World.h"
#include "GameFramework/Pawn.h"
#include "GameFramework/PlayerController.h"
#include "UObject/UObjectIterator.h"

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

void URuinPointerComponent::TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction)
{
	Super::TickComponent(DeltaTime, TickType, ThisTickFunction);
	FVector Start, Direction;
	URuinPanelComponent* Found = nullptr;
	FVector2D Point = FVector2D::ZeroVector;
	if (FindRay(Start, Direction))
	{
		float Nearest = Reach;
		// A press keeps its panel until it's let go, as a button does on a screen.
		URuinPanelComponent* Kept = Held > 0 ? Over.Get() : nullptr;
		for (TObjectIterator<URuinPanelComponent> It; It; ++It)
		{
			FVector2D There;
			float Distance = 0;
			if (It->GetWorld() == GetWorld() && It->IsVisible() && (!Kept || Kept == *It)
				&& It->Trace(Start, Direction, There, Distance) && Distance < Nearest)
			{
				Nearest = Distance;
				Found = *It;
				Point = There;
			}
		}
		if (Found && !Kept)
		{
			FCollisionQueryParams Except(SCENE_QUERY_STAT(RuinPointer), false, GetOwner());
			if (const AController* Controller = Cast<AController>(GetOwner()))
			{
				Except.AddIgnoredActor(Controller->GetPawn());
			}
			FHitResult Hit;
			if (GetWorld()->LineTraceSingleByChannel(Hit, Start, Start + Direction * FMath::Max(Nearest - 0.5f, 0.f), Blocking, Except))
			{
				Found = nullptr;
			}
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
	Over = Found;
	if (Found)
	{
		At = Point;
		Found->PointerMove(Point);
	}
}

bool URuinPointerComponent::Press(int32 Button, bool bDown)
{
	URuinPanelComponent* Panel = Over.Get();
	if (!Panel)
	{
		Held = 0;
		return false;
	}
	Held = FMath::Max(Held + (bDown ? 1 : -1), 0);
	return Panel->PointerButton(At, Button, bDown);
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
	Over = nullptr;
	Super::EndPlay(Reason);
}
