// What the film makes of the page's shapes: solid letters, their curves laid bare, beads on them, flowers in them.

#include "Making.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/SplineComponent.h"
#include "Components/StaticMeshComponent.h"
#include "CompGeom/Delaunay2.h"
#include "Engine/StaticMeshActor.h"
#include "Engine/World.h"
#include "GameFramework/PlayerController.h"
#include "Materials/MaterialInstanceDynamic.h"

#include "Cloner/CEClonerActor.h"
#include "Cloner/CEClonerComponent.h"
#include "Cloner/Extensions/CEClonerEffectorExtension.h"
#include "Cloner/Layouts/CEClonerSplineLayout.h"
#include "Effector/CEEffectorActor.h"
#include "Effector/CEEffectorComponent.h"
#include "Effector/Modes/CEEffectorOffsetMode.h"
#include "Effector/Types/CEEffectorBoxType.h"

#include "Ferreal/RuinView.h"
#include "NiagaraSystem.h"
#include "NiagaraMeshRendererProperties.h"
#include "FireflyMenu.h"
#include "MakingMesh.h"
#include "RuinPanelComponent.h"

namespace
{
	/** A pipe along a line, in the plane X = 0. */
	void Pipe(FMakingMesh& To, const TArray<FVector2D>& Line, bool bClosed, double Radius, double Thick)
	{
		const int32 Many = Line.Num(), Sides = 8;
		const auto Ring = [&](int32 I, int32 Side)
		{
			const FVector2D Before = bClosed || I > 0 ? Line[(I + Many - 1) % Many] : Line[I];
			const FVector2D After = bClosed || I + 1 < Many ? Line[(I + 1) % Many] : Line[I];
			const FVector2D Way = (After - Before).GetSafeNormal();
			const double Turn = UE_DOUBLE_TWO_PI * Side / Sides;
			const FVector2D Off = FVector2D(-Way.Y, Way.X) * FMath::Cos(Turn);
			const FVector2D At = Line[I] + Off * Radius;
			return FMakingCorner{ FVector(0.5 + Thick * FMath::Sin(Turn), At.X, At.Y), FVector(FMath::Sin(Turn), Off.X, Off.Y) };
		};
		for (int32 I = 0; I < Many - (bClosed ? 0 : 1); ++I)
		{
			const int32 Next = (I + 1) % Many;
			for (int32 Side = 0; Side < Sides; ++Side)
			{
				To.Quad(Ring(I, Side), Ring(I, Side + 1), Ring(Next, Side + 1), Ring(Next, Side));
			}
		}
	}
}

