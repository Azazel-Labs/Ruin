#include "RuinWorldModule.h"

#include "BindingCheck.h"
#include "Core/Application/Application.h"
#include "Core/CommandLine/CommandLine.h"
#include "Core/Engine/Engine.h"
#include "Core/Module/ModuleManager.h"
#include "Input/InputViewport.h"
#include "Log/Log.h"
#include "World/World.h"
#include "World/WorldManager.h"

using namespace Lumina;

IMPLEMENT_MODULE(FRuinWorldModule, "RuinWorld");

void FRuinWorldModule::StartupModule()
{
    Loaded = Global::GEngine->GetProjectLoadedDelegate().AddMember(this, &FRuinWorldModule::OpenWorld);
}

void FRuinWorldModule::ShutdownModule()
{
    Global::GEngine->GetProjectLoadedDelegate().Remove(Loaded);
    World = nullptr;
}

void FRuinWorldModule::OpenWorld()
{
    // -server -checkbinding: no window and no graphics card.
    if (Global::GCommandLine->Has("checkbinding"))
    {
        std::exit(CheckBinding() == 0 ? 0 : 1);
    }
    World = NewObject<CWorld>(nullptr, "Orrery", FGuid::New(), OF_Transient);
    if (Global::GWorldManager->CreateWorldContext(World.Get(), EWorldType::Game, ENetMode::Standalone) == nullptr)
    {
        LOG_ERROR("RuinWorld: the world didn't start.");
        return;
    }
    if (FInputViewport* Primary = Global::GApp ? Global::GApp->GetPrimaryViewport() : nullptr)
    {
        Primary->SetWorld(World.Get());
    }
}
