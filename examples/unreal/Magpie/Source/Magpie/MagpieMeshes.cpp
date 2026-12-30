#include "MagpieMeshes.h"

#include "Hash/CityHash.h"
#include "MagpieSlab.h"
#include "Mesh.h"
#include "Ferreal/RuinView.h"

// A box whose vertices know which corner they're of, which way they are from its middle, and where they are on the bevel. The
// material puts them where a corner of any radius has them, so one mesh is every rounded box there is.
static void MakeSlab(UStaticMesh* Into)
{
	using namespace MagpieSlab;
	FMakingMesh Mesh;
	const auto Corner = [](int32 Ring, int32 Point)
	{
		const int32 Quarter = (Point / (Turns + 1)) % 4, Step = Point % (Turns + 1);
		const double Turn = UE_DOUBLE_HALF_PI * (Quarter + (double)Step / Turns);
		const FVector2D Way(FMath::Cos(Turn), FMath::Sin(Turn));
		const FVector2D Sign(Quarter == 0 || Quarter == 3 ? 1 : -1, Quarter < 2 ? 1 : -1);
		const double Up = Ring < 0 ? 0 : UE_DOUBLE_HALF_PI * Ring / Steps;
		const double Inset = 1 - FMath::Cos(Up), Out = Ring < 0 ? -1 : FMath::Sin(Up);
		const FVector2D At = Sign * 0.4 + Way * (0.1 - 0.05 * Inset);
		FMakingCorner Made{ FVector(Ring < 0 ? 0 : 0.95 + 0.05 * Out, At.X, At.Y), FVector(FMath::Sin(Up), Way.X * FMath::Cos(Up), Way.Y * FMath::Cos(Up)) };
		Made.Uv0 = Sign; Made.Uv1 = Way; Made.Uv2 = FVector2D(Out, Inset);
		return Made;
	};
	const int32 Around = 4 * (Turns + 1);
	for (int32 Ring = -1; Ring < Steps; ++Ring)
	{
		for (int32 I = 0; I < Around; ++I) { Mesh.Quad(Corner(Ring, I), Corner(Ring, (I + 1) % Around), Corner(Ring + 1, (I + 1) % Around), Corner(Ring + 1, I)); }
	}
	FMakingCorner Middle{ FVector(1, 0, 0), FVector(1, 0, 0) };
	Middle.Uv2 = FVector2D(1, 1);
	FMakingCorner Behind{ FVector(0, 0, 0), FVector(-1, 0, 0) };
	Behind.Uv2 = FVector2D(-2, 0);
	for (int32 I = 0; I < Around; ++I)
	{
		FMakingCorner A = Corner(Steps, I), B = Corner(Steps, (I + 1) % Around);
		A.Normal = B.Normal = FVector(1, 0, 0);
		Mesh.Tri(Middle, A, B);
		// And the back, for what turns over.
		for (FMakingCorner* Each : { &A, &B })
		{
			Each->At.X = 0;
			Each->Normal = FVector(-1, 0, 0);
			Each->Uv2 = FVector2D(-2, 0);
		}
		Mesh.Tri(Behind, A, B);
	}
	Mesh.Build(Into);
}

UStaticMesh* UMagpieMeshes::Slab()
{
	// No outline has the key 0.
	if (UStaticMesh* Has = Find(0)) { return Has; }
	if (!Making.ContainsByPredicate([](const FMaking& Each) { return Each.Key == 0; })) { Start(0, nullptr, [](UStaticMesh* Into) { MakeSlab(Into); }); }
	return nullptr;
}

UStaticMesh* UMagpieMeshes::Find(uint64 Key)
{
	if (Taken != GFrameCounter) { Take(); }
	const TObjectPtr<UStaticMesh>* Has = Cut.Find(Key);
	return Has ? Has->Get() : nullptr;
}

const FMagpieSteps* UMagpieMeshes::StepsOf(uint64 Key) const
{
	const TSharedPtr<FMagpieSteps>* Has = Steps.Find(Key);
	return Has ? Has->Get() : nullptr;
}

uint64 UMagpieMeshes::KeyOf(const FRuinOutline& Outline, double Bevel)
{
	uint64 Key = CityHash64WithSeed(reinterpret_cast<const char*>(&Bevel), sizeof(Bevel), Outline.bEvenOdd ? 2 : 1);
	Key = CityHash64WithSeed(reinterpret_cast<const char*>(&Outline.Stroke), sizeof(float), Key);
	for (const FRuinContour& Each : Outline.Contours) { Key = CityHash64WithSeed(reinterpret_cast<const char*>(Each.Points.GetData()), Each.Points.Num() * sizeof(FVector2D), Key); }
	return Key ? Key : 1;
}

void UMagpieMeshes::Make(uint64 Key, const FRuinOutline& Outline, double Bevel)
{
	if (Cut.Contains(Key) || Making.ContainsByPredicate([&](const FMaking& Each) { return Each.Key == Key; })) { return; }
	TSharedPtr<FMagpieSteps> Of = MakeShared<FMagpieSteps>();
	Of->Outline = Outline;
	Start(Key, Of, [Of, Bevel](UStaticMesh* Into)
	{
		// Ruin's part, the same in every engine: from curves to triangles.
		Of->Solid = URuinViewBase::MakeSolid(Of->Outline, (float)Bevel);
		const FRuinSolid& S = Of->Solid;
		TSet<TPair<int32, int32>> Edges;
		FMakingMesh Mesh;
		for (int32 I = 0; I + 2 < S.Triangles.Num(); I += 3)
		{
			const int32 T[] = { S.Triangles[I], S.Triangles[I + 1], S.Triangles[I + 2] };
			const auto At = [&](int32 K) { return FMakingCorner{ S.Places[K], S.Normals[K] }; };
			Mesh.Tri(At(T[0]), At(T[1]), At(T[2]));
			if (S.Places[T[0]].X < 1 || S.Places[T[1]].X < 1 || S.Places[T[2]].X < 1) { continue; }
			for (int32 K = 0; K < 3; ++K) { Edges.Add({ FMath::Min(T[K], T[(K + 1) % 3]), FMath::Max(T[K], T[(K + 1) % 3]) }); }
		}
		Of->Front = Edges.Array();
		Mesh.Build(Into);
	});
}

void UMagpieMeshes::Start(uint64 Key, TSharedPtr<FMagpieSteps> Of, TUniqueFunction<void(UStaticMesh*)> Fill)
{
	++Made;
	FMaking& New = Making.AddDefaulted_GetRef();
	New.Key = Key;
	New.Steps = Of;
	New.Mesh.Reset(FMakingMesh::Empty(this));
	New.Work = UE::Tasks::Launch(UE_SOURCE_LOCATION, [Fill = MoveTemp(Fill), Mesh = New.Mesh.Get()]() mutable { Fill(Mesh); }, UE::Tasks::ETaskPriority::BackgroundHigh);
}

void UMagpieMeshes::Take()
{
	Taken = GFrameCounter;
	for (int32 I = Making.Num() - 1; I >= 0; --I)
	{
		if (!Making[I].Work.IsCompleted()) { continue; }
		Cut.Add(Making[I].Key, Making[I].Mesh.Get());
		Steps.Add(Making[I].Key, Making[I].Steps);
		Making.RemoveAt(I);
	}
}

void UMagpieMeshes::Deinitialize()
{
	// A worker still has its mesh.
	for (FMaking& Each : Making) { Each.Work.Wait(); }
	Making.Reset();
	Super::Deinitialize();
}