UStaticMesh* AMaking::Solidify(const FRuinOutline& Outline, float Bevel)
{
	FMakingMesh Made;
	if (Outline.Stroke > 0)
	{
		for (const FRuinOutline::FContour& Contour : Outline.Contours)
		{
			Pipe(Made, FFireflyHomes::Flat(Contour, 14), Contour.bClosed, Outline.Stroke / 2, 0.5);
		}
		return Made.Build(this);
	}
	TArray<TArray<FVector2D>> Rims;
	double Area = 0;
	for (const FRuinOutline::FContour& Contour : Outline.Contours)
	{
		TArray<FVector2D> Line = FFireflyHomes::Flat(Contour, 10);
		for (int32 I = Line.Num() - 1; I > 0; --I) { if (Line[I].Equals(Line[I - 1], 1e-6)) { Line.RemoveAt(I); } }
		if (Line.Num() < 3) { continue; }
		for (int32 I = 0; I < Line.Num(); ++I) { Area += FVector2D::CrossProduct(Line[I], Line[(I + 1) % Line.Num()]) / 2; }
		Rims.Add(MoveTemp(Line));
	}
	const double Inward = Area > 0 ? 1 : -1;
	const double Slope = 0.9;
	TArray<FVector2d> Front;
	TArray<UE::Geometry::FIndex2i> Edges;
	for (const TArray<FVector2D>& Line : Rims)
	{
		const int32 Many = Line.Num(), First = Front.Num();
		const auto Out = [&](int32 I)
		{
			const FVector2D Way = (Line[(I + 1 + Many) % Many] - Line[(I + Many) % Many]).GetSafeNormal();
			return FVector2D(Way.Y, -Way.X) * Inward;
		};
		const auto Inset = [&](int32 I)
		{
			const FVector2D A = Out(I - 1), B = Out(I), Mid = (A + B).GetSafeNormal();
			return Line[I % Many] - Mid * Bevel / FMath::Max(0.6, FVector2D::DotProduct(Mid, B));
		};
		// Round where the curve is, sharp where it turns.
		const auto Facing = [&](int32 Corner, int32 Side)
		{
			const FVector2D Own = Out(Side), Other = Out(Corner == Side ? Side - 1 : Side + 1);
			return FVector2D::DotProduct(Own, Other) > 0.8 ? (Own + Other).GetSafeNormal() : Own;
		};
		for (int32 I = 0; I < Many; ++I)
		{
			const FVector2D A = Line[I], B = Line[(I + 1) % Many], C = Inset(I), D = Inset(I + 1), Na = Facing(I, I), Nb = Facing(I + 1, I);
			const auto Wall = [](const FVector2D& P, double X, const FVector2D& N, double Up) { return FMakingCorner{ FVector(X, P.X, P.Y), FVector(Up, N.X, N.Y) }; };
			Made.Quad(Wall(A, 0, Na, 0), Wall(B, 0, Nb, 0), Wall(B, Slope, Nb, 0), Wall(A, Slope, Na, 0));
			Made.Quad(Wall(A, Slope, Na, 0.8), Wall(B, Slope, Nb, 0.8), Wall(D, 1, Nb, 0.8), Wall(C, 1, Na, 0.8));
			Front.Add(C);
			Edges.Add({ First + I, First + (I + 1) % Many });
		}
	}
	UE::Geometry::FDelaunay2 Cut;
	Cut.bAutomaticallyFixEdgesToDuplicateVertices = true;
	Cut.Triangulate(TArrayView<const FVector2d>(Front), TArrayView<const UE::Geometry::FIndex2i>(Edges));
	TArray<UE::Geometry::FIndex3i> Faces;
	Cut.GetFilledTriangles(Faces, Edges, UE::Geometry::FDelaunay2::EFillMode::NonZeroWinding);
	for (const UE::Geometry::FIndex3i& Face : Faces)
	{
		const auto Corner = [&](int32 I) { return FMakingCorner{ FVector(1, Front[I].X, Front[I].Y), FVector(1, 0, 0) }; };
		Made.Tri(Corner(Face.A), Corner(Face.B), Corner(Face.C));
	}
	return Made.Build(this);
}

UStaticMesh* AMaking::Handles(const FRuinOutline& Outline, float Size)
{
	FMakingMesh Made;
	const auto Knob = [&](const FVector2D& At, double Radius, bool bSquare)
	{
		const int32 Sides = bSquare ? 4 : 12;
		for (int32 Side = 0; Side < Sides; ++Side)
		{
			const auto Rim = [&](int32 S, double X, double Share)
			{
				const double Turn = UE_DOUBLE_TWO_PI * (S + (bSquare ? 0.5 : 0)) / Sides;
				const FVector2D Way(FMath::Cos(Turn), FMath::Sin(Turn));
				return FMakingCorner{ FVector(X, At.X + Way.X * Radius * Share, At.Y + Way.Y * Radius * Share), FVector(Share > 0 ? 0.6 : 1, Way.X, Way.Y) };
			};
			Made.Quad(Rim(Side, 0, 1), Rim(Side + 1, 0, 1), Rim(Side + 1, 1, 1), Rim(Side, 1, 1));
			Made.Tri(Rim(Side, 1, 1), Rim(Side + 1, 1, 1), Rim(Side, 1.2, 0));
		}
	};
	for (const FRuinOutline::FContour& Contour : Outline.Contours)
	{
		for (int32 I = 0; I + 3 < Contour.Points.Num(); I += 3)
		{
			const FVector2D* P = &Contour.Points[I];
			Knob(P[0], Size, true);
			const bool bStraight = FMath::Abs(FVector2D::CrossProduct(P[1] - P[0], P[3] - P[0])) < 1e-4 * FVector2D::DistSquared(P[0], P[3]);
			if (!bStraight)
			{
				Knob(P[1], Size * 0.75, false);
				Knob(P[2], Size * 0.75, false);
				Pipe(Made, { P[0], P[1] }, false, Size * 0.14, 0.2);
				Pipe(Made, { P[3], P[2] }, false, Size * 0.14, 0.2);
			}
		}
	}
	return Made.Build(this);
}

