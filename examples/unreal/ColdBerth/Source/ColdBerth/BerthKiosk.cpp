#include "BerthKiosk.h"

#include "Components/PointLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Dom/JsonValue.h"
#include "Engine/StaticMesh.h"
#include "Materials/MaterialInterface.h"

#include "BerthLook.h"
#include "BerthPilot.h"
#include "Ferreal/RuinView.h"
#include "RuinControlComponent.h"
#include "RuinPanelComponent.h"

namespace
{
	/** A piece of a good's model: one of Berth::Shape's, or a whole mesh by its path. In cm, about the model's middle. */
	struct FPart
	{
		const TCHAR* Shape;
		FVector At;
		FVector Size;
		FRotator Turn = FRotator::ZeroRotator;
	};

	struct FGood
	{
		const TCHAR* Id;
		const TCHAR* Shelf;
		const TCHAR* Name;
		int32 Price;
		const TCHAR* About;
		TArray<FPart> Model;
	};

	const FRotator Lying(90, 0, 0);

	const TArray<FGood>& Goods()
	{
		static const TArray<FGood> All = {
			{ TEXT("rounds"), TEXT("supplies"), TEXT("Rifle rounds"), 600, TEXT("Thirty-two. They don't care about vacuum, and neither should you."),
				{ { TEXT("Cylinder"), FVector(0, -7, -2), FVector(5, 5, 16) }, { TEXT("Cone"), FVector(0, -7, 9), FVector(5, 5, 6) },
				  { TEXT("Cylinder"), FVector(0, 0, -2), FVector(5, 5, 16) }, { TEXT("Cone"), FVector(0, 0, 9), FVector(5, 5, 6) },
				  { TEXT("Cylinder"), FVector(0, 7, -2), FVector(5, 5, 16) }, { TEXT("Cone"), FVector(0, 7, 9), FVector(5, 5, 6) } } },
			{ TEXT("gel"), TEXT("supplies"), TEXT("Med gel"), 900, TEXT("Seals small holes in people. Sting is normal."),
				{ { TEXT("Cylinder"), FVector(0, 0, -2), FVector(11, 11, 18) }, { TEXT("Cylinder"), FVector(0, 0, 9), FVector(6, 6, 4) },
				  { TEXT("Cylinder"), FVector(0, 0, -10), FVector(12.5, 12.5, 2) }, { TEXT("Cylinder"), FVector(0, 0, 6), FVector(12.5, 12.5, 2) } } },
			{ TEXT("trauma"), TEXT("supplies"), TEXT("Trauma pack"), 2100, TEXT("Everything the gel can't fix. Read the card first."),
				{ { TEXT("Cube"), FVector(0, 0, -2), FVector(9, 24, 15) }, { TEXT("Cube"), FVector(0, 0, -2), FVector(10.5, 4, 11) },
				  { TEXT("Cube"), FVector(0, 0, -2), FVector(10.5, 11, 4) }, { TEXT("Cube"), FVector(0, 0, 8), FVector(3, 10, 2) },
				  { TEXT("Cube"), FVector(0, -5, 6.5), FVector(3, 2, 3) }, { TEXT("Cube"), FVector(0, 5, 6.5), FVector(3, 2, 3) } } },
			{ TEXT("cell"), TEXT("supplies"), TEXT("Coil cell"), 750, TEXT("A full charge for whatever hums on your back."),
				{ { TEXT("Cylinder"), FVector(0, 0, 0), FVector(7, 7, 20) }, { TEXT("Cylinder"), FVector(0, 0, -7), FVector(12, 12, 3) },
				  { TEXT("Cylinder"), FVector(0, 0, 0), FVector(12, 12, 3) }, { TEXT("Cylinder"), FVector(0, 0, 7), FVector(12, 12, 3) } } },
			{ TEXT("drum"), TEXT("tools"), TEXT("Drum magazine"), 2400, TEXT("Forty-eight rounds before you have to think again."),
				{ { TEXT("Cylinder"), FVector(0, 0, -3), FVector(18, 18, 8), Lying }, { TEXT("Cylinder"), FVector(0, 0, -3), FVector(7, 7, 10), Lying },
				  { TEXT("Cube"), FVector(0, 0, 8), FVector(6, 9, 8) } } },
			{ TEXT("pistol"), TEXT("tools"), TEXT("Rivet pistol"), 3200, TEXT("Made for hull plates. Works on most things that rush you."),
				{ { TEXT("/Game/Weapons/Pistol/Meshes/SM_Pistol.SM_Pistol"), FVector::ZeroVector, FVector(26) } } },
			{ TEXT("launcher"), TEXT("tools"), TEXT("Breach launcher"), 12500, TEXT("Opens doors. Also walls, and the next room."),
				{ { TEXT("/Game/Weapons/GrenadeLauncher/Meshes/SM_GrenadeLauncher.SM_GrenadeLauncher"), FVector::ZeroVector, FVector(30) } } },
			{ TEXT("plate"), TEXT("suit"), TEXT("Hull plating"), 5000, TEXT("An extra quarter of you, bolted on."),
				{ { TEXT("Cube"), FVector(0, 0, 2), FVector(3, 20, 18) }, { TEXT("Cube"), FVector(1.5, 0, 2), FVector(3, 13, 12) },
				  { TEXT("Cube"), FVector(0, 0, -7), FVector(3, 14, 14), FRotator(0, 0, 45) } } },
			{ TEXT("winding"), TEXT("suit"), TEXT("Coil winding"), 1800, TEXT("The coil fills twice as fast, and hums a third lower."),
				{ { TEXT("Cylinder"), FVector(0, 0, 9), FVector(19, 19, 2) }, { TEXT("Cylinder"), FVector(0, 0, -9), FVector(19, 19, 2) },
				  { TEXT("Cylinder"), FVector(0, 0, 0), FVector(13, 13, 14) }, { TEXT("Cylinder"), FVector(0, 0, 0), FVector(5, 5, 24) } } },
			{ TEXT("copper"), TEXT("sell"), TEXT("Copper spool"), 340, TEXT("Clean, uncut. Nobody will ask which wall."),
				{ { TEXT("Cylinder"), FVector(0, 0, 9), FVector(18, 18, 2) }, { TEXT("Cylinder"), FVector(0, 0, -9), FVector(18, 18, 2) },
				  { TEXT("Cylinder"), FVector(0, 0, 0), FVector(14, 14, 16) } } },
			{ TEXT("lens"), TEXT("sell"), TEXT("Cracked lens"), 1250, TEXT("Off a survey head. The crack is most of the charm."),
				{ { TEXT("Cylinder"), FVector(0, 0, 0), FVector(21, 21, 3), Lying }, { TEXT("Sphere"), FVector(0, 0, 0), FVector(8, 17, 17) } } },
			{ TEXT("core"), TEXT("sell"), TEXT("Guidance core"), 4200, TEXT("Still warm. Still knows where it was going."),
				{ { TEXT("Sphere"), FVector(0, 0, 0), FVector(11) }, { TEXT("Cylinder"), FVector(0, 0, 0), FVector(22, 22, 1.5) },
				  { TEXT("Cylinder"), FVector(0, 0, 0), FVector(22, 22, 1.5), Lying }, { TEXT("Cylinder"), FVector(0, 0, 0), FVector(22, 22, 1.5), FRotator(0, 0, 90) } } },
		};
		return All;
	}

