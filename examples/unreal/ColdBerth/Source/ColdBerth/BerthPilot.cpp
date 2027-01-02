#include "BerthPilot.h"

#include "Animation/AnimInstance.h"
#include "Camera/CameraComponent.h"
#include "Components/CapsuleComponent.h"
#include "Components/PointLightComponent.h"
#include "Components/SkeletalMeshComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/DamageEvents.h"
#include "Engine/SkeletalMesh.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "GameFramework/CharacterMovementComponent.h"
#include "GameFramework/PlayerController.h"
#include "GameFramework/SpringArmComponent.h"
#include "Kismet/GameplayStatics.h"
#include "Misc/CommandLine.h"
#include "Misc/Parse.h"

#include "BerthKiosk.h"
#include "BerthLook.h"
#include "BerthPlayer.h"
#include "Ferreal/RuinView.h"
#include "RuinControlComponent.h"
#include "RuinPanelComponent.h"
#include "RuinPointerComponent.h"

ABerthPilot::ABerthPilot()
{
	PrimaryActorTick.bCanEverTick = true;
	GetCapsuleComponent()->InitCapsuleSize(34, 90);
	bUseControllerRotationYaw = true;
	GetCharacterMovement()->MaxWalkSpeed = 290;
	GetCharacterMovement()->BrakingDecelerationWalking = 900;

	GetMesh()->SetRelativeLocationAndRotation(FVector(0, 0, -90), FRotator(0, -90, 0));

	Boom = CreateDefaultSubobject<USpringArmComponent>(TEXT("Boom"));
	Boom->SetupAttachment(RootComponent);
	Boom->SetRelativeLocation(FVector(0, 0, 45));
	Boom->bUsePawnControlRotation = true;
	Boom->ProbeSize = 8;
	Camera = CreateDefaultSubobject<UCameraComponent>(TEXT("Camera"));
	Camera->SetupAttachment(Boom);

	Rifle = CreateDefaultSubobject<USkeletalMeshComponent>(TEXT("Rifle"));
	Rifle->SetupAttachment(GetMesh(), TEXT("HandGrip_R"));
	Rifle->SetCollisionEnabled(ECollisionEnabled::NoCollision);

	// On the pilot's back: hardware with a light in it, so there are no scan lines and nothing shows from behind.
	const auto Worn = [this](const TCHAR* Name, const TCHAR* Page, FIntPoint Size, float Width, float Curve)
	{
		URuinPanelComponent* Panel = CreateDefaultSubobject<URuinPanelComponent>(Name);
		Panel->SetupAttachment(GetMesh());
		Panel->Page = Page;
		Panel->PageSize = Size;
		Panel->Width = Width;
		Panel->Curve = Curve;
		Panel->Resolution = 2;
		Panel->ScanLines = 0;
		Panel->Flicker = 0.05f;
		Panel->Fringe = 0;
		Panel->Behind = 0;
		Panel->Brightness = 7;
		return Panel;
	};
	Spine = Worn(TEXT("Spine"), TEXT("Pages/spine.html"), FIntPoint(120, 560), 7, 0);
	Coil = Worn(TEXT("Coil"), TEXT("Pages/coil.html"), FIntPoint(200, 200), 12, 0);
	Coil->Brightness = 2.5f;

	Ammo = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Ammo"));
	Ammo->SetupAttachment(Rifle);
	Ammo->Page = TEXT("Pages/ammo.html");
	Ammo->PageSize = FIntPoint(400, 230);
	Ammo->Width = 17;
	Ammo->Resolution = 1.5f;
	Ammo->Brightness = 4;
	// It's to be read in a fight, so it has little of a hologram's wear.
	Ammo->ScanLines = 0.06f;
	Ammo->Flicker = 0.03f;
	Ammo->Fringe = 0;
	// It turns to the camera, once the rifle is where this frame has it.
	Ammo->SetUsingAbsoluteRotation(true);

	Pointer = CreateDefaultSubobject<URuinPointerComponent>(TEXT("Pointer"));
	Pointer->SetComponentTickEnabled(false);

	Flash = CreateDefaultSubobject<UPointLightComponent>(TEXT("Flash"));
	Flash->SetupAttachment(Rifle);
	Flash->SetRelativeLocation(FVector(0, 62, 11));
	Flash->SetLightColor(FLinearColor(1, 0.75f, 0.4f));
	Flash->SetAttenuationRadius(420);
	Flash->SetIntensityUnits(ELightUnits::Candelas);
	Flash->SetIntensity(0);

	Camera->PostProcessSettings.bOverride_AutoExposureMethod = true;
	Camera->PostProcessSettings.AutoExposureMethod = AEM_Manual;
	Camera->PostProcessSettings.bOverride_AutoExposureApplyPhysicalCameraExposure = true;
	Camera->PostProcessSettings.AutoExposureApplyPhysicalCameraExposure = false;
	Camera->PostProcessSettings.bOverride_AutoExposureBias = true;
	Camera->PostProcessSettings.AutoExposureBias = 0;
	Camera->PostProcessSettings.bOverride_BloomIntensity = true;
	Camera->PostProcessSettings.BloomIntensity = 0.7f;
	Camera->PostProcessSettings.bOverride_VignetteIntensity = true;
	Camera->PostProcessSettings.VignetteIntensity = 0.5f;
}

