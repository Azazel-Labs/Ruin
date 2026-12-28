#include "FireflyMenu.h"

#include "Components/PointLightComponent.h"
#include "Dom/JsonValue.h"
#include "Engine/Texture2D.h"
#include "Kismet/KismetSystemLibrary.h"
#include "NiagaraComponent.h"
#include "NiagaraFunctionLibrary.h"
#include "NiagaraSystem.h"

#include "Ferreal/RuinView.h"
#include "FireflyMeadow.h"
#include "FireflyTimes.h"
#include "RuinPanelComponent.h"

AFireflyMenu::AFireflyMenu()
{
	PrimaryActorTick.bCanEverTick = true;
	// After the page's own tick, so the swarm has this frame's page.
	PrimaryActorTick.TickGroup = TG_PostUpdateWork;
	RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));

	Panel = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Panel"));
	Panel->SetupAttachment(RootComponent);
	Panel->Page = TEXT("Pages/menu.html");
	Panel->PageSize = FIntPoint(1280, 720);
	Panel->Resolution = 1;
	Panel->Width = 240;
	Panel->SetVisibility(false);

	Swarm = CreateDefaultSubobject<UNiagaraComponent>(TEXT("Swarm"));
	Swarm->SetupAttachment(RootComponent);
	Swarm->SetAutoActivate(false);

	// Their light on the grass, in three parts across the page and a little in front of it.
	for (int32 I = 0; I < 3; ++I)
	{
		UPointLightComponent* Light = CreateDefaultSubobject<UPointLightComponent>(*FString::Printf(TEXT("Light%d"), I));
		Light->SetupAttachment(RootComponent);
		Light->SetRelativeLocation(FVector(30, (I - 1) * 75, -50));
		Light->SetMobility(EComponentMobility::Movable);
		Light->SetIntensityUnits(ELightUnits::Candelas);
		Light->SetIntensity(0.01f);
		Light->SetLightColor(FLinearColor(0.8f, 1, 0.35f));
		Light->SetSourceRadius(20);
		Light->SetAttenuationRadius(600);
		Light->SetVolumetricScatteringIntensity(0.03f);
		// Thousands of small lights cast no shadow anyone could see.
		Light->SetCastShadows(false);
		Lights.Add(Light);
	}
}

void AFireflyMenu::BeginPlay()
{
	Super::BeginPlay();
	Homes = MakeUnique<FFireflyHomes>();

	URuinView* Page = Panel->GetView();
	Page->SetText(TEXT("screen"), Screen);
	Page->SetNumber(TEXT("moon"), 60);
	Page->SetNumber(TEXT("flies"), 90);
	Page->SetNumber(TEXT("wind"), 35);
	Page->SetHandler(TEXT("go"), FRuinHandler::CreateWeakLambda(this, [this](const TArray<TSharedPtr<FJsonValue>>& Args)
	{
		if (Args.Num() && Args[0])
		{
			Go(Args[0]->AsString());
		}
	}));

	const FVector Middle = Panel->GetComponentLocation();
	const FVector Across = Panel->PointInWorld(FVector2D(1280, 360)) - Panel->PointInWorld(FVector2D(0, 360));
	const FVector Up = Panel->PointInWorld(FVector2D(640, 0)) - Panel->PointInWorld(FVector2D(640, 720));
	Swarm->SetAsset(LoadObject<UNiagaraSystem>(nullptr, TEXT("/Game/Fireflies/NS_Fireflies.NS_Fireflies")));
	Swarm->SetVariableVec3(TEXT("Origin"), Middle);
	Swarm->SetVariableVec3(TEXT("AxisX"), Across);
	Swarm->SetVariableVec3(TEXT("AxisY"), Up);
	Swarm->SetVariableVec3(TEXT("Meadow"), FVector(-40, 0, 80));
	Swarm->SetVariableVec3(TEXT("MeadowSize"), FVector(760, 1300, 150));
	UNiagaraFunctionLibrary::SetTextureObject(Swarm, TEXT("Homes"), Homes->GetHomes());
	UNiagaraFunctionLibrary::SetTextureObject(Swarm, TEXT("Shapes"), Homes->GetShapes());
	Swarm->Activate(true);
	Call(true, 4);
}

void AFireflyMenu::Call(bool bIn, float Over)
{
	GatherTo = bIn ? 1 : 0;
	GatherSpeed = 1 / FMath::Max(Over, 0.01f);
}

void AFireflyMenu::Go(const FString& To)
{
	if (To == TEXT("leave"))
	{
		// They go first, and then the game does.
		Send(bPad ? Find(To) : PointAt);
		Call(false, 0.25f);
		Leaving = 0;
		return;
	}
	Send(bPad ? Find(To) : PointAt);
	if (To == TEXT("begin"))
	{
		Beginning = 0;
		Call(false, 0.25f);
		return;
	}
	const FString From = Screen;
	Screen = To;
	Panel->GetView()->SetText(TEXT("screen"), Screen);
	Focus(Screen == TEXT("settings") ? TEXT("moon") : Screen == TEXT("title") && From == TEXT("settings") ? TEXT("settings") : TEXT("begin"));
}

void AFireflyMenu::Focus(const FString& Id)
{
	// The page shows the screen in its next frame, and only what's shown can have the focus.
	Wanted = bPad ? Id : FString();
	WantedIn = 2;
}

