#include "Modules/ModuleManager.h"
#include "Ferreal/FerrealRuinUnreal.h"

class FRuinUnrealModule : public IModuleInterface
{
public:
	virtual void StartupModule() override
	{
		Ferreal::RuinUnreal::Register();
	}
};

IMPLEMENT_MODULE(FRuinUnrealModule, RuinUnreal)
