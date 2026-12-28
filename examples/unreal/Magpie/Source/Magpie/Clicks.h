// The deck's sounds, recorded from a real one (Sounds/README.md): a key going down, coming up, and a slider's detents.

#pragma once

#include "CoreMinimal.h"

class UAudioComponent;
class USoundWaveProcedural;

enum class EMagpieSound : uint8 { Down, Up, Tick };

/** A few voices that always play, silent until something is put in them: a click starts with the next buffer. */
class FMagpieClicks
{
public:
	void Start(AActor* Owner);
	/** Of is for the log, which the film's sound is made from. */
	void Play(EMagpieSound Sound, const FVector& Where, float Loud = 1, const FString& Of = FString());
	int32 Played = 0;
	/** How loud they all are, and the film's time. */
	float Volume = 1;
	double Clock = 0;

private:
	struct FVoice { TWeakObjectPtr<UAudioComponent> From; TWeakObjectPtr<USoundWaveProcedural> Wave; };
	TArray<FVoice> Voices;
	/** Three of each, so that the same key doesn't sound the same twice. */
	TArray<int16> Made[3][3];
	int32 Next = 0;
};
