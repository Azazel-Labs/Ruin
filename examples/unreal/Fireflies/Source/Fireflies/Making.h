// "Le' Firefly, behind the scenes": the film about how the menu works, played by the menu itself. It isn't there in a game
// that's played:
//
//     UnrealEditor-Cmd Fireflies.uproject -game -RenderOffscreen -Making=a/folder -MakingScene=03-map -MakingCues=cues.txt
//
// Each scene is a function of its own clock and of when the narrator says each line, which the cues have: the scene, the
// line's start and end in seconds, and its words. -MakingShots=2.5,9 takes only the pictures at those seconds.
// Scripts/make_making.py makes its materials.

#pragma once

#include <atomic>

#include "CoreMinimal.h"
#include "GameFramework/Actor.h"
#include "Subsystems/WorldSubsystem.h"
#include "Making.generated.h"

class ACEClonerActor;
class ACEEffectorActor;
class AFireflyMenu;
class AFireflyPlayer;
class UInstancedStaticMeshComponent;
class UMaterialInstanceDynamic;
class UNiagaraComponent;
class UPointLightComponent;
class URuinControlComponent;
class URuinPanelComponent;
class URuinView;
class USkyLightComponent;
class UStaticMesh;
class UStaticMeshComponent;
struct FRuinOutline;
struct FRuinShape;

/** One of the page's shapes, as a thing in the world. */
struct FMakingPiece
{
	UStaticMeshComponent* Body = nullptr;
	UMaterialInstanceDynamic* Look = nullptr;
	uint32 Key = 0;
	/** How thick it is, and how far in front of the page, in centimeters. */
	float Deep = 1;
	float Off = 0;
};

/** One contour of a letter, with beads on it. */
struct FMakingString
{
	AActor* Path = nullptr;
	FTransform From;
	ACEClonerActor* Cloner = nullptr;
	int32 Count = 0;
	bool bSet = false;
};

struct FMakingLine
{
	float Start = 0;
	float End = 0;
	FString Words;
};

/** The set, its props and what happens on it. */
UCLASS()
class AMaking : public AActor
{
	GENERATED_BODY()

public:
	AMaking();
	virtual void Tick(float DeltaTime) override;

	FString Scene;
	TArray<FMakingLine> Lines;
	float Total = 10;
	/** The scene's clock: less than 0 while it gets ready, off camera. */
	double Clock = -1;
	double Before = -1;

	UPROPERTY()
	TObjectPtr<AFireflyMenu> Menu;
	UPROPERTY()
	TObjectPtr<AFireflyPlayer> Player;

	/** How long a scene gets ready for. */
	static float Warm(const FString& Scene);

private:
	struct FView { double When; FVector Stand, Look; float Fov = 60; };

	void Begin();
	void Play01(); void Play02(); void Play03(); void Play04(); void Play05();
	void Play06(); void Play07(); void Play08(); void Play09(); void Play10(); void Play11();
	void Say();

	bool At(double When) const { return Before < When && Clock >= When; }
	/** From 0 to 1 over a stretch of time, eased. */
	float Ease(double From, double To) const;
	float Starts(int32 Line) const { return Lines.IsValidIndex(Line) ? Lines[Line].Start : 0; }
	float Ends(int32 Line) const { return Lines.IsValidIndex(Line) ? Lines[Line].End : 0; }
	/** When the narrator is so much of the way through a line. */
	double During(int32 Line, float Share) const { return FMath::Lerp(Starts(Line), Ends(Line), Share); }
	void Shoot(TConstArrayView<FView> Views);
	void Tap(double When, const FKey& Key);
	void PointTo(const FString& Id, float Speed = 3.2f);

	void Studio(bool bOn);
	/** The page itself, where the swarm is: 0 hides it. */
	void ShowPage(float Opacity, float Brightness = 1);
	void PlaceSwarm(const FVector& Origin, const FVector& AcrossPage, const FVector& UpPage, float Size = 1);
	void SwarmOnPage(float Off = 0);
	void Strut(UStaticMeshComponent* Part, const FVector& From, const FVector& To, float Thick);

	UMaterialInstanceDynamic* Look(const TCHAR* Name);
	UMaterialInstanceDynamic* Solid(const FLinearColor& Color, float Rough, float Metal, float Glow = 0);
	UStaticMeshComponent* Put(const TCHAR* Shape, UMaterialInstanceDynamic* With, const FVector& Place, const FVector& Scale, const FRotator& Turn = FRotator::ZeroRotator, USceneComponent* On = nullptr);
	URuinPanelComponent* Panel(const TCHAR* Page, FIntPoint Size, float Width, const FVector& Place, const FRotator& Turn);
	URuinPanelComponent* Label(const FString& Text, float Width, const FVector& Place, const FRotator& Turn = FRotator::ZeroRotator);
	void Fade(URuinPanelComponent* Which, float To);