void ABerthPilot::BeginPlay()
{
	GetMesh()->SetSkeletalMesh(LoadObject<USkeletalMesh>(nullptr, TEXT("/Game/Characters/Mannequins/Meshes/SKM_Manny_Simple.SKM_Manny_Simple")));
	Rifle->SetSkeletalMesh(LoadObject<USkeletalMesh>(nullptr, TEXT("/Game/Weapons/Rifle/Meshes/SKM_Rifle.SKM_Rifle")));
	// Before it's animated: the pose it was made in, which is where the panels were fitted.
	Wear(Spine, TEXT("spine_04"), FVector(-14.5f, 0, 127), FRotator(6, 180, 0));
	Wear(Coil, TEXT("spine_05"), FVector(-15.5f, 12, 146), FRotator(8, 180, 0));
	GetMesh()->SetAnimInstanceClass(LoadClass<UAnimInstance>(nullptr, TEXT("/Game/Variant_Shooter/Anims/ABP_TP_Rifle.ABP_TP_Rifle_C")));
	GetMesh()->SetMaterial(0, Berth::Look(TEXT("MI_Suit1")));
	GetMesh()->SetMaterial(1, Berth::Look(TEXT("MI_Suit2")));
	// What the gauges are set in.
	const auto Worn = [this](const TCHAR* Shape, UMaterialInterface* Material, USceneComponent* To, FVector At, FVector Size, FRotator Turn = FRotator::ZeroRotator)
	{
		UStaticMeshComponent* Made = Berth::Piece(this, Shape, Material, FVector::ZeroVector, Size, Turn);
		Made->SetCollisionEnabled(ECollisionEnabled::NoCollision);
		Made->AttachToComponent(To, FAttachmentTransformRules::KeepRelativeTransform);
		Made->SetRelativeTransform(FTransform(Turn, At, Size / 100));
	};
	Worn(TEXT("Cube"), Berth::Trim(), Spine, FVector(-2.4f, 0, 0), FVector(4, 8.6f, 35));
	Worn(TEXT("Cylinder"), Berth::Trim(), Coil, FVector(-2.2f, 0, 0), FVector(13.5f, 13.5f, 4), FRotator(90, 0, 0));
	Worn(TEXT("Cylinder"), Berth::Hull(), Coil, FVector(-0.4f, 0, 0), FVector(6, 6, 2), FRotator(90, 0, 0));
	// Health, down the spine: five lit chevrons, each a cell of the page's gauge, which has how bright and what color it is.
	for (int32 Cell = 0; Cell < 5; ++Cell)
	{
		URuinControlComponent* Vertebra = NewObject<URuinControlComponent>(this);
		Vertebra->Element = FString::Printf(TEXT("cell-%d"), Cell);
		Vertebra->Panel = Spine;
		Vertebra->SetupAttachment(Spine);
		Vertebra->SetRelativeLocation(FVector(0, 0, 13 - Cell * 6.5));
		Vertebra->RegisterComponent();
		for (const float Side : { -1.f, 1.f })
		{
			Worn(TEXT("Cube"), Berth::Light(), Vertebra, FVector(0, Side * 1.65f, 0), FVector(1.6f, 3.6f, 3.1f), FRotator(0, 0, Side * -22));
		}
		Vertebra->DriveMaterial(TEXT("--glow"), TEXT("Strength"));
		Vertebra->DriveMaterial(TEXT("--hue"), TEXT("Color"));
	}
	Tracer = Berth::Piece(this, TEXT("Cylinder"), Berth::LightWarm(), FVector::ZeroVector, FVector(1));
	Tracer->SetCollisionEnabled(ECollisionEnabled::NoCollision);
	Tracer->SetAbsolute(true, true, true);
	Tracer->SetVisibility(false);
	Super::BeginPlay();
}