	const FGood* Find(const FString& Id)
	{
		return Goods().FindByPredicate([&](const FGood& Good) { return Id == Good.Id; });
	}

	const TCHAR* Shelves[] = { TEXT("supplies"), TEXT("tools"), TEXT("suit"), TEXT("sell") };

	FString First(const TArray<TSharedPtr<FJsonValue>>& Args)
	{
		return Args.Num() > 0 && Args[0] ? Args[0]->AsString() : FString();
	}
}

ABerthKiosk::ABerthKiosk()
{
	PrimaryActorTick.bCanEverTick = true;
	RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));

	Panel = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Panel"));
	Panel->SetupAttachment(RootComponent);
	Panel->SetRelativeLocationAndRotation(FVector(12, 0, 162), FRotator(4, 0, 0));
	Panel->Page = TEXT("Pages/store.html");
	Panel->PageSize = FIntPoint(1280, 760);
	Panel->Resolution = 1.5f;
	Panel->Width = 190;
	Panel->Brightness = 2.3f;

	Beam = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Beam"));
	Beam->SetupAttachment(RootComponent);
	Beam->SetRelativeLocation(FVector(12, 0, 92));
	Beam->Page = TEXT("Pages/beam.html");
	Beam->PageSize = FIntPoint(640, 70);
	Beam->Resolution = 1;
	Beam->Width = 176;
	Beam->Curve = 40;
	Beam->Brightness = 1.2f;
	Beam->ScanLines = 0.1f;
	Beam->bShowPointer = false;

	// On a slope at the front of the counter, turned up to whoever stands there.
	const FTransform Slope(FRotator(-40, 0, 0), FVector(35, -35, 92));
	Labels = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Labels"));
	Labels->SetupAttachment(RootComponent);
	Labels->SetRelativeTransform(FTransform(FRotator(90, 0, 0), FVector(0, 0, 0.4)) * Slope);
	Labels->Page = TEXT("Pages/counter.html");
	Labels->PageSize = FIntPoint(1000, 230);
	Labels->Resolution = 1.5f;
	Labels->Width = 100;
	Labels->Brightness = 3;
	Labels->ScanLines = 0;
	Labels->Flicker = 0;
	Labels->Fringe = 0;
	Labels->Behind = 0;
	Labels->bShowPointer = false;
	// What's said still shows, faintly, through whoever stands in front of it.
	Panel->Ghost = Labels->Ghost = 0.2f;
	Lever = CreateDefaultSubobject<URuinControlComponent>(TEXT("Lever"));
	Lever->SetupAttachment(RootComponent);
	Lever->SetRelativeTransform(FTransform(FVector(0, 38, 2)) * Slope);
	Lever->Element = TEXT("dimmer");
	Lever->Panel = Panel;
	Lever->Track = FRuinTrack::Arc(FVector(0, 11.5, 11.5), FVector::ZeroVector, FVector::ForwardVector, 90);
	Pay = CreateDefaultSubobject<URuinControlComponent>(TEXT("Pay"));
	Pay->SetupAttachment(RootComponent);
	Pay->SetRelativeTransform(FTransform(FVector(0, -7.5, 1)) * Slope);
	Pay->Element = TEXT("pay");
	Pay->Panel = Panel;
	Pay->Track = FRuinTrack::Line(FVector::ZeroVector, FVector(0, 0, -1.6));

	Model = CreateDefaultSubobject<USceneComponent>(TEXT("Model"));
	Model->SetupAttachment(RootComponent);

	Glow = CreateDefaultSubobject<UPointLightComponent>(TEXT("Glow"));
	Glow->SetupAttachment(RootComponent);
	Glow->SetRelativeLocation(FVector(60, 0, 140));
	Glow->SetLightColor(FLinearColor(0.35f, 0.85f, 1));
	Glow->SetAttenuationRadius(520);
	Glow->SetIntensity(0);
	Glow->SetCastShadows(true);
}

