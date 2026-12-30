// What the plugin's functions take where a bool wouldn't say what it's for: in C++ and in Blueprints.

#pragma once

#include "CoreMinimal.h"
#include "RuinEnums.generated.h"

/** What a key or a button did. */
UENUM(BlueprintType)
enum class ERuinPress : uint8
{
	/** It was let go. */
	Up,
	/** It was pressed. */
	Down,
	/** It's still held: a key that the system's key repeat sent again. A button that says so does nothing. */
	Held,
};

/** Whether a pointer's ray meets what it's pointing at. */
UENUM(BlueprintType)
enum class ERuinAim : uint8
{
	On,
	/** Beside it, as while something pressed there is still held. */
	Off,
};

/** What a texture's alpha means where it's a picture on a page. */
UENUM(BlueprintType)
enum class ERuinAlpha : uint8
{
	/** Nothing: the picture covers what's behind it. */
	Opaque,
	/** What's behind shows through. The colors are premultiplied, as in a render target of Ruin's own. */
	Transparent,
};

/** What a page keeps from what's behind it: the game, Unreal's own widgets and other pages. */
UENUM(BlueprintType)
enum class ERuinTakes : uint8
{
	/** The mouse and touches where it shows something, and all over it when its html or body has a background or a modal
	 * dialog is open. */
	Shown,
	/** The mouse and touches anywhere on it, and every key from the pages behind it, as a window does. */
	Everywhere,
	/** Nothing. It hears all that comes to it, and so does what's behind it. */
	Nothing,
};

/** What a call that sets something did. */
UENUM(BlueprintType)
enum class ERuinChange : uint8
{
	/** Nothing: it can't be that. What was set before stays. */
	Failed,
	Changed,
	/** It was that already. */
	Unchanged,
};
