#include "MagpiePage.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/LineBatchComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Dom/JsonValue.h"
#include "Engine/World.h"
#include "Ferreal/RuinView.h"
#include "MagpieMeshes.h"
#include "MagpieSlab.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "RuinPanelComponent.h"

namespace
{
	constexpr int32 Floats = 14;
	/** How far apart the service switch takes what stands on each other, in CSS pixels. */
	constexpr double Gap = 16;

	UMaterialInterface* Look(const TCHAR* Name) { return LoadObject<UMaterialInterface>(nullptr, *FString::Printf(TEXT("/Game/Magpie/%s.%s"), Name, Name)); }

	FLinearColor Linear(const FLinearColor& C)
	{
		const auto One = [](float V) { return V <= 0.04045f ? V / 12.92f : FMath::Pow((V + 0.055f) / 1.055f, 2.4f); };
		return FLinearColor(One(C.R), One(C.G), One(C.B), C.A);
	}

	FVector2D OnCurve(const FVector2D* P, double T)
	{
		const double S = 1 - T;
		return P[0] * (S * S * S) + P[1] * (3 * S * S * T) + P[2] * (3 * S * T * T) + P[3] * (T * T * T);
	}
}

AMagpiePage::AMagpiePage()
{
	PrimaryActorTick.bCanEverTick = true;
	PrimaryActorTick.TickGroup = TG_PostUpdateWork;
	RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
	Panel = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Panel"));
	Panel->SetupAttachment(RootComponent);
	Panel->SetVisibility(false);
	Slab = CreateDefaultSubobject<UInstancedStaticMeshComponent>(TEXT("Slab"));
	Slab->SetUsingAbsoluteLocation(true);
	Slab->SetUsingAbsoluteRotation(true);
	Slab->NumCustomDataFloats = Floats;
	Slab->SetCollisionEnabled(ECollisionEnabled::NoCollision);
}

AMagpiePage* AMagpiePage::Open(UWorld* World, const TCHAR* Page, const FIntPoint& Size, double Scale, const FTransform& At, FMagpieClicks* Sounds)
{
	AMagpiePage* Made = World->SpawnActorDeferred<AMagpiePage>(StaticClass(), At);
	Made->Panel->Page = Page;
	Made->Panel->PageSize = Size;
	Made->Panel->Width = (float)(Size.X * Scale);
	Made->Cm = Scale;
	Made->Clicks = Sounds;
	Made->FinishSpawning(At);
	return Made;
}

URuinView* AMagpiePage::GetView() { return Panel->GetView(); }

void AMagpiePage::BeginPlay()
{
	Super::BeginPlay();
	SlabLook = UMaterialInstanceDynamic::Create(Look(TEXT("M_Slab")), this);
	SlabLook->SetScalarParameterValue(TEXT("Scale"), (float)Cm);
	Slab->SetMaterial(0, SlabLook);
	for (const TCHAR* Name : { TEXT("key"), TEXT("type") })
	{
		GetView()->SetHandler(Name, FRuinHandler::CreateWeakLambda(this, [this, Name = FString(Name)](const TArray<TSharedPtr<FJsonValue>>& Args)
		{
			if (FString What; Args.Num() == 1 && Args[0]->TryGetString(What) && OnCall) { OnCall(Name, What); }
		}));
	}
}

void AMagpiePage::SetText(const FString& Id, const FString& Text) { GetView()->SetElementText(Id, Text); Wake(); }
void AMagpiePage::SetClass(const FString& Id, const FString& Name, bool bOn) { GetView()->SetElementClass(Id, Name, bOn); Wake(); }

FVector AMagpiePage::PlaceOf(const FVector2D& Point, double Out) const { return Panel->PointInWorld(Point) + Panel->GetForwardVector() * Out * Cm; }

FVector2D AMagpiePage::ToPage(const FVector& Place, double& Out) const
{
	Out = FVector::DotProduct(Place - Panel->GetComponentLocation(), Panel->GetForwardVector()) / Cm;
	return Panel->PagePoint(Place);
}