void ABerthKiosk::BeginPlay()
{
	Super::BeginPlay();
	// The counter, with the light that throws the panel up along its top.
	Berth::Box(this, Berth::Hull(), FVector(-4, 0, 38), FVector(46, 178, 76));
	Berth::Box(this, Berth::Trim(), FVector(2, 0, 79), FVector(58, 190, 6));
	Berth::Box(this, Berth::Trim(), FVector(2, 0, 4), FVector(56, 186, 8));
	Berth::Box(this, Berth::Light(), FVector(12, 0, 82.5), FVector(5, 164, 1.5));
	for (const float Side : { -1.f, 1.f })
	{
		Berth::Box(this, Berth::Trim(), FVector(-14, Side * 106, 110), FVector(18, 10, 220));
	}

	// The lever and the button. The page has what they are and do; these are only what they look like.
	const auto Part = [this](USceneComponent* On, const TCHAR* Shape, UMaterialInterface* Material, const FVector& At, const FVector& Size, const FQuat& Turn = FQuat::Identity)
	{
		UStaticMeshComponent* Made = Berth::Piece(this, Shape, Material, FVector::ZeroVector, Size);
		Made->AttachToComponent(On, FAttachmentTransformRules::KeepRelativeTransform);
		Made->SetRelativeTransform(FTransform(Turn, At, Size / 100));
		return Made;
	};
	Berth::Box(this, Berth::Trim(), FVector(30.2, -35, 86.3), FVector(23, 100, 15), FRotator(-40, 0, 0));
	Part(Lever, TEXT("Cylinder"), Berth::Hull(), FVector(0, 0, 0), FVector(11, 11, 6), FQuat(FVector::YAxisVector, UE_HALF_PI));
	const FQuat Lean(FVector::XAxisVector, -UE_PI / 4);
	Lever->Carry(Part(Lever, TEXT("Cylinder"), Berth::Hull(), FVector(0, 5.75, 5.75), FVector(2.4, 2.4, 17), Lean));
	UStaticMeshComponent* Knob = Part(Lever, TEXT("Sphere"), Berth::LightWarm(), FVector(0, 11.5, 11.5), FVector(7));
	Lever->Carry(Knob);
	Lever->DriveMaterial(TEXT("--glow"), TEXT("Strength"), Knob);
	const auto Ring = [&](URuinControlComponent* Around, float Height, float Width)
	{
		UStaticMeshComponent* Made = Part(Around, TEXT("Cylinder"), Berth::Light(), FVector(0, 0, Height), FVector(Width, Width, 1.2));
		Around->DriveMaterial(TEXT("--ring"), TEXT("Strength"), Made);
		Around->DriveMaterial(TEXT("--ring-hue"), TEXT("Color"), Made);
	};
	Ring(Lever, -1.8, 17.5);
	Part(Lever, TEXT("Cylinder"), Berth::Trim(), FVector(0, 0, -1.4), FVector(15, 15, 1.2));
	Part(Pay, TEXT("Cylinder"), Berth::Hull(), FVector(0, 0, 0.6), FVector(18, 18, 3));
	UStaticMeshComponent* Cap = Part(Pay, TEXT("Cylinder"), Berth::LightWarm(), FVector(0, 0, 2.8), FVector(13, 13, 4));
	Pay->Carry(Cap, TEXT("--in"));
	Pay->DriveMaterial(TEXT("--glow"), TEXT("Strength"), Cap);
	Pay->DriveMaterial(TEXT("--hue"), TEXT("Color"), Cap);
	Ring(Pay, -0.6, 21);

	URuinView* Page = Panel->GetView();
	Page->SetNumber(TEXT("light"), Light);
	Page->SetHandler(TEXT("turn"), FRuinHandler::CreateWeakLambda(this, [this](const auto& Args) { ShowShelf(First(Args)); }));
	Page->SetHandler(TEXT("look"), FRuinHandler::CreateWeakLambda(this, [this](const auto& Args) { Look(First(Args)); }));
	Page->SetHandler(TEXT("choose"), FRuinHandler::CreateWeakLambda(this, [this](const auto& Args) { Choose(First(Args)); }));
	Page->SetHandler(TEXT("deal"), FRuinHandler::CreateWeakLambda(this, [this](const auto&) { Deal(); }));
	Page->SetHandler(TEXT("leave"), FRuinHandler::CreateWeakLambda(this, [this](const auto&) { if (User.IsValid()) { User->Use(); } }));
	Page->SetList(TEXT("tabs"), TArray<FBerthTab>{ { TEXT("supplies"), TEXT("Supplies") }, { TEXT("tools"), TEXT("Tools") }, { TEXT("suit"), TEXT("Suit") }, { TEXT("sell"), TEXT("Sell") } });
	Picked = TEXT("rounds");
	Show();
}

