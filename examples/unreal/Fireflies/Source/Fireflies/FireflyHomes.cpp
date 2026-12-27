#include "FireflyHomes.h"

#include "Engine/Texture2D.h"
#include "TextureResource.h"

namespace
{
	UTexture2D* Numbers(int32 Width, int32 Height)
	{
		UTexture2D* Made = UTexture2D::CreateTransient(Width, Height, PF_A32B32G32R32F);
		Made->Filter = TF_Nearest;
		Made->SRGB = false;
		Made->AddressX = Made->AddressY = TA_Clamp;
		Made->UpdateResource();
		return Made;
	}

	void Write(UTexture2D* To, TArray<FVector4f>&& What)
	{
		const int32 Width = To->GetSizeX(), Height = To->GetSizeY();
		FUpdateTextureRegion2D* Region = new FUpdateTextureRegion2D(0, 0, 0, 0, Width, Height);
		TArray<FVector4f>* Kept = new TArray<FVector4f>(MoveTemp(What));
		To->UpdateTextureRegions(0, 1, Region, Width * sizeof(FVector4f), sizeof(FVector4f), reinterpret_cast<uint8*>(Kept->GetData()),
			[Kept](uint8*, const FUpdateTextureRegion2D* Done) { delete Done; delete Kept; });
	}

	/** How many times the lines go around a point: inside is anything but none. */
	int32 Winding(TConstArrayView<TArray<FVector2D>> Lines, const FVector2D& P)
	{
		int32 Around = 0;
		for (const TArray<FVector2D>& Line : Lines)
		{
			for (int32 I = 0; I < Line.Num(); ++I)
			{
				const FVector2D& A = Line[I];
				const FVector2D& B = Line[(I + 1) % Line.Num()];
				if ((A.Y <= P.Y) == (B.Y <= P.Y)) { continue; }
				const double X = A.X + (P.Y - A.Y) / (B.Y - A.Y) * (B.X - A.X);
				if (X > P.X) { Around += B.Y > A.Y ? 1 : -1; }
			}
		}
		return Around;
	}
}

FFireflyHomes::FFireflyHomes()
{
	Of.SetNum(Many);
	Order.SetNum(Many);
	for (int32 I = 0; I < Many; ++I) { Order[I] = I; }
	for (int32 I = Many - 1; I > 0; --I) { Order.Swap(I, Dice.RandRange(0, I)); }
	Homes.Reset(Numbers(Side, Side));
	Shapes.Reset(Numbers(4, MostShapes));
}

TArray<FVector2D> FFireflyHomes::Flat(const FRuinOutline::FContour& Contour, int32 Steps)
{
	TArray<FVector2D> Line;
	if (Contour.Points.Num()) { Line.Add(Contour.Points[0]); }
	for (int32 I = 0; I + 3 < Contour.Points.Num(); I += 3)
	{
		const FVector2D* P = &Contour.Points[I];
		const bool bStraight = FMath::Abs(FVector2D::CrossProduct(P[1] - P[0], P[3] - P[0])) + FMath::Abs(FVector2D::CrossProduct(P[2] - P[0], P[3] - P[0])) < 1e-6 * FVector2D::DistSquared(P[0], P[3]);
		for (int32 Step = bStraight ? Steps : 1; Step <= Steps; ++Step)
		{
			const double T = (double)Step / Steps, S = 1 - T;
			Line.Add(P[0] * (S * S * S) + P[1] * (3 * S * S * T) + P[2] * (3 * S * T * T) + P[3] * (T * T * T));
		}
	}
	if (Contour.bClosed && Line.Num() > 1 && Line[0].Equals(Line.Last(), 1e-9)) { Line.Pop(); }
	return Line;
}

