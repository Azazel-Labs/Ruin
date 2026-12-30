// A game's save menu that's a tape deck: each saved game is a cassette. Put one in and press Play to go on with it, hold Record
// to save, wind back to an earlier save, turn the cassette over for the settings, and name a blank one with the label maker.

#pragma once

#include "CoreMinimal.h"
#include "Clicks.h"
#include "GameFramework/Actor.h"
#include "MagpieMenu.generated.h"

class AMagpiePage;

/** What a tape has of a game that was saved: one for each time it was. */
struct FMagpieSave
{
	FString Place;
	int32 Minutes = 0;
};

struct FMagpieTape
{
	/** Empty on a blank one. */
	FString Name, Color;
	TArray<FMagpieSave> Saves;
	int32 At = 0;
	AMagpiePage* Page = nullptr;
	/** How far it's pulled out of the shelf, from 0 to 1. */
	double Pulled = 0;
};

UCLASS()
class AMagpieMenu : public AActor
{
	GENERATED_BODY()
public:
	AMagpieMenu();
	virtual void BeginPlay() override;
	virtual void Tick(float DeltaTime) override;

	/** The pointer's ray, and its button. */
	void Point(const FVector& From, const FVector& Way);
	void Press(bool bDown);
	void Unpoint();
	/** The keyboard's and a gamepad's keys. False for one that nothing here is done with. */
	bool Key(const FKey& Key, bool bDown);
	void Axis(const FKey& Key, float Value);

	/** The middle of what has this name: a tape's number (`tape2`), or an `id` on the deck or the label maker (`k-a`). */
	bool FrontOf(const FString& Id, FVector& Where, bool bThumb = false) const;
	bool IsWhole() const;
	void Report() const;

	/** Where the settings have them, from 0 to 1. */
	double Light = 0.55, Warm = 0.5;
	/** Whether a blank tape is being named: the camera looks at the label maker then. */
	bool IsNaming() const { return bNaming; }
	bool IsServiced() const { return Serviced == 1; }
	/** Whether the card with the keys' CSS is out: what's typed goes into it. */
	bool IsStyling() const { return Serviced == 2; }
	void Type(const FString& Text);
	FMagpieClicks Clicks;
	double Clock = 0;

private:
	struct FPose { FVector At; FQuat Turn; };
	/** Part of a tape's way through the air. */
	struct FMove { FPose To; double Seconds = 0.4, High = 0; TFunction<void()> Then; };
	enum class EWhere { Shelf, Deck, Maker };

	void Pushed(const FString& Key);
	void Typed(const FString& Letter);
	void Go(EWhere To);
	void Pick(int32 Tape);
	void Insert(int32 Tape);
	void Eject(TFunction<void()> Then = nullptr);
	void TurnOver();
	void Name();
	void Named(bool bKeep);
	void Wind(int32 Way);
	void Saved();
	void ShowTape(FMagpieTape& Tape);
	void ShowDeck();
	void Service();
	void Fly(float DeltaTime);
	void Settings();
	void Style(float DeltaTime);
	void Load();
	void Store() const;
	FPose OnShelf(int32 Tape) const;
	FPose InBay(double High) const;
	FMagpieTape* In() { return Loaded >= 0 ? &Tapes[Loaded] : nullptr; }
	static FString Hours(int32 Minutes);

	UPROPERTY() TObjectPtr<AMagpiePage> Deck;
	UPROPERTY() TObjectPtr<AMagpiePage> Shelf;
	UPROPERTY() TObjectPtr<AMagpiePage> Maker;
	UPROPERTY() TObjectPtr<AMagpiePage> Card;
	UPROPERTY() TArray<TObjectPtr<AMagpiePage>> Pages;
	TArray<FMagpieTape> Tapes;
	/** The tape in the bay or on its way there, the one that flies, and the one that's picked on the shelf. */
	int32 Loaded = -1, Flying = -1, Picked = -1;
	bool bSeated = false, bSideB = false, bPlaying = false, bNaming = false, bFocus = false;
	TArray<FMove> Moves;
	FPose From;
	double Moved = 0;
	EWhere Where = EWhere::Shelf;
	/** What the pointer is on, and what it pressed. */
	AMagpiePage* Pointed = nullptr;
	AMagpiePage* Held = nullptr;
	/** The counter: what it shows, and what it goes to. */
	double Count = 0, CountTo = 0;
	int32 Shown = -1;
	double Recorded = 0, Said = 0;
	FString Typing;
	TMap<FString, double> Tapped;
	/** What the service switch is at: put together, taken apart, or with its CSS out. */
	int32 Serviced = 0;
	double ServiceAt = 0, CardAt = 0;
	/** The CSS that the deck has from the card. */
	FString Styled;
};
