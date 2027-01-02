#include "Modules/ModuleManager.h"
#include "Ferreal/FerrealRuinUnreal.h"
#include "RuinCook.h"
#include "RuinGather.h"
#include "RuinPages.h"
#include "RuinWorldDraw.h"

class FRuinUnrealModule : public IModuleInterface
{
public:
	virtual void StartupModule() override
	{
		Ferreal::RuinUnreal::Register();
		RuinCook::Start();
		RuinGather::Start();
	}

	virtual void ShutdownModule() override
	{
		RuinGather::Stop();
		RuinPages::Stop();
		RuinCook::Stop();
		RuinWorldDraw::Stop();
	}
};

IMPLEMENT_MODULE(FRuinUnrealModule, RuinUnreal)