FTransform AMaking::PlaceOf(const FRuinShape& Shape, float Deep, float Off) const
{
	URuinPanelComponent* Page = Menu->GetPanel();
	const FVector Zero = Page->PointInWorld(FVector2D::ZeroVector), Out = Page->GetForwardVector();
	const auto Way = [&](const FVector2D& V) { return Page->PointInWorld(V) - Zero; };
	return FTransform(FMatrix(Out * Deep, Way(Shape.X), Way(Shape.Y), Page->PointInWorld(Shape.At) + Out * Off));
}

const FRuinShape* AMaking::LetterOf(const FString& Id, int32 Nth) const
{
	for (const FRuinShape& Shape : Menu->GetHomes().Lit())
	{
		if (Shape.Kind == ERuinShape::Letter && Shape.Id == Id && Nth-- == 0) { return &Shape; }
	}
	return nullptr;
}

float AMaking::LiftOf(int32 LitShape) const
{
	const URuinPanelComponent* Page = Menu->GetPanel();
	return Menu->GetHomes().LiftOf(LitShape) * Page->Width / Page->PageSize.X;
}

void AMaking::Shapes(const TCHAR* Material, TFunctionRef<bool(const FRuinShape& Shape, FMakingPiece& Piece)> Each)
{
	const FFireflyHomes& Homes = Menu->GetHomes();
	TSet<FString> Shown;
	for (int32 I = 0; I < Homes.Lit().Num(); ++I)
	{
		const FRuinShape& Shape = Homes.Lit()[I];
		const FString Name = FString(Material) + Homes.LitNames()[I];
		FMakingPiece& Piece = Pieces.FindOrAdd(Name);
		if (!Piece.Body)
		{
			Piece.Look = Look(Material);
			Piece.Body = Put(TEXT("Cube"), Piece.Look, FVector::ZeroVector, FVector::OneVector);
		}
		if (!Each(Shape, Piece)) { continue; }
		if (Piece.Key != Shape.Key)
		{
			UStaticMesh*& Made = Solids.FindOrAdd(Shape.Key);
			if (!Made)
			{
				const bool bLetter = Shape.Kind == ERuinShape::Letter;
				Made = Solidify(Menu->GetPanel()->GetView()->GetOutline(Shape.Index), bLetter ? (Shape.X.Size() > 100 ? 0.011f : 0.006f) : 0.4f);
				Kept.Add(Made);
			}
			Piece.Key = Shape.Key;
			Piece.Body->SetStaticMesh(Made);
			Piece.Body->SetMaterial(0, Piece.Look);
		}
		Piece.Body->SetWorldTransform(PlaceOf(Shape, Piece.Deep, Piece.Off + LiftOf(I)));
		Piece.Body->SetVisibility(true);
		Shown.Add(Name);
	}
	for (auto& [Name, Piece] : Pieces)
	{
		if (Name.StartsWith(Material) && !Shown.Contains(Name)) { Piece.Body->SetVisibility(false); }
	}
}

