#include "RuinPanelComponent.h"

#include "DynamicMeshBuilder.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Materials/Material.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "Materials/MaterialRenderProxy.h"
#include "Misc/Paths.h"
#include "PrimitiveSceneProxy.h"
#include "PrimitiveViewRelevance.h"
#include "SceneInterface.h"
#include "SceneManagement.h"
#include "UObject/ConstructorHelpers.h"
#include "UObject/UObjectIterator.h"

#include "Ferreal/RuinView.h"
#include "RuinControlComponent.h"
#include "RuinPanelSeen.h"
#include "RuinPanelShape.h"
#include "RuinWorldDraw.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinPanel, Log, All);

namespace
{
	/**
	 * A panel's shape for the render thread: a grid along its bend, in columns. Of one drawn straight into the frame (InSeen) nothing is
	 * drawn here: the renderer only finds which views it's in, by its bounds, what hides it, and who may see it.
	 */
	class FRuinPanelProxy final : public FPrimitiveSceneProxy
	{
	public:
		FRuinPanelProxy(const URuinPanelComponent* Panel, const UMaterialInterface* Material, TArray<FDynamicMeshVertex>&& InVertices, uint32 Tall,
			TSharedPtr<FRuinPanelSeen, ESPMode::ThreadSafe> InSeen)
			: FPrimitiveSceneProxy(Panel)
			, Seen(MoveTemp(InSeen))
			, bThrough(Seen && Panel->Ghost > 0)
			, Vertices(MoveTemp(InVertices))
			, Render(Material->GetRenderProxy())
			, Relevance(Material->GetRelevance_Concurrent(GetScene().GetShaderPlatform()))
		{
			// Tall vertices down each column.
			for (uint32 At = 0; At + Tall + 1 < (uint32)Vertices.Num(); ++At)
			{
				if (At % Tall + 1 < Tall) { Indices.Append({ At, At + 1, At + Tall, At + Tall, At + 1, At + Tall + 1 }); }
			}
		}

		virtual SIZE_T GetTypeHash() const override
		{
			static size_t Unique;
			return reinterpret_cast<size_t>(&Unique);
		}

		virtual bool CanBeOccluded() const override { return !bThrough && FPrimitiveSceneProxy::CanBeOccluded(); }

