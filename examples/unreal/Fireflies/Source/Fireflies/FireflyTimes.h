// Plays the film as fast as the machine draws it, with no pictures taken, and writes what each frame took:
//
//     UnrealEditor-Cmd Fireflies.uproject -game -RenderOffscreen -ResX=1920 -ResY=1080 -FireflyTimes=a/file.csv -FireflySeconds=48
//
// It works with -Making and its scene as well. Each row has the film's own clock, so that a stretch can be looked at alone.

#pragma once

#include "CoreMinimal.h"
#include "ProfilingDebugging/CsvProfiler.h"

CSV_DECLARE_CATEGORY_EXTERN(Fireflies);

struct FFireflyTimes
{
	/** Whether the command line asks for times instead of pictures. */
	static bool Wanted();
	/** Every frame: starts at From, writes until To, and then quits. */
	static void Follow(double Clock, double From, double To);
};