FFireflyPerches FFireflyHomes::PerchesOf(const FRuinOutline& Outline)
{
	const int32 Most = 1500;
	FFireflyPerches Made;
	TArray<TArray<FVector2D>> Lines;
	FBox2D Around(ForceInit);
	double Long = 0, Area = 0;
	for (const FRuinOutline::FContour& Contour : Outline.Contours)
	{
		TArray<FVector2D> Line = Flat(Contour);
		if (Line.Num() < 2) { continue; }
		const int32 Sides = Line.Num() - (Contour.bClosed ? 0 : 1);
		for (int32 I = 0; I < Sides; ++I)
		{
			const FVector2D& A = Line[I];
			const FVector2D& B = Line[(I + 1) % Line.Num()];
			Long += FVector2D::Distance(A, B);
			Area += FVector2D::CrossProduct(A, B) / 2;
		}
		for (const FVector2D& P : Line) { Around += P; }
		Lines.Add(MoveTemp(Line));
	}
	if (Lines.IsEmpty() || Long <= 0) { return Made; }

	// Along the line itself: all there is for one that's stroked, and what keeps a filled one's edge sharp.
	const auto Along = [&](int32 Count, double Thick)
	{
		for (int32 I = 0; I < Count; ++I)
		{
			double At = FMath::Frac(0.5 + I * 0.6180339887498949) * Long;
			const double Side = (FMath::Frac(0.5 + I * 0.7548776662466927) - 0.5) * Thick;
			for (int32 L = 0; L < Lines.Num() && At >= 0; ++L)
			{
				const TArray<FVector2D>& Line = Lines[L];
				const int32 Sides = Line.Num() - (Outline.Stroke > 0 && !Outline.Contours[FMath::Min(L, Outline.Contours.Num() - 1)].bClosed ? 1 : 0);
				for (int32 J = 0; J < Sides; ++J)
				{
					const FVector2D A = Line[J], B = Line[(J + 1) % Line.Num()];
					const double Each = FVector2D::Distance(A, B);
					if (At < Each)
					{
						const FVector2D Way = (B - A) / Each;
						Made.Points.Add(FVector2f(A + Way * At + FVector2D(-Way.Y, Way.X) * Side));
						At = -1;
						break;
					}
					At -= Each;
				}
			}
		}
	};
	if (Outline.Stroke > 0)
	{
		Made.Area = Long * Outline.Stroke;
		Along(Most, Outline.Stroke);
		return Made;
	}
	Made.Area = FMath::Abs(Area);
	TArray<FVector2f> Inside;
	const FVector2D Size = Around.GetSize();
	for (int32 Try = 0; Try < Most * 12 && Inside.Num() < Most * 2 / 3; ++Try)
	{
		// The same steps for every shape: a bar that grows keeps everyone's place along it.
		const FVector2D P = Around.Min + Size * FVector2D(FMath::Frac(0.5 + Try * 0.7548776662466927), FMath::Frac(0.5 + Try * 0.5698402909980532));
		if (Winding(Lines, P) != 0) { Inside.Add(FVector2f(P)); }
	}
	Along(FMath::Max(1, Inside.Num() / 2), 0);
	// Two inside, one on the edge.
	TArray<FVector2f> Edge = MoveTemp(Made.Points);
	Made.Points.Reset();
	for (int32 I = 0; I < Inside.Num() || I < Edge.Num() * 2; ++I)
	{
		if (I < Inside.Num()) { Made.Points.Add(Inside[I]); }
		if (I % 2 && I / 2 < Edge.Num()) { Made.Points.Add(Edge[I / 2]); }
	}
	if (Made.Points.IsEmpty()) { Made.Points.Add(FVector2f(Around.GetCenter())); }
	return Made;
}

