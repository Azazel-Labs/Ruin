#include "BerthDrone.h"

#include "Components/PointLightComponent.h"
#include "Components/SphereComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Engine/DamageEvents.h"
#include "Engine/World.h"
#include "Kismet/GameplayStatics.h"

#include "BerthLook.h"
#include "BerthPilot.h"

ABerthDrone::ABerthDrone()
{
	PrimaryActorTick.bCanEverTick = true;
	Body = CreateDefaultSubobject<USphereComponent>(TEXT("Body"));
	RootComponent = Body;
	Body->InitSphereRadius(24);
	Body->SetCollisionProfileName(TEXT("BlockAllDynamic"));
	Eye = CreateDefaultSubobject<UPointLightComponent>(TEXT("Eye"));
	Eye->SetupAttachment(Body);
	Eye->SetRelativeLocation(FVector(34, 0, 0));
	Eye->SetLightColor(FLinearColor(1, 0.12f, 0.05f));
	Eye->SetAttenuationRadius(320);
	Eye->SetIntensityUnits(ELightUnits::Candelas);
	Eye->SetIntensity(4);
}

void ABerthDrone::BeginPlay()
{
	Super::BeginPlay();
	const auto Part = [this](const TCHAR* Shape, UMaterialInterface* Material, FVector At, FVector Size, FRotator Turn = FRotator::ZeroRotator)
	{
		UStaticMeshComponent* Made = Berth::Piece(this, Shape, Material, At, Size, Turn);
		Made->SetCollisionEnabled(ECollisionEnabled::NoCollision);
		return Made;
	};
	const FRotator Forward(90, 0, 0);
	Part(TEXT("Sphere"), Berth::Hull(), FVector::ZeroVector, FVector(42));
	Part(TEXT("Cylinder"), Berth::Trim(), FVector(14, 0, 0), FVector(30, 30, 16), Forward);
	Lens = Part(TEXT("Sphere"), Berth::LightRed(), FVector(20, 0, 0), FVector(12, 17, 17));
	Ring = Part(TEXT("Cylinder"), Berth::Trim(), FVector(-2, 0, 0), FVector(60, 60, 4));
	for (const float Side : { -1.f, 1.f })
	{
		Part(TEXT("Cube"), Berth::Hazard(), FVector(-2, Side * 30, 0), FVector(20, 9, 11));
		Part(TEXT("Cylinder"), Berth::Trim(), FVector(10, Side * 14, -20), FVector(3, 3, 22), FRotator(-24, 0, Side * 14));
	}
	Spark = Part(TEXT("Sphere"), Berth::LightRed(), FVector::ZeroVector, FVector(9));
	Spark->SetUsingAbsoluteLocation(true);
	Spark->SetVisibility(false);
}

FVector ABerthDrone::GetHeart() const
{
	return GetActorLocation();
}

float ABerthDrone::TakeDamage(float Damage, const FDamageEvent& Event, AController* By, AActor* Causer)
{
	if (!IsAlive())
	{
		return 0;
	}
	Health -= Damage;
	Struck = 1;
	Velocity += (GetActorLocation() - Causer->GetActorLocation()).GetSafeNormal() * 60;
	if (!IsAlive())
	{
		Lens->SetMaterial(0, Berth::Trim());
		Eye->SetIntensity(0);
		Spark->SetVisibility(false);
		SparkLeft = 0;
		Body->SetSimulatePhysics(true);
		Body->AddImpulse(Velocity * 1.4f + FVector(0, 0, 90), NAME_None, true);
		Body->AddAngularImpulseInDegrees(FVector(200, 500, 90), NAME_None, true);
	}
	return Damage;
}

void ABerthDrone::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Clock += DeltaTime;
	ABerthPilot* Pilot = Cast<ABerthPilot>(UGameplayStatics::GetPlayerPawn(this, 0));
	if (!IsAlive() || !Pilot)
	{
		return;
	}
	Struck = FMath::FInterpTo(Struck, 0, DeltaTime, 9);
	Eye->SetIntensity(4 + Struck * 40);

	// It keeps its distance, at head height, and never holds still.
	const FVector Chest = Pilot->GetActorLocation() + FVector(0, 0, 35);
	const FVector Away = (GetActorLocation() - Chest).GetSafeNormal2D();
	const FVector Side(-Away.Y, Away.X, 0);
	const FVector Want = Chest + Away * 270 + Side * FMath::Sin(Clock * 1.1f) * 55 + FVector(0, 0, 20 + FMath::Sin(Clock * 2.3f) * 12);
	Velocity = FMath::VInterpTo(Velocity, (Want - GetActorLocation()).GetClampedToMaxSize(170) * 1.3f, DeltaTime, 3);
	AddActorWorldOffset(Velocity * DeltaTime, true);
	const FRotator Facing = (Chest - GetActorLocation()).Rotation() + FRotator(0, 0, FVector::DotProduct(Velocity, Side) * 0.12f);
	SetActorRotation(FMath::RInterpTo(GetActorRotation(), Facing, DeltaTime, 6));
	Ring->AddLocalRotation(FRotator(0, DeltaTime * 200, 0));

	NextSpark -= DeltaTime;
	if (NextSpark <= 0 && FVector::Dist(GetActorLocation(), Chest) < 420)
	{
		NextSpark = 2.4f;
		SparkLeft = 1.2f;
		Spark->SetWorldLocation(GetActorLocation() + GetActorForwardVector() * 32);
		SparkWay = (Chest - Spark->GetComponentLocation()).GetSafeNormal() * 720;
		Spark->SetVisibility(true);
	}
	if (SparkLeft > 0)
	{
		SparkLeft -= DeltaTime;
		Spark->AddWorldOffset(SparkWay * DeltaTime);
		if (FVector::Dist2D(Spark->GetComponentLocation(), Chest) < 34)
		{
			Pilot->TakeDamage(17, FDamageEvent(), nullptr, this);
			SparkLeft = 0;
		}
		if (SparkLeft <= 0)
		{
			Spark->SetVisibility(false);
		}
	}
}
