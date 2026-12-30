#include "RuinControlComponent.h"

#include "Components/PoseableMeshComponent.h"
#include "Components/PrimitiveComponent.h"
#include "Engine/World.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "MovieSceneSequencePlayer.h"
#include "UObject/UObjectIterator.h"

#include "Ferreal/RuinView.h"
#include "RuinPanelComponent.h"

FRuinTrack FRuinTrack::Line(const FVector& Start, const FVector& End)
{
	FRuinTrack Track;
	Track.Kind = ERuinTrack::Line;
	Track.Start = Start;
	Track.End = End;
	return Track;
}

FRuinTrack FRuinTrack::Arc(const FVector& Start, const FVector& Pivot, const FVector& Axis, float Degrees)
{
	FRuinTrack Track;
	Track.Kind = ERuinTrack::Arc;
	Track.Start = Start;
	Track.Pivot = Pivot;
	Track.Axis = Axis;
	Track.Degrees = Degrees;
	return Track;
}

FRuinTrack FRuinTrack::Pad(const FVector& TopLeft, const FVector& TopRight, const FVector& BottomLeft)
{
	FRuinTrack Track;
	Track.Kind = ERuinTrack::Pad;
	Track.Start = TopLeft;
	Track.End = TopRight;
	Track.Bottom = BottomLeft;
	return Track;
}

FTransform FRuinTrack::Motion(float At) const
{
	if (Kind == ERuinTrack::Line)
	{
		return FTransform((End - Start) * At);
	}
	if (Kind == ERuinTrack::Arc)
	{
		const FQuat Turn(Axis.GetSafeNormal(), FMath::DegreesToRadians((double)Degrees * At));
		return FTransform(Turn, Pivot - Turn.RotateVector(Pivot));
	}
	return FTransform::Identity;
}

TArray<float> FRuinTrack::Numbers() const
{
	const auto All = [this](const FVector& A, const FVector& B, const FVector& C)
	{
		return TArray<float>{ (float)Kind, (float)A.X, (float)A.Y, (float)A.Z, (float)B.X, (float)B.Y, (float)B.Z, (float)C.X, (float)C.Y, (float)C.Z, Degrees };
	};
	switch (Kind)
	{
	case ERuinTrack::Line: return All(Start, End, FVector::ZeroVector);
	case ERuinTrack::Arc: return All(Pivot, Axis, Start - Pivot);
	case ERuinTrack::Pad: return All(Start, End - Start, Bottom - Start);
	default: return {};
	}
}

URuinControlComponent::URuinControlComponent()
{
	PrimaryComponentTick.bCanEverTick = true;
	// After its panel, which has the page's frame by then: see BeginPlay.
	PrimaryComponentTick.TickGroup = TG_PostPhysics;
}

void URuinControlComponent::BeginPlay()
{
	Super::BeginPlay();
	if (!Panel && !View.IsValid() && GetOwner())
	{
		Panel = GetOwner()->FindComponentByClass<URuinPanelComponent>();
	}
	if (Panel)
	{
		AddTickPrerequisiteComponent(Panel);
	}
	// Before the page's first frame, so that it never shows there.
	SetDraws(true);
}

void URuinControlComponent::EndPlay(const EEndPlayReason::Type Reason)
{
	PointerLeave();
	SetDraws(false);
	Super::EndPlay(Reason);
}

void URuinControlComponent::SetView(URuinView* InView)
{
	SetDraws(false);
	View = InView;
	Panel = nullptr;
	SetDraws(true);
}

URuinView* URuinControlComponent::GetView() const
{
	return View.IsValid() ? View.Get() : Panel ? Panel->GetView() : nullptr;
}

void URuinControlComponent::SetDraws(bool bOn)
{
	URuinView* Now = bOn && !Element.IsEmpty() ? GetView() : nullptr;
	if (Told.Get() == Now && (!Now || ToldOf == Element))
	{
		return;
	}
	if (URuinView* Before = Told.Get())
	{
		Before->DrawControl(ToldOf, false);
	}
	Told = Now;
	ToldOf = Element;
	if (Now)
	{
		Now->DrawControl(Element, true);
	}
}

