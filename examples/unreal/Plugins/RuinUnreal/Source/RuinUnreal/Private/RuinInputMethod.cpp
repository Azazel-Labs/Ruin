#include "RuinInputMethod.h"

#include "Framework/Application/SlateApplication.h"
#include "Layout/Geometry.h"
#include "Widgets/SWidget.h"
#include "Widgets/SWindow.h"

#include "RuinViewBase.h"

FRuinInputMethod::FRuinInputMethod(URuinViewBase* InView)
	: View(InView)
	, CaretAt(0, 0, 0, 0)
	, ViewAt(0, 0, 0, 0)
{
}

/** The platform's input methods, where Unreal has them. */
static ITextInputMethodSystem* InputMethods()
{
	return FSlateApplication::IsInitialized() ? FSlateApplication::Get().GetTextInputMethodSystem() : nullptr;
}

static FSlateRect OnDesktop(const FGeometry& Geometry, const FVector2f& Position, const FVector2f& Size)
{
	const FVector2f From(Geometry.LocalToAbsolute(Position));
	const FVector2f To(Geometry.LocalToAbsolute(Position + Size));
	return FSlateRect(FMath::Min(From.X, To.X), FMath::Min(From.Y, To.Y), FMath::Max(From.X, To.X), FMath::Max(From.Y, To.Y));
}

void FRuinInputMethod::Follow(const TSharedRef<SWidget>& Widget, const FGeometry& Geometry)
{
	URuinViewBase* Page = View.Get();
	const TArray<float> At = Page && Widget->HasKeyboardFocus() ? Page->TypingAt() : TArray<float>();
	if (At.Num() < 4)
	{
		Stop();
		return;
	}
	Shown = Widget;
	// A page's CSS pixels are the widget's own units.
	const FSlateRect NewCaret = OnDesktop(Geometry, FVector2f(At[0], At[1]), FVector2f(At[2], At[3]));
	const FSlateRect NewView = OnDesktop(Geometry, FVector2f::ZeroVector, FVector2f(Geometry.GetLocalSize()));
	const bool bMoved = NewCaret != CaretAt || NewView != ViewAt;
	CaretAt = NewCaret;
	ViewAt = NewView;
	if (!Notifier)
	{
		ITextInputMethodSystem* System = InputMethods();
		if (!System)
		{
			return;
		}
		const TSharedRef<ITextInputMethodContext> Context = AsShared();
		Notifier = System->RegisterContext(Context);
		if (!Notifier)
		{
			return;
		}
		Notifier->NotifyLayoutChanged(ITextInputMethodChangeNotifier::ELayoutChangeType::Created);
		System->ActivateContext(Context);
	}
	else if (bMoved)
	{
		Notifier->NotifyLayoutChanged(ITextInputMethodChangeNotifier::ELayoutChangeType::Changed);
	}
	if (!bComposing && !Text.IsEmpty())
	{
		// Idle again: the next composition begins with nothing. Not as it ends, when the input method still reads it.
		const int32 Was = Text.Len();
		Text.Reset();
		Typed = SelectionBegin = SelectionLength = 0;
		Notifier->NotifyTextChanged(0, Was, 0);
		Notifier->NotifySelectionChanged();
	}
}

void FRuinInputMethod::Finish()
{
	if (!bComposing)
	{
		return;
	}
	EndComposition();
	if (Notifier)
	{
		TGuardValue<bool> Cancelling(bCancelling, true);
		Notifier->CancelComposition();
	}
}

void FRuinInputMethod::Stop()
{
	Finish();
	if (Notifier)
	{
		if (ITextInputMethodSystem* System = InputMethods())
		{
			const TSharedRef<ITextInputMethodContext> Context = AsShared();
			if (System->IsActiveContext(Context))
			{
				System->DeactivateContext(Context);
			}
			System->UnregisterContext(Context);
		}
		Notifier.Reset();
	}
	Text.Reset();
	Typed = SelectionBegin = SelectionLength = 0;
}

void FRuinInputMethod::GetSelectionRange(uint32& OutBegin, uint32& OutLength, ECaretPosition& OutCaret)
{
	OutBegin = SelectionBegin;
	OutLength = SelectionLength;
	OutCaret = Caret;
}

void FRuinInputMethod::SetSelectionRange(const uint32 InBegin, const uint32 InLength, const ECaretPosition InCaret)
{
	SelectionBegin = (int32)FMath::Min(InBegin, (uint32)Text.Len());
	SelectionLength = (int32)FMath::Min(InLength, (uint32)(Text.Len() - SelectionBegin));
	Caret = InCaret;
	if (bComposing)
	{
		Show();
	}
}

void FRuinInputMethod::GetTextInRange(const uint32 InBegin, const uint32 InLength, FString& OutText)
{
	const int32 Begin = (int32)FMath::Min(InBegin, (uint32)Text.Len());
	OutText = Text.Mid(Begin, (int32)FMath::Min(InLength, (uint32)(Text.Len() - Begin)));
}

void FRuinInputMethod::SetTextInRange(const uint32 InBegin, const uint32 InLength, const FString& InText)
{
	if (bCancelling)
	{
		return;
	}
	// What's typed is the page's by now.
	const int32 End = FMath::Clamp((int32)FMath::Min((uint64)InBegin + InLength, (uint64)Text.Len()), Typed, Text.Len());
	const int32 Begin = FMath::Clamp((int32)FMath::Min(InBegin, (uint32)Text.Len()), Typed, End);
	Text = Text.Left(Begin) + InText + Text.Mid(End);
	SelectionBegin = Begin + InText.Len();
	SelectionLength = 0;
	if (bComposing)
	{
		Show();
	}
	else
	{
		// Written without composing it, as an emoji picker does.
		Commit();
	}
}

bool FRuinInputMethod::GetTextBounds(const uint32 InBegin, const uint32 InLength, FVector2D& OutPosition, FVector2D& OutSize)
{
	OutPosition = FVector2D(CaretAt.GetTopLeft());
	OutSize = FVector2D(CaretAt.GetSize());
	return false;
}

void FRuinInputMethod::GetScreenBounds(FVector2D& OutPosition, FVector2D& OutSize)
{
	OutPosition = FVector2D(ViewAt.GetTopLeft());
	OutSize = FVector2D(ViewAt.GetSize());
}

TSharedPtr<FGenericWindow> FRuinInputMethod::GetWindow()
{
	const TSharedPtr<SWidget> Widget = Shown.Pin();
	const TSharedPtr<SWindow> Window = Widget ? FSlateApplication::Get().FindWidgetWindow(Widget.ToSharedRef()) : nullptr;
	return Window ? Window->GetNativeWindow() : nullptr;
}

void FRuinInputMethod::BeginComposition()
{
	bComposing = !bCancelling;
}

void FRuinInputMethod::EndComposition()
{
	// Some say so twice.
	if (bComposing)
	{
		bComposing = false;
		Commit();
	}
}

/** Shows what's composed in the page's field. */
void FRuinInputMethod::Show()
{
	if (URuinViewBase* Page = View.Get())
	{
		const int32 Start = FMath::Max(SelectionBegin - Typed, 0);
		Page->Compose(Text.Mid(Typed), Start, Start + SelectionLength);
	}
}

/** Types what was composed, in its place. */
void FRuinInputMethod::Commit()
{
	const FString Composed = Text.Mid(Typed);
	Typed = Text.Len();
	URuinViewBase* Page = View.Get();
	if (!Page)
	{
		return;
	}
	if (Composed.IsEmpty())
	{
		Page->Compose(Composed, 0, 0);
	}
	else
	{
		Page->TextInput(Composed);
	}
}