FTransform ABerthKiosk::GetEye() const
{
	const FVector At(258, 30, 178);
	return FTransform(FRotationMatrix::MakeFromX(FVector(12, 34, 154) - At).Rotator(), At) * GetActorTransform();
}

FVector ABerthKiosk::KnobAt(float Share) const
{
	return Lever->GetComponentTransform().TransformPosition(Lever->Track.Motion(Share).TransformPosition(Lever->Track.Start));
}

FVector ABerthKiosk::GetSpot() const
{
	return GetActorTransform().TransformPosition(FVector(112, 104, 0));
}

void ABerthKiosk::Open(ABerthPilot* For, bool bWithPad)
{
	User = For;
	bPad = bWithPad;
	Said.Reset();
	Show();
	FocusPicked();
}

void ABerthKiosk::Close()
{
	User = nullptr;
	Panel->LetGo();
	Panel->PointerLeave();
	// It goes out with what was on it.
	Panel->GetView()->SetBool(TEXT("open"), false);
	Beam->GetView()->SetBool(TEXT("open"), false);
	Labels->GetView()->SetBool(TEXT("open"), false);
}

void ABerthKiosk::SetPad(bool bOn)
{
	if (bPad == bOn)
	{
		return;
	}
	bPad = bOn;
	Show();
	if (bPad)
	{
		Panel->PointerLeave();
		FocusPicked();
	}
	else
	{
		Panel->GetView()->FocusElement(FString());
	}
}

