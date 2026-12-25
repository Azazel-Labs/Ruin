#include "RuinPanelComponent.h"

#include "DynamicMeshBuilder.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Materials/Material.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Materials/MaterialRenderProxy.h"
#include "Misc/Paths.h"
#include "PrimitiveSceneProxy.h"
#include "PrimitiveViewRelevance.h"
#include "SceneManagement.h"
#include "UObject/ConstructorHelpers.h"

#include "Ferreal/RuinView.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinPanel, Log, All);

namespace
{
	/** A panel's shape for the render thread: a strip along its curve. */
	class FRuinPanelProxy final : public FPrimitiveSceneProxy
	{
	public:
		FRuinPanelProxy(const URuinPanelComponent* Panel, const UMaterialInterface* Material, TArray<FDynamicMeshVertex>&& InVertices)
			: FPrimitiveSceneProxy(Panel)
			, Vertices(MoveTemp(InVertices))
			, Render(Material->GetRenderProxy())
			, Relevance(Material->GetRelevance_Concurrent(GetScene().GetShaderPlatform()))
		{
			for (uint32 At = 0; At + 3 < (uint32)Vertices.Num(); At += 2)
			{
				Indices.Append({ At, At + 1, At + 2, At + 2, At + 1, At + 3 });
			}
		}

		virtual SIZE_T GetTypeHash() const override
		{
			static size_t Unique;
			return reinterpret_cast<size_t>(&Unique);
		}

		virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& Family, uint32 Visible,
			FMeshElementCollector& Collector) const override
		{
			for (int32 V = 0; V < Views.Num(); ++V)
			{
				if (Visible & (1 << V))
				{
					FDynamicMeshBuilder Mesh(Views[V]->GetFeatureLevel());
					Mesh.AddVertices(Vertices);
					Mesh.AddTriangles(Indices);
					Mesh.GetMesh(GetLocalToWorld(), Render, SDPG_World, true, false, V, Collector);
				}
			}
		}

		virtual FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override
		{
			FPrimitiveViewRelevance Result;
			Result.bDrawRelevance = IsShown(View);
			Result.bDynamicRelevance = true;
			Result.bShadowRelevance = false;
			Result.bRenderInMainPass = ShouldRenderInMainPass();
			Result.bRenderCustomDepth = ShouldRenderCustomDepth();
			Result.bUsesLightingChannels = GetLightingChannelMask() != GetDefaultLightingChannelMask();
			Relevance.SetPrimitiveViewRelevance(Result);
			return Result;
		}

		virtual uint32 GetMemoryFootprint() const override
		{
			return sizeof(*this) + GetAllocatedSize() + Vertices.GetAllocatedSize() + Indices.GetAllocatedSize();
		}

	private:
		TArray<FDynamicMeshVertex> Vertices;
		TArray<uint32> Indices;
		const FMaterialRenderProxy* Render;
		FMaterialRelevance Relevance;
	};
}

URuinPanelComponent::URuinPanelComponent(const FObjectInitializer& ObjectInitializer)
	: Super(ObjectInitializer)
{
	static ConstructorHelpers::FObjectFinder<UMaterialInterface> Hologram(TEXT("/RuinUnreal/M_RuinHologram.M_RuinHologram"));
	Material = Hologram.Object;
	PrimaryComponentTick.bCanEverTick = true;
	// What the game sets this frame is on the page this frame.
	PrimaryComponentTick.TickGroup = TG_PostPhysics;
	CastShadow = false;
	bReceivesDecals = false;
	bAffectDynamicIndirectLighting = false;
	bAffectDistanceFieldLighting = false;
	SetCollisionEnabled(ECollisionEnabled::NoCollision);
	SetGenerateOverlapEvents(false);
	CanCharacterStepUpOn = ECB_No;
}

void URuinPanelComponent::OnRegister()
{
	Super::OnRegister();
	SetMaterialValues();
}

URuinView* URuinPanelComponent::GetView()
{
	if (IsTemplate())
	{
		return nullptr;
	}
	if (!View)
	{
		View = NewObject<URuinView>(this, NAME_None, RF_Transient);
		View->SetMipmaps(true);
	}
	if (Opened != Page && !Page.IsEmpty())
	{
		Opened = Page;
		const FString Path = FPaths::IsRelative(Page) ? FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / Page) : Page;
		if (!View->OpenPage(Path))
		{
			UE_LOG(LogRuinPanel, Error, TEXT("Ruin: %s couldn't open %s"), *GetPathName(), *Path);
		}
	}
	return View;
}

UMaterialInstanceDynamic* URuinPanelComponent::GetPanelMaterial()
{
	if (!Drawn && Material && !IsTemplate())
	{
		Drawn = UMaterialInstanceDynamic::Create(Material, this);
		MarkRenderStateDirty();
	}
	return Drawn;
}