void ABerthPilot::Wear(USceneComponent* Part, FName Bone, const FVector& At, const FRotator& Turn)
{
	const FTransform Feet(GetActorQuat(), GetActorLocation() - FVector(0, 0, 90));
	Part->AttachToComponent(GetMesh(), FAttachmentTransformRules::KeepWorldTransform, Bone);
	Part->SetWorldTransform(FTransform(Turn, At) * Feet);
}

bool ABerthPilot::Key(const FKey& Key, EInputEvent Event, float Amount)
{
	const bool bDown = Event == IE_Pressed || Event == IE_Repeat;
	// What was used last is what they play with. A stick at rest and a desk that shakes aren't use.
	if (Event == IE_Axis ? FMath::Abs(Amount) > (Key.IsGamepadKey() ? 0.4f : 2.f) : bDown)
	{
		SetPad(Key.IsGamepadKey());
	}
	if (ABerthKiosk* At = Kiosk.Get())
	{
		if (Key.IsGamepadKey())
		{
			if (Event == IE_Axis)
			{
				return At->Panel->AxisInput(Key, Amount);
			}
			if (Key == EKeys::Gamepad_LeftShoulder || Key == EKeys::Gamepad_RightShoulder)
			{
				if (Event == IE_Pressed) { At->Turn(Key == EKeys::Gamepad_LeftShoulder ? -1 : 1); }
				return true;
			}
			if (Key == EKeys::Gamepad_FaceButton_Right)
			{
				if (Event == IE_Pressed) { Use(); }
				return true;
			}
			if (Key == EKeys::Gamepad_FaceButton_Bottom && Event == IE_Repeat)
			{
				// Held since stepping up to it, or since buying: each thing bought takes a press of its own.
				return true;
			}
			return At->Panel->KeyInput(Key, bDown ? ERuinPress::Down : ERuinPress::Up);
		}
		if (Key == EKeys::LeftMouseButton && Event != IE_Repeat)
		{
			return Pointer->Press(0, bDown ? ERuinPress::Down : ERuinPress::Up);
		}
		if (Event == IE_Pressed && (Key == EKeys::E || Key == EKeys::BackSpace))
		{
			Use();
			return true;
		}
		if (Event == IE_Pressed && (Key == EKeys::MouseScrollUp || Key == EKeys::MouseScrollDown))
		{
			return Pointer->Wheel(Key == EKeys::MouseScrollUp ? -1 : 1);
		}
		return false;
	}
	if (Event != IE_Pressed && Event != IE_Released)
	{
		return false;
	}
	if (Key == EKeys::RightMouseButton || Key == EKeys::Gamepad_LeftTrigger) { SetAiming(bDown); }
	else if (Key == EKeys::LeftMouseButton || Key == EKeys::Gamepad_RightTrigger) { SetFiring(bDown); }
	else if (bDown && (Key == EKeys::R || Key == EKeys::Gamepad_FaceButton_Left)) { Reload(); }
	else if (bDown && (Key == EKeys::E || Key == EKeys::Gamepad_FaceButton_Bottom)) { Use(); }
	else { return false; }
	return true;
}

void ABerthPilot::Move(float DeltaTime)
{
	APlayerController* Player = Cast<APlayerController>(GetController());
	if (!Player || IsShopping())
	{
		return;
	}
	const auto Held = [Player](const FKey& Key) { return Player->IsInputKeyDown(Key) ? 1.f : 0.f; };
	const auto Stick = [Player](const FKey& Key)
	{
		const float Value = Player->GetInputAnalogKeyState(Key);
		return FMath::Abs(Value) < 0.18f ? 0.f : Value;
	};
	const FRotator Yaw(0, GetControlRotation().Yaw, 0);
	const float Ahead = Held(EKeys::W) - Held(EKeys::S) + Stick(EKeys::Gamepad_LeftY);
	const float Right = Held(EKeys::D) - Held(EKeys::A) + Stick(EKeys::Gamepad_LeftX);
	if (Ahead != 0 || Right != 0)
	{
		AddMovementInput(Yaw.RotateVector(FVector(Ahead, Right, 0)).GetClampedToMaxSize(1), 1);
	}
	float X = 0, Y = 0;
	Player->GetInputMouseDelta(X, Y);
	const float Fast = bAiming ? 60 : 130;
	FRotator Look = GetControlRotation();
	Look.Yaw += X * 1.6f + Stick(EKeys::Gamepad_RightX) * Fast * DeltaTime;
	Look.Pitch = FMath::Clamp(FRotator::NormalizeAxis(Look.Pitch) + Y * 1.6f + Stick(EKeys::Gamepad_RightY) * Fast * DeltaTime, -55.f, 50.f);
	Player->SetControlRotation(Look);
}

