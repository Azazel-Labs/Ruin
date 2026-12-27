#include "Modules/ModuleManager.h"
#include "Ferreal/FerrealRuinUnreal.h"
#include "RuinWorldDraw.h"

class FRuinUnrealModule : public IModuleInterface
{
public:
	virtual void StartupModule() override
	{
		Ferreal::RuinUnreal::Register();
	}

	virtual void ShutdownModule() override
	{
		RuinWorldDraw::Stop();
	}
};

IMPLEMENT_MODULE(FRuinUnrealModule, RuinUnreal)