void URuinControlComponent::AddDrive(const FString& Property, TFunction<void(TConstArrayView<float>)> To)
{
	Drives.Add({ Property, MoveTemp(To), {} });
}

void URuinControlComponent::Drive(const FString& Property, TFunction<void(float)> To)
{
	AddDrive(Property, [To = MoveTemp(To)](TConstArrayView<float> Numbers)
	{
		if (Numbers.Num() == 1) { To(Numbers[0]); }
	});
}

void URuinControlComponent::Carry(USceneComponent* Part, const FString& Property)
{
	if (!Part)
	{
		return;
	}
	// Where it is at 0, in the control's space: its own parent can be anything, and move.
	const FTransform Rest = Part->GetComponentTransform().GetRelativeTransform(GetComponentTransform());
	Drive(Property, [this, Rest, Part = TWeakObjectPtr<USceneComponent>(Part)](float To)
	{
		if (USceneComponent* Moved = Part.Get())
		{
			Moved->SetWorldTransform(Rest * Track.Motion(To) * GetComponentTransform());
		}
	});
}

void URuinControlComponent::DriveBone(const FString& Property, FName Bone, UPoseableMeshComponent* On)
{
	if (!On || On->GetBoneIndex(Bone) == INDEX_NONE)
	{
		UE_LOG(LogTemp, Warning, TEXT("Ruin: %s has no bone %s to drive"), *GetNameSafe(On), *Bone.ToString());
		return;
	}
	const FTransform Rest = On->GetBoneTransformByName(Bone, EBoneSpaces::WorldSpace).GetRelativeTransform(GetComponentTransform());
	Drive(Property, [this, Rest, Bone, On = TWeakObjectPtr<UPoseableMeshComponent>(On)](float To)
	{
		if (UPoseableMeshComponent* Mesh = On.Get())
		{
			Mesh->SetBoneTransformByName(Bone, Rest * Track.Motion(To) * GetComponentTransform(), EBoneSpaces::WorldSpace);
		}
	});
}

void URuinControlComponent::DriveMaterial(const FString& Property, FName Parameter, UPrimitiveComponent* On)
{
	AddDrive(Property, [this, Parameter, bAll = On == nullptr, On = TWeakObjectPtr<UPrimitiveComponent>(On)](TConstArrayView<float> Numbers)
	{
		TArray<UPrimitiveComponent*> All;
		if (bAll)
		{
			TArray<USceneComponent*> Under;
			GetChildrenComponents(true, Under);
			for (USceneComponent* Each : Under)
			{
				if (UPrimitiveComponent* Primitive = Cast<UPrimitiveComponent>(Each)) { All.Add(Primitive); }
			}
		}
		else if (On.IsValid())
		{
			All.Add(On.Get());
		}
		for (UPrimitiveComponent* Each : All)
		{
			for (int32 Slot = 0; Slot < Each->GetNumMaterials(); ++Slot)
			{
				// The instance it has already, or one of its own.
				UMaterialInstanceDynamic* To = Each->GetMaterial(Slot) ? Each->CreateAndSetMaterialInstanceDynamic(Slot) : nullptr;
				if (!To)
				{
					continue;
				}
				if (Numbers.Num() == 4)
				{
					// CSS colors are sRGB-encoded and a material's are linear.
					const FLinearColor Color = FLinearColor(FColor(FMath::RoundToInt(Numbers[0] * 255), FMath::RoundToInt(Numbers[1] * 255), FMath::RoundToInt(Numbers[2] * 255)));
					To->SetVectorParameterValue(Parameter, Color.CopyWithNewOpacity(Numbers[3]));
				}
				else
				{
					To->SetScalarParameterValue(Parameter, Numbers[0]);
				}
			}
		}
	});
}

void URuinControlComponent::DriveSequence(const FString& Property, UMovieSceneSequencePlayer* Player)
{
	Drive(Property, [Player = TWeakObjectPtr<UMovieSceneSequencePlayer>(Player)](float To)
	{
		if (UMovieSceneSequencePlayer* Playing = Player.Get())
		{
			const double Seconds = Playing->GetStartTime().AsSeconds() + Playing->GetDuration().AsSeconds() * FMath::Clamp(To, 0.f, 1.f);
			Playing->SetPlaybackPosition(FMovieSceneSequencePlaybackParams((float)Seconds, EUpdatePositionMethod::Scrub));
		}
	});
}

