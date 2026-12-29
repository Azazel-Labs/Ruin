// The Slate widget that shows a URuinViewBase's page and hands it Slate's input. It ticks the view with its size in
// pixels, draws into Slate's surface (or presents its texture), and passes on what the page didn't take, so the game
// under it gets the pointer and keys wherever the page has nothing. While a screen reader is on, the page's nodes are
// widgets in it (RuinPageReader.h).

#pragma once

#include "CoreMinimal.h"
#include "Styling/SlateBrush.h"
#include "UObject/WeakObjectPtrTemplates.h"
#include "Widgets/SPanel.h"

#include "RuinPageReader.h"

class FRuinInputMethod;
class URuinViewBase;

class SRuinView : public SPanel
{
public:
	SLATE_BEGIN_ARGS(SRuinView) {}
	SLATE_END_ARGS()

#if WITH_ACCESSIBILITY
	SRuinView() : Nodes(this, false), Reader(*this, Nodes) {}
#endif
	void Construct(const FArguments& InArgs, URuinViewBase* InOwner);
	virtual ~SRuinView() override;

	virtual void Tick(const FGeometry& AllottedGeometry, const double InCurrentTime, const float InDeltaTime) override;
	virtual int32 OnPaint(const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect,
		FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) const override;
	virtual FVector2D ComputeDesiredSize(float) const override { return FVector2D(320.0, 240.0); }
	virtual void OnArrangeChildren(const FGeometry& AllottedGeometry, FArrangedChildren& ArrangedChildren) const override;
	virtual FChildren* GetChildren() override;

	virtual FReply OnMouseMove(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) override;
	virtual FReply OnMouseButtonDown(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) override;
	virtual FReply OnMouseButtonUp(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) override;
	virtual FReply OnMouseButtonDoubleClick(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) override;
	virtual void OnMouseLeave(const FPointerEvent& MouseEvent) override;
	virtual FReply OnTouchStarted(const FGeometry& MyGeometry, const FPointerEvent& TouchEvent) override;
	virtual FReply OnTouchMoved(const FGeometry& MyGeometry, const FPointerEvent& TouchEvent) override;
	virtual FReply OnTouchEnded(const FGeometry& MyGeometry, const FPointerEvent& TouchEvent) override;
	virtual void OnMouseCaptureLost(const FCaptureLostEvent& CaptureLostEvent) override;
	virtual FReply OnMouseWheel(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent) override;
	virtual FReply OnKeyDown(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent) override;
	virtual FReply OnKeyUp(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent) override;
	virtual FReply OnAnalogValueChanged(const FGeometry& MyGeometry, const FAnalogInputEvent& InEvent) override;
	virtual FReply OnKeyChar(const FGeometry& MyGeometry, const FCharacterEvent& InCharacterEvent) override;
	virtual FReply OnFocusReceived(const FGeometry& MyGeometry, const FFocusEvent& InFocusEvent) override;
	virtual void OnFocusLost(const FFocusEvent& InFocusEvent) override;
	virtual bool SupportsKeyboardFocus() const override { return true; }
	virtual FCursorReply OnCursorQuery(const FGeometry& MyGeometry, const FPointerEvent& CursorEvent) const override;

private:
	FReply Pointer(int32 Phase, const FGeometry& MyGeometry, const FPointerEvent& MouseEvent);
	bool Touch(int32 Phase, const FGeometry& MyGeometry, const FPointerEvent& TouchEvent);
	bool Key(const FKeyEvent& InKeyEvent, bool bDown);

	TWeakObjectPtr<URuinViewBase> Owner;
#if WITH_ACCESSIBILITY
	FRuinNodes Nodes;
	FRuinPageReader Reader;
#endif
	mutable FSlateBrush Brush;
#if RUIN_INSPECTOR
	mutable FSlateBrush InspectorBrush;
#endif
	TSharedPtr<FRuinInputMethod> InputMethod;
	/** The fingers on the page, by Slate's numbers. One it didn't take is the game's. */
	TSet<int32> Fingers;
	double LastTick = -1.0;
	/** The page's time, in seconds. */
	double Clock = 0.0;
	/** A UTF-16 high surrogate waiting for its low half. */
	TCHAR HighSurrogate = 0;
};