		virtual void GetDynamicMeshElements(const TArray<const FSceneView*>& Views, const FSceneViewFamily& Family, uint32 Visible,
			FMeshElementCollector& Collector) const override
		{
			for (int32 V = 0; V < Views.Num(); ++V)
			{
				if ((Visible & (1 << V)) && Seen) { Seen->Add(Views[V]); }
				else if (Visible & (1 << V))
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
			if (!Seen) { Relevance.SetPrimitiveViewRelevance(Result); }
			return Result;
		}

		virtual uint32 GetMemoryFootprint() const override
		{
			return sizeof(*this) + GetAllocatedSize() + Vertices.GetAllocatedSize() + Indices.GetAllocatedSize();
		}

	private:
		TSharedPtr<FRuinPanelSeen, ESPMode::ThreadSafe> Seen;
		bool bThrough;
		TArray<FDynamicMeshVertex> Vertices;
		TArray<uint32> Indices;
		const FMaterialRenderProxy* Render;
		FMaterialRelevance Relevance;
	};
}

URuinPanelComponent::URuinPanelComponent(const FObjectInitializer& ObjectInitializer)
	: Super(ObjectInitializer)
	, Seen(MakeShared<FRuinPanelSeen, ESPMode::ThreadSafe>())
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

static TAutoConsoleVariable<bool> CVarDirectPanels(TEXT("ruin.DirectPanels"), true,
	TEXT("Whether pages on panels are drawn straight into the frame, where they can be. Off, each is drawn into a texture first. For panels whose page isn't open yet."),
	ECVF_Scalability);

bool URuinPanelComponent::IsDirect() const
{
	if (View) { return View->InWorld(); }
	const UWorld* World = GetWorld();
	return bDirect && CVarDirectPanels.GetValueOnGameThread() && Material == GetDefault<URuinPanelComponent>()->Material && World && World->IsGameWorld()
		&& World->GetFeatureLevel() >= ERHIFeatureLevel::SM5 && FSceneInterface::GetShadingPath(World->GetFeatureLevel()) == EShadingPath::Deferred;
}

URuinView* URuinPanelComponent::GetView()
{
	if (IsTemplate())
	{
		return nullptr;
	}
	if (!View)
	{
		const bool bStraight = IsDirect();
		View = NewObject<URuinView>(this, NAME_None, RF_Transient);
		View->SetMipmaps(true);
		if (bStraight)
		{
			View->SetInWorld(true);
			RuinWorldDraw::Start();
		}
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
	if (IsDirect())
	{
		// The renderer has whether it can be hidden from when it was made.
		if (bThrough != Ghost > 0)
		{
			bThrough = Ghost > 0;
			MarkRenderStateDirty();
		}
		return;
	}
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

uint32 URuinPanelComponent::GamepadInputs = 0;

void URuinPanelComponent::TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction)
{
	Super::TickComponent(DeltaTime, TickType, ThisTickFunction);
	URuinView* Shown = GetView();
	if (!Shown)
	{
		return;
	}
	Clock += DeltaTime;
	Pull(DeltaTime);
	SetMaterialValues();
	// A page nobody sees keeps its time, and isn't laid out or drawn. One that has never been drawn is, and one that's used.
	if (Shown->GetFrameSize(0).X > 0 && !WasRecentlyRendered(0.5f) && !bUsed)
	{
		return;
	}
	bUsed = false;
	const FIntPoint Pixels(FMath::Max(FMath::RoundToInt(PageSize.X * Resolution), 1), FMath::Max(FMath::RoundToInt(PageSize.Y * Resolution), 1));
	Shown->Frame(Pixels.X, Pixels.Y, Resolution, Clock);
	const float Bent = GetCurve();
	const ERuinBend Way = GetBend();
	const TArray<float> Says = Shown->PageCurve();
	PageCurve.Reset();
	if (Says.Num() == 2)
	{
		PageCurve = FMath::Clamp(Says[0], -350.f, 350.f);
		PageBend = (ERuinBend)(uint8)Says[1];
	}
	if (Bent != GetCurve() || Way != GetBend())
	{
		UpdateBounds();
		MarkRenderStateDirty();
	}
	if (UMaterialInstanceDynamic* To = IsDirect() ? nullptr : GetPanelMaterial())
	{
		To->SetTextureParameterValue(TEXT("Page"), Shown->GetTarget());
	}
	Shown->RunHandlers();
}

FRuinPanelShape URuinPanelComponent::Shape() const
{
	return FRuinPanelShape(Width, GetHeight(), GetBend(), GetCurve());
}

FPrimitiveSceneProxy* URuinPanelComponent::CreateSceneProxy()
{
	UMaterialInterface* Used = GetMaterial(0);
	if (!Used)
	{
		return nullptr;
	}
	const FRuinPanelShape Bent = Shape();
	const int32 Pieces = FMath::Clamp(FMath::CeilToInt(FMath::Abs(GetCurve()) / 3), 1, 120);
	const int32 Columns = Bent.Bend == ERuinBend::TopToBottom ? 1 : Pieces, Rows = Bent.Bend == ERuinBend::SideToSide ? 1 : Pieces;
	TArray<FDynamicMeshVertex> Vertices;
	Vertices.Reserve((Columns + 1) * (Rows + 1));
	for (int32 I = 0; I <= Columns; ++I)
	{
		for (int32 J = 0; J <= Rows; ++J)
		{
			const double U = (double)I / Columns, V = (double)J / Rows;
			FVector Normal;
			const FVector At = Bent.Place(U - 0.5, V - 0.5, &Normal);
			const FVector Along = Bent.Bend == ERuinBend::TopToBottom ? -FVector::RightVector : FVector::CrossProduct(Normal, FVector::UpVector).GetSafeNormal();
			Vertices.Emplace(FVector3f(At), FVector3f(Along), FVector3f(Normal), FVector2f(U, V), FColor::White);
		}
	}
	return new FRuinPanelProxy(this, Used, MoveTemp(Vertices), Rows + 1, IsDirect() ? Seen : nullptr);
}

FBoxSphereBounds URuinPanelComponent::CalcBounds(const FTransform& LocalToWorld) const
{
	FBox Box(ForceInit);
	const FRuinPanelShape Bent = Shape();
	for (int32 I = 0; I <= 16; ++I)
	{
		for (int32 J = 0; J <= 16; ++J) { Box += Bent.Place(I / 16.0 - 0.5, J / 16.0 - 0.5); }
	}
	// With room for what the page lifts.
	return FBoxSphereBounds(Box.ExpandBy(1 + Width * 0.05)).TransformBy(LocalToWorld);
}

bool URuinPanelComponent::Trace(const FVector& Start, const FVector& Direction, FVector2D& OutPoint, float& OutDistance) const
{
	const FTransform& ToWorld = GetComponentTransform();
	const FVector S = ToWorld.InverseTransformPosition(Start);
	// Not made a unit again: a distance along it stays one of the world's.
	const FVector D = ToWorld.InverseTransformVector(Direction.GetSafeNormal());
	FVector2D At;
	double Times;
	if (!Shape().Trace(S, D, At, Times))
	{
		return false;
	}
	OutPoint = FVector2D((At.X + 0.5) * PageSize.X, (At.Y + 0.5) * PageSize.Y);
	OutDistance = (float)Times;
	return true;
}

FVector URuinPanelComponent::PointInWorld(const FVector2D& Point) const
{
	return GetComponentTransform().TransformPosition(Shape().Place(Point.X / FMath::Max(PageSize.X, 1) - 0.5, Point.Y / FMath::Max(PageSize.Y, 1) - 0.5));
}

FVector2D URuinPanelComponent::PagePoint(const FVector& Place) const
{
	const FVector2D At = Shape().Point(GetComponentTransform().InverseTransformPosition(Place));
	return FVector2D((At.X + 0.5) * PageSize.X, (At.Y + 0.5) * PageSize.Y);
}

bool URuinPanelComponent::HasAt(const FVector2D& Point) const
{
	return !View || View->PointerMeets((float)Point.X, (float)Point.Y);
}

bool URuinPanelComponent::PointerMove(const FVector2D& Point)
{
	PointerAt = Point;
	bPointer = bUsed = true;
	return View && View->PointerInput(0, (float)Point.X, (float)Point.Y, 0);
}

bool URuinPanelComponent::PointerButton(const FVector2D& Point, int32 Button, ERuinPress Press)
{
	if (Press == ERuinPress::Held) { return false; }
	const bool bDown = Press == ERuinPress::Down;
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

bool URuinPanelComponent::KeyInput(FKey Key, ERuinPress Press)
{
	bUsed = true;
	const bool bDown = Press != ERuinPress::Up;
	// Ruin repeats a gamepad's held direction itself.
	if (Press == ERuinPress::Held && Key.IsGamepadKey()) { return true; }
	GamepadInputs += bDown && Key.IsGamepadKey() ? 1 : 0;
	// The stick is what moves a lever in the world, so every way of the d-pad goes on from it.
	const FKey Ways[] = { EKeys::Gamepad_DPad_Up, EKeys::Gamepad_DPad_Down, EKeys::Gamepad_DPad_Left, EKeys::Gamepad_DPad_Right };
	for (int32 Way = 0; Way < UE_ARRAY_COUNT(Ways); ++Way)
	{
		if (Key == Ways[Way])
		{
			if (bDown && FindPulled())
			{
				return View->MoveFocus(Way);
			}
			HeldWay = bDown ? Key : FKey();
		}
	}
	return View && View->KeyOrPadInput(Key, FString(), Press, 0);
}

bool URuinPanelComponent::AxisInput(FKey Key, float Value)
{
	bUsed = true;
	GamepadInputs += Key.IsGamepadKey() && FMath::Abs(Value) > 0.3f ? 1 : 0;
	const bool bX = Key == EKeys::Gamepad_LeftX;
	if (!bX && Key != EKeys::Gamepad_LeftY)
	{
		return View && View->StickInput(Key, Value);
	}
	(bX ? Stick.X : Stick.Y) = Value;
	if (IsStickIdle())
	{
		Pulled = nullptr;
	}
	// What it moved the focus to isn't pulled by the same push: it's let go first.
	if (!Pulled.IsValid() && !bStickDone && (bStickMoves || !FindPulled()))
	{
		bStickMoves = !IsStickIdle();
		return View && View->StickInput(Key, FindPulled() ? 0 : Value);
	}
	bStickDone &= !IsStickIdle();
	return true;
}

URuinControlComponent* URuinPanelComponent::FindPulled() const
{
	for (TObjectIterator<URuinControlComponent> It; It; ++It)
	{
		if (View && It->IsRegistered() && It->GetView() == View && It->TakesStick()) { return *It; }
	}
	return nullptr;
}

void URuinPanelComponent::Pull(float DeltaTime)
{
	if (HeldWay.IsValid() && FindPulled())
	{
		// A held direction goes on repeating in the page, and got here: it's let go, so that it doesn't step the control.
		View->KeyOrPadInput(HeldWay, FString(), ERuinPress::Up, 0);
		HeldWay = FKey();
	}
	if (!Pulled.IsValid() && !bStickMoves && !bStickDone && Stick.SizeSquared() > 0.3 * 0.3)
	{
		// The way it's first pushed says what it's for until it's let go: along the control's track, or off to another.
		URuinControlComponent* Control = FindPulled();
		if (Control && FMath::Abs(FVector2D::DotProduct(Stick.GetSafeNormal(), Control->Way())) > 0.7)
		{
			Pulled = Control;
			PulledTo = Control->GetValue();
		}
		else
		{
			bStickDone = true;
			View->MoveFocus(FMath::Abs(Stick.X) > FMath::Abs(Stick.Y) ? (Stick.X < 0 ? 2 : 3) : Stick.Y > 0 ? 0 : 1);
		}
	}
	if (URuinControlComponent* Control = Pulled.Get())
	{
		const float By = FMath::Clamp((float)FVector2D::DotProduct(Stick, Control->Way()), -1.f, 1.f);
		// Slower than it's pushed at first, for a small change. Where it gets to is kept here: the page has it to its step.
		PulledTo = FMath::Clamp(PulledTo + By * FMath::Abs(By) * Control->PullSpeed * DeltaTime, 0.f, 1.f);
		Control->Slide(PulledTo);
	}
}

void URuinPanelComponent::LetGo()
{
	Stick = FVector2D::ZeroVector;
	bStickMoves = bStickDone = false;
	HeldWay = FKey();
	Pulled = nullptr;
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