	UStaticMesh* TileMesh();
	UStaticMesh* FlowerMesh();
	UInstancedStaticMeshComponent* Grid(UStaticMesh* Mesh, const TCHAR* Material, const FTransform& On, FVector2D Size, float Wild);
	void MakeFirefly();
	void MoveFirefly(const FVector& Place, const FRotator& Turn, float Flap, const FLinearColor& Light, float Glow);
	void MakeLever();

	// What's made of the page's shapes: MakingShapes.cpp.

	/** A shape's outline as a solid thing, one deep: what's drawn in it is Y and Z. A stroke is a tube. */
	UStaticMesh* Solidify(const FRuinOutline& Outline, float Bevel);
	/** The points that make its curves, and the lines to them. */
	UStaticMesh* Handles(const FRuinOutline& Outline, float Size);
	/** Where a shape is in the world, so many centimeters thick, and so far in front of the page. */
	FTransform PlaceOf(const FRuinShape& Shape, float Deep, float Off = 0) const;
	/** A thing for each of the page's shapes, that follows it. Says how each is: false leaves it out. */
	void Shapes(const TCHAR* Material, TFunctionRef<bool(const FRuinShape& Shape, FMakingPiece& Piece)> Each);
	void NoShapes();
	/** How far out of the page a shape is, in centimeters: its element's --lift. */
	float LiftOf(int32 LitShape) const;
	/** The frame around an element, as layout made it, or a box from there to so far in front of it. */
	void Frame(const FString& Id, float Off, float Glow, const FLinearColor& Color, float Deep = 0);
	/** Beads along the letters, by Motion Design's cloners, and an effector for each button, that pushes its beads out by its --lift. */
	void Beads(bool bSeen);
	void NoBeads();
	void Flowers();
	void Bloom(double From, double Until);
	/** The first shape of an element that's a letter. */
	const FRuinShape* LetterOf(const FString& Id, int32 Nth = 0) const;

	TMap<FString, FMakingPiece> Pieces;
	TMap<uint32, UStaticMesh*> Solids;
	TMap<FString, TArray<UStaticMeshComponent*>> Frames;
	TMap<FString, FMakingString> Strings;
	/** Each flower's letter, by name. */
	TArray<FString> Stalks;
	TArray<FVector2D> Roots;
	TArray<FTransform> Beds;
	TArray<float> Risen;
	FVector Hand = FVector(0, -90, 110);
	bool bBegun = false;
	float Delta = 0;

	UPROPERTY()
	TObjectPtr<UNiagaraComponent> Swarm;
	UPROPERTY()
	TObjectPtr<URuinView> Caption;
	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Room;
	UPROPERTY()
	TObjectPtr<UStaticMeshComponent> Floor;
	UPROPERTY()
	TObjectPtr<USkyLightComponent> Fill;
	UPROPERTY()
	TArray<TObjectPtr<UPointLightComponent>> Lamps;
	UPROPERTY()
	TArray<TObjectPtr<UObject>> Kept;
	UPROPERTY()
	TMap<FString, TObjectPtr<ACEEffectorActor>> Effectors;
	UPROPERTY()
	TArray<TObjectPtr<URuinPanelComponent>> Panels;
	UPROPERTY()
	TArray<TObjectPtr<UInstancedStaticMeshComponent>> Grids;
	UPROPERTY()
	TArray<TObjectPtr<UStaticMeshComponent>> Parts;
	UPROPERTY()
	TObjectPtr<USceneComponent> Bug;
	UPROPERTY()
	TArray<TObjectPtr<USceneComponent>> Wings;
	UPROPERTY()
	TObjectPtr<UPointLightComponent> Tail;
	UPROPERTY()
	TObjectPtr<UMaterialInstanceDynamic> TailLook;
	UPROPERTY()
	TObjectPtr<URuinControlComponent> Lever;
	UPROPERTY()
	TObjectPtr<UMaterialInstanceDynamic> MoonLook;
};

/** Runs a scene and takes its pictures. */
UCLASS()
class UMakingFilm : public UTickableWorldSubsystem
{
	GENERATED_BODY()

public:
	virtual bool DoesSupportWorldType(const EWorldType::Type WorldType) const override;
	virtual bool ShouldCreateSubsystem(UObject* Outer) const override;
	virtual void OnWorldBeginPlay(UWorld& InWorld) override;
	virtual void Tick(float DeltaTime) override;
	virtual TStatId GetStatId() const override;

private:
	void Keep(int32 Width, int32 Height, const TArray<FColor>& Colors);

	FString Folder;
	TArray<float> Shots;
	int32 Frame = 0;
	/** Pictures on their way to the disk. */
	std::atomic<int32> Saving = 0;
	UPROPERTY()
	TObjectPtr<AMaking> Making;
};
