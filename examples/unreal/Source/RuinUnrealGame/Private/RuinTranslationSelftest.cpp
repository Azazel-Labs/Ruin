#include "RuinTranslationSelftest.h"

#include "Internationalization/Culture.h"
#include "Internationalization/Internationalization.h"
#include "Misc/Paths.h"
#include "UObject/StrongObjectPtr.h"

#include "Ferreal/RuinView.h"
#include "RuinBindingSelftest.h"

namespace
{
	struct FPage
	{
		explicit FPage(URuinBindingCheck* Game) : View(NewObject<URuinView>())
		{
			View->SetReadAloud(true);
			View->OnSpoken.AddLambda([this](const FString& Text, bool, const FString& Language) { Said += Text + TEXT(" [") + Language + TEXT("];"); });
			View->OpenPage(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir() / TEXT("Pages/translated.html")));
			if (Game) { View->Bind(Game); }
			else { View->SetData(TEXT("max_health"), TEXT("1250")); }
			Frame();
		}

		~FPage() { View->Bind(nullptr); }

		void Frame()
		{
			Time += 1 / 60.0;
			View->Frame(800, 800, 1, Time);
			View->RunHandlers();
		}

		/** What's said when the focus comes to an element: its name, what it is, and in which language. */
		FString Hear(const TCHAR* Id)
		{
			View->FocusElement(TEXT("repair"));
			Frame();
			View->FocusElement(TEXT("leave"));
			Frame();
			Said.Reset();
			if (FCString::Strcmp(Id, TEXT("leave")) == 0) { View->FocusElement(TEXT("repair")); Frame(); Said.Reset(); }
			View->FocusElement(Id);
			Frame();
			return Said;
		}

		/** Whether the first button is left of the second. */
		bool FromLeft() { return View->DrawnRect(TEXT("repair"))[0] < View->DrawnRect(TEXT("hull"))[0]; }

		TStrongObjectPtr<URuinView> View;
		FString Said;
		double Time = 0;
	};
}

FString CheckRuinTranslation()
{
	FString Wrong;
	const auto Need = [&Wrong](const FString& Of, const FString& Is, const TCHAR* Wanted)
	{
		if (Is != Wanted) { Wrong += FString::Printf(TEXT("%s: \"%s\", not \"%s\"; "), *Of, *Is, Wanted); }
	};
	FInternationalization& I18N = FInternationalization::Get();
	const FString Before = I18N.GetCurrentLanguage()->GetName();
	const auto Speak = [&](FPage& Page, const TCHAR* Language)
	{
		if (!I18N.SetCurrentLanguageAndLocale(Language)) { Wrong += FString::Printf(TEXT("can't speak %s; "), Language); }
		Page.Frame();
	};

	const TStrongObjectPtr<URuinBindingCheck> Game(NewObject<URuinBindingCheck>());
	Game->MaxHealth = 1250;
	// With values that the game sets, and with an object's.
	for (URuinBindingCheck* Bound : { static_cast<URuinBindingCheck*>(nullptr), Game.Get() })
	{
		const FString Way = Bound ? TEXT("bound") : TEXT("set");
		I18N.SetCurrentLanguageAndLocale(TEXT("en"));
		FPage Page(Bound);
		const auto English = [&](const FString& When)
		{
			Need(Way + When, Page.Hear(TEXT("repair")), TEXT("Repair \"all\" of it, button [en];"));
			Need(Way + When, Page.Hear(TEXT("hull")), TEXT("Hull: 1,250, button [en];"));
			Need(Way + When, Page.Hear(TEXT("crew")), TEXT("1,250 hands, button [en];"));
			Need(Way + When, Page.Hear(TEXT("leave")), TEXT("Leave, button [en];"));
			if (!Page.FromLeft()) { Wrong += Way + When + TEXT(": English from the right; "); }
		};
		English(TEXT(" at first"));

		Speak(Page, TEXT("de"));
		Need(Way, Page.Hear(TEXT("repair")), TEXT("\"Alles\" reparieren, Schaltfl\u00E4che [de];"));
		Need(Way, Page.Hear(TEXT("hull")), TEXT("1.250 am Rumpf, Schaltfl\u00E4che [de];"));
		Need(Way, Page.Hear(TEXT("crew")), TEXT("1.250 Leute, Schaltfl\u00E4che [de];"));
		Need(Way, Page.Hear(TEXT("leave")), TEXT("Verlassen, Schaltfl\u00E4che [de];"));
		// A value that changes in it.
		if (Bound) { Bound->MaxHealth = 1; }
		else { Page.View->SetData(TEXT("max_health"), TEXT("1")); }
		Page.Frame();
		Need(Way, Page.Hear(TEXT("crew")), TEXT("1 Mensch, Schaltfl\u00E4che [de];"));
		if (Bound) { Bound->MaxHealth = 1250; }
		else { Page.View->SetData(TEXT("max_health"), TEXT("1250")); }
		Page.Frame();

		// The game has "de" alone, which is what someone in Austria gets.
		Speak(Page, TEXT("de-AT"));
		Need(Way, Page.Hear(TEXT("leave")), TEXT("Verlassen, Schaltfl\u00E4che [de];"));

		Speak(Page, TEXT("ar"));
		Need(Way, Page.Hear(TEXT("repair")), TEXT("\u0623\u0635\u0644\u062D, button [ar];"));
		if (Page.FromLeft()) { Wrong += Way + TEXT(": Arabic from the left; "); }

		// One the game has nothing in, and its own again.
		Speak(Page, TEXT("fr"));
		Need(Way, Page.Hear(TEXT("repair")), TEXT("Repair \"all\" of it, button [en];"));
		Speak(Page, TEXT("en"));
		English(TEXT(" again"));
	}
	I18N.SetCurrentLanguageAndLocale(Before);
	return Wrong;
}