void AMaking::NoShapes()
{
	for (auto& [Name, Piece] : Pieces) { Piece.Body->SetVisibility(false); }
}

void AMaking::Frame(const FString& Id, float Off, float Glow, const FLinearColor& Color, float Deep)
{
	TArray<UStaticMeshComponent*>& Sides = Frames.FindOrAdd(Id);
	if (Sides.IsEmpty())
	{
		UMaterialInstanceDynamic* With = Look(TEXT("M_Line"));
		for (int32 I = 0; I < 12; ++I)
		{
			Sides.Add(Put(TEXT("Cylinder"), With, FVector::ZeroVector, FVector(0.01f)));
			Sides[I]->SetCastShadow(false);
		}
	}
	UMaterialInstanceDynamic* With = Cast<UMaterialInstanceDynamic>(Sides[0]->GetMaterial(0));
	With->SetVectorParameterValue(TEXT("Color"), Color);
	With->SetScalarParameterValue(TEXT("Glow"), Glow);
	URuinPanelComponent* Page = Menu->GetPanel();
	FBox2D Where(ForceInit);
	const bool bThere = Glow > 0.001f && Page->GetView()->GetElementRect(Id, Where);
	const FVector2D Corners[] = { Where.Min, FVector2D(Where.Max.X, Where.Min.Y), Where.Max, FVector2D(Where.Min.X, Where.Max.Y) };
	const FVector Out = Page->GetForwardVector();
	const float Thick = Deep > 0 ? 0.2f : 0.36f;
	for (int32 I = 0; I < 12; ++I)
	{
		// Four around the page's side, four around the near one, and four between them.
		const bool bShown = bThere && (I < 4 || Deep > 0.1f);
		if (bShown)
		{
			const FVector From = Page->PointInWorld(Corners[I % 4]) + Out * Off, To = Page->PointInWorld(Corners[(I + 1) % 4]) + Out * Off, Way = Out * Deep;
			if (I < 4) { Strut(Sides[I], From, To, Thick); }
			else if (I < 8) { Strut(Sides[I], From + Way, To + Way, Thick); }
			else { Strut(Sides[I], From, From + Way, Thick); }
		}
		Sides[I]->SetVisibility(bShown);
	}
}

// A cloner that's hidden stops, and takes a while to start again, and one with nothing to draw keeps its last picture.
// So it goes on as it is, and the camera leaves it out.
static void Show(const FMakingString& String, bool bShown)
{
	UCEClonerComponent* Cloner = String.Cloner->GetClonerComponent();
	TArray<TWeakObjectPtr<UPrimitiveComponent>>& Unseen = Cloner->GetWorld()->GetFirstPlayerController()->HiddenPrimitiveComponents;
	if (bShown) { Unseen.Remove(Cloner); }
	else { Unseen.AddUnique(Cloner); }
}

