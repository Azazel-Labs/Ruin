// Unreal's keys and gamepad buttons by the names and numbers Ruin takes.

#pragma once

#include "CoreMinimal.h"

struct FKey;

/** What a key means on the player's layout ("a", "Enter"), and which key it is whatever the layout ("KeyA"). */
struct FRuinKeyNames
{
	FString Key;
	FString Code;
};

/** Character is what the key types, or empty. */
FRuinKeyNames RuinKeyNames(const FKey& Key, const FString& Character, bool bShift);

/** A gamepad button's number in the W3C standard gamepad, or INDEX_NONE. */
int32 RuinPadButton(const FKey& Key);

/** Null when the library linked is the one this plugin goes with, or what's wrong with it. */
const TCHAR* WhyNoRuin();
