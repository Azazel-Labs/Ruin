// A page in the game's world: a panel, flat or curved, that Ruin draws straight into the frame, as sharp as the screen is.
// It's a hologram by default (see-through, it glows, and it has scan lines), hidden by what's in front of it, and it takes a
// pointer and a gamepad:
//
//     URuinPanelComponent* Panel = CreateDefaultSubobject<URuinPanelComponent>(TEXT("Panel"));
//     Panel->Page = TEXT("Pages/shop.html");
//     Panel->PageSize = FIntPoint(1280, 720);
//     Panel->Width = 180;   // cm
//     Panel->Curve = 40;    // degrees
//
// The panel faces along its X axis: someone in front of it, looking back at it, reads the page. What the page lifts with
// `translateZ` stands off it, a CSS pixel for a CSS pixel.

#pragma once

#include "CoreMinimal.h"
#include "Components/MeshComponent.h"
#include "InputCoreTypes.h"
#include "RuinEnums.h"
#include "RuinPanelComponent.generated.h"

class UMaterialInstanceDynamic;
class URuinControlComponent;
class URuinView;
struct FRuinPanelSeen;
struct FRuinPanelShape;

/** Which way a panel goes around whoever reads it. */
UENUM(BlueprintType)
enum class ERuinBend : uint8
{
	SideToSide,
	TopToBottom,
	/** Both ways, as part of a ball: the longer of its sides goes as far as Curve says, half of the ball at most. */
	Dome,
};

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

	/**
	 * Texture pixels for each CSS pixel, for a panel drawn through a texture: more keeps small text sharp close up. One drawn
	 * straight into the frame has only its blurs, masks and faded groups in textures.
	 */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin", meta = (ClampMin = 0.1, ClampMax = 8))
	float Resolution = 1.5f;

	/** How wide the panel is, in cm, along its bend. Its height follows from PageSize. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin", meta = (ClampMin = 0.1))
	float Width = 120;

	/**
	 * How far the panel goes around whoever reads it, in degrees: 0 is flat, and less than 0 bulges toward them. A page that
	 * has a bend of its own, `:root { -ruin-host-bend: y 40deg }`, is bent as it says, and can animate it: GetCurve has it.
	 */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin", meta = (ClampMin = -350, ClampMax = 350))
	float Curve = 0;

	/** Which way it goes around. */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin")
	ERuinBend Bend = ERuinBend::SideToSide;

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

	/** How far red and blue come apart, in CSS pixels, on a panel drawn through a texture. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0))
	float Fringe = 0.6f;

	/** How bright the page is seen from behind, where it's mirrored. 0 hides it there. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0, ClampMax = 1))
	float Behind = 0.35f;

	/** Whether the page shows a mark where the pointer is. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram")
	bool bShowPointer = true;

	/**
	 * Whether a URuinPointerComponent finds the panel. Off, the pointer goes on to what's behind it, as if it weren't there:
	 * for a page the player only looks at, or one on their own body.
	 */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Ruin")
	bool bTakesPointer = true;

	/** The pointer's mark. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram")
	FLinearColor PointerColor = FLinearColor(1, 1, 1, 1);

	/** How much of the page's text shows through what hides it, on a panel drawn straight into the frame. */
	UPROPERTY(EditAnywhere, BlueprintReadWrite, Category = "Hologram", meta = (ClampMin = 0, ClampMax = 1))
	float Ghost = 0;

	/**
	 * What a panel drawn through a texture is drawn with: the plugin's hologram, or one of your own, and then the panel is
	 * always drawn that way. It gets the page as the texture parameter `Page` (premultiplied and sRGB-encoded, as Ruin blends
	 * it) and the settings above as scalars of the same names.
	 */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin")
	TObjectPtr<UMaterialInterface> Material;

	/**
	 * Draws the page straight into the frame, just before bloom, so that its text is as sharp as the screen is at any
	 * distance. Off, the page is drawn into a texture that the panel shows with Material: for a scene capture that skips
	 * post-processing, or a panel that fills a 4K screen on a slow graphics card. Mobile renderers and the editor's own
	 * viewports always have the texture. Choose it before the page opens.
	 */
	UPROPERTY(EditAnywhere, BlueprintReadOnly, Category = "Ruin")
	bool bDirect = true;

	/** Whether the page is drawn straight into the frame: as bDirect says, where that can be. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	bool IsDirect() const;

	/** The view that has the page, made and opened when it's first asked for: give it values and handlers. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	URuinView* GetView();

	/** The instance of the material that's drawn, when the panel is drawn through a texture. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	UMaterialInstanceDynamic* GetPanelMaterial();

	/** The panel's height in cm. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	float GetHeight() const { return Width * PageSize.Y / FMath::Max(PageSize.X, 1); }

	/** How the panel is bent now, in degrees: as its page says (`-ruin-host-bend`), or else Curve. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	float GetCurve() const { return PageCurve.Get(Curve); }

	/** Which way it's bent now: as its page says, or else Bend. */
	UFUNCTION(BlueprintPure, Category = "Ruin")
	ERuinBend GetBend() const { return PageCurve ? PageBend : Bend; }

	/**
	 * Where a ray meets the panel: the point of the page, in CSS pixels, and how far along the ray it is. It meets only the
	 * front. What's between isn't looked at: URuinPointerComponent does that.
	 */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool Trace(const FVector& Start, const FVector& Direction, FVector2D& OutPoint, float& OutDistance) const;

	/**
	 * Whether the page has something at a point of it, in CSS pixels. It hasn't where it's see-through, with no element or
	 * only ones that say `pointer-events: none`, and no background of its own behind them.
	 */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool HasAt(const FVector2D& Point) const;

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
	bool PointerButton(const FVector2D& Point, int32 Button, ERuinPress Press);
	UE_DEPRECATED(5.0, "Say ERuinPress::Down for true, and ERuinPress::Up for false.")
	bool PointerButton(const FVector2D& Point, int32 Button, bool bDown) { return PointerButton(Point, Button, bDown ? ERuinPress::Down : ERuinPress::Up); }
	bool PointerWheel(float Dx, float Dy);
	void PointerLeave();

	/** A gamepad's or the keyboard's key, by Unreal's name for it. Returns whether the page took it. */
	UFUNCTION(BlueprintCallable, Category = "Ruin")
	bool KeyInput(FKey Key, ERuinPress Press);
	UE_DEPRECATED(5.0, "Say ERuinPress::Down for true, and ERuinPress::Up for false.")
	bool KeyInput(FKey Key, bool bDown) { return KeyInput(Key, bDown ? ERuinPress::Down : ERuinPress::Up); }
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
	/** The surface its page is on now. */
	FRuinPanelShape Shape() const;
	void SetMaterialValues();
	friend class FRuinWorldExtension;
	/** Which views the renderer found it in, for what draws it into them. */
	TSharedPtr<FRuinPanelSeen, ESPMode::ThreadSafe> Seen;
	/** Whether what's drawn now shows through what hides it. */
	bool bThrough = false;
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
	/** The page's own curve, when it has one, and which way that goes. */
	TOptional<float> PageCurve;
	ERuinBend PageBend = ERuinBend::SideToSide;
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
