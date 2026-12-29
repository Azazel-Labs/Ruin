// A page whose pieces are solid things: each box is a rounded slab (all of them one instanced mesh), and each letter and path
// is cut out of its outline. A piece stands on whatever is painted under it, as far out as its CSS says. The page can lie on a
// table, stand on a shelf or fly through the air: it's wherever its actor is.

#pragma once

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "RuinViewBase.h"
#include "Clicks.h"
#include "Components/LineBatchComponent.h"
#include "MagpiePage.generated.h"

class UInstancedStaticMeshComponent;

class UMaterialInstanceDynamic;
class URuinPanelComponent;
class URuinView;
class UStaticMeshComponent;

USTRUCT()
struct FMagpieSolid
{
	GENERATED_BODY()
	UPROPERTY() TObjectPtr<UStaticMeshComponent> Body;
	UPROPERTY() TObjectPtr<UMaterialInstanceDynamic> Look;
	uint64 Key = 0;
	/** What it's of, for it to stay as it was until what it's to be is made. */
	FString Id;
	ERuinShapeKind Kind = ERuinShapeKind::Letter;
	/** What its material was last given. */
	FLinearColor Color = FLinearColor::Transparent;
	FVector4f Made = FVector4f(0, 0, 0, 0);
};

UCLASS()
class AMagpiePage : public AActor
{
	GENERATED_BODY()
public:
	AMagpiePage();
	/** Puts a page at a place, Scale cm for each of its CSS pixels. Clicks makes its sounds, when it has any. */
	static AMagpiePage* Open(UWorld* World, const TCHAR* Page, const FIntPoint& Size, double Scale, const FTransform& At, FMagpieClicks* Clicks);
	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;

	URuinView* GetView();
	/** What an element's `data-on-activated` calls: the function's name, and what it's given. */
	TFunction<void(const FString& Name, const FString& What)> OnCall;

	void SetText(const FString& Id, const FString& Text);
	void SetClass(const FString& Id, const FString& Name, bool bOn);
	/** A page that nothing changes on isn't looked at. Something will change now. */
	void Wake() { Awake = 1; }
	/** One that always moves. */
	bool bRunning = false;

	/** Where a ray meets the nearest piece, on its front or its side, and how far along it is. While something's pressed that's
	 * wherever it is over the page, as far out as it was. */
	bool Trace(const FVector& From, const FVector& Way, double& OutDistance);
	/** Points where Trace found something, and on what: the nearest `id`. */
	void Point();
	const FString& PointedId() const { return FoundId; }
	void Press(bool bDown);
	bool IsPressed() const { return bPressed; }
	void Unpoint();
	/** The keyboard's and a gamepad's keys. */
	bool Input(const FKey& Key, bool bDown);
	bool Axis(const FKey& Key, float Value);
	void Focus(const FString& Id);
	void Type(const FString& Text);

	/** Where a piece is in the world: the middle of its front. A slider's is its handle's, when bThumb. */
	bool FrontOf(const FString& Id, FVector& Where, bool bThumb = false) const;
	/** A point of the page, Out CSS pixels in front of it. */
	FVector PlaceOf(const FVector2D& Point, double Out) const;
	double Number(const FString& Id, const TCHAR* Name, double Otherwise);
	/** Whether every piece has been there at once: until then none is seen. */
	bool IsWhole() const { return bWhole; }

	/** How far the page is taken apart, from 0 to 1, to show what each piece is made of: from left to right, the page's flat
	 * boxes, their curves, the triangles, those with thickness, and the finished thing. Bands are where one ends and the
	 * next starts, in CSS pixels. */
	double Service = 0;
	TArray<double> Bands;

	/** What a frame cost the CPU, in ms: asking the page for its shapes, and placing the pieces; and the worst once whole. */
	double AskMs = 0, PlaceMs = 0, WorstMs = 0;
	int32 Late = 0, Frames = 0, Slabs = 0, SolidCount = 0;

private:
	FVector2D ToPage(const FVector& Place, double& Out) const;
	float Value(const FString& Id, const TCHAR* Name, float Otherwise);
	void Place();
	double StageAt(double X, double Wide) const;

	UPROPERTY() TObjectPtr<URuinPanelComponent> Panel;
	UPROPERTY() TObjectPtr<UInstancedStaticMeshComponent> Slab;
	UPROPERTY() TObjectPtr<UMaterialInstanceDynamic> SlabLook;
	UPROPERTY() TObjectPtr<ULineBatchComponent> Lines;
	UPROPERTY() TArray<FMagpieSolid> Solids;
	double Cm = 0.15;
	bool bWhole = false;
	double Awake = 2;
	/** The Service that the pieces were last placed with. */
	double Apart = 0;
	FTransform Was;
	/** Each box's size and corners, by its key: top left, top right, bottom right, bottom left. */
	struct FBoxed { FVector2D Size; double Radii[4]; };
	TMap<int64, FBoxed> Boxes;
	/** The outlines met so far, by their keys on this page, and the keys of their meshes. */
	struct FKnown { FRuinOutline Outline; TMap<double, uint64> Meshes; };
	TMap<int64, FKnown> Known;
	TMap<FString, float> Values;
	/** The boxes of the last frame, from the first drawn to the last, in CSS pixels: where on the page and how far out. */
	struct FPiece { FBox2D Where; double Bottom, Top; FString Id; bool bThumb; };
	TArray<FPiece> Pieces;
	/** Where Trace met the page, and how far out that is; and where the pointer is. */
	TOptional<FVector2D> Found, PointedAt;
	FString FoundId;
	double FoundHeight = 0;
	bool bPressed = false;
	FMagpieClicks* Clicks = nullptr;
	/** How far out each piece that clicks was, and which detent each slider was at. */
	TMap<FString, float> Lifts;
	TMap<FString, int32> Detents;
	TArray<float> Data;
	TArray<FTransform> Places;
	TArray<FBatchedLine> Drawn;
};