TArray<float> URuinControlComponent::Read(const FString& Property) const
{
	if (!Property.StartsWith(TEXT("--")))
	{
		return Value >= 0 ? TArray<float>{ Value } : TArray<float>();
	}
	URuinView* Page = GetView();
	return Page ? Page->CustomValue(Element, Property) : TArray<float>();
}

float URuinControlComponent::GetNumber(const FString& Property) const
{
	const TArray<float> Numbers = Read(Property);
	return Numbers.Num() == 1 ? Numbers[0] : 0;
}

bool URuinControlComponent::IsSeen() const
{
	if (HitOn && HitOn->WasRecentlyRendered(0.5f))
	{
		return true;
	}
	TArray<USceneComponent*> Under;
	GetChildrenComponents(true, Under);
	return Under.ContainsByPredicate([](const USceneComponent* Each)
	{
		const UPrimitiveComponent* Primitive = Cast<UPrimitiveComponent>(Each);
		return Primitive && Primitive->WasRecentlyRendered(0.5f);
	});
}

void URuinControlComponent::TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction)
{
	Super::TickComponent(DeltaTime, TickType, ThisTickFunction);
	SetDraws(true);
	URuinView* Page = GetView();
	if (!Page)
	{
		return;
	}
	if (Panel && (!bOnPage || IsSeen()))
	{
		// The page goes on while any of its controls is seen, wherever its panel is.
		Panel->KeepUp();
	}
	const TArray<float> Now = Page->ControlState(Element);
	const bool bNow = Now.Num() == 2;
	bool bChanged = bNow != bOnPage;
	if (bChanged)
	{
		bOnPage = bNow;
		SetVisibility(bOnPage, true);
	}
	if (!bOnPage)
	{
		if (bChanged) { OnChanged.Broadcast(this); }
		return;
	}
	bChanged |= Value != Now[0] || State != (int32)Now[1];
	Value = Now[0];
	State = (int32)Now[1];
	for (FDrive& Each : Drives)
	{
		TArray<float> Numbers = Read(Each.Property);
		if (!Numbers.IsEmpty() && Numbers != Each.Last)
		{
			Each.Last = Numbers;
			Each.To(Numbers);
			bChanged = true;
		}
	}
	Place();
	if (bChanged)
	{
		OnChanged.Broadcast(this);
	}
}

void URuinControlComponent::Place()
{
	if (!Panel)
	{
		return;
	}
	FBox Around(ForceInit);
	TArray<USceneComponent*> Under;
	GetChildrenComponents(true, Under);
	for (const USceneComponent* Each : Under)
	{
		if (const UPrimitiveComponent* Primitive = Cast<UPrimitiveComponent>(Each)) { Around += Primitive->Bounds.GetBox(); }
	}
	if (!Around.IsValid)
	{
		Around = FBox(GetComponentLocation(), GetComponentLocation());
	}
	FBox2f Where(ForceInit);
	for (int32 Corner = 0; Corner < 8; ++Corner)
	{
		Where += FVector2f(Panel->PagePoint(FVector(Corner & 1 ? Around.Max.X : Around.Min.X, Corner & 2 ? Around.Max.Y : Around.Min.Y,
			Corner & 4 ? Around.Max.Z : Around.Min.Z)));
	}
	if (!Placed.bIsValid || !Where.Min.Equals(Placed.Min, 0.5f) || !Where.Max.Equals(Placed.Max, 0.5f))
	{
		Placed = Where;
		const FVector2f Size = Where.GetSize();
		GetView()->PlaceControl(Element, Where.Min.X, Where.Min.Y, FMath::Max(Size.X, 1.f), FMath::Max(Size.Y, 1.f));
	}
}

