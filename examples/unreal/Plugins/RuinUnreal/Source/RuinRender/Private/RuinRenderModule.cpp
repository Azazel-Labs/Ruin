#include "Interfaces/IPluginManager.h"
#include "Misc/Paths.h"
#include "Modules/ModuleManager.h"
#include "ShaderCore.h"

#include "RuinShaders.h"

IMPLEMENT_GLOBAL_SHADER(FRuinPaintVS, "/Plugin/RuinUnreal/Private/RuinPaint.usf", "MainVS", SF_Vertex);
IMPLEMENT_GLOBAL_SHADER(FRuinPaintPS, "/Plugin/RuinUnreal/Private/RuinPaint.usf", "MainPS", SF_Pixel);
IMPLEMENT_GLOBAL_SHADER(FRuinWorldVS, "/Plugin/RuinUnreal/Private/RuinPaint.usf", "WorldVS", SF_Vertex);
IMPLEMENT_GLOBAL_SHADER(FRuinWorldPS, "/Plugin/RuinUnreal/Private/RuinPaint.usf", "WorldPS", SF_Pixel);

/**
 * Maps the plugin's Shaders folder to /Plugin/RuinUnreal, before the engine compiles its global shaders. The plugin is this
 * one or the integration kit's, which has the same module (crates/ruin-capi/kit/unreal).
 */
class FRuinRenderModule : public IModuleInterface
{
public:
	virtual void StartupModule() override
	{
		const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT(RUIN_PLUGIN));
		check(Plugin.IsValid());
		AddShaderSourceDirectoryMapping(TEXT("/Plugin/RuinUnreal"), FPaths::Combine(Plugin->GetBaseDir(), TEXT("Shaders")));
	}
};

IMPLEMENT_MODULE(FRuinRenderModule, RuinRender)
