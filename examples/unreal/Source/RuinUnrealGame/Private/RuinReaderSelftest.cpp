#include "RuinReaderSelftest.h"

#if WITH_ACCESSIBILITY
#include "Engine/GameViewportClient.h"
#include "Engine/World.h"
#include "Framework/Application/SlateApplication.h"
#include "HAL/IConsoleManager.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Widgets/Accessibility/SlateAccessibleMessageHandler.h"
#include "Widgets/Accessibility/SlateAccessibleWidgetCache.h"
#include "Widgets/SWindow.h"

#include "Ferreal/RuinView.h"

static const TCHAR* ReaderPage = TEXT(R"(<!doctype html><html lang="en"><title>Menu</title><style>
button { display: block; width: 200px; height: 30px }
</style><h1>Paused</h1>
<p>Press <b>Resume</b> to go on, or <a href="#help">read the help</a>.</p>
<button id="go" aria-label="Resume">&gt;</button>
<input id="invert" type="checkbox" aria-label="Invert look">
<input id="volume" type="range" min="0" max="10" step="1" value="4" aria-label="Volume">
<input id="name" value="Ada" aria-label="Name">
<div role="tablist" aria-label="Pages"><button role="tab" aria-selected="true">Sound</button><button role="tab" aria-selected="false">Video</button></div>
<button disabled>Save</button>
<div role="status" id="saved"></div></html>)");

static const TCHAR* ReaderSays =
	TEXT("Text 'Paused' (heading level 1)\n")
	TEXT("Text 'Press Resume to go on, or'\n")
	TEXT("Hyperlink 'read the help'\n")
	TEXT("Button 'Resume'\n")
	TEXT("CheckBox 'Invert look' off\n")
	TEXT("Slider 'Volume' = 4 of 0 to 10 by 1\n")
	TEXT("TextEdit 'Name' = Ada\n")
	TEXT("List 'Pages'\n")
	TEXT("  ListItem 'Sound' chosen (tab)\n")
	TEXT("  ListItem 'Video' (tab)\n")
	TEXT("Button 'Save' disabled\n");

static const TCHAR* NameOf(EAccessibleWidgetType Type)
{
	switch (Type)
	{
	case EAccessibleWidgetType::Text: return TEXT("Text");
	case EAccessibleWidgetType::Hyperlink: return TEXT("Hyperlink");
	case EAccessibleWidgetType::Button: return TEXT("Button");
	case EAccessibleWidgetType::CheckBox: return TEXT("CheckBox");
	case EAccessibleWidgetType::Slider: return TEXT("Slider");
	case EAccessibleWidgetType::TextEdit: return TEXT("TextEdit");
	case EAccessibleWidgetType::ComboBox: return TEXT("ComboBox");
	case EAccessibleWidgetType::List: return TEXT("List");
	case EAccessibleWidgetType::ListItem: return TEXT("ListItem");
	case EAccessibleWidgetType::Image: return TEXT("Image");
	case EAccessibleWidgetType::Layout: return TEXT("Layout");
	default: return TEXT("Other");
	}
}

/** What's in a widget, a line each, as a reader has it. */
static void Describe(const TSharedPtr<IAccessibleWidget>& In, const FString& Indent, FString& Out, TMap<FString, TSharedPtr<IAccessibleWidget>>& Named)
{
	for (int32 I = 0; I < In->GetNumberOfChildren(); ++I)
	{
		const TSharedPtr<IAccessibleWidget> Child = In->GetChildAt(I);
		const FString Name = Child->GetWidgetName();
		Named.Add(Name, Child);
		Out += FString::Printf(TEXT("%s%s '%s'"), *Indent, NameOf(Child->GetWidgetType()), *Name);
		if (IAccessibleActivatable* Toggle = Child->AsActivatable(); Toggle && Toggle->IsCheckable()) { Out += Toggle->GetCheckedState() ? TEXT(" on") : TEXT(" off"); }
		if (IAccessibleTableRow* Row = Child->AsTableRow(); Row && Row->IsSelected()) { Out += TEXT(" chosen"); }
		if (IAccessibleProperty* Value = Child->AsProperty())
		{
			Out += TEXT(" = ") + Value->GetValue();
			if (Value->GetStepSize() > 0) { Out += FString::Printf(TEXT(" of %g to %g by %g"), Value->GetMinimum(), Value->GetMaximum(), Value->GetStepSize()); }
		}
		if (!Child->IsEnabled()) { Out += TEXT(" disabled"); }
		if (const FString Help = Child->GetHelpText(); !Help.IsEmpty()) { Out += TEXT(" (") + Help + TEXT(")"); }
		Out += TEXT("\n");
		Describe(Child, Indent + TEXT("  "), Out, Named);
	}
}
#endif

