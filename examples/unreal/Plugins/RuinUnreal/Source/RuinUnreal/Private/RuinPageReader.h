// The page for screen readers, through Unreal's own support for them: a Slate widget that draws nothing for each thing on
// the page that's worth a stop, in the page's own widget, which Unreal hands to NVDA and JAWS on Windows and to VoiceOver on
// iOS. They're there only while Unreal says that a reader is on, which it never does without `Accessibility.Enable`.

#pragma once

#include "CoreMinimal.h"

#if WITH_ACCESSIBILITY

#include "GenericPlatform/Accessibility/GenericAccessibleInterfaces.h"
#include "Layout/Children.h"
#include "Widgets/SPanel.h"

THIRD_PARTY_INCLUDES_START
#include <ruin.h>
THIRD_PARTY_INCLUDES_END

class FSlateAccessibleWidget;
class SRuinNode;

/** One thing for a reader to stop at. */
struct FRuinReadItem
{
	RuinNode Node = RUIN_NO_NODE;
	/** The one it's in, or RUIN_NO_NODE for the page itself. */
	RuinNode Parent = RUIN_NO_NODE;
	EAccessibleWidgetType Type = EAccessibleWidgetType::Layout;
	FString Name;
	FString Value;
	/** What Unreal has no way of its own to say: a heading's level, that a list is open. */
	FString Help;
	/** From the page's top left corner, in pixels. */
	FBox2f Frame = FBox2f(ForceInit);
	/** RUIN_ACCESS_CAN_* flags. */
	uint32 Actions = 0;
	float Least = 0;
	float Most = 0;
	/** A slider's, above 0. */
	float Step = 0;
	/** Ticked or not. */
	bool bToggle = false;
	bool bOn = false;
	/** One of a set: a tab, an option. */
	bool bChoice = false;
	bool bChosen = false;
	bool bSeveral = false;
	bool bReadOnly = false;
	bool bPassword = false;
	bool bDisabled = false;
};

/** A widget's children that are a page's nodes, SRuinNodes all. */
using FRuinNodes = TSlotlessChildren<SWidget>;

/** A page's nodes in the widget that shows it, for as long as a reader is on. */
class FRuinPageReader
{
public:
	/** Root is the page's widget, and Nodes its children. */
	FRuinPageReader(SWidget& InRoot, FRuinNodes& InNodes) : Root(InRoot), Nodes(InNodes) {}

	/** Once a frame, after the page's own, with nothing calling into it: Page is null when no page is open. */
	void Tick(RuinDocument* Page, float PixelsPerUnit);

	/** The widget has Slate's focus: the reader goes to what has the page's. */
	void Focused() { Followed = RUIN_NO_NODE; }

	/** Tells the page what the reader's user did. */
	bool Act(RuinNode Node, uint32 Action, const FString& Value = FString()) const;

private:
	void Close();
	/** The page's tree, as what's worth a stop. */
	void Read();
	void AddChildren(int32 Of, RuinNode Parent);
	void Add(int32 Index, RuinNode Parent);
	void AddLine(int32 Of, RuinNode Parent);
	void AddControls(int32 Of, RuinNode Parent);
	FRuinReadItem& AddItem(const RuinAccessNode& From, RuinNode Parent, EAccessibleWidgetType Type, FString Name);
	void AddText(int32 Index, FString& Text) const;
	bool IsText(int32 Index) const;
	bool IsIn(int32 Index, uint32 Role) const;
	/** Those as Slate's widgets. */
	void Write(float PixelsPerUnit);
	void FollowReader();
	void FollowPage();
	void Say(const FString& Line) const;

	SWidget& Root;
	FRuinNodes& Nodes;
	/** The page read, compared and never read through: it may be gone. */
	RuinDocument* Reading = nullptr;
	/** The same, during Tick and between it and the next, when Reading is the page that's open. */
	RuinDocument* Open = nullptr;

	const RuinAccessNode* Tree = nullptr;
	TArray<int32> FirstChild;
	TArray<int32> NextSibling;
	TArray<FRuinReadItem> Items;
	TMap<RuinNode, TSharedRef<SRuinNode>> Widgets;
	/** Which nodes the widgets are for, each with the one it's in. */
	TArray<TPair<RuinNode, RuinNode>> Placed;
	float Scale = 1.0f;

	RuinNode PageFocus = RUIN_NO_NODE;
	/** The focus the reader was last told of. */
	RuinNode Followed = RUIN_NO_NODE;
	/** The node the reader is on. */
	RuinNode At = RUIN_NO_NODE;
	FString AtValue;
};

/** One of the page's nodes in Slate: it takes no input and draws nothing, and has a place, a parent and what a reader says. */
class SRuinNode : public SPanel
{
public:
	SLATE_BEGIN_ARGS(SRuinNode) {}
	SLATE_END_ARGS()

	SRuinNode();
	void Construct(const FArguments& InArgs, const FRuinPageReader& InReader) { Reader = &InReader; }

	virtual void OnArrangeChildren(const FGeometry& AllottedGeometry, FArrangedChildren& ArrangedChildren) const override;
	virtual FVector2D ComputeDesiredSize(float) const override { return FVector2D::ZeroVector; }
	virtual FChildren* GetChildren() override { return &Children; }
	virtual int32 OnPaint(const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect,
		FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) const override;
	virtual TSharedRef<FSlateAccessibleWidget> CreateAccessibleWidget() override;

	static void ArrangeAll(const FRuinNodes& Nodes, FVector2f Corner, const FGeometry& AllottedGeometry, FArrangedChildren& ArrangedChildren);
	/** Puts each in its place in a widget whose own top left corner is at Corner of the page: Slate has a widget's place from
		when it was last painted, and a reader asks for one that's scrolled out of sight too. */
	static int32 PaintAll(const FRuinNodes& Nodes, FVector2f Corner, const SWidget& In, const FPaintArgs& Args, const FGeometry& AllottedGeometry,
		const FSlateRect& MyCullingRect, FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bEnabled);

	void Show(FRuinReadItem&& InItem, float PixelsPerUnit);

	FRuinReadItem Item;
	/** On the page, in Slate's units. */
	FBox2f Place = FBox2f(ForceInit);
	FRuinNodes Children;
	const FRuinPageReader* Reader = nullptr;
	/** What Unreal's readers have for this, once one has asked. */
	TWeakPtr<FSlateAccessibleWidget> Told;
};

#endif
