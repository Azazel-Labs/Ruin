// A page's control that the game draws in its world: a lever, a big button, a gauge. The page has the control, with
// `appearance: host(brass-lever)` in its CSS; this component is what's seen and touched of it. What's attached under it is
// its picture, and what the pointer hits:
//
//     Lever = CreateDefaultSubobject<URuinControlComponent>(TEXT("Lever"));
//     Lever->Element = TEXT("throttle");                                                  // <input type=range id=throttle>
//     Lever->Track = FRuinTrack::Arc(Knob, FVector::ZeroVector, FVector::RightVector, 70); // how the knob swings
//     Lever->Carry(Handle);                                                               // a mesh that goes with it
//     Lever->DriveMaterial(TEXT("--lit"), TEXT("Glow"));                                  // a property that CSS transitions
//
// The page keeps its value, its hover, press and focus, the keyboard and gamepad, and its handlers. URuinPointerComponent
// finds it by the line trace it makes anyway; a pointer of the game's own calls PointerMove and PointerButton.

#pragma once

#include "CoreMinimal.h"
#include "Components/SceneComponent.h"
#include "RuinEnums.h"
#include "RuinControlComponent.generated.h"

class UMaterialInstanceDynamic;
class UMovieSceneSequencePlayer;
class UPoseableMeshComponent;
class UPrimitiveComponent;
class URuinPanelComponent;
class URuinView;

UENUM(BlueprintType)
enum class ERuinTrack : uint8
{
	/** It isn't dragged along anything: a button, a gauge. */
	None,
	/** Straight: a fader. */
	Line,
	/** About a hinge: a lever, a dial. */
	Arc,
	/** Over a flat face: a joystick, a touch pad. */
	Pad,
};

/** The way a control's handle goes as its value goes from its lowest to its highest, in the component's own space. */
USTRUCT(BlueprintType)
struct RUINUNREAL_API FRuinTrack
{
	GENERATED_BODY()

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	ERuinTrack Kind = ERuinTrack::None;

	/** Where the handle is at the lowest value: what a hand holds, not where it's hinged. A pad's top left corner. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin", meta = (EditCondition = "Kind != ERuinTrack::None"))
	FVector Start = FVector::ZeroVector;

	/** Where it is at the highest, for a line. A pad's top right corner. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin", meta = (EditCondition = "Kind == ERuinTrack::Line || Kind == ERuinTrack::Pad"))
	FVector End = FVector::ZeroVector;

	/** A pad's bottom left corner. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin", meta = (EditCondition = "Kind == ERuinTrack::Pad"))
	FVector Bottom = FVector::ZeroVector;

	/** The hinge, for an arc, what it turns about there, and how far: as a rotation about that axis, so less than 0 is the other way. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin", meta = (EditCondition = "Kind == ERuinTrack::Arc"))
	FVector Pivot = FVector::ZeroVector;
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin", meta = (EditCondition = "Kind == ERuinTrack::Arc"))
	FVector Axis = FVector::RightVector;
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin", meta = (EditCondition = "Kind == ERuinTrack::Arc"))
	float Degrees = 90;

	static FRuinTrack Line(const FVector& Start, const FVector& End);
	static FRuinTrack Arc(const FVector& Start, const FVector& Pivot, const FVector& Axis, float Degrees);
	static FRuinTrack Pad(const FVector& TopLeft, const FVector& TopRight, const FVector& BottomLeft);

	/** How far something on the track has moved from where it is at 0, at fraction At. */
	FTransform Motion(float At) const;

	/** As URuinView::TrackAt takes it. */
	TArray<float> Numbers() const;
};

DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FRuinControlChanged, URuinControlComponent*, Control);

UCLASS(ClassGroup = (Ruin), meta = (BlueprintSpawnableComponent, DisplayName = "Ruin Control"))
class RUINUNREAL_API URuinControlComponent : public USceneComponent
{
	GENERATED_BODY()

public:
	URuinControlComponent();

	/** The control's `id` on the page. Its CSS says `appearance: host(...)`, any name. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin")
	FString Element;

	/** The panel whose page has it: the owner's first when none. For a page that isn't on a panel, call SetView. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	TObjectPtr<URuinPanelComponent> Panel;

	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	FRuinTrack Track;

	/**
	 * One mesh with several controls on it isn't attached under any: it's named here, and the bone of it that's this
	 * control's (none for the whole mesh).
	 */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	TObjectPtr<UPrimitiveComponent> HitOn;
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	FName HitBone;

	/** How much of its track a gamepad's stick pulls it along in a second, pushed all the way. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	float PullSpeed = 1;

	/** Its value, how it's used or a property it drives changed. */
	UPROPERTY(BlueprintAssignable, Category = "Ruin")
	FRuinControlChanged OnChanged;

	// What follows it. Property is "value" (0 to 1) or a custom property of the element's CSS, "--lit" say: register it with
	// @property and transition it, and it moves here as it would there.

