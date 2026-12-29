#pragma once

#include "CoreMinimal.h"

struct RuinModel;

/**
 * A page's words in the player's language, from the game's own localization, where a page's messages are texts like any other:
 * in the namespace "Ruin", by their keys, or "key.title" for an attribute's. Ruin's own words, such as the "Copy" of its menus,
 * are in "RuinWords", by what they are in English.
 */
namespace RuinLanguage
{
	/**
	 * What the player reads for a message: Source, the page's own words, while the game has no translation of them. Values is a
	 * JSON object of what goes in its braces, which FText::Format fills in: "{count}|plural(one=coin,other=coins)" works, and
	 * numbers are written the language's way.
	 */
	FString Message(const FString& Key, const FString& Source, const FString& Values);
	/** What Ruin says for one of its own words. */
	FString Word(const FString& English);
	/** Has a model of Ruin's C API ask for its messages here. */
	void Install(RuinModel* Model);

	/** Another number once any text of the game's may be another: the player's language changed, or a translation was loaded. */
	uint32 Revision();
	/** The language the game's texts are in, such as "ar". Empty while it has no translation to the player's. */
	FString Language();
	bool ReadsRightToLeft();
}
