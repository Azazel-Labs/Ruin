#pragma once

#include "Core/Delegates/Delegate.h"
#include "Core/Module/ModuleInterface.h"
#include "Core/Object/ObjectHandleTyped.h"

namespace Lumina
{
    class CWorld;

    // Opens an empty world once the project is loaded. COrrery, a subsystem of every world, fills it.
    class RUINWORLD_API FRuinWorldModule : public IModuleInterface
    {
    public:

        void StartupModule() override;
        void ShutdownModule() override;

    private:

        void OpenWorld();

        FDelegateHandle          Loaded;
        TStrongObjectPtr<CWorld> World;
    };
}
