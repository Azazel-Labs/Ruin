# Ruin {{version}} for Unreal Engine

Pages written in HTML and CSS as your game's UI, drawn by Unreal's own renderer. It's for Unreal Engine 5.8.

1. In a project of Blueprints alone, add an empty C++ class first (Tools > New C++ Class > None): Unreal builds a project's
   plugins only when the project has C++ in it. You need Visual Studio, Rider or Xcode for that, as for any C++ in Unreal.
2. Close Unreal.
3. On Windows, double-click `setup.bat` and give it the folder with your `.uproject` in it. On a Mac or Linux, run
   `./setup.sh path/to/YourGame`.
4. Build your editor as you always do. Unreal builds the plugin with it, and runs Cargo for its Rust part: 5 to 10 minutes the
   first time.

## Your first page

The setup puts one in your project, `Pages/first_page.html`. It shows two values, `{{gold}}` and the list `bag`, and calls
`buy()`: any object of yours that has those by name can show it. In the level's Blueprint (Blueprints > Open Level Blueprint):

1. Add a variable `Gold`, an Integer of 40, and a variable `Bag`, an array of Strings.
2. From *Event BeginPlay*, call **Show Page**, with `Pages/first_page.html` as its *Page*.
3. Add a custom event `Buy` that takes 12 from `Gold` and adds "Lamp" to `Bag`.

Press Play, and press B, the button's own key, to buy a lamp. Then change the HTML while the game runs, and save it. In C++, that's:

```cpp
#include "RuinViewBase.h"  // and "RuinUnreal" in your module's dependencies

UCLASS()
class AFirstPage : public AActor
{
	GENERATED_BODY()

	UPROPERTY()
	int32 Gold = 40;

	UPROPERTY()
	TArray<FString> Bag;

	UFUNCTION()
	void Buy() { Gold -= 12; Bag.Add(TEXT("Lamp")); }

	virtual void BeginPlay() override
	{
		Super::BeginPlay();
		URuinViewBase::ShowPage(this, TEXT("Pages/first_page.html"));
	}
};
```

*Kind* says what the page takes from the game. A **Hud**, the default, leaves it the mouse, the keyboard and the gamepad, but for a
button's own key. A **Menu** shows the cursor and has them all until it closes. **Watch** keeps nothing.

Leave `html` and `body` without a background in a HUD, as this one does: with one, even a see-through one, the page keeps every click
on the screen from the game. Give the background to the panels instead.

Before you package the game, add `Pages` to "Additional Non-Asset Directories to Package" in the project's packaging settings.

## What goes where

The plugin goes to `Plugins/RuinUnreal` in your project. If you build the engine itself from source, give the setup that
folder instead, and it goes to `Engine/Plugins/Runtime/RuinUnreal`, for every project to turn on.

Emoji are drawn in Google's Noto Color Emoji, which is built in and takes 5 MB. Its license goes beside your game's program
as `NotoColorEmoji-OFL.txt`: ship it too. To leave the font out, take `emoji` out of the features in
`Source/RuinUnreal/RuinUnreal.Build.cs`.

[Ruin in Unreal](https://github.com/Azazel-Labs/Ruin/blob/v{{version}}/examples/unreal/README.md) says how to use it, and has two
sample games.
