**Unreal: pages share the screen, and the player's input.** Lay one page over another, or over Unreal's own widgets, each as big
as the screen: a click goes to what shows under it, and through the empty parts to what's behind. `SetTakes` has a page keep every
click, as a window does, or none, and `ERuinPage::Watch` opens one that only watches. A HUD made of three pages hears the keys of
its buttons (`accesskey`) as one page would.

**Unreal: the setup comes with your first page.** `Pages/first_page.html` is there to start from, and the plugin's README shows it
from a level in three steps of Blueprint, or a few lines of C++.
