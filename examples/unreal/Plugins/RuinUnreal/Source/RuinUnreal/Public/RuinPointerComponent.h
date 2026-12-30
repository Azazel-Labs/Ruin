// What a player points at Ruin panels and controls in the world with. Put it on the player's pawn or controller. Each frame
// it finds the panel its ray meets first, with nothing in the way, or the control (URuinControlComponent) that is in the way,
// and moves the pointer of its page. Where a page is see-through, it goes on to the page or the control behind it.

#pragma once

#include "CoreMinimal.h"
#include "Components/ActorComponent.h"
#include "InputCoreTypes.h"
#include "RuinEnums.h"
#include "RuinPointerComponent.generated.h"

class URuinControlComponent;
class URuinPanelComponent;

UENUM(BlueprintType)
enum class ERuinPointerFrom : uint8
{
	/** The mouse's cursor, of the player who has the owner. */
	Cursor,
	/** The middle of that player's screen. */
	ScreenCenter,
	/** The ray SetRay gave: a motion controller's, or a pointer of the game's own. */
	Ray,
};

UCLASS(ClassGroup = (Ruin), meta = (BlueprintSpawnableComponent, DisplayName = "Ruin Pointer"))
class RUINUNREAL_API URuinPointerComponent : public UActorComponent
{
	GENERATED_BODY()

public:
	URuinPointerComponent();

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	ERuinPointerFrom From = ERuinPointerFrom::Cursor;

	/**
	 * Whether it points at nothing while its player uses a gamepad, until the mouse moves: a gamepad works a panel by the
	 * focus (URuinPanelComponent::KeyInput and AxisInput), not by a cursor. Only for a pointer that's the mouse's.
	 */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	bool bAwayForGamepad = true;

	/** How far it reaches, in cm. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	float Reach = 500;

	/** What a panel can be behind, and how a control is hit. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	TEnumAsByte<ECollisionChannel> Blocking = ECC_Visibility;

	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void SetRay(const FVector& Start, const FVector& Direction);

	/** Presses or lets go: 0 the primary button, 1 the secondary, 2 the middle. Returns whether a page took it. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool Press(int32 Button, ERuinPress Press);
	UE_DEPRECATED(5.0, "Say ERuinPress::Down for true, and ERuinPress::Up for false.")
	bool Press(int32 Button, bool bDown) { return Press(Button, bDown ? ERuinPress::Down : ERuinPress::Up); }

	/** Turns the wheel, in notches: more than 0 scrolls down. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool Wheel(float Notches);

	/** The panel it points at, if any. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	URuinPanelComponent* GetPanel() const { return Over.Get(); }

	/** The control the game draws that it points at, if any. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	URuinControlComponent* GetControl() const { return On.Get(); }

	virtual void TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction) override;
	virtual void EndPlay(const EEndPlayReason::Type Reason) override;

private:
	/** Looks at which device the player uses, for bAwayForGamepad. */
	void FollowDevice();
	void Follow();
	bool FindRay(FVector& OutStart, FVector& OutDirection) const;
	/** The first thing in the way, no further than Distance. */
	bool TraceTo(const FVector& Start, const FVector& Direction, float Distance, FHitResult& Hit) const;

	TWeakObjectPtr<URuinPanelComponent> Over;
	TWeakObjectPtr<URuinControlComponent> On;
	FVector2D At = FVector2D::ZeroVector;
	FVector RayStart = FVector::ZeroVector;
	FVector RayDirection = FVector::ForwardVector;
	int32 Held = 0;
	bool bAway = false;
	FVector2D MouseAt = FVector2D(-1, -1);
	uint32 GamepadInputs = 0;
};
