// A page in the game's world: a panel, flat or curved, that Ruin draws on. It's a hologram by default (see-through, it
// glows, and it has scan lines), hidden by what's in front of it, and it takes a pointer and a gamepad:
//
//     URuinPanelComponent* Panel = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Panel"));
//     Panel->Page = TEXT("Pages/shop.html");
//     Panel->PageSize = FIntPoint(1280, 720);
//     Panel->Width = 180;   // cm
//     Panel->Curve = 40;    // degrees
//
// The panel faces along its X axis: someone in front of it, looking back at it, reads the page.

#pragma once

#include "CoreMinimal.h"
#include "Components/MeshComponent.h"
#include "InputCoreTypes.h"
#include "RuinPanelComponent.generated.h"

class UMaterialInstanceDynamic;
class URuinControlComponent;
class URuinView;

UCLASS(ClassGroup = (Ruin), meta = (BlueprintSpawnableComponent, DisplayName = "Ruin Panel"))
class RUINUNREAL_API URuinPanelComponent : public UMeshComponent
{
	GENERATED_BODY()

public:
	URuinPanelComponent(const FObjectInitializer& ObjectInitializer);

	/** The HTML file, from the project's folder. Its style sheets, images and fonts load from beside it. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin")
	FString Page;

	/** The size the page is laid out at, in CSS pixels. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin", meta = (ClampMin = 1))
	FIntPoint PageSize = FIntPoint(1280, 720);

	/** Texture pixels for each CSS pixel: more keeps small text sharp close up. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin", meta = (ClampMin = 0.1, ClampMax = 8))
	float Resolution = 1.5f;

	/** How wide the panel is, in cm, along its curve. Its height follows from PageSize. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin", meta = (ClampMin = 0.1))
	float Width = 120;

	/** How far the panel goes around whoever reads it, in degrees: 0 is flat, and less than 0 bulges toward them. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin", meta = (ClampMin = -350, ClampMax = 350))
	float Curve = 0;

	/** The page's light, as a multiple of its colors: over 1, bright parts glow through the camera's bloom. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0))
	float Brightness = 4;

	/** How much of what's behind the panel its page covers. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0, ClampMax = 1))
	float Opacity = 1;

	/** How dark the lines between scan lines are. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0, ClampMax = 1))
	float ScanLines = 0.35f;

	/** How unsteady its light is. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0, ClampMax = 1))
	float Flicker = 0.12f;

	/** How far red and blue come apart, in CSS pixels. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0))
	float Fringe = 0.6f;

	/** How bright the page is seen from behind, where it's mirrored. 0 hides it there. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0, ClampMax = 1))
	float Behind = 0.35f;

	/** Whether the page shows a mark where the pointer is. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram")
	bool bShowPointer = true;

	/** The pointer's mark. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram")
	FLinearColor PointerColor = FLinearColor(1, 1, 1, 1);

	/**
	 * What the panel is drawn with: the plugin's hologram when none. One of your own gets the page as the texture parameter
	 * `Page` (premultiplied and sRGB-encoded, as Ruin blends it) and the settings above as scalars of the same names.
	 */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin")
	TObjectPtr<UMaterialInterface> Material;

	/** The view that has the page, made and opened when it's first asked for: give it values and handlers. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	URuinView* GetView();

	/** The instance of the material that's drawn. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	UMaterialInstanceDynamic* GetPanelMaterial();

	/** The panel's height in cm. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	float GetHeight() const { return Width * PageSize.Y / FMath::Max(PageSize.X, 1); }

	/**
	 * Where a ray meets the panel: the point of the page, in CSS pixels, and how far along the ray it is. It meets only the
	 * front. What's between isn't looked at: URuinPointerComponent does that.
	 */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool Trace(const FVector& Start, const FVector& Direction, FVector2D& OutPoint, float& OutDistance) const;

	/** Where a point of the page is in the world. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	FVector PointInWorld(const FVector2D& Point) const;

	/** The point of the page a place in the world is in front of or behind, in CSS pixels. Beside the panel, it's off the page. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	FVector2D PagePoint(const FVector& Place) const;

	/** Has the page's next frame even if nobody sees the panel. Call it each frame that something shows what the page says. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void KeepUp() { bUsed = true; }

	/** The pointer, at a point of the page in CSS pixels. Each returns whether the page took it. */
	bool PointerMove(const FVector2D& Point);
	bool PointerButton(const FVector2D& Point, int32 Button, bool bDown);
	bool PointerWheel(float Dx, float Dy);
	void PointerLeave();

	/** A gamepad's or the keyboard's key, by Unreal's name for it. Returns whether the page took it. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool KeyInput(FKey Key, bool bDown);
	/**
	 * A gamepad's stick: Gamepad_LeftX, Gamepad_RightY... The left one moves the focus, and pulls the control the game draws
	 * (URuinControlComponent) that has the focus along its track, by how far it's pushed.
	 */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool AxisInput(FKey Key, float Value);
	/** How many inputs of a gamepad's panels have had: whoever has a cursor puts it away when there are more. */
	static uint32 GetGamepadInputs() { return GamepadInputs; }
	/** Lets go of what was pressed and held, when the player turns to something else. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	void LetGo();

	virtual void TickComponent(float DeltaTime, ELevelTick TickType, FActorComponentTickFunction* ThisTickFunction) override;
	virtual FPrimitiveSceneProxy* CreateSceneProxy() override;
	virtual FBoxSphereBounds CalcBounds(const FTransform& LocalToWorld) const override;
	virtual int32 GetNumMaterials() const override { return 1; }
	virtual UMaterialInterface* GetMaterial(int32 Index) const override;
	virtual void GetUsedMaterials(TArray<UMaterialInterface*>& OutMaterials, bool bGetDebugMaterials = false) const override;
#if WITH_EDITOR
	virtual void PostEditChangeProperty(FPropertyChangedEvent& Event) override;
#endif

protected:
	virtual void OnRegister() override;

private:
	/** A point of the panel, from (-0.5, -0.5) at the page's top left to (0.5, 0.5), and which way it faces. */
	FVector Place(double U, double V, FVector* OutNormal = nullptr) const;
	void SetMaterialValues();
	/** Whether the left stick is let go. */
	bool IsStickIdle() const { return Stick.SizeSquared() < 0.2 * 0.2; }
	/** The control the stick can pull now, if any. */
	URuinControlComponent* FindPulled() const;
	void Pull(float DeltaTime);

	UPROPERTY(Transient)
	TObjectPtr<URuinView> View;
	UPROPERTY(Transient)
	TObjectPtr<UMaterialInstanceDynamic> Drawn;
	static uint32 GamepadInputs;
	FString Opened;
	double Clock = 0;
	FVector2D PointerAt = FVector2D::ZeroVector;
	bool bPointer = false;
	bool bPressed = false;
	/** The left stick, right and up; whether it moves the focus until it's let go, or is done until then; or what it pulls, and to where. */
	FVector2D Stick = FVector2D::ZeroVector;
	bool bStickMoves = false;
	bool bStickDone = false;
	/** The direction of the d-pad that's held, in the page's eyes. */
	FKey HeldWay;
	TWeakObjectPtr<URuinControlComponent> Pulled;
	float PulledTo = 0;
	/** Whether it had input since its last frame. */
	bool bUsed = false;
};
