#pragma once

#include "CoreMinimal.h"

class FConfigCacheIni;

/**
 * Cooks the game's pages when Unreal cooks the game, so that it reads them rather than parse them. A page of a folder that's
 * packaged ("Additional Non-Asset Directories to Package") gets `menu.html.cooked` beside it in the cooked game, never in the
 * project. It's made at each cook: nothing is kept from the last, so a page or a Ruin that changed leaves nothing old.
 */
namespace RuinCook
{
	void Start();
	void Stop();
#if WITH_EDITOR
	/** The pages in the folders of the project's that are packaged by these settings, by their whole paths. */
	TArray<FString> Pages(FConfigCacheIni* Config);
#endif
}