FString CheckRuinReader(UWorld* World)
{
	FString Wrong;
#if WITH_ACCESSIBILITY
	const auto Need = [&](bool bRight, const FString& What) { if (!bRight) { Wrong += TEXT("screen reader: ") + What + TEXT("; "); } };
	FSlateApplication& Slate = FSlateApplication::Get();
	const TSharedRef<FSlateAccessibleMessageHandler> Handler = Slate.GetAccessibleMessageHandler();
	IConsoleVariable* Enable = IConsoleManager::Get().FindConsoleVariable(TEXT("Accessibility.Enable"));
	const bool bWas = Enable->GetBool();
	Enable->Set(true);
	Handler->SetActive(true);
	FGenericAccessibleUserRegistry& Users = Handler->GetAccessibleUserRegistry();
	if (!Users.IsUserRegistered(0)) { Users.RegisterUser(MakeShared<FGenericAccessibleUser>(0)); }
	TArray<FString> Said;
	Handler->SetAccessibleEventDelegate(FGenericAccessibleMessageHandler::FAccessibleEvent::CreateLambda([&Said](const FAccessibleEventArgs& Args)
	{
		if (Args.Event == EAccessibleEvent::Notification) { Said.Add(Args.NewValue.GetValue<FString>()); }
	}));

	const FString File = FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir() / TEXT("reader.html"));
	FFileHelper::SaveStringToFile(ReaderPage, *File, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM);
	URuinView* View = NewObject<URuinView>(World);
	Need(View->OpenPage(File), TEXT("the page doesn't open"));
	// A window of its own, never shown, so that nothing else is in what's read.
	const TSharedRef<SWindow> Window = SNew(SWindow).CreateTitleBar(false).ClientSize(FVector2D(800, 600))[View->TakeWidget()];
	Slate.AddWindow(Window, false);
	const TSharedRef<SWidget> Widget = View->TakeWidget();
	double Time = 0;
	const auto Frames = [&]
	{
		// The page's changes, then Unreal's tree of them, then what waited for that.
		for (int32 I = 0; I < 3; ++I)
		{
			Time += 1 / 60.0;
			Widget->Tick(FGeometry::MakeRoot(FVector2f(800, 600), FSlateLayoutTransform()), Time, 1 / 60.f);
			for (int32 J = 0; J < 20; ++J) { Handler->Tick(); }
		}
	};
	FString Read;
	TMap<FString, TSharedPtr<IAccessibleWidget>> Named;
	const auto Look = [&]
	{
		Frames();
		Read.Reset();
		Named.Reset();
		Describe(FSlateAccessibleWidgetCache::GetAccessibleWidget(Window), FString(), Read, Named);
	};
	Look();
	Need(Read == ReaderSays, FString::Printf(TEXT("it reads\n%s\nand not\n%s\n"), *Read, ReaderSays));
	if (Wrong.IsEmpty())
	{
		// What stays on the page stays the same to a reader.
		const TSharedPtr<IAccessibleWidget> Invert = Named[TEXT("Invert look")];
		Invert->AsActivatable()->Activate();
		Named[TEXT("Volume")]->AsProperty()->SetValue(TEXT("7"));
		Named[TEXT("Name")]->AsProperty()->SetValue(TEXT("Grace"));
		Named[TEXT("Video")]->AsTableRow()->Select();
		View->SetElementText(TEXT("saved"), TEXT("Game saved"));
		Look();
		Need(Named.FindRef(TEXT("Invert look")) == Invert, TEXT("the check box became another"));
		Need(Invert->AsActivatable()->GetCheckedState(), TEXT("its user can't tick a box"));
		Need(Named[TEXT("Volume")]->AsProperty()->GetValue() == TEXT("7"), TEXT("nor move a slider"));
		Need(Named[TEXT("Name")]->AsProperty()->GetValue() == TEXT("Grace"), TEXT("nor fill in a field"));
		Need(Said.Contains(TEXT("Game saved")), TEXT("a change in a status isn't announced"));

		// The page's focus takes the reader along, and the reader's takes the page's.
		const auto At = [&] { const auto On = Users.GetUser(0)->GetFocusedAccessibleWidget(); return On ? On->GetWidgetName() : FString(); };
		Slate.SetUserFocus(0, Widget);
		View->FocusElement(TEXT("go"));
		Frames();
		Need(At() == TEXT("Resume"), TEXT("with the focus on Resume, the reader is on '") + At() + TEXT("'"));
		View->KeyInput(TEXT("Tab"), FString(), true, false, 0);
		View->KeyInput(TEXT("Tab"), FString(), false, false, 0);
		Frames();
		Need(At() == TEXT("Invert look"), TEXT("after Tab it's on '") + At() + TEXT("'"));
		Named[TEXT("Resume")]->SetUserFocus(0);
		Frames();
		View->KeyInput(TEXT("Tab"), FString(), true, false, 0);
		View->KeyInput(TEXT("Tab"), FString(), false, false, 0);
		Frames();
		Need(At() == TEXT("Invert look"), TEXT("Tab after the reader went to Resume is at '") + At() + TEXT("'"));
	}
	// Nothing is left of it once the reader is off.
	Handler->SetActive(false);
	Frames();
	Need(Widget->GetChildren()->Num() == 0, TEXT("its widgets stay when it's off"));
	Slate.DestroyWindowImmediately(Window);
	Handler->UnbindAccessibleEventDelegate();
	Enable->Set(bWas);
#endif
	return Wrong;
}