	/** Part goes along the track with a property: at 0 it's where it is now. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void Carry(USceneComponent* Part, const FString& Property = TEXT("value"));

	/** Bone of On goes along the track, and what's below it with it. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void DriveBone(const FString& Property, FName Bone, UPoseableMeshComponent* On);

	/** A parameter of the materials of On, or of everything under the control: a scalar for a number, a vector for a color. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void DriveMaterial(const FString& Property, FName Parameter, UPrimitiveComponent* On = nullptr);

	/** A sequence is at its start at 0 and its end at 1: whatever an artist keyed follows the control. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void DriveSequence(const FString& Property, UMovieSceneSequencePlayer* Player);

	/** Anything else: To is called with the number at first, and whenever it changes. */
	void Drive(const FString& Property, TFunction<void(float)> To);

	/** From 0 to 1, as the page's last frame has it; 0 for a control without one. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	float GetValue() const { return FMath::Max(Value, 0.f); }
	/** A property's number: "value", or "--lit". 0 when it has none. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	float GetNumber(const FString& Property) const;
	UFUNCTION(BlueprintPure, Category = "Ruin")
	bool IsHovered() const { return (State & 1) != 0; }
	UFUNCTION(BlueprintPure, Category = "Ruin")
	bool IsPressed() const { return (State & 2) != 0; }
	/** Whether a gamepad or the keyboard is on it, and shows it. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	bool IsFocusShown() const { return (State & 8) != 0; }
	UFUNCTION(BlueprintPure, Category = "Ruin")
	bool IsChecked() const { return (State & 16) != 0; }
	UFUNCTION(BlueprintPure, Category = "Ruin")
	bool IsDisabled() const { return (State & 32) != 0; }
	/** Whether the page has it now. What's under the component is hidden when it hasn't. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	bool IsOnPage() const { return bOnPage; }

	/** For a page that isn't on a panel. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void SetView(URuinView* InView);
	UFUNCTION(BlueprintPure, Category = "Ruin")
	URuinView* GetView() const;

	/** The control a trace hit, if it hit one: Hit's component is under it, or is its HitOn. */
	static URuinControlComponent* Find(const UPrimitiveComponent* Hit, FName Bone = NAME_None);

	/**
	 * Moves a slider to Share of its way, from 0 to 1, by an input of the game's own, with no pointer and wherever the focus
	 * is: a trigger, a lean, a hand in VR. The page takes it as its user's change. Returns whether it did.
	 */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool Slide(float Share);
	/** Whether a stick can pull it now: it's a slider with a track, and has the focus. */
	bool TakesStick() const;
	/** Which way a stick is pushed to raise it, right and up: the way it goes seen from the front of its panel, up for away. */
	FVector2D Way() const;

	/** The pointer's ray, while it's on the control or something pressed there is still held. Aim: whether it hits it. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool PointerMove(const FVector& Start, const FVector& Direction, ERuinAim Aim = ERuinAim::On);
	UE_DEPRECATED(5.0, "Say ERuinAim::On for true, and ERuinAim::Off for false.")
	bool PointerMove(const FVector& Start, const FVector& Direction, bool bOn) { return PointerMove(Start, Direction, bOn ? ERuinAim::On : ERuinAim::Off); }
	/** Presses or lets go: 0 the primary button, 1 the secondary, 2 the middle. Returns whether the page took it. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool PointerButton(int32 Button, ERuinPress Press);
	UE_DEPRECATED(5.0, "Say ERuinPress::Down for true, and ERuinPress::Up for false.")
	bool PointerButton(int32 Button, bool bDown) { return PointerButton(Button, bDown ? ERuinPress::Down : ERuinPress::Up); }
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void PointerLeave();

	virtual void BeginPlay() override;
	virtual void EndPlay(const EEndPlayReason::Type Reason) override;
	virtual void TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction) override;

private:
	struct FDrive
	{
		FString Property;
		TFunction<void(TConstArrayView<float>)> To;
		TArray<float> Last;
	};
	void AddDrive(const FString& Property, TFunction<void(TConstArrayView<float>)> To);
	/** A property's number, a color's four, or none. */
	TArray<float> Read(const FString& Property) const;
	/** Tells the page that this component draws the element, or doesn't any more. */
	void SetDraws(bool bOn);
	void Place();
	bool IsSeen() const;
	bool Point(int32 Phase, int32 Button);

	TArray<FDrive> Drives;
	TWeakObjectPtr<URuinView> View;
	/** The view that was told, and of which element. */
	TWeakObjectPtr<URuinView> Told;
	FString ToldOf;
	float Value = -1;
	int32 State = 0;
	bool bOnPage = true;
	/** Where the pointer is along it, whether it's on it, and how far from the handle it took hold. */
	FVector2f At = FVector2f(0.5f, 0.5f);
	bool bPointerOn = false;
	int32 Held = 0;
	float Grip = 0;
	FBox2f Placed = FBox2f(ForceInit);
};
