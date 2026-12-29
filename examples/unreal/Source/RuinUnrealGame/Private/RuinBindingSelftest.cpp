#include "RuinBindingSelftest.h"

#include "Engine/World.h"
#include "GameFramework/PlayerController.h"
#include "HAL/FileManager.h"
#include "Misc/FileHelper.h"
#include "Misc/OutputDevice.h"
#include "Misc/Paths.h"
#include "UObject/StrongObjectPtr.h"

#include "Ferreal/RuinView.h"
#include "RuinInputMethod.h"

void URuinBindingCheck::SetNick(const FString& Now)
{
	Did += Nick + TEXT(" to ") + Now + TEXT(";");
	Nick = Now;
}

void URuinBindingCheck::Drop(int32 Row)
{
	Did += TEXT("drop ") + Things[Row].Name + TEXT(";");
	Things.RemoveAt(Row);
}

void URuinBindingCheck::Look(FRuinCheckThing Thing)
{
	Did += FString::Printf(TEXT("look %s %d;"), *Thing.Name, Thing.Price);
}

void URuinBindingCheck::Inspect(const FRuinCheckThing& Thing)
{
	Did += TEXT("inspect ") + Thing.Name + TEXT(";");
}

void URuinBindingCheck::Hear(URuinCheckBird* Bird)
{
	Did += TEXT("hear ") + Bird->Song + TEXT(";");
	Bird->Song = TEXT("caw");
}

void URuinBindingCheck::Pick(int32 Number, ERuinCheckMood How, bool bSure)
{
	Did += FString::Printf(TEXT("pick %d %s%s;"), Number, How == ERuinCheckMood::Calm ? TEXT("calm") : TEXT("cross"), bSure ? TEXT(" sure") : TEXT(""));
}

void URuinBindingCheck::Take(FName Key, FRuinCheckThing Thing)
{
	Did += FString::Printf(TEXT("take %s %s;"), *Key.ToString(), *Thing.Name);
}

/** A page of the game's, and what the log says of it. */
struct FRuinCheckPage : FOutputDevice
{
	FRuinCheckPage(const TCHAR* Name, const TCHAR* Html) : Game(NewObject<URuinBindingCheck>()), View(NewObject<URuinView>())
	{
		Game->Things = { { TEXT("Lamp"), 12 }, { TEXT("Rope"), 5 }, { TEXT("Map"), 40 } };
		Game->Best = { TEXT("Crown"), 900 };
		Game->Numbers = { 7, 8 };
		Game->Tags = { TEXT("old"), TEXT("rare") };
		Game->Prices = { { TEXT("Oil"), 4 }, { TEXT("Ink"), 9 } };
		// One that's gone leaves a gap.
		Game->Stock = { { 1, { TEXT("Pin"), 1 } }, { 30, { TEXT("Axe"), 7 } }, { 4, { TEXT("Saw"), 8 } } };
		Game->Stock.Remove(1);
		for (int32 I = 0; I < 2; ++I) { Game->Birds.Add(NewObject<URuinCheckBird>(Game.Get())); }
		GLog->AddOutputDevice(this);
		Page = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / Name);
		FFileHelper::SaveStringToFile(Html, *Page);
		View->OpenPage(Page);
		View->Bind(Game.Get());
		Frame();
	}

	virtual ~FRuinCheckPage() override
	{
		GLog->RemoveOutputDevice(this);
		View->Bind(nullptr);
		IFileManager::Get().Delete(*Page);
	}

	virtual void Serialize(const TCHAR* Text, ELogVerbosity::Type Verbosity, const FName& Category) override
	{
		if (Verbosity <= ELogVerbosity::Warning && Category == TEXT("LogRuin")) { Said += FString(Text) + TEXT("\n"); }
	}

	void Frame()
	{
		Time += 1 / 60.0;
		View->Frame(800, 800, 1, Time);
		View->RunHandlers();
		GLog->Flush();
	}

	void Press(const TCHAR* Id)
	{
		View->FocusElement(Id);
		View->KeyOrPadInput(EKeys::Enter, FString(), ERuinPress::Down, 0);
		View->KeyOrPadInput(EKeys::Enter, FString(), ERuinPress::Up, 0);
		Frame();
	}

	void Type(const TCHAR* Id, const TCHAR* Letters)
	{
		View->FocusElement(Id);
		// Ctrl.
		View->KeyOrPadInput(EKeys::A, FString(), ERuinPress::Down, 2);
		View->KeyOrPadInput(EKeys::A, FString(), ERuinPress::Up, 2);
		View->TextInput(Letters);
		Frame();
	}

	/** What the game was called with since the last time. */
	FString Did() { return MoveTemp(Game->Did); }

	TStrongObjectPtr<URuinBindingCheck> Game;
	TStrongObjectPtr<URuinView> View;
	FString Page;
	FString Said;
	double Time = 0;
};

