// The Slate widget that shows an FRuinPage and hands it Slate's input, each Slate user as a player of their own. What the
// page doesn't take goes on to the game.

#pragma once

#include "CoreMinimal.h"
#include "Styling/SlateBrush.h"
#include "Widgets/SLeafWidget.h"

class FRuinPage;

class RUINKIT_API SRuinPage : public SLeafWidget
{
public:
	SLATE_BEGIN_ARGS(SRuinPage) {}
		SLATE_ARGUMENT(TSharedPtr<FRuinPage>, Page)
	SLATE_END_ARGS()

	void Construct(const FArguments& InArgs);
	/** The page's clock stops, as for a game that's paused, and goes on from there. */
	void SetPaused(bool bInPaused) { bPaused = bInPaused; }

	virtual void Tick(const FGeometry& AllottedGeometry, const double InCurrentTime, const float InDeltaTime) override;
	virtual int32 OnPaint(const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect,
		FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) const override;
	virtual FVector2D ComputeDesiredSize(float) const override { return FVector2D(320.0, 240.0); }

	virtual FReply OnMouseMove(const FGeometry& MyGeometry, const FPointerEvent& Event) override;
	virtual FReply OnMouseButtonDown(const FGeometry& MyGeometry, const FPointerEvent& Event) override;
	virtual FReply OnMouseButtonUp(const FGeometry& MyGeometry, const FPointerEvent& Event) override;
	virtual FReply OnMouseButtonDoubleClick(const FGeometry& MyGeometry, const FPointerEvent& Event) override;
	virtual void OnMouseLeave(const FPointerEvent& Event) override;
	virtual FReply OnMouseWheel(const FGeometry& MyGeometry, const FPointerEvent& Event) override;
	virtual FReply OnKeyDown(const FGeometry& MyGeometry, const FKeyEvent& Event) override;
	virtual FReply OnKeyUp(const FGeometry& MyGeometry, const FKeyEvent& Event) override;
	virtual FReply OnAnalogValueChanged(const FGeometry& MyGeometry, const FAnalogInputEvent& Event) override;
	virtual FReply OnKeyChar(const FGeometry& MyGeometry, const FCharacterEvent& Event) override;
	virtual void OnFocusLost(const FFocusEvent& Event) override;
	virtual bool SupportsKeyboardFocus() const override { return true; }

private:
	FVector2f At(const FGeometry& MyGeometry, const FPointerEvent& Event) const;
	FReply Button(const FGeometry& MyGeometry, const FPointerEvent& Event, bool bDown);
	FReply Key(const FKeyEvent& Event, bool bDown);

	TSharedPtr<FRuinPage> Page;
	mutable FSlateBrush Brush;
	double LastTick = -1.0;
	double Clock = 0.0;
	bool bPaused = false;
	/** A UTF-16 high surrogate waiting for its low half. */
	TCHAR HighSurrogate = 0;
};