void ABerthPilot::SetAiming(bool bOn)
{
	bAiming = bOn && !IsShopping();
	if (!bAiming)
	{
		bFiring = false;
	}
}

void ABerthPilot::SetFiring(bool bOn)
{
	bFiring = bOn && bAiming;
}

void ABerthPilot::Reload()
{
	if (ReloadLeft <= 0 && Rounds < MagazineSize && Spare > 0)
	{
		ReloadLeft = 1.4f;
	}
}

ABerthKiosk* ABerthPilot::FindKiosk() const
{
	for (TActorIterator<ABerthKiosk> It(GetWorld()); It; ++It)
	{
		const FVector To = It->GetActorLocation() - GetActorLocation();
		if (To.Size2D() < 270 && FVector::DotProduct(To.GetSafeNormal2D(), GetActorForwardVector()) > 0.4f)
		{
			return *It;
		}
	}
	return nullptr;
}

void ABerthPilot::SetPad(bool bOn)
{
	if (bPad == bOn)
	{
		return;
	}
	bPad = bOn;
	if (ABerthKiosk* At = Kiosk.Get())
	{
		SetPointer();
		At->SetPad(bPad);
	}
}

void ABerthPilot::SetPointer()
{
	const bool bPoint = IsShopping() && !bPad;
	Pointer->SetComponentTickEnabled(bPoint);
	if (ABerthPlayer* Player = Cast<ABerthPlayer>(GetController()))
	{
		Player->SetPointing(bPoint);
	}
}

void ABerthPilot::Use()
{
	if (ABerthKiosk* At = Kiosk.Get())
	{
		At->Close();
		Kiosk = nullptr;
	}
	else if (ABerthKiosk* Near = FindKiosk())
	{
		SetAiming(false);
		Kiosk = Last = Near;
		Near->Open(this, bPad);
	}
	else
	{
		return;
	}
	SetPointer();
	// The rifle is put away at the kiosk: it folds up.
	GetMesh()->SetAnimInstanceClass(LoadClass<UAnimInstance>(nullptr, IsShopping() ? TEXT("/Game/Characters/Mannequins/Anims/Unarmed/ABP_Unarmed.ABP_Unarmed_C")
		: TEXT("/Game/Variant_Shooter/Anims/ABP_TP_Rifle.ABP_TP_Rifle_C")));
}

bool ABerthPilot::CanTake(const FString& Id) const
{
	if (Id == TEXT("gel") || Id == TEXT("trauma")) { return Health < MaxHealth; }
	if (Id == TEXT("cell")) { return Charge < 1; }
	return Id == TEXT("rounds") || !Owned.Contains(Id);
}

void ABerthPilot::Take(const FString& Id)
{
	if (Id == TEXT("gel")) { Health = FMath::Min(Health + 35, MaxHealth); }
	else if (Id == TEXT("trauma")) { Health = MaxHealth; }
	else if (Id == TEXT("cell")) { Charge = 1; }
	else if (Id == TEXT("rounds")) { Spare += 32; }
	else
	{
		Owned.Add(Id);
		if (Id == TEXT("drum")) { MagazineSize = 48; Rounds = 48; }
		if (Id == TEXT("plate")) { MaxHealth += 25; Health += 25; }
		if (Id == TEXT("winding")) { ChargeSpeed *= 2; }
	}
}

FString ABerthPilot::Has(const FString& Id) const
{
	return Id == TEXT("rounds") ? FString::Printf(TEXT("%d held"), Spare) : Owned.Contains(Id) ? TEXT("Fitted") : FString();
}