void ABerthKiosk::FocusPicked()
{
	if (!bPad)
	{
		return;
	}
	// The rows are the page's in its next frame.
	GetWorldTimerManager().SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(this, [this]
	{
		if (bPad && User.IsValid())
		{
			Panel->GetView()->FocusElement(TEXT("good-") + Picked);
		}
	}));
}

void ABerthKiosk::Turn(int32 By)
{
	const int32 Count = UE_ARRAY_COUNT(Shelves);
	int32 At = 0;
	while (At < Count - 1 && Shelf != Shelves[At]) { ++At; }
	ShowShelf(Shelves[(At + By + Count) % Count]);
}

void ABerthKiosk::ShowShelf(const FString& Id)
{
	Shelf = Id;
	Picked.Reset();
	Show();
	FocusPicked();
}

void ABerthKiosk::Look(const FString& Id)
{
	Picked = Id;
	Show();
}

void ABerthKiosk::Choose(const FString& Id)
{
	const bool bAgain = Picked == Id;
	Look(Id);
	// With a gamepad the row it's on is picked already, so its button is the deal.
	if (bPad && bAgain)
	{
		Deal();
	}
}

void ABerthKiosk::Deal()
{
	ABerthPilot* Me = User.Get();
	const FGood* Good = Find(Picked);
	if (!Me || !Good)
	{
		return;
	}
	const FString Id = Good->Id;
	if (Shelf == TEXT("sell"))
	{
		int32* Held = Me->Salvage.Find(Id);
		if (!Held || *Held < 1)
		{
			return;
		}
		Me->Scrip += Good->Price;
		if (--*Held == 0)
		{
			Me->Salvage.Remove(Id);
		}
		Said = FString::Printf(TEXT("Sold: %s. Pleasure."), Good->Name);
	}
	else
	{
		if (Me->Scrip < Good->Price || !Me->CanTake(Id))
		{
			return;
		}
		Me->Scrip -= Good->Price;
		Me->Take(Id);
		Said = FString::Printf(TEXT("Dispensed: %s"), Good->Name);
	}
	SaidFor = 2.5f;
	Lit = 1.9f;
	Show();
	// The focus goes with what had it: a row that's sold out, or a button there's no more money for. It's back on a row then.
	if (Picked != Id || !bCan)
	{
		FocusPicked();
	}
}

void ABerthKiosk::Show()
{
	URuinView* Page = Panel->GetView();
	const ABerthPilot* Me = User.Get();
	TArray<FBerthRow> Rows;
	for (const FGood& Good : Goods())
	{
		if (Shelf != Good.Shelf)
		{
			continue;
		}
		FBerthRow Row;
		Row.Id = Good.Id;
		Row.Name = Good.Name;
		Row.Icon = Good.Id;
		Row.Price = Good.Price;
		Row.Sell = Shelf == TEXT("sell");
		if (Row.Sell)
		{
			const int32* Held = Me ? Me->Salvage.Find(Row.Id) : nullptr;
			if (!Held)
			{
				continue;
			}
			Row.Have = FString::Printf(TEXT("%d held"), *Held);
		}
		else if (Me)
		{
			Row.Have = Me->Has(Row.Id);
		}
		Rows.Add(Row);
	}
	if (!Rows.ContainsByPredicate([&](const FBerthRow& Row) { return Row.Id == Picked; }))
	{
		Picked = Rows.IsEmpty() ? FString() : Rows[0].Id;
	}

	Page->SetBool(TEXT("open"), Me != nullptr);
	Beam->GetView()->SetBool(TEXT("open"), Me != nullptr);
	Page->SetBool(TEXT("pad"), bPad);
	Page->SetNumber(TEXT("scrip"), Me ? Me->Scrip : 0);
	Page->SetText(TEXT("said"), Said);
	Page->SetText(TEXT("at"), Shelf);
	Page->SetText(TEXT("picked"), Picked);
	Page->SetList(TEXT("goods"), Rows);

	FBerthPick Pick;
	TArray<FBerthStat> Stats;
	if (const FGood* Good = Find(Picked))
	{
		Pick.Name = Good->Name;
		Pick.About = Good->About;
		Pick.Price = Good->Price;
		if (Shelf == TEXT("sell"))
		{
			Pick.Deal = TEXT("Sell");
			Pick.Can = true;
		}
		else if (Me)
		{
			const bool bTakes = Me->CanTake(Picked);
			const bool bPays = Me->Scrip >= Good->Price;
			Pick.Deal = !bTakes ? TEXT("No need") : bPays ? TEXT("Buy") : TEXT("Too dear");
			Pick.Can = bTakes && bPays;
			Stats = Me->Change(Picked);
		}
	}
	bCan = Pick.Can;
	Page->SetRecord(TEXT("pick"), Pick);
	Page->SetList(TEXT("stats"), Stats);

	URuinView* Printed = Labels->GetView();
	Printed->SetBool(TEXT("open"), Me != nullptr);
	Printed->SetBool(TEXT("pad"), bPad);
	Printed->SetText(TEXT("at"), !bPad ? TEXT("") : Lever->IsFocusShown() ? TEXT("lever") : Pay->IsFocusShown() ? TEXT("button") : TEXT(""));
	Printed->SetText(TEXT("deal"), Pick.Deal);
	Printed->SetBool(TEXT("can"), bCan);
	if (bPad)
	{
		// The shoulder buttons and the way out are the game's, so neither page is sent all that the gamepad does.
		Page->UseGamepad();
		Printed->UseGamepad();
	}
	ShowModel(Picked);
}

