// Meshes made while the film runs: triangles in, a static mesh out.

#pragma once

#include "Engine/StaticMesh.h"
#include "MeshDescription.h"
#include "StaticMeshAttributes.h"

struct FMakingCorner
{
	FVector At, Normal;
	FVector2D Uv0 = FVector2D::ZeroVector, Uv1 = FVector2D::ZeroVector, Uv2 = FVector2D::ZeroVector;
};

/** A mesh from triangles, each turned so that its front is where its corners' normals point. */
struct FMakingMesh
{
	FMeshDescription Made;
	FStaticMeshAttributes Has{ Made };
	FPolygonGroupID Group;

	FMakingMesh()
	{
		Has.Register();
		Has.GetVertexInstanceUVs().SetNumChannels(3);
		Group = Made.CreatePolygonGroup();
		Has.GetPolygonGroupMaterialSlotNames()[Group] = TEXT("All");
	}
	FVertexInstanceID Add(const FMakingCorner& Corner)
	{
		const FVertexID Vertex = Made.CreateVertex();
		Has.GetVertexPositions()[Vertex] = FVector3f(Corner.At);
		const FVertexInstanceID Instance = Made.CreateVertexInstance(Vertex);
		Has.GetVertexInstanceNormals()[Instance] = FVector3f(Corner.Normal.GetSafeNormal());
		const TVertexInstanceAttributesRef<FVector2f> Uv = Has.GetVertexInstanceUVs();
		Uv.Set(Instance, 0, FVector2f(Corner.Uv0));
		Uv.Set(Instance, 1, FVector2f(Corner.Uv1));
		Uv.Set(Instance, 2, FVector2f(Corner.Uv2));
		return Instance;
	}
	void Tri(const FMakingCorner& A, const FMakingCorner& B, const FMakingCorner& C)
	{
		const bool bFront = FVector::DotProduct(FVector::CrossProduct(B.At - C.At, A.At - C.At), A.Normal + B.Normal + C.Normal) >= 0;
		const FVertexInstanceID a = Add(A), b = Add(B), c = Add(C);
		bFront ? Made.CreateTriangle(Group, { a, b, c }) : Made.CreateTriangle(Group, { a, c, b });
	}
	void Quad(const FMakingCorner& A, const FMakingCorner& B, const FMakingCorner& C, const FMakingCorner& D)
	{
		Tri(A, B, C);
		Tri(A, C, D);
	}
	UStaticMesh* Build(UObject* Owner)
	{
		UStaticMesh* Mesh = NewObject<UStaticMesh>(Owner);
		Mesh->GetStaticMaterials().Add(FStaticMaterial(nullptr, TEXT("All")));
		UStaticMesh::FBuildMeshDescriptionsParams Params;
		Params.bFastBuild = true;
		Params.bBuildSimpleCollision = false;
		Mesh->BuildFromMeshDescriptions({ &Made }, Params);
		return Mesh;
	}
};
