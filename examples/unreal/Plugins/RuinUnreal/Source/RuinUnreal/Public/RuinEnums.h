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

/** How a page shows over the game. */
UENUM(BlueprintType)
enum class ERuinShowAs : uint8
{
	/** The game keeps the mouse, the keyboard and the gamepad. */
	Hud,
	/** It shows the cursor, and takes them until it closes. */
	Menu,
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