UMaterialInterface* URuinPanelComponent::GetMaterial(int32 Index) const
{
	return Drawn ? ToRawPtr(Drawn) : ToRawPtr(Material);
}

void URuinPanelComponent::GetUsedMaterials(TArray<UMaterialInterface*>& OutMaterials, bool) const
{
	if (UMaterialInterface* Used = GetMaterial(0))
	{
		OutMaterials.Add(Used);
	}
}

void URuinPanelComponent::SetMaterialValues()
{
	UMaterialInstanceDynamic* To = GetPanelMaterial();
	if (!To)
	{
		return;
	}
	To->SetScalarParameterValue(TEXT("Brightness"), Brightness);
	To->SetScalarParameterValue(TEXT("Opacity"), Opacity);
	To->SetScalarParameterValue(TEXT("ScanLines"), ScanLines);
	To->SetScalarParameterValue(TEXT("Flicker"), Flicker);
	To->SetScalarParameterValue(TEXT("Fringe"), Fringe);
	To->SetScalarParameterValue(TEXT("Behind"), Behind);
	To->SetVectorParameterValue(TEXT("PageSize"), FLinearColor(PageSize.X, PageSize.Y, 0, 0));
	To->SetVectorParameterValue(TEXT("Pointer"),
		FLinearColor(PointerAt.X, PointerAt.Y, bPointer && bShowPointer ? 1 : 0, bPressed ? 1 : 0));
	To->SetVectorParameterValue(TEXT("PointerColor"), PointerColor);
}

void URuinPanelComponent::TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction)
{
	Super::TickComponent(DeltaTime, TickType, ThisTickFunction);
	URuinView* Shown = GetView();
	if (!Shown)
	{
		return;
	}
	Clock += DeltaTime;
	SetMaterialValues();
	// A page nobody sees keeps its time, and isn't laid out or drawn. One that has never been drawn is, and one that's used.
	if (Shown->GetTarget() && !WasRecentlyRendered(0.5f) && !bUsed)
	{
		return;
	}
	bUsed = false;
	const FIntPoint Pixels(FMath::Max(FMath::RoundToInt(PageSize.X * Resolution), 1), FMath::Max(FMath::RoundToInt(PageSize.Y * Resolution), 1));
	Shown->TickView(Pixels.X, Pixels.Y, Resolution, Clock);
	if (UMaterialInstanceDynamic* To = GetPanelMaterial())
	{
		To->SetTextureParameterValue(TEXT("Page"), Shown->GetTarget());
	}
	Shown->RunHandlers();
}

FVector URuinPanelComponent::Place(double U, double V, FVector* OutNormal) const
{
	const double Z = -V * GetHeight();
	const double Angle = FMath::DegreesToRadians((double)Curve);
	if (FMath::Abs(Angle) < 1e-3)
	{
		if (OutNormal) { *OutNormal = FVector::ForwardVector; }
		return FVector(0, -U * Width, Z);
	}
	// Around a point in front of the panel's middle, or behind it when it bulges.
	const double Radius = Width / Angle;
	const double At = U * Angle;
	if (OutNormal) { *OutNormal = FVector(FMath::Cos(At), FMath::Sin(At), 0); }
	return FVector(Radius * (1 - FMath::Cos(At)), -Radius * FMath::Sin(At), Z);
}

FPrimitiveSceneProxy* URuinPanelComponent::CreateSceneProxy()
{
	UMaterialInterface* Used = GetMaterial(0);
	if (!Used)
	{
		return nullptr;
	}
	const int32 Pieces = FMath::Clamp(FMath::CeilToInt(FMath::Abs(Curve) / 3), 1, 120);
	TArray<FDynamicMeshVertex> Vertices;
	Vertices.Reserve((Pieces + 1) * 2);
	for (int32 I = 0; I <= Pieces; ++I)
	{
		const double U = (double)I / Pieces;
		for (const double V : { 0.0, 1.0 })
		{
			FVector Normal;
			const FVector At = Place(U - 0.5, V - 0.5, &Normal);
			const FVector Along = FVector::CrossProduct(Normal, FVector::UpVector);
			Vertices.Emplace(FVector3f(At), FVector3f(Along), FVector3f(Normal), FVector2f(U, V), FColor::White);
		}
	}
	return new FRuinPanelProxy(this, Used, MoveTemp(Vertices));
}

FBoxSphereBounds URuinPanelComponent::CalcBounds(const FTransform& LocalToWorld) const
{
	FBox Box(ForceInit);
	for (int32 I = 0; I <= 16; ++I)
	{
		Box += Place(I / 16.0 - 0.5, -0.5);
		Box += Place(I / 16.0 - 0.5, 0.5);
	}
	return FBoxSphereBounds(Box.ExpandBy(1)).TransformBy(LocalToWorld);
}

