// Several pages on one screen. Slate hands the mouse to the widget in front and to nothing behind it, so a page that fills the
// screen would keep it from the pages, and from Unreal's own widgets, that show where it doesn't. This has each page there for
// the mouse only where it takes it (URuinViewBase::PointerMeets), and tells it of the rest itself. And a key that nothing with the
// focus had a use for presses the button on any page that has it as its `accesskey`, before the game hears of it.

#pragma once

#include "CoreMinimal.h"

class SRuinView;
class UGameViewportClient;
class URuinViewBase;

namespace RuinPages
{
/** The widget of a page, from when it's made. */
void Add(const TSharedRef<SRuinView>& Page);
/** The game's keys in a viewport go by the pages shown over it from now on. */
void Hear(UGameViewportClient* Viewport);
void Stop();
}