void AMaking::Beads(bool bSeen)
{
	UWorld* World = GetWorld();
	const FFireflyHomes& Homes = Menu->GetHomes();
	const float Scale = (Menu->GetPanel()->PointInWorld(FVector2D(1, 0)) - Menu->GetPanel()->PointInWorld(FVector2D::ZeroVector)).Size();
	if (Effectors.IsEmpty())
	{
		// What a cloner's layout is made of: it would load in its own time, and a film has none.
		Kept.Add(LoadObject<UNiagaraSystem>(nullptr, TEXT("/ClonerEffector/Systems/NS_ClonerSampleSpline.NS_ClonerSampleSpline")));
	}
	// One for each element, that pushes nothing but the beads of its own letters, and all of them alike.
	for (int32 I = 0; I < Homes.Lit().Num(); ++I)
	{
		const FRuinShape& Shape = Homes.Lit()[I];
		if (Shape.Kind != ERuinShape::Letter) { continue; }
		TObjectPtr<ACEEffectorActor>& Effector = Effectors.FindOrAdd(Shape.Id);
		if (!Effector)
		{
			Effector = World->SpawnActor<ACEEffectorActor>(Menu->Find(Shape.Id), FRotator::ZeroRotator);
			UCEEffectorComponent* Push = Effector->GetEffectorComponent();
			Push->SetTypeName(TEXT("Box"));
			Push->SetModeName(TEXT("Offset"));
			if (UCEEffectorBoxType* Box = Cast<UCEEffectorBoxType>(Push->GetActiveType()))
			{
				Box->SetInnerExtent(FVector(200));
				Box->SetOuterExtent(FVector(210));
			}
			Push->SetMagnitude(1);
		}
		const FVector Out(LiftOf(I), 0, 0);
		UCEEffectorOffsetMode* Moves = Cast<UCEEffectorOffsetMode>(Effector->GetEffectorComponent()->GetActiveMode());
		if (Moves && !Moves->GetOffset().Equals(Out, 0.001)) { Moves->SetOffset(Out); }
		const FLinearColor Color(FMath::Pow(Shape.Color.R, 2.2f), FMath::Pow(Shape.Color.G, 2.2f), FMath::Pow(Shape.Color.B, 2.2f));
		if (!Effector->GetEffectorComponent()->GetColor().Equals(Color, 0.002f)) { Effector->GetEffectorComponent()->SetColor(Color); }
	}
	FlushAsyncLoading();
	TSet<FString> Shown;
	for (int32 I = 0; I < Homes.Lit().Num(); ++I)
	{
		const FRuinShape& Shape = Homes.Lit()[I];
		if (Shape.Kind != ERuinShape::Letter) { continue; }
		// Niagara can't sample a spline that's mirrored or much scaled: it's made at its size, and moves from there.
		FTransform Place = PlaceOf(Shape, Shape.X.Size() * Scale);
		Place.SetScale3D(Place.GetScale3D().GetAbs());
		FRuinOutline Outline;
		for (int32 Nth = 0; Nth < 4; ++Nth)
		{
			const FString Name = FString::Printf(TEXT("%s/%d"), *Homes.LitNames()[I], Nth);
			FMakingString* Has = Strings.Find(Name);
			if (!Has)
			{
				if (!Nth) { Outline = Menu->GetPanel()->GetView()->GetOutline(Shape.Index); }
				if (!Outline.Contours.IsValidIndex(Nth)) { break; }
				const TArray<FVector2D> Line = FFireflyHomes::Flat(Outline.Contours[Nth], 6);
				Has = &Strings.Add(Name);
				Has->Path = World->SpawnActor<AActor>();
				USplineComponent* Along = NewObject<USplineComponent>(Has->Path);
				Along->SetMobility(EComponentMobility::Movable);
				Has->Path->SetRootComponent(Along);
				Along->RegisterComponent();
				Has->From = Place;
				Along->ClearSplinePoints(false);
				for (const FVector2D& P : Line)
				{
					Along->AddSplinePoint(Place.TransformPosition(FVector(0, P.X, P.Y)), ESplineCoordinateSpace::Local, false);
					Along->SetSplinePointType(Along->GetNumberOfSplinePoints() - 1, ESplinePointType::Linear, false);
				}
				Along->SetClosedLoop(true, false);
				Along->UpdateSpline();
				const bool bBig = Shape.X.Size() > 100;
				Has->Count = FMath::Max(8, FMath::RoundToInt(Along->GetSplineLength() / (bBig ? 1.3f : 0.78f)));
				Has->Cloner = World->SpawnActor<ACEClonerActor>();
				AStaticMeshActor* Bead = World->SpawnActor<AStaticMeshActor>();
				Bead->SetMobility(EComponentMobility::Movable);
				Bead->GetStaticMeshComponent()->SetStaticMesh(LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Sphere.Sphere")));
				Bead->GetStaticMeshComponent()->SetMaterial(0, LoadObject<UMaterialInterface>(nullptr, TEXT("/Game/Making/M_Bead.M_Bead")));
				Bead->SetActorScale3D(FVector(bBig ? 0.0165f : 0.0098f));
				Bead->AttachToActor(Has->Cloner, FAttachmentTransformRules::KeepRelativeTransform);
				Has->Cloner->GetClonerComponent()->SetLayoutName(TEXT("Spline"));
			}
			UCEClonerComponent* Cloner = Has->Cloner->GetClonerComponent();
			if (!Has->bSet)
			{
				// Its layout loads in its own time.
				if (UCEClonerSplineLayout* Layout = Cloner->GetActiveLayout<UCEClonerSplineLayout>())
				{
					Layout->SetSplineActor(Has->Path);
					Layout->SetCount(Has->Count);
					if (UCEClonerEffectorExtension* Links = Cloner->GetExtension<UCEClonerEffectorExtension>(); Links) { Links->LinkEffector(Effectors[Shape.Id]); }
					Has->bSet = true;
				}
			}
			if (Has->bSet && !Cloner->IsActive()) { Cloner->Activate(true); }
			UNiagaraMeshRendererProperties* Draws = Has->bSet ? Cloner->GetActiveLayout()->GetMeshRenderer() : nullptr;
			UStaticMesh* Ball = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/BasicShapes/Sphere.Sphere"));
			if (Draws && (Draws->Meshes.IsEmpty() || Draws->Meshes[0].Mesh != Ball))
			{
				// A cloner makes one mesh of all that's attached to it, which only happens in the editor. Here it's given one.
				FNiagaraMeshRendererMeshProperties Bead;
				Bead.Mesh = Ball;
				Bead.Scale = FVector(Shape.X.Size() > 100 ? 0.0126 : 0.0075);
				Draws->Meshes = { Bead };
				UClass* Arrays = FindObject<UClass>(nullptr, TEXT("/Script/Niagara.NiagaraDataInterfaceArrayMesh"));
				struct { UNiagaraComponent* On; FName Named; TArray<FNiagaraMeshRendererMeshPropertiesBase> Meshes; } Given{ Cloner, TEXT("MeshArray"), { Bead } };
				Arrays->GetDefaultObject()->ProcessEvent(Arrays->FindFunctionByName(TEXT("SetNiagaraArrayMesh")), &Given);
				Draws->bOverrideMaterials = true;
				FNiagaraMeshMaterialOverride With;
				With.ExplicitMat = LoadObject<UMaterialInterface>(nullptr, TEXT("/Game/Making/M_Bead.M_Bead"));
				Draws->OverrideMaterials = { With };
				Cloner->ReinitializeSystem();
			}
			const FLinearColor Color = FLinearColor(FMath::Pow(Shape.Color.R, 2.2f), FMath::Pow(Shape.Color.G, 2.2f), FMath::Pow(Shape.Color.B, 2.2f));
			if (!Cloner->GetColor().Equals(Color, 0.002f)) { Cloner->SetColor(Color); }
			const FTransform Moved = Has->From.Inverse() * Place;
			if (!Has->Path->GetActorTransform().Equals(Moved, 0.0005)) { Has->Path->SetActorTransform(Moved); }
			Show(*Has, bSeen);
			Shown.Add(Name);
		}
	}
	for (auto& [Name, Has] : Strings) { if (!Shown.Contains(Name)) { Show(Has, false); } }
}

void AMaking::NoBeads()
{
	for (auto& [Name, Has] : Strings) { Show(Has, false); }
}

void AMaking::Flowers()
{
	UInstancedStaticMeshComponent* Made = NewObject<UInstancedStaticMeshComponent>(this);
	Made->SetStaticMesh(FlowerMesh());
	Made->SetMaterial(0, Look(TEXT("M_Flowers")));
	Made->SetCollisionEnabled(ECollisionEnabled::NoCollision);
	Made->SetNumCustomDataFloats(6);
	Made->SetupAttachment(RootComponent);
	// The page on its back in the meadow, its top away from the camera.
	Made->SetRelativeTransform(FTransform(FRotator(90, 0, 0), FVector(-120, 0, 6)));
	Made->RegisterComponent();
	const FFireflyHomes& Homes = Menu->GetHomes();
	const float Scale = 1000.f / 1280;
	FRandomStream Dice(5);
	TArray<FTransform> Places;
	for (int32 I = 0; I < Homes.Lit().Num(); ++I)
	{
		const FRuinShape& Shape = Homes.Lit()[I];
		if (Shape.Kind != ERuinShape::Letter) { continue; }
		const FFireflyPerches& Has = Homes.PerchesOf(I);
		// Small letters are of small flowers, and more of them.
		const bool bSmall = Shape.X.Size() < 100;
		const float Area = Has.Area * FMath::Abs(FVector2D::CrossProduct(Shape.X, Shape.Y)) * Scale * Scale;
		const int32 Many = FMath::Min(Has.Points.Num(), FMath::RoundToInt(Area / (bSmall ? 2.8f : 5.f)));
		for (int32 P = 0; P < Many; ++P)
		{
			const FVector2D At = Shape.OnPage(FVector2D(Has.Points[P]));
			Places.Add(FTransform(FQuat::Identity, FVector(0, (640 - At.X) * Scale, (360 - At.Y) * Scale), FVector(1, 1, 1) * (bSmall ? 0.74 : 1)));
			Stalks.Add(Homes.LitNames()[I]);
			Roots.Add(At);
		}
	}
	Made->AddInstances(Places, false);
	for (int32 I = 0; I < Places.Num(); ++I) { Made->SetCustomDataValue(I, 4, Dice.FRand()); }
	Risen.SetNumZeroed(Places.Num());
	Beds = MoveTemp(Places);
	Grids.Add(Made);
	UE_LOG(LogTemp, Display, TEXT("Making: %d flowers"), Beds.Num());
}

void AMaking::Bloom(double From, double Until)
{
	const FFireflyHomes& Homes = Menu->GetHomes();
	TMap<FString, FLinearColor> Colors;
	TMap<FString, float> Lifts;
	for (int32 I = 0; I < Homes.Lit().Num(); ++I)
	{
		Colors.Add(Homes.LitNames()[I], Homes.Lit()[I].Color);
		Lifts.Add(Homes.LitNames()[I], Homes.LiftOf(I));
	}
	UInstancedStaticMeshComponent* Field = Grids.Last();
	for (int32 I = 0; I < Stalks.Num(); ++I)
	{
		const FLinearColor* Color = Colors.Find(Stalks[I]);
		// They come up from the left to the right, as it's read.
		const double Late = FMath::Lerp(From, Until, FMath::Clamp(Roots[I].X / 1280 * 0.75 + Roots[I].Y / 720 * 0.25, 0., 1.));
		const float Lit = Color ? Ease(Late, Late + 1.1) : 0;
		const float Has[] = { Color ? Color->R : 0, Color ? Color->G : 0, Color ? Color->B : 0, Lit };
		for (int32 Value = 0; Value < 4; ++Value) { Field->SetCustomDataValue(I, Value, Has[Value]); }
		// A button's --lift is how much taller its flowers grow, and they're bigger for it.
		const float Lift = Lifts.FindRef(Stalks[I]) * 0.45f;
		if (FMath::Abs(Lift - Risen[I]) > 0.01f)
		{
			Risen[I] = Lift;
			FTransform Taller = Beds[I];
			Taller.SetScale3D(Beds[I].GetScale3D() * (1 + Lift / 110));
			Field->UpdateInstanceTransform(I, Taller, false, false, true);
			Field->SetCustomDataValue(I, 5, Lift);
		}
	}
	Field->MarkRenderInstancesDirty();
}