TArray<FBerthStat> ABerthPilot::Change(const FString& Id) const
{
	const auto Of = [](const TCHAR* Name, float Now, float After, float Full)
	{
		const FString Text = Now == After ? FString::Printf(TEXT("%.0f"), Now) : FString::Printf(TEXT("%.0f to %.0f"), Now, After);
		return FBerthStat{ Name, Now / Full, After / Full, Text };
	};
	if (Id == TEXT("gel")) { return { Of(TEXT("Health"), Health, FMath::Min(Health + 35, MaxHealth), MaxHealth) }; }
	if (Id == TEXT("trauma")) { return { Of(TEXT("Health"), Health, MaxHealth, MaxHealth) }; }
	if (Id == TEXT("cell")) { return { Of(TEXT("Charge"), Charge * 100, 100, 100) }; }
	if (Id == TEXT("rounds")) { return { Of(TEXT("Spare"), Spare, Spare + 32, 200) }; }
	const bool bHas = Owned.Contains(Id);
	if (Id == TEXT("drum")) { return { Of(TEXT("Rounds"), MagazineSize, 48, 60) }; }
	if (Id == TEXT("plate")) { return { Of(TEXT("Most"), MaxHealth, bHas ? MaxHealth : MaxHealth + 25, 150) }; }
	if (Id == TEXT("winding")) { return { Of(TEXT("Coil"), ChargeSpeed * 1000, bHas ? ChargeSpeed * 1000 : ChargeSpeed * 2000, 120) }; }
	if (Id == TEXT("pistol")) { return { Of(TEXT("Damage"), 34, 34, 100), Of(TEXT("Speed"), 55, 55, 100) }; }
	if (Id == TEXT("launcher")) { return { Of(TEXT("Damage"), 96, 96, 100), Of(TEXT("Speed"), 12, 12, 100) }; }
	return {};
}

float ABerthPilot::TakeDamage(float Damage, const FDamageEvent& Event, AController* By, AActor* Causer)
{
	Health = FMath::Clamp(Health - Damage, 0.f, MaxHealth);
	SinceHurt = 0;
	return Damage;
}

void ABerthPilot::Fire()
{
	--Rounds;
	Kick = 1;
	Charge = FMath::Max(Charge - 0.012f, 0.f);
	const FVector From = Camera->GetComponentLocation();
	const FVector Way = FMath::VRandCone(Camera->GetForwardVector(), 0.006f);
	FVector End = From + Way * 4000;
	FCollisionQueryParams Except(SCENE_QUERY_STAT(BerthShot), false, this);
	FHitResult Hit;
	if (GetWorld()->LineTraceSingleByChannel(Hit, From + Way * Boom->TargetArmLength, End, ECC_Visibility, Except))
	{
		End = Hit.ImpactPoint;
		if (AActor* Struck = Hit.GetActor())
		{
			Struck->TakeDamage(9, FDamageEvent(), GetController(), this);
		}
	}
	const FVector Muzzle = Flash->GetComponentLocation();
	const FVector Line = End - Muzzle;
	Tracer->SetWorldTransform(FTransform(FRotationMatrix::MakeFromZ(Line).Rotator(), Muzzle + Line / 2, FVector(0.009f, 0.009f, Line.Size() / 100)));
	Tracer->SetVisibility(true);
}

