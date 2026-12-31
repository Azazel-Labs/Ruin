// An input method, such as those that Chinese, Japanese and Korean are typed with, composing in a page's text field:
// what the operating system's asks of the field it types in, answered for the one that has the caret.

#pragma once

#include "CoreMinimal.h"
#include "GenericPlatform/ITextInputMethodSystem.h"
#include "UObject/WeakObjectPtrTemplates.h"

class SWidget;
class URuinViewBase;

/**
 * It has a text of its own, which begins empty with each composition: what's composed is shown in the page's field and
 * typed there once it's committed, so the input method never sees, nor changes, what the field already has.
 */
class RUINUNREAL_API FRuinInputMethod : public ITextInputMethodContext, public TSharedFromThis<FRuinInputMethod>
{
public:
	explicit FRuinInputMethod(URuinViewBase* InView);

	/** Turns the input method on while Widget has the keyboard and a text field of the page has the caret, and off when not.
	 * Called with each frame, once the page is laid out. */
	void Follow(const TSharedRef<SWidget>& Widget, const FGeometry& Geometry);
	/** Commits what's being composed, as before a click that moves the caret. */
	void Finish();
	/** Finishes, and turns the input method off. */
	void Stop();

	virtual bool IsComposing() override { return bComposing; }
	virtual bool IsReadOnly() override { return false; }
	virtual uint32 GetTextLength() override { return Text.Len(); }
	virtual void GetSelectionRange(uint32& OutBegin, uint32& OutLength, ECaretPosition& OutCaret) override;
	virtual void SetSelectionRange(const uint32 InBegin, const uint32 InLength, const ECaretPosition InCaret) override;
	virtual void GetTextInRange(const uint32 InBegin, const uint32 InLength, FString& OutText) override;
	virtual void SetTextInRange(const uint32 InBegin, const uint32 InLength, const FString& InText) override;
	virtual int32 GetCharacterIndexFromPoint(const FVector2D& Point) override { return INDEX_NONE; }
	virtual bool GetTextBounds(const uint32 InBegin, const uint32 InLength, FVector2D& OutPosition, FVector2D& OutSize) override;
	virtual void GetScreenBounds(FVector2D& OutPosition, FVector2D& OutSize) override;
	virtual TSharedPtr<FGenericWindow> GetWindow() override;
	virtual void BeginComposition() override;
	virtual void UpdateCompositionRange(const int32 InBegin, const uint32 InLength) override {}
	virtual void EndComposition() override;

private:
	void Show();
	void Commit();

	TWeakObjectPtr<URuinViewBase> View;
	TWeakPtr<SWidget> Shown;
	TSharedPtr<ITextInputMethodChangeNotifier> Notifier;
	/** What the input method wrote since it was last idle. */
	FString Text;
	/** How much of Text is typed in the page: the rest is being composed. */
	int32 Typed = 0;
	int32 SelectionBegin = 0;
	int32 SelectionLength = 0;
	ECaretPosition Caret = ECaretPosition::Ending;
	/** The caret and the view on the desktop. */
	FSlateRect CaretAt;
	FSlateRect ViewAt;
	bool bComposing = false;
	/** While this cancels a composition itself, which the input method may answer by ending it. */
	bool bCancelling = false;
};
