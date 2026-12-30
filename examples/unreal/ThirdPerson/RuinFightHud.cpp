#include "RuinFightHud.h"

#include "CombatCharacter.h"
#include "CombatEnemy.h"
#include "Components/WidgetComponent.h"
#include "Engine/GameViewportClient.h"
#include "Engine/World.h"
#include "EngineUtils.h"
#include "GameFramework/PlayerController.h"
#include "Misc/Paths.h"
#include "Widgets/SWidget.h"

#include "Ferreal/RuinView.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinFight, Log, All);

/** The page has this many name tags. */
static constexpr int32 MaxFoes = 4;
/** Seconds a combo waits for its next hit. */
static constexpr float ComboTime = 2.2f;

/** The template keeps some of its characters' health to itself: this reads it as Blueprints and the editor do. */
static float Read(const UObject* Object, const TCHAR* Name)
{
	const FFloatProperty* Property = FindFProperty<FFloatProperty>(Object->GetClass(), Name);
	return Property ? Property->GetPropertyValue_InContainer(Object) : 0;
}

static void HideLifeBar(const AActor* Of)
{
	if (UWidgetComponent* Bar = Of->FindComponentByClass<UWidgetComponent>())
	{
		Bar->SetVisibility(false);
	}
}

static FString Full(float Part)
{
	return FString::Printf(TEXT("transform: scaleX(%.3f)"), FMath::Clamp(Part, 0.f, 1.f));
}

bool URuinFightHud::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game || WorldType == EWorldType::PIE;
}

void URuinFightHud::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	View = NewObject<URuinView>(this);
	View->SetDirectSlate(true);
	const FString Page = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / TEXT("Pages/fight.html"));
	if (!View->OpenPage(Page))
	{
		UE_LOG(LogRuinFight, Error, TEXT("Ruin: couldn't open %s"), *Page);
	}
	if (UGameViewportClient* Viewport = InWorld.GetGameViewport())
	{
		View->AddToViewport(Viewport);
		// All of the pointer and the keys are the game's.
		View->TakeWidget()->SetVisibility(EVisibility::HitTestInvisible);
	}
}

void URuinFightHud::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	if (!View)
	{
		return;
	}
	Manny();
	Foes(DeltaTime);
	if (ComboLeft > 0)
	{
		ComboLeft -= DeltaTime;
		if (ComboLeft <= 0)
		{
			Hits = 0;
		}
	}
	Class(TEXT("combo"), TEXT("on"), Hits > 1);
	Style(TEXT("combo-left"), Full(ComboLeft / ComboTime));
}

void URuinFightHud::Manny()
{
	const APlayerController* Player = GetWorld()->GetFirstPlayerController();
	const ACombatCharacter* Me = Player ? Cast<ACombatCharacter>(Player->GetPawn()) : nullptr;
	if (!Me)
	{
		return;
	}
	HideLifeBar(Me);
	const float Health = FMath::Max(Read(Me, TEXT("CurrentHP")), 0.f);
	const float Most = Read(Me, TEXT("MaxHP"));
	if (Health < MyHealth)
	{
		Again(TEXT("hurt"), Hurts);
		Hits = 0;
		ComboLeft = 0;
	}
	MyHealth = Health;
	Text(TEXT("my-health"), FString::Printf(TEXT("%.0f / %.0f"), Health, Most));
	Style(TEXT("my-fill"), Full(Health / Most));
	Style(TEXT("my-late"), Full(Health / Most));
	Class(TEXT("my-bar"), TEXT("low"), Health <= Most * 0.4f);
}

void URuinFightHud::Foes(float DeltaTime)
{
	Fighters.SetNum(MaxFoes);
	for (TActorIterator<ACombatEnemy> It(GetWorld()); It; ++It)
	{
		if (Fighters.ContainsByPredicate([&](const FFoe& Foe) { return Foe.Enemy == *It; }))
		{
			continue;
		}
		FFoe* Free = Fighters.FindByPredicate([](const FFoe& Foe) { return !Foe.Enemy.IsValid(); });
		if (Free && It->CurrentHP > 0)
		{
			HideLifeBar(*It);
			*Free = { *It, FString::Printf(TEXT("Rival %d"), ++Met), It->CurrentHP };
			const FString Slot = FString::FromInt(Free - Fighters.GetData());
			Text(TEXT("tag-name-") + Slot, Free->Name);
		}
	}

	for (int32 Slot = 0; Slot < MaxFoes; ++Slot)
	{
		FFoe& Foe = Fighters[Slot];
		const FString Tag = FString::Printf(TEXT("tag-%d"), Slot);
		const ACombatEnemy* Enemy = Foe.Enemy.Get();
		if (!Enemy)
		{
			Class(Tag, TEXT("on"), false);
			continue;
		}
		const float Health = FMath::Max(Enemy->CurrentHP, 0.f);
		if (Health < Foe.Health)
		{
			Foe.Health = Health;
			Facing = Slot;
			Hit(Slot, Enemy->GetActorLocation() + FVector(0, 0, 55));
		}
		const int32 Lost = FMath::Clamp(FMath::CeilToInt((1 - Health / Read(Enemy, TEXT("MaxHP"))) * 3), 0, 3);
		for (int32 Cells = 1; Cells <= 3; ++Cells)
		{
			Class(FString::Printf(TEXT("tag-cells-%d"), Slot), *FString::Printf(TEXT("lost-%d"), Cells), Lost == Cells);
		}
		FVector2D At;
		const bool bSeen = Health > 0 && OnPage(Enemy->GetActorLocation() + FVector(0, 0, 112), At);
		Class(Tag, TEXT("on"), bSeen);
		if (bSeen)
		{
			Style(Tag, FString::Printf(TEXT("transform: translate(%.1fpx, %.1fpx)"), At.X, At.Y));
		}
	}
	const bool bFacing = Facing != INDEX_NONE && Fighters[Facing].Enemy.IsValid();
	Class(TEXT("foe"), TEXT("on"), bFacing);
	if (bFacing)
	{
		ShowFoe(Facing);
	}
}

