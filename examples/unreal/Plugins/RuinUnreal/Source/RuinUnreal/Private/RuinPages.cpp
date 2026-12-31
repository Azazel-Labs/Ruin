#include "RuinPages.h"

#include "Engine/GameViewportClient.h"
#include "Framework/Application/IInputProcessor.h"
#include "Framework/Application/SlateApplication.h"
#include "Framework/Application/SlateUser.h"

#include "RuinViewBase.h"
#include "SRuinView.h"

namespace
{
/** Told of the mouse and of touches before Slate looks for the widget under them. It keeps none of them. */
class FRuinPointing : public IInputProcessor
{
public:
	TArray<TWeakPtr<SRuinView>> Pages;

	virtual void Tick(const float DeltaTime, FSlateApplication& Slate, TSharedRef<ICursor> Cursor) override {}
	virtual bool HandleMouseMoveEvent(FSlateApplication& Slate, const FPointerEvent& Event) override { return Tell(Slate, Event, ERuinPointed::Moved); }
	virtual bool HandleMouseButtonDownEvent(FSlateApplication& Slate, const FPointerEvent& Event) override { return Tell(Slate, Event, ERuinPointed::Down); }
	virtual bool HandleMouseButtonDoubleClickEvent(FSlateApplication& Slate, const FPointerEvent& Event) override { return Tell(Slate, Event, ERuinPointed::Down); }
	virtual bool HandleMouseButtonUpEvent(FSlateApplication& Slate, const FPointerEvent& Event) override { return Tell(Slate, Event, ERuinPointed::Up); }
	virtual bool HandleMouseWheelOrGestureEvent(FSlateApplication& Slate, const FPointerEvent& Event, const FPointerEvent*) override { return Tell(Slate, Event, ERuinPointed::Wheel); }
	virtual const TCHAR* GetDebugName() const override { return TEXT("RuinPages"); }

	/** Those there still are. What one is told may open or close another. */
	TArray<TSharedRef<SRuinView>> Now()
	{
		TArray<TSharedRef<SRuinView>> All;
		Pages.RemoveAll([](const TWeakPtr<SRuinView>& Page) { return !Page.IsValid(); });
		for (const TWeakPtr<SRuinView>& Page : Pages) { All.Add(Page.Pin().ToSharedRef()); }
		return All;
	}

private:
	bool Tell(FSlateApplication& Slate, const FPointerEvent& Event, ERuinPointed What)
	{
		const TSharedPtr<FSlateUser> User = Slate.GetUser(Event);
		// What has it held gets all of it, wherever it is.
		const bool bHeld = User && User->HasCapture(Event.GetPointerIndex());
		for (const TSharedRef<SRuinView>& Page : Now()) { Page->PointedAt(Event, What, bHeld); }
		return false;
	}
};

TSharedPtr<FRuinPointing> Pointing;

bool PressAccessKey(const FInputKeyEventArgs& Key)
{
	if (!Pointing || (Key.Event != IE_Pressed && Key.Event != IE_DoubleClick) || Key.Key.IsMouseButton() || Key.Key.IsTouch()
		|| URuinViewBase::IsPlayingTouch() || !FSlateApplication::IsInitialized())
	{
		return false;
	}
	const FModifierKeysState Mods = FSlateApplication::Get().GetModifierKeys();
	const int32 ModBits = (Mods.IsShiftDown() ? 1 : 0) | (Mods.IsControlDown() ? 2 : 0) | (Mods.IsAltDown() ? 4 : 0) | (Mods.IsCommandDown() ? 8 : 0);
	TArray<TSharedRef<SRuinView>> Pages = Pointing->Now();
	Pages.RemoveAll([&](const TSharedRef<SRuinView>& Page) { return !Page->IsShownIn(Key.Viewport); });
	// The one in front first.
	Pages.StableSort([](const TSharedRef<SRuinView>& A, const TSharedRef<SRuinView>& B) { return A->PaintedAt() > B->PaintedAt(); });
	for (const TSharedRef<SRuinView>& Page : Pages)
	{
		URuinViewBase* View = Page->GetView();
		// One that has the focus was asked when it got the key.
		if (!View) { continue; }
		if (!Page->HasAnyUserFocus().IsSet() && View->AccessKey(Key.Key, ModBits)) { return true; }
		if (View->GetTakes() == ERuinTakes::Everywhere) { break; }
	}
	return false;
}

/** The viewports whose keys go by the pages, each with the handler that's there for them. */
TMap<TWeakObjectPtr<UGameViewportClient>, FDelegateHandle> Heard;
}

void RuinPages::Add(const TSharedRef<SRuinView>& Page)
{
	if (!Pointing)
	{
		Pointing = MakeShared<FRuinPointing>();
		FSlateApplication::Get().RegisterInputPreProcessor(Pointing);
	}
	Pointing->Pages.Add(Page);
}

void RuinPages::Hear(UGameViewportClient* Viewport)
{
	for (auto Each = Heard.CreateIterator(); Each; ++Each)
	{
		if (!Each.Key().IsValid()) { Each.RemoveCurrent(); }
	}
	FOverrideInputKeyHandler& Handler = Viewport->OnOverrideInputKey();
	if (const FDelegateHandle* Ours = Heard.Find(Viewport); Ours && Handler.GetHandle() == *Ours) { return; }
	// There's room for one. The game's own, a "press any key" screen's say, goes first.
	Handler = FOverrideInputKeyHandler::CreateLambda([Before = Handler](FInputKeyEventArgs& Key)
	{
		return (Before.IsBound() && Before.Execute(Key)) || PressAccessKey(Key);
	});
	Heard.Add(Viewport, Handler.GetHandle());
}

void RuinPages::Stop()
{
	for (const TPair<TWeakObjectPtr<UGameViewportClient>, FDelegateHandle>& Each : Heard)
	{
		if (UGameViewportClient* Viewport = Each.Key.Get(); Viewport && Viewport->OnOverrideInputKey().GetHandle() == Each.Value)
		{
			Viewport->OnOverrideInputKey().Unbind();
		}
	}
	Heard.Empty();
	if (Pointing && FSlateApplication::IsInitialized()) { FSlateApplication::Get().UnregisterInputPreProcessor(Pointing); }
	Pointing.Reset();
}