bool AMagpiePage::FrontOf(const FString& Id, FVector& Where, bool bThumb) const
{
	const FPiece* Piece = Pieces.FindByPredicate([&](const FPiece& Each) { return Each.Id == Id && Each.bThumb == bThumb; });
	if (!Piece) { return false; }
	Where = PlaceOf(Piece->Where.GetCenter(), Piece->Top);
	return true;
}

// The pieces stand straight out of the page, so where the ray meets one is over the point of the page to give it: hovering,
// pressing, dragging a slider and letting go beside a button all work as they do on a flat page.
bool AMagpiePage::Trace(const FVector& From, const FVector& Way, double& OutDistance)
{
	double Near = 0, Far = 0;
	const FVector2D A = ToPage(From, Near), B = ToPage(From + Way * 100, Far);
	const FVector Start(A.X, A.Y, Near), Step(B.X - A.X, B.Y - A.Y, Far - Near);
	if (bPressed)
	{
		OutDistance = 0;
		if (Step.Z < 0) { const FVector There = Start + Step * ((FoundHeight - Start.Z) / Step.Z); Found = FVector2D(There.X, There.Y); }
		return true;
	}
	Found.Reset();
	double Nearest = TNumericLimits<double>::Max();
	for (const FPiece& Piece : Pieces)
	{
		const FVector Min(Piece.Where.Min.X, Piece.Where.Min.Y, Piece.Bottom), Max(Piece.Where.Max.X, Piece.Where.Max.Y, Piece.Top);
		double In = 0, Out = TNumericLimits<double>::Max();
		for (int32 Axis = 0; Axis < 3; ++Axis)
		{
			if (FMath::Abs(Step[Axis]) < 1e-9)
			{
				if (Start[Axis] < Min[Axis] || Start[Axis] > Max[Axis]) { Out = -1; }
				continue;
			}
			const double T0 = (Min[Axis] - Start[Axis]) / Step[Axis], T1 = (Max[Axis] - Start[Axis]) / Step[Axis];
			In = FMath::Max(In, FMath::Min(T0, T1));
			Out = FMath::Min(Out, FMath::Max(T0, T1));
		}
		// What's drawn later wins where two fronts are as near.
		if (In > Out || In > Nearest) { continue; }
		Nearest = In;
		const FVector There = Start + Step * In;
		// A side is met at its very edge, which the page may count as beside it.
		const FVector2D Edge = FVector2D::Min(FVector2D(1, 1), Piece.Where.GetSize() / 2);
		Found = FVector2D(FMath::Clamp(There.X, Piece.Where.Min.X + Edge.X, Piece.Where.Max.X - Edge.X), FMath::Clamp(There.Y, Piece.Where.Min.Y + Edge.Y, Piece.Where.Max.Y - Edge.Y));
		FoundHeight = There.Z;
		FoundId = Piece.Id;
	}
	OutDistance = Nearest * 100;
	return Found.IsSet();
}

void AMagpiePage::Point()
{
	if (!Found) { Unpoint(); return; }
	if (!PointedAt || !PointedAt->Equals(*Found, 0.01))
	{
		Panel->PointerMove(*Found);
		Wake();
	}
	PointedAt = Found;
}

void AMagpiePage::Press(bool bDown)
{
	if (!PointedAt || bDown == bPressed) { return; }
	bPressed = bDown;
	Panel->PointerButton(*PointedAt, 0, bDown ? ERuinPress::Down : ERuinPress::Up);
	Wake();
}

void AMagpiePage::Unpoint()
{
	if (!PointedAt) { return; }
	Panel->PointerLeave();
	PointedAt.Reset();
	bPressed = false;
	Wake();
}