void FFireflyHomes::Follow(URuinViewBase& Page, float DeltaTime)
{
	TArray<FString> Was = MoveTemp(Names);
	Now.Reset();
	Names.Reset();
	Lifts.Reset();
	Perches.Reset();
	TArray<float> Room;
	TMap<FString, int32> Nth;
	TMap<FString, float> Lift;
	for (const FRuinShape& Shape : Page.GetShapes())
	{
		if (Now.Num() == MostShapes) { break; }
		// Black is where no firefly goes.
		const float Bright = FMath::Max3(Shape.Color.R, Shape.Color.G, Shape.Color.B) * Shape.Color.A;
		if (Bright < 0.1f) { continue; }
		TUniquePtr<FFireflyPerches>& Has = Known.FindOrAdd(Shape.Key);
		if (!Has) { Has = MakeUnique<FFireflyPerches>(PerchesOf(Page.GetOutline(Shape.Index))); }
		const float Area = Has->Area * FMath::Abs(FVector2D::CrossProduct(Shape.X, Shape.Y));
		if (Area < 0.5f || Has->Points.IsEmpty()) { continue; }
		// The third letter of the button `begin` is the same one after its style has changed.
		const FString Whose = FString::Printf(TEXT("%s %s %d"), *Shape.Id, *Shape.Element, (int32)Shape.Kind);
		Names.Add(FString::Printf(TEXT("%s %d"), *Whose, Nth.FindOrAdd(Whose)++));
		Now.Add(Shape);
		float* Out = Lift.Find(Shape.Id);
		if (!Out)
		{
			const TArray<float> Says = Page.CustomValue(Shape.Id, TEXT("--lift"));
			Out = &Lift.Add(Shape.Id, Says.IsEmpty() ? 0 : Says[0]);
		}
		Lifts.Add(*Out);
		Perches.Add(Has.Get());
		Room.Add(FMath::Pow(Area, 0.92f) * Bright);
	}

	if (Names != Was)
	{
		// Who lives on a shape that's still there stays with it.
		TMap<FString, int32> Where;
		for (int32 I = 0; I < Names.Num(); ++I) { Where.Add(Names[I], I); }
		TArray<int32> To;
		for (const FString& Name : Was) { const int32* At = Where.Find(Name); To.Add(At ? *At : -1); }
		for (FHome& Home : Of) { Home.Shape = To.IsValidIndex(Home.Shape) ? To[Home.Shape] : -1; }
	}
	Share(Room);

	// Now and then two of them trade places, so there's always someone on the way.
	for (int32 Trades = FMath::CeilToInt(Many * DeltaTime / 60); Trades > 0; --Trades)
	{
		Of.Swap(Dice.RandRange(0, Many - 1), Dice.RandRange(0, Many - 1));
	}

	TArray<FVector4f> Lives, Rows;
	Lives.SetNumUninitialized(Many);
	for (int32 I = 0; I < Many; ++I)
	{
		const FHome& Home = Of[I];
		if (Home.Shape < 0) { Lives[I] = FVector4f(0, 0, 0, 0); continue; }
		const TArray<FVector2f>& Points = Perches[Home.Shape]->Points;
		const FVector2f P = Points[Home.Perch % Points.Num()];
		Lives[I] = FVector4f(P.X, P.Y, Home.Shape, 1);
	}
	Rows.SetNumZeroed(4 * MostShapes);
	const FVector2f Page01(1.f / 1280, 1.f / 720);
	for (int32 I = 0; I < Now.Num(); ++I)
	{
		const FRuinShape& Shape = Now[I];
		Rows[I * 4] = FVector4f(Shape.X.X * Page01.X, Shape.X.Y * Page01.Y, Shape.Y.X * Page01.X, Shape.Y.Y * Page01.Y);
		Rows[I * 4 + 1] = FVector4f(Shape.At.X * Page01.X, Shape.At.Y * Page01.Y, Lifts[I] * Page01.Y, 0);
		Rows[I * 4 + 2] = FVector4f(Shape.Color.R, Shape.Color.G, Shape.Color.B, Shape.Color.A);
	}
	Write(Homes.Get(), MoveTemp(Lives));
	Write(Shapes.Get(), MoveTemp(Rows));

	if (Known.Num() > 2000)
	{
		// Outlines of a bar at every width it had: only those in use are worth keeping.
		TSet<uint32> Used;
		for (const FRuinShape& Shape : Now) { Used.Add(Shape.Key); }
		for (auto It = Known.CreateIterator(); It; ++It) { if (!Used.Contains(It.Key())) { It.RemoveCurrent(); } }
	}
}

void FFireflyHomes::Share(TConstArrayView<float> Room)
{
	float Total = 0;
	for (const float Each : Room) { Total += Each; }
	TArray<int32> Should;
	int32 Left = Many;
	float So = 0;
	for (const float Each : Room)
	{
		So += Each;
		const int32 Count = FMath::Max(0, Left - FMath::RoundToInt(Many * (1 - So / Total)));
		Should.Add(Count);
		Left -= Count;
	}
	if (Should == Wanted && !Of.ContainsByPredicate([](const FHome& Home) { return Home.Shape < 0; })) { return; }
	Wanted = Should;
	TArray<int32> Free, Has;
	Has.SetNumZeroed(Room.Num());
	for (const int32 I : Order)
	{
		FHome& Home = Of[I];
		if (Home.Shape >= 0 && Has[Home.Shape] < Should[Home.Shape]) { ++Has[Home.Shape]; }
		else { Home.Shape = -1; Free.Add(I); }
	}
	int32 Next = 0;
	// A little for each in turn, so that everywhere fills from everywhere.
	for (bool bMore = true; bMore && Next < Free.Num();)
	{
		bMore = false;
		for (int32 S = 0; S < Should.Num() && Next < Free.Num(); ++S)
		{
			if (Has[S] >= Should[S]) { continue; }
			Of[Free[Next++]] = { S, Has[S]++ };
			bMore = true;
		}
	}
}

int32 FFireflyHomes::ShapeOf(int32 Firefly, FVector2D& OnPage) const
{
	const FHome& Home = Of[Firefly];
	if (!Now.IsValidIndex(Home.Shape)) { return -1; }
	const TArray<FVector2f>& Points = Perches[Home.Shape]->Points;
	OnPage = Now[Home.Shape].OnPage(FVector2D(Points[Home.Perch % Points.Num()]));
	return Home.Shape;
}
