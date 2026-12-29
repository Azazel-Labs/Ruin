#include "Clicks.h"

#include "Audio.h"
#include "Components/AudioComponent.h"
#include "GameFramework/Actor.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Sound/SoundWaveProcedural.h"

static constexpr int32 Rate = 48000;

void FMagpieClicks::Start(AActor* Owner)
{
	const TCHAR* const Kinds[] = { TEXT("down"), TEXT("up"), TEXT("tick") };
	for (int32 Kind = 0; Kind < 3; ++Kind)
	{
		for (int32 Take = 0; Take < 3; ++Take)
		{
			const FString File = FPaths::ProjectDir() / FString::Printf(TEXT("Sounds/%s-%d.wav"), Kinds[Kind], Take + 1);
			TArray<uint8> Bytes;
			FWaveModInfo Wave;
			if (!FFileHelper::LoadFileToArray(Bytes, *File) || !Wave.ReadWaveInfo(Bytes.GetData(), Bytes.Num()) || *Wave.pSamplesPerSec != Rate || *Wave.pChannels != 1 || *Wave.pBitsPerSample != 16)
			{
				UE_LOG(LogTemp, Warning, TEXT("MAGPIE: no sound of 48 kHz, 16 bits and one channel in %s"), *File);
				continue;
			}
			Made[Kind][Take].Append(reinterpret_cast<const int16*>(Wave.SampleDataStart), Wave.SampleDataSize / sizeof(int16));
		}
	}
	for (int32 I = 0; I < 6; ++I)
	{
		USoundWaveProcedural* Wave = NewObject<USoundWaveProcedural>(Owner);
		Wave->SetSampleRate(Rate);
		Wave->NumChannels = 1;
		Wave->Duration = INDEFINITELY_LOOPING_DURATION;
		Wave->bLooping = true;
		UAudioComponent* From = NewObject<UAudioComponent>(Owner);
		From->bAutoDestroy = false;
		From->bOverrideAttenuation = true;
		From->AttenuationOverrides.bSpatialize = true;
		From->AttenuationOverrides.bAttenuate = true;
		From->AttenuationOverrides.AttenuationShapeExtents = FVector(250);
		From->AttenuationOverrides.FalloffDistance = 1500;
		From->SetSound(Wave);
		From->RegisterComponent();
		From->Play();
		Voices.Add({ From, Wave });
	}
}

void FMagpieClicks::Play(EMagpieSound Sound, const FVector& Where, float Loud, const FString& Of)
{
	++Played;
	UE_LOG(LogTemp, Display, TEXT("MAGPIE: %.2f s: %s %s, %.2f loud"), Clock, *Of, Sound == EMagpieSound::Down ? TEXT("clicks, going in") : Sound == EMagpieSound::Up ? TEXT("clicks, going out") : TEXT("ticks"), Loud * Volume);
	if (Voices.IsEmpty()) { return; }
	FVoice& Voice = Voices[Next % Voices.Num()];
	const TArray<int16>& Line = Made[(int32)Sound][Next % 3];
	++Next;
	if (!Voice.From.IsValid() || !Voice.Wave.IsValid()) { return; }
	Voice.From->SetWorldLocation(Where);
	Voice.From->SetVolumeMultiplier(Loud * Volume);
	// A line that's behind would play it late.
	if (Voice.Wave->GetAvailableAudioByteCount() > Rate / 2) { Voice.Wave->ResetAudio(); }
	Voice.Wave->QueueAudio(reinterpret_cast<const uint8*>(Line.GetData()), Line.Num() * sizeof(int16));
}