bool AMagpiePage::Input(const FKey& Key, bool bDown) { Wake(); return Panel->KeyInput(Key, bDown ? ERuinPress::Down : ERuinPress::Up); }
bool AMagpiePage::Axis(const FKey& Key, float Value) { Wake(); return Panel->AxisInput(Key, Value); }
void AMagpiePage::Type(const FString& Text) { Wake(); GetView()->TextInput(Text); }
void AMagpiePage::Focus(const FString& Id) { Wake(); GetView()->FocusElement(Id); }

float AMagpiePage::Value(const FString& Id, const TCHAR* Name, float Otherwise)
{
	const FString Key = Id + Name;
	if (const float* Has = Values.Find(Key)) { return *Has; }
	const TArray<float> Said = Id.IsEmpty() ? TArray<float>() : GetView()->CustomValue(Id, Name);
	return Values.Add(Key, Said.Num() == 1 ? Said[0] : Otherwise);
}

double AMagpiePage::Number(const FString& Id, const TCHAR* Name, double Otherwise)
{
	const TArray<float> Said = GetView()->CustomValue(Id, Name);
	return Said.Num() == 1 ? Said[0] : Otherwise;
}

// 4 is the finished thing, 3 has thickness and no bevel, 2 is flat triangles, 1 is curves, and 0 is the page's flat box.
double AMagpiePage::StageAt(double X, double Wide) const
{
	if (Service <= 0 || Bands.IsEmpty() || Wide > 300) { return 4; }
	int32 Band = 0;
	while (Band < Bands.Num() && X > Bands[Band]) { ++Band; }
	return FMath::Lerp(4.0, (double)FMath::Min(Band, 4), FMath::Clamp(Service, 0.0, 1.0));
}

void AMagpiePage::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	const bool bMoved = !Was.Equals(Panel->GetComponentTransform(), 1e-4);
	Was = Panel->GetComponentTransform();
	if (!bWhole || bRunning || Service != Apart || PointedAt || bMoved) { Awake = FMath::Max(Awake, 0.2); }
	if (Awake <= 0) { return; }
	// However slow a frame is, a few more come after it: what this one starts, such as the letters' first showing, the next ones do.
	Awake -= FMath::Min(DeltaTime, 0.05f);
	Apart = Service;
	Panel->KeepUp();
	Place();
}

