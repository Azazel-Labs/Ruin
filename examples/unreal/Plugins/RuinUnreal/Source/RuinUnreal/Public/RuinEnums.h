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

/** How long input waits before it means something: see URuinViewBase::SetInputTime. */
UENUM(BlueprintType)
enum class ERuinInputTime : uint8
{
	/** A gamepad's direction that's held, before it repeats: 0.4 seconds. */
	FirstRepeat,
	/** Then, between repeats: 0.1. */
	Repeat,
	/** A finger held still, before it selects the word under it or is a long press: 0.5. */
	Hold,
	/** How soon a second click has to come to make a double click: 0.5. */
	MultiClick,
	/** How soon after a press another one of the same is a shaking hand's, and ignored: 0, which ignores none. */
	Again,
	/** How long a pointer rests on a control before that presses it: 0, which never does. */
	Rest,
	/** How long the focus stays on each control before it goes on by itself, for playing with one switch: 0, which stays. */
	Scan,
};
