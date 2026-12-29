#pragma once

/**
 * Has Unreal's localization gather the words of the game's pages, with those of its C++. The Localization Dashboard, and the
 * GatherText commandlet it runs, look for texts in source files, so each time they do, a page's messages are written as
 * NSLOCTEXTs to Intermediate/Ruin/Localization/Pages/menu.html.h, on the lines they're on in the page, and that folder is added
 * to those looked in. RuinLanguage shows what comes of it. A localization target that isn't to have them excludes that folder.
 */
namespace RuinGather
{
	void Start();
	void Stop();
}