void URuinFightHud::Hit(int32 Slot, const FVector& Where)
{
	++Hits;
	ComboLeft = ComboTime;
	Text(Again(TEXT("hits"), Slams), FString::FromInt(Hits));
	static const TCHAR* Praise[] = { TEXT(""), TEXT(""), TEXT("Nice"), TEXT("Great"), TEXT("Brutal"), TEXT("Unreal") };
	Text(TEXT("praise"), Praise[FMath::Min(Hits / 2 + 1, 5)]);

	FVector2D At;
	if (OnPage(Where, At))
	{
		static const TCHAR* Words[] = { TEXT("Pow!"), TEXT("Wham!"), TEXT("Crack!"), TEXT("Smash!") };
		const FString Pop = Again(TEXT("pop"), Pops, 4);
		Style(Pop, FString::Printf(TEXT("transform: translate(%.1fpx, %.1fpx)"), At.X, At.Y));
		Text(Pop + TEXT("-word"), Words[Pops % 4]);
	}
	if (Fighters[Slot].Health <= 0)
	{
		Text(TEXT("kos"), FString::FromInt(++Knockouts));
		Again(TEXT("ko"), KnockoutCalls);
	}
}

void URuinFightHud::ShowFoe(int32 Slot)
{
	const FFoe& Foe = Fighters[Slot];
	const float Most = Read(Foe.Enemy.Get(), TEXT("MaxHP"));
	Text(TEXT("foe-name"), Foe.Name);
	Text(TEXT("foe-health"), FString::Printf(TEXT("%.0f / %.0f"), Foe.Health, Most));
	Style(TEXT("foe-fill"), Full(Foe.Health / Most));
	Style(TEXT("foe-late"), Full(Foe.Health / Most));
}

bool URuinFightHud::OnPage(const FVector& Place, FVector2D& Out) const
{
	const APlayerController* Player = GetWorld()->GetFirstPlayerController();
	if (!Player || !Player->ProjectWorldLocationToScreen(Place, Out, true))
	{
		return false;
	}
	const float Scale = View->TakeWidget()->GetTickSpaceGeometry().Scale;
	Out /= Scale > 0 ? Scale : 1;
	return true;
}

void URuinFightHud::Text(const FString& Id, const FString& To)
{
	FString& Last = Shown.FindOrAdd(Id);
	if (Last != To)
	{
		Last = To;
		View->SetElementText(Id, To);
	}
}

void URuinFightHud::Class(const FString& Id, const TCHAR* Name, bool bOn)
{
	FString& Last = Shown.FindOrAdd(Id + TEXT(".") + Name);
	const TCHAR* To = bOn ? TEXT("on") : TEXT("");
	if (Last != To)
	{
		Last = To;
		View->SetElementClass(Id, Name, bOn);
	}
}

void URuinFightHud::Style(const FString& Id, const FString& To)
{
	FString& Last = Shown.FindOrAdd(Id + TEXT("@style"));
	if (Last != To)
	{
		Last = To;
		View->SetElementAttribute(Id, TEXT("style"), To);
	}
}

FString URuinFightHud::Again(const TCHAR* Id, int32& Turn, int32 Count)
{
	Class(FString::Printf(TEXT("%s-%d"), Id, (Turn + 1) % Count), TEXT("go"), false);
	const FString Next = FString::Printf(TEXT("%s-%d"), Id, Turn % Count);
	Class(Next, TEXT("go"), true);
	++Turn;
	return Next;
}

TStatId URuinFightHud::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(URuinFightHud, STATGROUP_Tickables);
}

void URuinFightHud::Deinitialize()
{
	if (View)
	{
		View->RemoveFromViewport();
	}
	View = nullptr;
	Super::Deinitialize();
}