void AMagpiePage::Place()
{
	double Start = FPlatformTime::Seconds();
	const TArray<FRuinShape> Shapes = GetView()->GetShapes();
	AskMs += (FPlatformTime::Seconds() - Start) * 1000;
	Start = FPlatformTime::Seconds();
	UMagpieMeshes* Meshes = GetWorld()->GetSubsystem<UMagpieMeshes>();
	UStaticMesh* Box1 = Meshes->Slab();
	bool bMissing = !Box1;
	if (Box1 && Slab->GetStaticMesh() != Box1) { Slab->SetStaticMesh(Box1); Slab->SetMaterial(0, SlabLook); }
	Values.Reset();
	Data.Reset();
	Places.Reset();
	Drawn.Reset();
	const FVector Zero = Panel->PointInWorld(FVector2D::ZeroVector), Out = Panel->GetForwardVector();
	const FVector X = Panel->PointInWorld(FVector2D(1, 0)) - Zero, Y = Panel->PointInWorld(FVector2D(0, 1)) - Zero;
	SlabLook->SetVectorParameterValue(TEXT("Out"), FLinearColor(Out));
	SlabLook->SetVectorParameterValue(TEXT("Left"), FLinearColor(-X.GetSafeNormal()));
	SlabLook->SetVectorParameterValue(TEXT("Up"), FLinearColor(-Y.GetSafeNormal()));
	const auto At = [&](const FVector2D& P, double High) { return Zero + X * P.X + Y * P.Y + Out * High * Cm; };
	const auto Line = [&](const FVector& A, const FVector& B, const FLinearColor& Color, double Thick) { Drawn.Add(FBatchedLine(A, B, Color, 0, (float)(Thick * Cm), SDPG_World)); };
	const FLinearColor Curve(1.f, 0.16f, 0.02f), Point(0.02f, 0.3f, 1.f), Edge(0.02f, 0.55f, 0.75f);
	TArray<FPiece>& Stood = Pieces;
	Stood.Reset();
	const auto Under = [&](const FVector2D& P) { for (int32 I = Stood.Num() - 1; I >= 0; --I) { if (Stood[I].Where.IsInside(P)) { return Stood[I].Top; } } return 0.0; };
	int32 Used = 0;
	for (const FRuinShape& Shape : Shapes)
	{
		const bool bOwn = Shape.Element.Contains(TEXT("#") + Shape.Id);
		const FLinearColor Color = Linear(Shape.Color);
		// A letter that's scrolled out of its text box.
		if (Shape.Kind == ERuinShapeKind::Letter && Shape.Clip.bIsValid && !Shape.Clip.IsInside(Shape.At)) { continue; }
		// What fades sinks into what it stands on.
		const double Shown = Shape.Color.A;
		if (Shown < 0.02) { continue; }
		FKnown* Of = Known.Find(Shape.Key);
		if (!Of)
		{
			Of = &Known.Add(Shape.Key);
			Of->Outline = GetView()->GetOutline(Shape.Index);
		}
		if (Shape.Kind == ERuinShapeKind::Box)
		{
			FBoxed* Box = Boxes.Find(Shape.Key);
			if (!Box)
			{
				if (Of->Outline.Contours.IsEmpty()) { continue; }
				const TArray<FVector2D>& P = Of->Outline.Contours[0].Points;
				FBoxed New;
				New.Size = FVector2D::ZeroVector;
				for (const FVector2D& Each : P) { New.Size = FVector2D::Max(New.Size, Each); }
				// A corner's radius is how far along the top or bottom edge the first point on it is.
				double Tl = New.Size.X, Tr = New.Size.X, Bl = New.Size.X, Br = New.Size.X;
				for (int32 I = 0; I < P.Num(); I += 3)
				{
					if (P[I].Y < 1e-3) { Tl = FMath::Min(Tl, P[I].X); Tr = FMath::Min(Tr, New.Size.X - P[I].X); }
					if (P[I].Y > New.Size.Y - 1e-3) { Bl = FMath::Min(Bl, P[I].X); Br = FMath::Min(Br, New.Size.X - P[I].X); }
				}
				New.Radii[0] = Tl; New.Radii[1] = Tr; New.Radii[2] = Br; New.Radii[3] = Bl;
				Box = &Boxes.Add(Shape.Key, New);
			}
			if (Box->Size.X < 1 || Box->Size.Y < 1) { continue; }
			const FVector2D Middle = Shape.OnPage(Box->Size / 2), Half = Box->Size / 2;
			const bool bThumb = Shape.Element.StartsWith(TEXT("ruin-thumb"));
			const double Stage = StageAt(Middle.X, Box->Size.X);
			const double Full = (bThumb ? Value(Shape.Id, TEXT("--thumb"), 10) : Value(Shape.Id, TEXT("--depth"), 4)) * Shown;
			const double Deep = FMath::Max(Full * FMath::Clamp(Stage - 2, 0.0, 1.0), Stage < 4 ? 0.4 : 0.0);
			const double Lift = bOwn ? Value(Shape.Id, TEXT("--lift"), 0) : 0;
			const double Stands = Under(Middle) + Lift + (Box->Size.X > 300 ? 0 : Service * Gap);
			const double Bevel = FMath::Min(bThumb ? 5.0 : (double)Value(Shape.Id, TEXT("--bevel"), 2), Full) * FMath::Clamp(Stage - 3, 0.0, 1.0);
			Stood.Add({ FBox2D(Middle - Half, Middle + Half), Stands, Stands + Deep, Shape.Id, bThumb });
			const FVector Spot = At(Middle, Stands);
			// Where a piece clicks is up to its CSS, and it does whatever moved it: a mouse, a gamepad, or another key.
			if (const float ClicksAt = bOwn ? Value(Shape.Id, TEXT("--click"), 0) : 0; ClicksAt != 0 && Clicks)
			{
				const float Before = Lifts.FindRef(Shape.Id);
				if ((Lift < ClicksAt) != (Before < ClicksAt)) { Clicks->Play(Lift < ClicksAt ? EMagpieSound::Down : EMagpieSound::Up, Spot, 1, Shape.Id); }
				Lifts.Add(Shape.Id, (float)Lift);
			}
			if (bThumb && Clicks)
			{
				const int32 Detent = FMath::FloorToInt(Middle.X / 14);
				if (const int32* Before = Detents.Find(Shape.Id); Before && *Before != Detent) { Clicks->Play(EMagpieSound::Tick, Spot, 0.6f, Shape.Id); }
				Detents.Add(Shape.Id, Detent);
			}
			if (Stage < 3.98)
			{
				// Its curves, its corners' points, and then the fan of triangles that its front is.
				using namespace MagpieSlab;
				const auto Rim = [&](int32 I)
				{
					const int32 Quarter = I / (Turns + 1) % 4;
					const double Turn = UE_DOUBLE_HALF_PI * (Quarter + (double)(I % (Turns + 1)) / Turns);
					const double R = Box->Radii[Quarter == 0 ? 1 : Quarter == 1 ? 0 : Quarter == 2 ? 3 : 2];
					const FVector2D Sign(Quarter == 0 || Quarter == 3 ? 1 : -1, Quarter < 2 ? -1 : 1);
					return Middle + Sign * (Half - R) + FVector2D(FMath::Cos(Turn), -FMath::Sin(Turn)) * R;
				};
				const int32 Around = 4 * (Turns + 1);
				const double Top = Stands + Deep + 0.4;
				if (Stage > 0.3)
				{
					for (int32 I = 0; I < Around; ++I)
					{
						Line(At(Rim(I), Top), At(Rim((I + 1) % Around), Top), Curve, Stage < 1.5 ? 2.2 : 1.2);
						if (Stage > 2.1 && I % 2 == 0) { Line(At(Rim(I), Top), At(Rim(I), Stands), Edge, 0.7); }
						if (Stage < 1.6 && (I % (Turns + 1) == 0 || I % (Turns + 1) == Turns)) { Line(At(Rim(I) - FVector2D(2, 0), Top), At(Rim(I) + FVector2D(2, 0), Top), Point, 8); }
					}
				}
				const double Fan = FMath::Clamp(Stage - 1, 0.0, 1.0);
				for (int32 I = 0; I < Around && Fan > 0; ++I) { if (I < Around * Fan) { Line(At(Middle, Top), At(Rim(I), Top), Edge, 0.6); } }
			}
			if (Stage > 0.6 && Stage < 1.98) { continue; }
			Places.Add(FTransform(Panel->GetComponentQuat(), Spot, FVector(Deep, Box->Size.X, Box->Size.Y) * Cm));
			Data.Append({ (float)Half.X, (float)Half.Y, (float)Deep, (float)Bevel, (float)Box->Radii[0], (float)Box->Radii[1], (float)Box->Radii[2], (float)Box->Radii[3],
				Color.R, Color.G, Color.B, bThumb || bOwn ? Value(Shape.Id, TEXT("--metal"), 0) : 0, Value(Shape.Id, TEXT("--rough"), 0.45f), bOwn ? Value(Shape.Id, TEXT("--glow"), 0) : 0 });
			continue;
		}
		const bool bBorder = Shape.Kind == ERuinShapeKind::Border;
		const double Unit = FMath::Max(Shape.X.Size(), 1e-3);
		// A border goes around its own box, and stands where that does. A letter stands on what's under it.
		const FVector2D Origin = Shape.OnPage(Shape.Kind == ERuinShapeKind::Letter ? FVector2D(0.25, 0.25) : Shape.Kind == ERuinShapeKind::Path ? FVector2D(24, 24) : FVector2D(2, 40));
		const double Stage = StageAt(Origin.X, bBorder ? 1000 : 0);
		// A letter's slope is as wide on the page whatever its size, by steps, so that a few sizes share a mesh.
		const double Bevel = bBorder ? 3 : Stage < 3.5 ? 0 : 0.7 / FMath::Pow(2.0, FMath::RoundToDouble(FMath::Log2(Unit) * 2) / 2);
		uint64& Key = Of->Meshes.FindOrAdd(Bevel);
		if (!Key) { Key = UMagpieMeshes::KeyOf(Of->Outline, Bevel); }
		UStaticMesh* Mesh = Meshes->Find(Key);
		if (!Mesh) { Meshes->Make(Key, Of->Outline, Bevel); }
		if (Used == Solids.Num())
		{
			FMagpieSolid& New = Solids.AddDefaulted_GetRef();
			New.Body = NewObject<UStaticMeshComponent>(this);
			New.Body->SetMobility(EComponentMobility::Movable);
			New.Body->SetCollisionEnabled(ECollisionEnabled::NoCollision);
			New.Body->RegisterComponent();
			New.Look = UMaterialInstanceDynamic::Create(Look(TEXT("M_Solid")), this);
		}
		FMagpieSolid& Solid = Solids[Used++];
		if (!Mesh)
		{
			// For the frame or two until it's made, a counter's old digit stays. Another piece's would be the wrong size.
			bMissing = true;
			if (!Solid.Key || Solid.Id != Shape.Id || Solid.Kind != Shape.Kind)
			{
				Solid.Body->SetVisibility(false);
				continue;
			}
		}
		else if (Solid.Key != Key)
		{
			Solid.Key = Key;
			Solid.Body->SetStaticMesh(Mesh);
			Solid.Body->SetMaterial(0, Solid.Look);
		}
		Solid.Id = Shape.Id;
		Solid.Kind = Shape.Kind;
		const double Full = (bBorder ? Value(Shape.Id, TEXT("--rim"), 6) : Value(Shape.Id, TEXT("--raise"), 3)) * Shown;
		const double Deep = FMath::Max(Full * FMath::Clamp(Stage - 2, 0.0, 1.0), Stage < 4 ? 0.3 : 0.01);
		const double Stands = Under(Origin) + (bBorder ? 0 : Service * Gap) - 0.2;
		if (Stage < 3.98)
		{
			// Small letters have no room for their points and triangles: their curves alone.
			const double Tall = Shape.Kind == ERuinShapeKind::Letter ? Unit : 64;
			const bool bRoom = Tall > 40;
			const auto Spot = [&](const FVector2D& P, double High) { return At(Shape.OnPage(P), Stands + Deep * High + 0.4); };
			if (Stage > 0.3)
			{
				for (const FRuinContour& Each : Of->Outline.Contours)
				{
					for (int32 I = 0; I + 3 < Each.Points.Num(); I += 3)
					{
						const FVector2D* P = &Each.Points[I];
						// A straight one needs no more than its ends.
						const FVector2D Along = P[3] - P[0];
						const bool bStraight = FMath::Abs(Along ^ (P[1] - P[0])) + FMath::Abs(Along ^ (P[2] - P[0])) < 1e-3 * Along.SizeSquared();
						const int32 Many = bStraight ? 1 : 6;
						for (int32 S = 0; S < Many; ++S) { Line(Spot(OnCurve(P, (double)S / Many), 1), Spot(OnCurve(P, (S + 1.0) / Many), 1), Curve, (Stage < 1.5 ? 1.6 : 0.8) * (bRoom ? 1 : 0.6)); }
						if (Stage < 1.6 && bRoom)
						{
							// The points that Ruin gives: where each curve starts, and what pulls it.
							Line(Spot(P[0], 1), Spot(P[1], 1), Point, 0.5);
							Line(Spot(P[3], 1), Spot(P[2], 1), Point, 0.5);
							const FVector2D Wide(1.2 / Unit, 0);
							Line(Spot(P[0] - Wide, 1), Spot(P[0] + Wide, 1), Point, 4.8);
						}
					}
				}
			}
			if (const FMagpieSteps* Steps = Stage > 1 && bRoom ? Meshes->StepsOf(Key) : nullptr)
			{
				const double Share = FMath::Clamp(Stage - 1, 0.0, 1.0);
				const auto Corner = [&](int32 K) { const FVector& P = Steps->Solid.Places[K]; return Spot(FVector2D(P.Y, P.Z), P.X); };
				for (int32 I = 0; I < Steps->Front.Num() * Share; ++I) { Line(Corner(Steps->Front[I].Key), Corner(Steps->Front[I].Value), Edge, 0.45); }
			}
		}
		const auto Way = [&](const FVector2D& V) { return X * V.X + Y * V.Y; };
		Solid.Body->SetWorldTransform(FTransform(FMatrix(Out * Deep * Cm, Way(Shape.X), Way(Shape.Y), At(Shape.At, Stands))));
		Solid.Body->SetVisibility(bWhole && !(Stage > 0.6 && Stage < 1.98));
		const bool bText = Shape.Kind != ERuinShapeKind::Path;
		// Ink isn't as shiny as what it's printed on, or a lamp's reflection would hide it.
		const float Metal = bText ? Value(Shape.Id, TEXT("--metal"), 0) : 0, Rough = Value(Shape.Id, TEXT("--rough"), 0.45f);
		const FVector4f Made(Metal, bBorder || Metal > 0 ? Rough : FMath::Max(Rough, 0.8f), bText ? Value(Shape.Id, TEXT("--glow"), 0) : 0, 1);
		if (Solid.Color != Color || Solid.Made != Made)
		{
			Solid.Color = Color;
			Solid.Made = Made;
			Solid.Look->SetVectorParameterValue(TEXT("Color"), Color);
			Solid.Look->SetScalarParameterValue(TEXT("Metal"), Made.X);
			Solid.Look->SetScalarParameterValue(TEXT("Rough"), Made.Y);
			Solid.Look->SetScalarParameterValue(TEXT("Glow"), Made.Z);
		}
	}
	for (int32 I = Used; I < Solids.Num(); ++I) { Solids[I].Body->SetVisibility(false); }
	if (Slab->GetInstanceCount() != Places.Num())
	{
		Slab->ClearInstances();
		Slab->AddInstances(Places, false, true);
	}
	else { Slab->BatchUpdateInstancesTransforms(0, Places, true, true, true); }
	for (int32 I = 0; I < Places.Num(); ++I) { Slab->SetCustomData(I, TArrayView<const float>(&Data[I * Floats], Floats), true); }
	if (Drawn.Num() || Lines)
	{
		if (!Lines)
		{
			Lines = NewObject<ULineBatchComponent>(this);
			Lines->SetUsingAbsoluteLocation(true);
			Lines->SetUsingAbsoluteRotation(true);
			Lines->RegisterComponent();
		}
		Lines->Flush();
		if (Drawn.Num()) { Lines->DrawLines(Drawn); }
	}
	const double Took = (FPlatformTime::Seconds() - Start) * 1000;
	PlaceMs += Took;
	if (bWhole) { WorstMs = FMath::Max(WorstMs, Took); Late += bMissing ? 1 : 0; }
	else if (!bMissing && Places.Num()) { bWhole = true; }
	// It stays awake until the last of its meshes is there.
	if (bMissing) { Awake = FMath::Max(Awake, 0.2); }
	Slab->SetVisibility(bWhole);
	Slabs = Places.Num();
	SolidCount = Used;
	++Frames;
}