void ABerthKiosk::ShowModel(const FString& Id)
{
	if (Id == Modeled)
	{
		return;
	}
	Modeled = Id;
	for (UStaticMeshComponent* Part : Parts)
	{
		Part->DestroyComponent();
	}
	Parts.Reset();
	const FGood* Good = Find(Id);
	if (!Good)
	{
		return;
	}
	for (const FPart& Part : Good->Model)
	{
		UStaticMeshComponent* Made = NewObject<UStaticMeshComponent>(this);
		UStaticMesh* Mesh = Part.Shape[0] == '/' ? LoadObject<UStaticMesh>(nullptr, Part.Shape) : Berth::Shape(Part.Shape);
		Made->SetStaticMesh(Mesh);
		Made->SetCollisionEnabled(ECollisionEnabled::NoCollision);
		Made->SetCastShadow(false);
		Made->SetupAttachment(Model);
		Made->RegisterComponent();
		for (int32 Slot = 0; Slot < Made->GetNumMaterials(); ++Slot)
		{
			Made->SetMaterial(Slot, Berth::Ghost());
		}
		if (Mesh)
		{
			// A basic shape is a metre each way; a whole mesh is made as long as it says, about its own middle.
			const FBox Box = Mesh->GetBoundingBox();
			const bool bWhole = Part.Shape[0] == '/';
			const FVector Scale = bWhole ? FVector(Part.Size.X / FMath::Max(Box.GetSize().GetMax(), 1)) : Part.Size / 100;
			Made->SetRelativeTransform(FTransform(Part.Turn, bWhole ? -Box.GetCenter() * Scale : Part.At, Scale));
		}
		Parts.Add(Made);
	}
}

void ABerthKiosk::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	if (SaidFor > 0 && (SaidFor -= DeltaTime) <= 0)
	{
		Said.Reset();
	}
	const bool bOpen = User.IsValid();
	if (bOpen)
	{
		// The pilot can be hurt here, or be out of something: what it says follows.
		Show();
	}
	Lit = FMath::FInterpTo(Lit, bOpen ? 1 : 0.12f, DeltaTime, 6);
	// Where the lever is: the page has it in `light`, and gives it back.
	Light = FCString::Atof(*Panel->GetView()->GetData(TEXT("light")));
	Glow->SetIntensity(Lit * Light * 9);
	Panel->Brightness = 0.023f * Light;
	Beam->Brightness = 0.012f * Light;

	FBox2D Where;
	const bool bPlaced = bOpen && Panel->GetView()->GetElementRect(TEXT("model"), Where) && Where.GetSize().X > 200;
	Model->SetVisibility(bPlaced, true);
	if (bPlaced)
	{
		// In front of its box, about as tall as it, and turning.
		Turned += DeltaTime * 42;
		const FVector At = Panel->PointInWorld(Where.GetCenter());
		const FVector Out = (GetEye().TransformPosition(FVector::ZeroVector) - At).GetSafeNormal();
		Model->SetWorldLocation(At + Out * 9);
		Model->SetWorldRotation((GetActorQuat() * FRotator(0, Turned, 0).Quaternion()));
		Model->SetWorldScale3D(FVector(Where.GetSize().Y * Panel->Width / Panel->PageSize.X / 31));
	}
}