bool URuinPanelComponent::Trace(const FVector& Start, const FVector& Direction, FVector2D& OutPoint, float& OutDistance) const
{
	const FTransform& ToWorld = GetComponentTransform();
	const FVector S = ToWorld.InverseTransformPosition(Start);
	// Not made a unit again: a distance along it stays one of the world's.
	const FVector D = ToWorld.InverseTransformVector(Direction.GetSafeNormal());
	const double Angle = FMath::DegreesToRadians((double)Curve);
	auto Meets = [&](double T)
	{
		if (!(T >= 0))
		{
			return false;
		}
		const FVector P = S + D * T;
		double U = -P.Y / Width;
		FVector Normal = FVector::ForwardVector;
		if (FMath::Abs(Angle) >= 1e-3)
		{
			const double Radius = Width / Angle;
			U = FMath::Atan2(-P.Y / Radius, 1 - P.X / Radius) / Angle;
		}
		const double V = -P.Z / GetHeight();
		if (FMath::Abs(U) > 0.5 || FMath::Abs(V) > 0.5)
		{
			return false;
		}
		Place(U, V, &Normal);
		if (FVector::DotProduct(Normal, D) >= 0)
		{
			return false;
		}
		OutPoint = FVector2D((U + 0.5) * PageSize.X, (V + 0.5) * PageSize.Y);
		OutDistance = (float)T;
		return true;
	};
	if (FMath::Abs(Angle) < 1e-3)
	{
		return FMath::Abs(D.X) > UE_DOUBLE_SMALL_NUMBER && Meets(-S.X / D.X);
	}
	// A line and a circle, seen from above.
	const double Radius = Width / Angle;
	const FVector2D C(S.X - Radius, S.Y), W(D.X, D.Y);
	const double A = W.SizeSquared(), B = FVector2D::DotProduct(C, W), Under = B * B - A * (C.SizeSquared() - Radius * Radius);
	if (A < UE_DOUBLE_SMALL_NUMBER || Under < 0)
	{
		return false;
	}
	const double Root = FMath::Sqrt(Under);
	return Meets((-B - Root) / A) || Meets((-B + Root) / A);
}

FVector URuinPanelComponent::PointInWorld(const FVector2D& Point) const
{
	return GetComponentTransform().TransformPosition(Place(Point.X / FMath::Max(PageSize.X, 1) - 0.5, Point.Y / FMath::Max(PageSize.Y, 1) - 0.5));
}

FVector2D URuinPanelComponent::PagePoint(const FVector& Place) const
{
	const FVector P = GetComponentTransform().InverseTransformPosition(Place);
	const double Angle = FMath::DegreesToRadians((double)Curve);
	const double Radius = FMath::Abs(Angle) < 1e-3 ? 0 : Width / Angle;
	const double U = Radius == 0 ? -P.Y / Width : FMath::Atan2(-P.Y / Radius, 1 - P.X / Radius) / Angle;
	return FVector2D((U + 0.5) * PageSize.X, (-P.Z / GetHeight() + 0.5) * PageSize.Y);
}

bool URuinPanelComponent::PointerMove(const FVector2D& Point)
{
	PointerAt = Point;
	bPointer = bUsed = true;
	return View && View->PointerInput(0, (float)Point.X, (float)Point.Y, 0);
}

bool URuinPanelComponent::PointerButton(const FVector2D& Point, int32 Button, bool bDown)
{
	PointerAt = Point;
	bPointer = bUsed = true;
	bPressed = bDown;
	return View && View->PointerInput(bDown ? 1 : 2, (float)Point.X, (float)Point.Y, Button);
}

bool URuinPanelComponent::PointerWheel(float Dx, float Dy)
{
	bUsed = true;
	return View && View->WheelInput(Dx, Dy);
}

void URuinPanelComponent::PointerLeave()
{
	bPointer = bPressed = false;
	if (View)
	{
		View->PointerInput(3, 0, 0, 0);
	}
}

bool URuinPanelComponent::KeyInput(FKey Key, bool bDown)
{
	bUsed = true;
	return View && View->KeyOrPadInput(Key, FString(), bDown, false, 0);
}

bool URuinPanelComponent::AxisInput(FKey Key, float Value)
{
	bUsed = true;
	return View && View->StickInput(Key, Value);
}

void URuinPanelComponent::LetGo()
{
	if (View)
	{
		View->FocusChanged(false);
	}
}

#if WITH_EDITOR
void URuinPanelComponent::PostEditChangeProperty(FPropertyChangedEvent& Event)
{
	if (Event.GetPropertyName() == GET_MEMBER_NAME_CHECKED(URuinPanelComponent, Material))
	{
		Drawn = nullptr;
	}
	Super::PostEditChangeProperty(Event);
}
#endif