void ABerthPilot::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Move(DeltaTime);
	Tracer->SetVisibility(false);
	Charge = FMath::Min(Charge + ChargeSpeed * DeltaTime, 1.f);
	SinceHurt += DeltaTime;
	NextShot -= DeltaTime;
	Kick = FMath::FInterpTo(Kick, 0, DeltaTime, 14);
	AtKiosk = FMath::FInterpConstantTo(AtKiosk, IsShopping() ? 1 : 0, DeltaTime, 1.6f);
	if (ABerthKiosk* At = Kiosk.Get())
	{
		// Up to its counter, facing it.
		const FVector To = At->GetSpot() - GetActorLocation();
		if (To.Size2D() > 8)
		{
			AddMovementInput(To.GetSafeNormal2D(), FMath::Clamp(To.Size2D() / 60, 0.25f, 1.f));
		}
		const float Yaw = At->GetActorRotation().Yaw + 180;
		if (AController* Mine = GetController())
		{
			Mine->SetControlRotation(FMath::RInterpTo(Mine->GetControlRotation(), FRotator(0, Yaw, 0), DeltaTime, 5));
		}
	}
	if (ReloadLeft > 0 && (ReloadLeft -= DeltaTime) <= 0)
	{
		const int32 Taken = FMath::Min(MagazineSize - Rounds, Spare);
		Rounds += Taken;
		Spare -= Taken;
	}
	if (bFiring && ReloadLeft <= 0 && NextShot <= 0)
	{
		if (Rounds > 0)
		{
			Fire();
			NextShot = 0.12f;
		}
		else
		{
			Reload();
		}
	}

	Boom->TargetArmLength = FMath::FInterpTo(Boom->TargetArmLength, bAiming ? 122 : 178, DeltaTime, 8);
	Boom->SocketOffset = FMath::VInterpTo(Boom->SocketOffset, bAiming ? FVector(0, 60, 20) : FVector(0, 44, 18), DeltaTime, 8);
	Camera->SetFieldOfView(FMath::FInterpTo(Camera->FieldOfView, bAiming ? 62 : 78, DeltaTime, 8));
	Ammo->SetWorldLocation(Rifle->GetComponentTransform().TransformPosition(FVector(0, 26, 17)) + Camera->GetRightVector() * 10 + Camera->GetUpVector() * 3.5);
	const FVector ToCamera = Camera->GetComponentLocation() - Ammo->GetComponentLocation();
	Ammo->SetWorldRotation(FRotator(ToCamera.Rotation().Pitch, ToCamera.Rotation().Yaw - 6, 0));
	Flash->SetIntensity(Kick > 0.5f ? 30 : 0);
	Rifle->SetRelativeScale3D(FVector(FMath::FInterpConstantTo(Rifle->GetRelativeScale3D().X, IsShopping() ? 0.01f : 1, DeltaTime, 5)));
	Rifle->SetVisibility(Rifle->GetRelativeScale3D().X > 0.02f);
	Show();
}

void ABerthPilot::CalcCamera(float DeltaTime, FMinimalViewInfo& View)
{
	Super::CalcCamera(DeltaTime, View);
	if (AtKiosk > 0 && Last.IsValid())
	{
		const float By = FMath::SmoothStep(0.f, 1.f, AtKiosk);
		const FTransform Eye = Last->GetEye();
		View.Location = FMath::Lerp(View.Location, Eye.GetLocation(), By);
		View.Rotation = FQuat::Slerp(View.Rotation.Quaternion(), Eye.GetRotation(), By).Rotator();
		View.FOV = FMath::Lerp(View.FOV, 62.f, By);
		// Leans from side to side, to see how the page's parts stand off each other.
		static const bool bSway = FParse::Param(FCommandLine::Get(), TEXT("BerthSway"));
		if (bSway)
		{
			const double Time = GetWorld()->GetTimeSeconds();
			View.Location += Eye.GetRotation().RotateVector(FVector(0, 110 * FMath::Sin(Time * 1.1) - 25, 14 * FMath::Sin(Time * 0.7))) * By;
			View.Rotation = FMath::Lerp(View.Rotation, (Last->Panel->GetComponentLocation() - View.Location).Rotation(), By);
		}
	}
	View.Rotation.Pitch += Kick * 0.5f;
}

void ABerthPilot::Show()
{
	if (URuinView* Page = Spine->GetView())
	{
		const float Full = Health / MaxHealth;
		Page->SetNumber(TEXT("health"), Full);
		TArray<double> Cells;
		for (int32 Cell = 5; Cell > 0; --Cell)
		{
			Cells.Add(FMath::RoundToDouble(FMath::Clamp(Full * 5 - (Cell - 1), 0, 1) * 100) / 100);
		}
		Page->SetNumbers(TEXT("cells"), Cells);
		Page->SetBool(TEXT("hurt"), SinceHurt < 0.45f);
	}
	if (URuinView* Page = Coil->GetView())
	{
		Page->SetNumber(TEXT("charge"), Charge);
	}
	if (URuinView* Page = Ammo->GetView())
	{
		Page->SetBool(TEXT("aiming"), bAiming);
		Page->SetNumber(TEXT("rounds"), Rounds);
		Page->SetNumber(TEXT("size"), MagazineSize);
		TArray<double> Magazine;
		for (int32 Round = 0; Round < MagazineSize; ++Round)
		{
			Magazine.Add(Round < Rounds ? 1 : 0);
		}
		Page->SetNumbers(TEXT("magazine"), Magazine);
		Page->SetNumber(TEXT("spare"), Spare);
		Page->SetBool(TEXT("reloading"), ReloadLeft > 0);
	}
}
