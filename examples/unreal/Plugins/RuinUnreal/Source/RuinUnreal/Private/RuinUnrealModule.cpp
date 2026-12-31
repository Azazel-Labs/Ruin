#include "Modules/ModuleManager.h"
#include "Ferreal/FerrealRuinUnreal.h"
#include "RuinCook.h"
#include "RuinPages.h"
#include "RuinWorldDraw.h"

class FRuinUnrealModule : public IModuleInterface
{
public:
	virtual void StartupModule() override
	{
		Ferreal::RuinUnreal::Register();
		RuinCook::Start();
	}

	virtual void ShutdownModule() override
	{
		RuinPages::Stop();
		RuinCook::Stop();
		RuinWorldDraw::Stop();
	}
};

IMPLEMENT_MODULE(FRuinUnrealModule, RuinUnreal)
