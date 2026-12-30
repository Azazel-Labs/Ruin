#include "Modules/ModuleManager.h"

#include "RuinKeys.h"

THIRD_PARTY_INCLUDES_START
#include "ruin_kit.h"
THIRD_PARTY_INCLUDES_END

const TCHAR* WhyNoRuin()
{
	// The library itself is asked, once: the build has compared only the package's manifest.
	static const FString Why = UTF8_TO_TCHAR(ruin_kit_check());
	return Why.IsEmpty() ? nullptr : *Why;
}

IMPLEMENT_MODULE(FDefaultModuleImpl, RuinKit)
