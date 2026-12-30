#include "FireflyTimes.h"

#include "Misc/CommandLine.h"
#include "Misc/Parse.h"
#include "Misc/Paths.h"

CSV_DEFINE_CATEGORY(Fireflies, true);

static FString File()
{
	FString Name;
	FParse::Value(FCommandLine::Get(), TEXT("FireflyTimes="), Name);
	return Name;
}

bool FFireflyTimes::Wanted()
{
	return !File().IsEmpty();
}

void FFireflyTimes::Follow(double Clock, double From, double To)
{
#if CSV_PROFILER
	static bool bBegun = false, bEnded = false;
	FCsvProfiler* Csv = FCsvProfiler::Get();
	if (!bBegun && Clock >= From)
	{
		bBegun = true;
		Csv->BeginCapture(-1, FPaths::GetPath(File()), FPaths::GetCleanFilename(File()));
	}
	CSV_CUSTOM_STAT(Fireflies, Clock, float(Clock), ECsvCustomStatOp::Set);
	if (bBegun && !bEnded && Clock >= To)
	{
		bEnded = true;
		Csv->EndCapture();
	}
	else if (bEnded && !Csv->IsCapturing() && !Csv->IsWritingFile() && !Csv->IsEndCapturePending())
	{
		FPlatformMisc::RequestExit(false);
	}
#endif
}