/** Whether the element was drawn in the last frame. */
static FString ShownText(const FRuinCheckPage& Page, const TCHAR* Id)
{
	return Page.View->DrawnRect(Id).IsEmpty() ? TEXT("hidden") : TEXT("shown");
}

/** A menu shows the cursor until it's closed, or until what it's bound to is gone. */
static FString CheckMenu(UWorld* World)
{
	APlayerController* Player = World->GetFirstPlayerController();
	if (!Player || !World->GetGameViewport()) { return TEXT("binding: there's no screen to show a menu on; "); }
	const FString File = TEXT("Saved/menu.html");
	const FString Page = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / File);
	FFileHelper::SaveStringToFile(TEXT("<p>{{max_health}}</p>"), *Page);
	const bool bBefore = Player->bShowMouseCursor;
	Player->SetShowMouseCursor(false);
	FString Shown;
	const auto Look = [&] { Shown += Player->bShowMouseCursor ? TEXT("shown;") : TEXT("hidden;"); };
	TStrongObjectPtr<URuinBindingCheck> Game(NewObject<URuinBindingCheck>(World));
	URuinViewBase* View = URuinViewBase::ShowPage(Game.Get(), File);
	Look();
	View->Close();
	View = URuinViewBase::ShowPage(Game.Get(), File, ERuinPage::Menu);
	Look();
	View->Close();
	Look();
	const TStrongObjectPtr<URuinViewBase> Left(URuinViewBase::ShowPage(Game.Get(), File, ERuinPage::Menu));
	Look();
	Game->MarkAsGarbage();
	Left->Frame(800, 800, 1, 0);
	Look();
	IFileManager::Get().Delete(*Page);
	Player->SetShowMouseCursor(bBefore);
	return Shown == TEXT("hidden;shown;hidden;shown;hidden;") ? FString() : TEXT("binding: a menu's cursor: ") + Shown + TEXT(" ");
}