URuinControlComponent* URuinControlComponent::Find(const UPrimitiveComponent* Hit, FName Bone)
{
	for (USceneComponent* At = Hit ? Hit->GetAttachParent() : nullptr; At; At = At->GetAttachParent())
	{
		if (URuinControlComponent* Control = Cast<URuinControlComponent>(At))
		{
			return Control;
		}
	}
	URuinControlComponent* Whole = nullptr;
	for (TObjectIterator<URuinControlComponent> It; Hit && It; ++It)
	{
		if (It->HitOn == Hit && It->IsRegistered())
		{
			if (!Bone.IsNone() && It->HitBone == Bone) { return *It; }
			if (It->HitBone.IsNone()) { Whole = *It; }
		}
	}
	return Whole;
}

bool URuinControlComponent::Slide(float Share)
{
	URuinView* Page = GetView();
	if (Panel)
	{
		Panel->KeepUp();
	}
	return Page && Page->SlideControl(Element, Share);
}

bool URuinControlComponent::TakesStick() const
{
	// Focused, a slider, and not disabled.
	return bOnPage && (State & (4 | 64 | 32)) == (4 | 64) && (Track.Kind == ERuinTrack::Line || Track.Kind == ERuinTrack::Arc);
}

FVector2D URuinControlComponent::Way() const
{
	const auto Handle = [this](float Share) { return GetComponentTransform().TransformPosition(Track.Motion(Share).TransformPosition(Track.Start)); };
	const USceneComponent* Front = Panel ? static_cast<const USceneComponent*>(Panel) : this;
	const FVector To = Front->GetComponentTransform().InverseTransformVectorNoScale(Handle(1) - Handle(0));
	const FVector2D Way = FVector2D(-To.Y, To.Z - To.X).GetSafeNormal();
	return Way.IsZero() ? FVector2D(1, 0) : Way;
}

bool URuinControlComponent::Point(int32 Phase, int32 Button)
{
	URuinView* Page = GetView();
	if (!Page)
	{
		return false;
	}
	if (Panel)
	{
		Panel->KeepUp();
	}
	const float Across = Held > 0 && Track.Kind != ERuinTrack::Pad ? FMath::Clamp(At.X + Grip, 0.f, 1.f) : At.X;
	return Page->PointOn(bPointerOn ? Element : FString(), Across, At.Y, Phase, Button);
}

bool URuinControlComponent::PointerMove(const FVector& Start, const FVector& Direction, ERuinAim Aim)
{
	URuinView* Page = GetView();
	if (Page && Track.Kind != ERuinTrack::None)
	{
		const FTransform& ToWorld = GetComponentTransform();
		const FVector S = ToWorld.InverseTransformPosition(Start), D = ToWorld.InverseTransformVector(Direction).GetSafeNormal();
		const bool bPad = Track.Kind == ERuinTrack::Pad;
		const TArray<float> Found = Page->TrackAt(Track.Numbers(), TArray<float>{ (float)S.X, (float)S.Y, (float)S.Z, (float)D.X, (float)D.Y, (float)D.Z,
			bPad ? At.X : GetValue(), At.Y });
		if (Found.Num() == 2)
		{
			At = FVector2f(Found[0], Found[1]);
		}
	}
	// What's dragged by its value follows the pointer anywhere; a button is only pressed while it's on it.
	const bool bDrags = Held > 0 && ((State & 64) != 0 || Track.Kind == ERuinTrack::Pad);
	bPointerOn = Aim == ERuinAim::On || bDrags;
	return Point(0, 0);
}

bool URuinControlComponent::PointerButton(int32 Button, ERuinPress Press)
{
	if (Press == ERuinPress::Held) { return false; }
	const bool bDown = Press == ERuinPress::Down;
	if (bDown && Held == 0)
	{
		// Taken near its handle, it doesn't jump to the pointer: it keeps where on the handle that is.
		Grip = Value >= 0 && Track.Kind != ERuinTrack::None && FMath::Abs(Value - At.X) < 0.15f ? Value - At.X : 0;
	}
	Held += bDown ? 1 : 0;
	const bool bTaken = Point(bDown ? 1 : 2, Button);
	Held = FMath::Max(Held - (bDown ? 0 : 1), 0);
	return bTaken;
}

void URuinControlComponent::PointerLeave()
{
	if (bPointerOn || Held > 0)
	{
		bPointerOn = false;
		Held = 0;
		Point(3, 0);
	}
}