FVector AFireflyMenu::Find(const FString& Id) const
{
	FBox2D Where;
	return Panel->GetView()->GetElementRect(Id, Where) ? Panel->PointInWorld(Where.GetCenter()) : Panel->GetComponentLocation();
}

void AFireflyMenu::Send(const FVector& From)
{
	PulseAt = From;
	PulseAge = 0;
}

void AFireflyMenu::Point(const FVector& From, const FVector& Way)
{
	float Far = 0;
	bPointing = Panel->Trace(From, Way, PagePoint, Far);
	if (bPointing)
	{
		if (bPad)
		{
			// The mouse has it now: nothing stays lit from the gamepad.
			bPad = false;
			Wanted.Reset();
			Panel->GetView()->FocusElement(FString());
		}
		const FVector To = Panel->PointInWorld(PagePoint);
		Moved += FVector::Dist(To, PointAt);
		PointAt = To;
		Panel->PointerMove(PagePoint);
	}
	else
	{
		Panel->PointerLeave();
	}
}

void AFireflyMenu::Unpoint()
{
	if (bPointing)
	{
		Panel->PointerLeave();
	}
	bPointing = false;
}

void AFireflyMenu::Press(bool bDown)
{
	if (bPointing)
	{
		Panel->PointerButton(PagePoint, 0, bDown ? ERuinPress::Down : ERuinPress::Up);
		if (bDown)
		{
			Send(PointAt);
		}
	}
}

bool AFireflyMenu::Key(const FKey& Key, bool bDown)
{
	if (bDown && !bPad)
	{
		// The first press only shows where the focus is.
		bPad = true;
		Unpoint();
		Focus(Screen == TEXT("settings") ? TEXT("moon") : TEXT("begin"));
		return true;
	}
	if (bDown && Screen == TEXT("settings") && (Key == EKeys::Gamepad_FaceButton_Right || Key == EKeys::Escape))
	{
		Go(TEXT("title"));
		return true;
	}
	return Panel->KeyInput(Key, bDown ? ERuinPress::Down : ERuinPress::Up);
}

void AFireflyMenu::Axis(const FKey& Key, float Value)
{
	if (bPad)
	{
		Panel->AxisInput(Key, Value);
	}
}

void AFireflyMenu::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	URuinView* Page = Panel->GetView();
	if (!Wanted.IsEmpty() && --WantedIn <= 0)
	{
		Page->FocusElement(Wanted);
		Wanted.Reset();
	}

	// Begin: they scatter, come back as the chapter's name, scatter, and are the title again.
	if (Beginning >= 0)
	{
		const float Was = Beginning;
		Beginning += DeltaTime;
		const auto At = [&](float When) { return Was < When && Beginning >= When; };
		if (At(1.6f)) { Screen = TEXT("chapter"); Page->SetText(TEXT("screen"), Screen); }
		if (At(2.2f)) { Call(true, 1.4f); }
		if (At(8.2f)) { Send(Panel->GetComponentLocation()); Call(false, 0.3f); }
		if (At(9.6f)) { Screen = TEXT("title"); Page->SetText(TEXT("screen"), Screen); }
		if (At(10.2f)) { Call(true, 1.6f); Focus(TEXT("begin")); Beginning = -1; }
	}

	const auto Setting = [Page](const TCHAR* Name) { return FCString::Atof(*Page->GetData(Name)) / 100; };
	const float Flies = Setting(TEXT("flies"));
	const float Wind = Setting(TEXT("wind"));
	if (Meadow)
	{
		Meadow->Moon = Setting(TEXT("moon"));
		Meadow->Wind = Wind;
	}

	Gather = FMath::FInterpConstantTo(Gather, GatherTo, DeltaTime, GatherSpeed);
	Pointing = FMath::FInterpTo(Pointing, bPointing ? 1 : 0, DeltaTime, 6);
	// It stirs them while it moves. At rest it lets them settle, so what it's on can be read.
	Stir = FMath::FInterpTo(Stir, FMath::Min(1.f, Moved / FMath::Max(DeltaTime, 0.001f) / 90), DeltaTime, 7);
	Moved = 0;
	PulseAge += DeltaTime;
	Swarm->SetVariableFloat(TEXT("Gather"), Gather);
	// Fewer on the page is more of them out in the meadow: nobody is made or killed.
	Swarm->SetVariableFloat(TEXT("Roamers"), 1 - 0.95f * Flies);
	Swarm->SetVariableFloat(TEXT("Restless"), 0.6f + Wind);
	Swarm->SetVariableVec4(TEXT("Pointer"), FVector4(PointAt, Pointing * (0.06f + 0.6f * Stir)));
	Swarm->SetVariableVec4(TEXT("Pulse"), FVector4(PulseAt, PulseAge));
	for (UPointLightComponent* Light : Lights)
	{
		Light->SetIntensity(FMath::FInterpTo(Light->Intensity, 0.01f + 48 * Gather * (0.15f + 0.85f * Flies), DeltaTime, 1.5f));
	}

	{
		CSV_SCOPED_TIMING_STAT(Fireflies, Page);
		Panel->KeepUp();
	}
	{
		CSV_SCOPED_TIMING_STAT(Fireflies, Homes);
		Homes->Follow(*Page, DeltaTime);
	}
	if (Leaving >= 0 && !bStays)
	{
		Leaving += DeltaTime;
		if (Leaving > 2.5f) { UKismetSystemLibrary::QuitGame(this, nullptr, EQuitPreference::Quit, false); }
	}
}