FString CheckRuinBinding(UWorld* World)
{
	FString Wrong = CheckMenu(World);
	const auto Need = [&Wrong](const FString& Is, const TCHAR* Wanted)
	{
		if (Is != Wanted) { Wrong += FString::Printf(TEXT("binding: \"%s\", not \"%s\"; "), *Is, Wanted); }
	};

	FRuinCheckPage Page(TEXT("binding.html"), TEXT(R"html(<body style="margin: 0; font: 16px sans-serif">
<button id="values" data-on-activated="see(max_health + ' ' + maxHealth + ' ' + speed + ' ' + (open ? 'open' : 'shut') + (locked ? ' locked' : '') + (lit ? ' lit ' : ' ') + title + ' ' + place + ' ' + mood + ' ' + total + ' ' + coins(total))">Values</button>
<button id="hurt" data-if="!bears(55)" data-on-activated="see(bears(20) + ' ' + bears(55))">Hurt {{twice(4)}}</button>
<button id="records" data-on-activated="see(best.name + ' ' + best.price + ' ' + best.weight + ' ' + (maybe ? maybe : 'none') + ' ' + (chosen ? chosen.song : 'nobody'))">Records</button>
<p><button data-for="thing, row in things" data-attr-id="thing.name" data-on-activated="drop(row)">{{thing.name}}</button></p>
<p><button data-for="thing in things" data-attr-id="'look-' + thing.name" data-on-activated="look(thing)">Look</button></p>
<p><button data-for="thing in things" data-attr-id="'inspect-' + thing.name" data-on-activated="inspect(thing)">Inspect</button></p>
<p><button data-for="n in numbers" data-attr-id="'n' + n" data-on-activated="pick(n, 'Calm', true)">{{n}}</button></p>
<p><button data-for="bird, i in birds" data-attr-id="'bird-' + i" data-on-activated="hear(bird)">{{bird.song}}</button></p>
<p><button data-for="tag, i in tags" data-attr-id="'tag-' + i" data-on-activated="see(tag)">{{tag}}</button></p>
<p><button data-for="entry, i in prices" data-attr-id="'price-' + i" data-on-activated="see(entry.key + ' ' + entry.value)">{{entry.key}}</button></p>
<p><button data-for="entry, i in stock" data-attr-id="'stock-' + i" data-on-activated="take(entry.key, entry.value)">{{entry.value.name}}</button></p>
<ul id="shop"><li data-for="thing in things" data-key="thing.price" data-attr-title="thing.name">{{thing.name}}</li></ul>
<input id="nick" data-value="nick"><input id="volume" data-value="volume">
</body>)html"));
	URuinBindingCheck& Game = *Page.Game;
	Page.Press(TEXT("values"));
	Need(Page.Did(), TEXT("60 60 0.1 open lit Ada Quay Cross 63 63c;"));
	Page.Press(TEXT("records"));
	Need(Page.Did(), TEXT("Crown 900 3 none nobody;"));
	for (const TCHAR* Id : { TEXT("tag-0"), TEXT("tag-1"), TEXT("price-0"), TEXT("price-1"), TEXT("stock-0"), TEXT("stock-1") }) { Page.Press(Id); }
	Need(Page.Did(), TEXT("old;rare;Oil 4;Ink 9;take 30 Axe;take 4 Saw;"));

	Need(ShownText(Page, TEXT("hurt")), TEXT("hidden"));

	// What changes is on the page a frame later, and nobody has to say so.
	Game.MaxHealth = 50;
	Game.bOpen = false;
	Game.bLocked = true;
	Game.Maybe = 3;
	Game.Chosen = Game.Birds[1];
	Game.Mood = ERuinCheckMood::Calm;
	Page.Frame();
	Page.Press(TEXT("values"));
	Page.Press(TEXT("records"));
	Need(Page.Did(), TEXT("50 50 0.1 shut locked lit Ada Quay Calm 53 53c;Crown 900 3 3 coo;"));
	// A function that reads the object is asked again each frame, and a static one only about another number.
	Need(ShownText(Page, TEXT("hurt")), TEXT("shown"));
	Page.Press(TEXT("hurt"));
	Need(Page.Did(), TEXT("true false;"));
	Need(FString::Printf(TEXT("asked %d times"), URuinBindingCheck::Asked), TEXT("asked 1 times"));

	// Each argument is what it is in the game, and what was drawn, though the game has changed its list since.
	for (const TCHAR* Id : { TEXT("look-Map"), TEXT("inspect-Rope"), TEXT("n8"), TEXT("bird-1") }) { Page.Press(Id); }
	Game.Things.RemoveAt(0);
	Page.Press(TEXT("Rope"));
	Need(Page.Did(), TEXT("look Map 40;inspect Rope;pick 8 calm sure;hear coo;drop Rope;"));
	Need(Game.Birds[0]->Song + Game.Birds[1]->Song, TEXT("coocaw"));

	Page.Type(TEXT("nick"), TEXT("Grace"));
	Page.Type(TEXT("volume"), TEXT("70"));
	// No byte has this, so the game keeps its own.
	Page.Type(TEXT("volume"), TEXT("700"));
	Need(Page.Did(), TEXT("Al to Grace;"));
	Need(FString::FromInt(Game.Volume), TEXT("70"));

	// An element and a row are kept by name.
	const FRuinElement Map = Page.View->Row(TEXT("shop"), 40), Hurt = Page.View->Element(TEXT("hurt")), None = Page.View->Row(TEXT("shop"), TEXT("axe"));
	FBox2D Before, After;
	Need(FString::Printf(TEXT("%s %d%d%d"), *Map.GetName(), Map.Exists(), Hurt.Exists(), None.Exists()), TEXT("shop 40 110"));
	const bool bBefore = Map.GetRect(Before);
	Game.Things.Insert({ TEXT("Bow"), 3 }, 0);
	Page.Frame();
	const bool bAfter = Map.GetRect(After);
	Need(FString::Printf(TEXT("%d%d%d"), bBefore, bAfter, After.Min.Y > Before.Min.Y), TEXT("111"));
	Need(FString::Printf(TEXT("%d%d%d"), Map.SetStyle(TEXT("display"), TEXT("none")), Hurt.SetClass(TEXT("on")), None.SetText(TEXT("x"))), TEXT("110"));
	Page.Frame();
	Need(FString::Printf(TEXT("%d%d%d"), Map.Exists(), Map.GetRect(After), None.Focus()), TEXT("100"));
	Need(FString::Printf(TEXT("%d"), FRuinElement().SetText(TEXT("x"))), TEXT("0"));
	Game.Things.RemoveAt(0);

	// An input method composes in the field, which has none of it until it's committed. By hand, as Windows would.
	Page.View->FocusElement(TEXT("nick"));
	Page.View->KeyInput(TEXT("End"), TEXT(""), true, false, 0);
	Page.Frame();
	Need(FString::FromInt(Page.View->TypingAt().Num()), TEXT("4"));
	const TSharedRef<FRuinInputMethod> Method = MakeShared<FRuinInputMethod>(Page.View.Get());
	Method->BeginComposition();
	Method->SetTextInRange(0, 0, TEXT("ni"));
	Page.Frame();
	Need(Page.Did(), TEXT(""));
	Method->SetTextInRange(0, 2, TEXT("\u4F60"));
	Method->EndComposition();
	Method->EndComposition();
	Page.Frame();
	Need(Page.Did(), TEXT("Grace to Grace\u4F60;"));
	Method->BeginComposition();
	Method->SetTextInRange(1, 0, TEXT("ha"));
	Method->SetTextInRange(1, 2, TEXT(""));
	Method->EndComposition();
	Page.Frame();
	Need(Page.Did(), TEXT(""));

	// Another object takes over the page, and the first hears no more of it.
	const TStrongObjectPtr<URuinBindingCheck> Second(NewObject<URuinBindingCheck>());
	Second->MaxHealth = 7;
	Page.View->Bind(Second.Get());
	Page.Frame();
	Page.Press(TEXT("values"));
	Need(Page.Did(), TEXT(""));
	Need(Second->Did, TEXT("7 7 0.1 open lit Ada Quay Cross 7 7c;"));
	Need(FString::Printf(TEXT("%d rows of the first's"), Page.View->FindElement(TEXT("Map")) != 0), TEXT("0 rows of the first's"));
	Need(Page.Said, TEXT(""));

	FRuinCheckPage Mistakes(TEXT("mistakes.html"), TEXT(R"html(<p>{{max_helth}} {{weather}}</p>
<p data-for="thing in things">{{thing.prise}}</p>
<button data-on-activated="sell(1)">Sell</button><button data-on-activated="drop()">Drop</button>
<button data-for="thing in things" data-attr-id="thing.name" data-on-activated="drop(thing)">{{thing.name}}</button>)html"));
	Mistakes.Press(TEXT("Lamp"));
	for (const TCHAR* Wanted : { TEXT("`max_helth`: URuinBindingCheck has no MaxHelth. Did you mean MaxHealth?"),
			 TEXT("`weather`: URuinBindingCheck has no Weather. It would be: UPROPERTY() int32 Weather = 0;"),
			 TEXT("`.prise`: FRuinCheckThing has no Prise. Did you mean Price?"),
			 TEXT("`sell()`: URuinBindingCheck has no method Sell. It would be: UFUNCTION() void Sell(int32 A);"),
			 TEXT("`drop()`: it's given 0 values here, and URuinBindingCheck::Drop(int32 Row) takes 1"),
			 TEXT("`drop()`: was given FRuinCheckThing, and URuinBindingCheck::Drop(int32 Row) takes int32. For its row, name it, ") })
	{
		if (!Mistakes.Said.Contains(Wanted)) { Wrong += FString::Printf(TEXT("binding: nothing said \"%s\", but \"%s\"; "), Wanted, *Mistakes.Said); }
	}
	return Wrong;
}
