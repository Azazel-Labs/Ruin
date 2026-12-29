#include "RuinPageReader.h"

#if WITH_ACCESSIBILITY

#include "Framework/Application/SlateApplication.h"
#include "Layout/ArrangedChildren.h"
#include "Widgets/Accessibility/SlateAccessibleMessageHandler.h"
#include "Widgets/Accessibility/SlateAccessibleWidgetCache.h"
#include "Widgets/Accessibility/SlateCoreAccessibleWidgets.h"

#define LOCTEXT_NAMESPACE "Ruin"

/** The first user: Unreal's readers are one person's. */
static constexpr uint32 ReaderUser = 1;

static FString Text(const RuinStr& From)
{
	return From.len ? FString::ConstructFromPtrSize(reinterpret_cast<const UTF8CHAR*>(From.ptr), (int32)From.len) : FString();
}

static bool Can(const RuinAccessNode& Node, uint32 Action) { return (Node.actions & Action) != 0; }

/** Whether what's in it reads as one line of text, which bold words in it don't break up. */
static bool IsInline(uint32 Role)
{
	return Role == RUIN_ROLE_STATIC_TEXT || Role == RUIN_ROLE_CODE || Role == RUIN_ROLE_EMPHASIS || Role == RUIN_ROLE_STRONG
		|| Role == RUIN_ROLE_TERM;
}

static bool IsLine(uint32 Role)
{
	switch (Role)
	{
	case RUIN_ROLE_PARAGRAPH:
	case RUIN_ROLE_LIST_ITEM:
	case RUIN_ROLE_CELL:
	case RUIN_ROLE_GRID_CELL:
	case RUIN_ROLE_COLUMN_HEADER:
	case RUIN_ROLE_ROW_HEADER:
	case RUIN_ROLE_DEFINITION:
	case RUIN_ROLE_STATUS:
	case RUIN_ROLE_ALERT:
	case RUIN_ROLE_TIMER:
		return true;
	default:
		return IsInline(Role);
	}
}

/** Whether there's more to say in it than a full stop after a link. */
static bool HasWords(const FString& Of)
{
	for (const TCHAR C : Of)
	{
		if (FChar::IsAlnum(C) || C >= 0x80 || C == '+' || C == '=' || C == '<' || C == '>' || C == '$')
		{
			return true;
		}
	}
	return false;
}

/** Layout is also for what Unreal has no name for: Add decides what becomes of it. */
static EAccessibleWidgetType TypeOf(const RuinAccessNode& Node)
{
	switch (Node.role)
	{
	case RUIN_ROLE_STATIC_TEXT:
	case RUIN_ROLE_LABEL:
	case RUIN_ROLE_MATH:
	case RUIN_ROLE_HEADING:
	case RUIN_ROLE_PROGRESS_BAR:
	case RUIN_ROLE_METER:
		return EAccessibleWidgetType::Text;
	case RUIN_ROLE_LINK:
		return EAccessibleWidgetType::Hyperlink;
	case RUIN_ROLE_BUTTON:
	case RUIN_ROLE_MENU_ITEM:
		return EAccessibleWidgetType::Button;
	case RUIN_ROLE_CHECK_BOX:
	case RUIN_ROLE_SWITCH:
	case RUIN_ROLE_RADIO_BUTTON:
	case RUIN_ROLE_MENU_ITEM_CHECK_BOX:
	case RUIN_ROLE_MENU_ITEM_RADIO:
		return EAccessibleWidgetType::CheckBox;
	case RUIN_ROLE_SLIDER:
		return EAccessibleWidgetType::Slider;
	case RUIN_ROLE_TEXT_INPUT:
	case RUIN_ROLE_MULTILINE_TEXT_INPUT:
	case RUIN_ROLE_SEARCH_INPUT:
	case RUIN_ROLE_PASSWORD_INPUT:
	case RUIN_ROLE_EMAIL_INPUT:
	case RUIN_ROLE_URL_INPUT:
	case RUIN_ROLE_PHONE_NUMBER_INPUT:
	case RUIN_ROLE_SPIN_BUTTON:
		return EAccessibleWidgetType::TextEdit;
	case RUIN_ROLE_COMBO_BOX:
		return EAccessibleWidgetType::ComboBox;
	case RUIN_ROLE_LIST_BOX:
	case RUIN_ROLE_TAB_LIST:
		return EAccessibleWidgetType::List;
	case RUIN_ROLE_LIST_BOX_OPTION:
	case RUIN_ROLE_TAB:
		return EAccessibleWidgetType::ListItem;
	case RUIN_ROLE_IMAGE:
	case RUIN_ROLE_CANVAS:
		return Can(Node, RUIN_ACCESS_CAN_CLICK) ? EAccessibleWidgetType::Button : EAccessibleWidgetType::Image;
	case RUIN_ROLE_SCROLLBAR:
	case RUIN_ROLE_SEPARATOR:
		// Nothing to say of it.
		return EAccessibleWidgetType::Unknown;
	default:
		return Can(Node, RUIN_ACCESS_CAN_CLICK) ? EAccessibleWidgetType::Button : EAccessibleWidgetType::Layout;
	}
}

static FString ValueOf(const RuinAccessNode& Node)
{
	return Node.value.len || FMath::IsNaN(Node.number) ? Text(Node.value) : FString::SanitizeFloat(Node.number, 0);
}

static FString HelpOf(const RuinAccessNode& Node)
{
	TArray<FString> Said;
	const auto Say = [&](const FText& What) { Said.Add(What.ToString()); };
	if (Node.role_description.len) { Said.Add(Text(Node.role_description)); }
	else if (Node.role == RUIN_ROLE_HEADING) { Say(FText::Format(LOCTEXT("Heading", "heading level {0}"), FMath::Max(1u, Node.level))); }
	else if (Node.role == RUIN_ROLE_TAB) { Say(LOCTEXT("Tab", "tab")); }
	else if (Node.role == RUIN_ROLE_RADIO_BUTTON) { Say(LOCTEXT("RadioButton", "radio button")); }
	else if (Node.role == RUIN_ROLE_SWITCH) { Say(LOCTEXT("Switch", "switch")); }
	else if (Node.role == RUIN_ROLE_PROGRESS_BAR) { Say(LOCTEXT("ProgressBar", "progress bar")); }
	if (Node.checked == RUIN_TRISTATE_MIXED || Node.pressed == RUIN_TRISTATE_MIXED) { Say(LOCTEXT("Mixed", "partly checked")); }
	if (Node.expanded == RUIN_TRISTATE_TRUE) { Say(LOCTEXT("Expanded", "expanded")); }
	if (Node.expanded == RUIN_TRISTATE_FALSE) { Say(LOCTEXT("Collapsed", "collapsed")); }
	if (Node.current.len) { Say(LOCTEXT("Current", "current")); }
	if (Node.states & RUIN_ACCESS_STATE_REQUIRED) { Say(LOCTEXT("Required", "required")); }
	if (Node.states & RUIN_ACCESS_STATE_INVALID) { Say(LOCTEXT("Invalid", "invalid entry")); }
	if (Node.description.len) { Said.Add(Text(Node.description)); }
	else if (Node.placeholder.len && !Node.value.len) { Said.Add(Text(Node.placeholder)); }
	return FString::Join(Said, TEXT(", "));
}

static FBox2f FrameOf(const RuinAccessNode& Node)
{
	return FBox2f(FVector2f(Node.x, Node.y), FVector2f(Node.x + Node.width, Node.y + Node.height));
}

// What Unreal's readers are told ------------------------------------------------------------------------------------

/** A node to Unreal's readers: it answers from the widget's item, on the game's thread, and what they do goes to the page. */
class FRuinAccessible final : public FSlateAccessibleWidget, public IAccessibleActivatable, public IAccessibleProperty,
	public IAccessibleText, public IAccessibleTable, public IAccessibleTableRow
{
public:
	explicit FRuinAccessible(const TSharedRef<SRuinNode>& In) : FSlateAccessibleWidget(In, In->Item.Type) {}

	virtual EAccessibleWidgetType GetWidgetType() const override { return Item().Type; }
	virtual FString GetWidgetName() const override { return Item().Name; }
	virtual FString GetHelpText() const override { return Item().Help; }

	virtual IAccessibleActivatable* AsActivatable() override
	{
		// One of a set is chosen instead.
		return !Item().bChoice && (Item().bToggle || Acts(RUIN_ACCESS_CAN_CLICK)) ? this : nullptr;
	}
	virtual IAccessibleProperty* AsProperty() override
	{
		const EAccessibleWidgetType Type = Item().Type;
		return Type == EAccessibleWidgetType::Slider || Type == EAccessibleWidgetType::TextEdit || Type == EAccessibleWidgetType::ComboBox
			|| !Item().Value.IsEmpty() ? this : nullptr;
	}
	virtual IAccessibleText* AsText() override { return Item().Type == EAccessibleWidgetType::Text ? this : nullptr; }
	virtual IAccessibleTable* AsTable() override
	{
		return Item().Type == EAccessibleWidgetType::List || Item().Type == EAccessibleWidgetType::ComboBox ? this : nullptr;
	}
	virtual IAccessibleTableRow* AsTableRow() override { return Item().bChoice && GetOwningTable() ? this : nullptr; }

	// IAccessibleActivatable
	virtual void Activate() override { Act(Acts(RUIN_ACCESS_CAN_CLICK) ? RUIN_ACCESS_ACTION_CLICK : RUIN_ACCESS_ACTION_FOCUS); }
	virtual bool IsCheckable() const override { return Item().bToggle; }
	virtual bool GetCheckedState() const override { return Item().bOn; }

	// IAccessibleProperty
	virtual bool IsReadOnly() const override { return Item().bReadOnly || !Acts(RUIN_ACCESS_CAN_SET_VALUE); }
	virtual bool IsPassword() const override { return Item().bPassword; }
	virtual float GetStepSize() const override { return Item().Step; }
	virtual float GetMaximum() const override { return Item().Most; }
	virtual float GetMinimum() const override { return Item().Least; }
	virtual FString GetValue() const override { return Item().Value; }
	virtual void SetValue(const FString& Value) override { Act(RUIN_ACCESS_ACTION_SET_VALUE, Value); }

	// IAccessibleText
	virtual const FString& GetText() const override { return Item().Name; }

	// IAccessibleTable
	virtual TArray<TSharedPtr<IAccessibleWidget>> GetSelectedItems() const override
	{
		TArray<TSharedPtr<IAccessibleWidget>> Chosen;
		if (const TSharedPtr<SRuinNode> Node = Mine())
		{
			for (int32 I = 0; I < Node->Children.Num(); ++I)
			{
				const TSharedRef<SRuinNode> Child = StaticCastSharedRef<SRuinNode>(Node->Children.GetChildAt(I));
				if (Child->Item.bChosen) { Chosen.Add(Child->Told.Pin()); }
			}
			Chosen.Remove(nullptr);
		}
		return Chosen;
	}
	virtual bool CanSupportMultiSelection() const override { return Item().bSeveral; }

	// IAccessibleTableRow
	virtual void Select() override { Act(RUIN_ACCESS_ACTION_CLICK); }
	virtual void AddToSelection() override { if (!Item().bChosen) { Select(); } }
	virtual void RemoveFromSelection() override { if (Item().bChosen) { Select(); } }
	virtual bool IsSelected() const override { return Item().bChosen; }
	virtual TSharedPtr<IAccessibleWidget> GetOwningTable() const override
	{
		TSharedPtr<IAccessibleWidget> In = Parent.Pin();
		while (In && !In->AsTable()) { In = In->GetParent(); }
		return In;
	}

private:
	TSharedPtr<SRuinNode> Mine() const { return StaticCastSharedPtr<SRuinNode>(Widget.Pin()); }
	const FRuinReadItem& Item() const
	{
		static const FRuinReadItem Gone;
		const TSharedPtr<SRuinNode> Node = Mine();
		return Node ? Node->Item : Gone;
	}
	bool Acts(uint32 Action) const { return (Item().Actions & Action) != 0; }
	void Act(uint32 Action, const FString& Value = FString()) const
	{
		if (const TSharedPtr<SRuinNode> Node = Mine()) { Node->Reader->Act(Node->Item.Node, Action, Value); }
	}
};

// Slate's widgets ---------------------------------------------------------------------------------------------------

SRuinNode::SRuinNode() : Children(this, false)
{
	SetCanTick(false);
	SetVisibility(EVisibility::HitTestInvisible);
	AccessibleBehavior = EAccessibleBehavior::Auto;
}

TSharedRef<FSlateAccessibleWidget> SRuinNode::CreateAccessibleWidget()
{
	const TSharedRef<FSlateAccessibleWidget> Made = MakeShared<FRuinAccessible>(SharedThis(this));
	Told = Made;
	return Made;
}

static FArrangedWidget Arranged(const TSharedRef<SRuinNode>& Node, FVector2f Corner, const FGeometry& In)
{
	return In.MakeChild(Node, Node->Place.GetSize(), FSlateLayoutTransform(Node->Place.Min - Corner));
}

void SRuinNode::ArrangeAll(const FRuinNodes& Nodes, FVector2f Corner, const FGeometry& AllottedGeometry, FArrangedChildren& ArrangedChildren)
{
	for (int32 I = 0; I < Nodes.Num(); ++I)
	{
		ArrangedChildren.AddWidget(Arranged(StaticCastSharedRef<SRuinNode>(const_cast<FRuinNodes&>(Nodes).GetChildAt(I)), Corner, AllottedGeometry));
	}
}

void SRuinNode::OnArrangeChildren(const FGeometry& AllottedGeometry, FArrangedChildren& ArrangedChildren) const
{
	ArrangeAll(Children, Place.Min, AllottedGeometry, ArrangedChildren);
}

int32 SRuinNode::PaintAll(const FRuinNodes& Nodes, FVector2f Corner, const SWidget& In, const FPaintArgs& Args, const FGeometry& AllottedGeometry,
	const FSlateRect& MyCullingRect, FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bEnabled)
{
	int32 Top = LayerId;
	const FPaintArgs Within = Args.WithNewParent(&In);
	for (int32 I = 0; I < Nodes.Num(); ++I)
	{
		const TSharedRef<SRuinNode> Node = StaticCastSharedRef<SRuinNode>(const_cast<FRuinNodes&>(Nodes).GetChildAt(I));
		const FArrangedWidget Where = Arranged(Node, Corner, AllottedGeometry);
		Top = FMath::Max(Top, Node->Paint(Within, Where.Geometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bEnabled));
	}
	return Top;
}

int32 SRuinNode::OnPaint(const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect,
	FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) const
{
	return PaintAll(Children, Place.Min, *this, Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
}

void SRuinNode::Show(FRuinReadItem&& InItem, float PixelsPerUnit)
{
	Item = MoveTemp(InItem);
	Place = FBox2f(Item.Frame.Min / PixelsPerUnit, Item.Frame.Max / PixelsPerUnit);
	SetEnabled(!Item.bDisabled);
}

// The page's tree ---------------------------------------------------------------------------------------------------

void FRuinPageReader::Read()
{
	size_t Count = 0;
	Tree = ruin_document_access_nodes(Open, ReaderUser, &Count);
	FirstChild.Init(INDEX_NONE, (int32)Count);
	NextSibling.Init(INDEX_NONE, (int32)Count);
	// From the last, so that each list starts with its first.
	for (int32 I = (int32)Count - 1; I > 0; --I)
	{
		const int32 Parent = (int32)Tree[I].parent_index;
		NextSibling[I] = FirstChild[Parent];
		FirstChild[Parent] = I;
	}
	Items.Reset();
	if (Count > 0) { AddChildren(0, RUIN_NO_NODE); }
}

void FRuinPageReader::AddChildren(int32 Of, RuinNode Parent)
{
	for (int32 C = FirstChild[Of]; C >= 0; C = NextSibling[C]) { Add(C, Parent); }
}

void FRuinPageReader::Add(int32 Index, RuinNode Parent)
{
	const RuinAccessNode& Node = Tree[Index];
	const EAccessibleWidgetType Type = TypeOf(Node);
	FString Name = Text(Node.name);
	const bool bEmpty = FirstChild[Index] < 0;
	if (Type == EAccessibleWidgetType::ComboBox || Type == EAccessibleWidgetType::List)
	{
		AddItem(Node, Parent, Type, MoveTemp(Name));
		// A closed list's options are nowhere to be seen.
		if (Type == EAccessibleWidgetType::List || Node.expanded == RUIN_TRISTATE_TRUE) { AddChildren(Index, Node.node); }
	}
	else if (Type != EAccessibleWidgetType::Layout)
	{
		// It says what's in it: only what the user can act on in there is worth a stop of its own, after it.
		if (Type != EAccessibleWidgetType::Unknown) { AddItem(Node, Parent, Type, MoveTemp(Name)); }
		AddControls(Index, Parent);
	}
	else if (!bEmpty && IsLine(Node.role)) { AddLine(Index, Parent); }
	else if (bEmpty)
	{
		if (!Name.IsEmpty()) { AddItem(Node, Parent, EAccessibleWidgetType::Text, MoveTemp(Name)); }
	}
	else if (!Name.IsEmpty() && !IsIn(Index, RUIN_ROLE_COMBO_BOX))
	{
		AddItem(Node, Parent, EAccessibleWidgetType::Layout, MoveTemp(Name));
		AddChildren(Index, Node.node);
	}
	// A group with no name tells the user nothing.
	else { AddChildren(Index, Parent); }
}

/** A line of text is one stop, though parts of it are bold. What's between two links in it is one too. */
void FRuinPageReader::AddLine(int32 Of, RuinNode Parent)
{
	FString Line;
	// The first of the text not added yet, and where that text is.
	int32 From = INDEX_NONE;
	FBox2f Frame(ForceInit);
	for (int32 C = FirstChild[Of];; C = NextSibling[C])
	{
		const bool bMore = C >= 0 && IsText(C);
		if (From >= 0 && !bMore)
		{
			if (HasWords(Line))
			{
				const bool bWhole = C < 0 && From == FirstChild[Of];
				FRuinReadItem& Item = AddItem(Tree[bWhole ? Of : From], Parent, EAccessibleWidgetType::Text, Line.TrimStartAndEnd());
				if (!bWhole) { Item.Frame = Frame; }
			}
			From = INDEX_NONE;
			Line.Reset();
		}
		if (C < 0) { return; }
		if (!bMore)
		{
			Add(C, Parent);
			continue;
		}
		AddText(C, Line);
		Frame = From < 0 ? FrameOf(Tree[C]) : Frame + FrameOf(Tree[C]);
		From = From < 0 ? C : From;
	}
}

void FRuinPageReader::AddControls(int32 Of, RuinNode Parent)
{
	for (int32 C = FirstChild[Of]; C >= 0; C = NextSibling[C])
	{
		if (Can(Tree[C], RUIN_ACCESS_CAN_CLICK | RUIN_ACCESS_CAN_SET_VALUE | RUIN_ACCESS_CAN_INCREMENT)) { Add(C, Parent); }
		else { AddControls(C, Parent); }
	}
}

FRuinReadItem& FRuinPageReader::AddItem(const RuinAccessNode& From, RuinNode Parent, EAccessibleWidgetType Type, FString Name)
{
	FRuinReadItem& Item = Items.AddDefaulted_GetRef();
	Item.Node = From.node;
	Item.Parent = Parent;
	Item.Type = Type;
	Item.Name = MoveTemp(Name);
	Item.Value = ValueOf(From);
	Item.Help = HelpOf(From);
	Item.Frame = FrameOf(From);
	Item.Actions = From.actions;
	Item.bToggle = Type == EAccessibleWidgetType::CheckBox || From.pressed != RUIN_TRISTATE_NONE;
	Item.bOn = From.checked == RUIN_TRISTATE_TRUE || From.pressed == RUIN_TRISTATE_TRUE;
	Item.bChoice = Type == EAccessibleWidgetType::ListItem;
	Item.bChosen = From.selected == RUIN_TRISTATE_TRUE;
	Item.bSeveral = (From.states & RUIN_ACCESS_STATE_MULTISELECTABLE) != 0;
	Item.bReadOnly = (From.states & RUIN_ACCESS_STATE_READ_ONLY) != 0;
	Item.bPassword = (From.states & RUIN_ACCESS_STATE_PROTECTED) != 0;
	Item.bDisabled = (From.states & RUIN_ACCESS_STATE_DISABLED) != 0;
	if (Type == EAccessibleWidgetType::Slider)
	{
		Item.Value = FString::SanitizeFloat(FMath::IsNaN(From.number) ? 0.0 : From.number, 0);
		Item.Least = FMath::IsNaN(From.min) ? 0.0f : (float)From.min;
		Item.Most = FMath::IsNaN(From.max) ? 100.0f : (float)From.max;
		// Unreal takes one with no step for a text field.
		Item.Step = From.step > 0 ? (float)From.step : FMath::Max((Item.Most - Item.Least) / 100.0f, UE_KINDA_SMALL_NUMBER);
	}
	return Item;
}

void FRuinPageReader::AddText(int32 Index, FString& Line) const
{
	if (FirstChild[Index] >= 0)
	{
		for (int32 C = FirstChild[Index]; C >= 0; C = NextSibling[C]) { AddText(C, Line); }
		return;
	}
	const FString More = Text(Tree[Index].name);
	// The space between two words may be in neither.
	if (!Line.IsEmpty() && !More.IsEmpty() && !FChar::IsWhitespace(Line[Line.Len() - 1]) && FChar::IsAlnum(More[0])) { Line += TEXT(" "); }
	Line += More;
}

/** Whether it's text, all of it, with nothing to press in it. */
bool FRuinPageReader::IsText(int32 Index) const
{
	if (!IsInline(Tree[Index].role) || Can(Tree[Index], RUIN_ACCESS_CAN_CLICK)) { return false; }
	for (int32 C = FirstChild[Index]; C >= 0; C = NextSibling[C])
	{
		if (!IsText(C)) { return false; }
	}
	return true;
}

bool FRuinPageReader::IsIn(int32 Index, uint32 Role) const
{
	while (Index > 0)
	{
		Index = (int32)Tree[Index].parent_index;
		if (Tree[Index].role == Role) { return true; }
	}
	return false;
}

// Slate's -----------------------------------------------------------------------------------------------------------

void FRuinPageReader::Write(float PixelsPerUnit)
{
	Scale = PixelsPerUnit;
	bool bSame = Items.Num() == Placed.Num();
	for (int32 I = 0; bSame && I < Items.Num(); ++I) { bSame = Placed[I].Key == Items[I].Node && Placed[I].Value == Items[I].Parent; }
	if (!bSame)
	{
		// All are taken out and put back in order. Those that stay on the page keep their widget, and so what readers have for it.
		Nodes.Reset();
		for (const auto& Pair : Widgets) { Pair.Value->Children.Reset(); }
		TMap<RuinNode, TSharedRef<SRuinNode>> Before = MoveTemp(Widgets);
		Widgets.Reset();
		Placed.Reset();
		for (const FRuinReadItem& Item : Items)
		{
			const TSharedRef<SRuinNode>* Had = Before.Find(Item.Node);
			const TSharedRef<SRuinNode> Node = Had ? *Had : SNew(SRuinNode, *this);
			const TSharedRef<SRuinNode>* Parent = Widgets.Find(Item.Parent);
			(Parent ? (*Parent)->Children : Nodes).Add(Node);
			Widgets.Add(Item.Node, Node);
			Placed.Emplace(Item.Node, Item.Parent);
		}
	}
	FSlateAccessibleMessageHandler& Handler = *FSlateApplication::Get().GetAccessibleMessageHandler();
	for (FRuinReadItem& Item : Items)
	{
		const TSharedRef<SRuinNode>& Node = Widgets[Item.Node];
		const bool bWas = Node->Item.bOn, bNow = Item.bOn;
		const bool bTell = Item.bToggle && bWas != bNow && Node->Told.IsValid();
		Node->Show(MoveTemp(Item), PixelsPerUnit);
		if (bTell)
		{
			Handler.OnWidgetEventRaised(FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(Node, EAccessibleEvent::Activate, bWas, bNow));
		}
	}
	Items.Reset();
}

void FRuinPageReader::Close()
{
	if (Open && Open == Reading) { ruin_document_access_stop(Open, ReaderUser); }
	Nodes.Reset();
	for (const auto& Pair : Widgets) { Pair.Value->Children.Reset(); }
	Widgets.Empty();
	Placed.Empty();
	Reading = nullptr;
	PageFocus = Followed = At = RUIN_NO_NODE;
	AtValue.Reset();
}

void FRuinPageReader::Tick(RuinDocument* Page, float PixelsPerUnit)
{
	Open = Page;
	const bool bOn = Page && FSlateApplication::Get().GetAccessibleMessageHandler()->IsActive();
	if (Reading && (!bOn || Reading != Page)) { Close(); }
	if (!bOn) { return; }
	RuinAccessUpdate Update = {};
	if (ruin_document_access_update(Page, ReaderUser, &Update) != RUIN_OK) { return; }
	const bool bFirst = !Reading;
	Reading = Page;
	if (bFirst || Update.changed + Update.removed > 0 || Scale != PixelsPerUnit)
	{
		Read();
		// In an open list, the focus is on the option that the arrow keys are on.
		PageFocus = Update.focus;
		for (int32 I = 0; I < FirstChild.Num(); ++I)
		{
			if (Tree[I].node == Update.focus && Tree[I].active_descendant != RUIN_NO_NODE)
			{
				PageFocus = Tree[I].active_descendant;
				break;
			}
		}
		Tree = nullptr;
		Write(PixelsPerUnit);
	}
	size_t Count = 0;
	const RuinAnnouncement* Said = ruin_document_access_announcements(Page, ReaderUser, &Count);
	for (size_t I = 0; I < Count; ++I) { Say(Text(Said[I].text)); }
	FollowReader();
	FollowPage();
}

void FRuinPageReader::Say(const FString& Line) const
{
	if (!Line.IsEmpty() && FSlateApplication::Get().GetActiveTopLevelWindow())
	{
		FSlateApplication::Get().GetAccessibleMessageHandler()->MakeAccessibleAnnouncement(Line);
	}
}

/** Where the reader's user has gone, the page's focus goes. */
void FRuinPageReader::FollowReader()
{
	const TSharedPtr<FGenericAccessibleUser> User = FSlateApplication::Get().GetAccessibleMessageHandler()->GetAccessibleUserRegistry().GetUser(0);
	const TSharedPtr<IAccessibleWidget> On = User ? User->GetFocusedAccessibleWidget() : nullptr;
	const TSharedRef<SRuinNode>* Node = nullptr;
	if (On)
	{
		for (const auto& Pair : Widgets)
		{
			if (Pair.Value->Told.HasSameObject(On.Get())) { Node = &Pair.Value; break; }
		}
	}
	if (!Node)
	{
		At = RUIN_NO_NODE;
		return;
	}
	const FRuinReadItem& Item = (*Node)->Item;
	if (Item.Node == At)
	{
		// Unreal's readers aren't told that a number moved under them.
		const bool bSays = Item.Type == EAccessibleWidgetType::Slider || Item.Type == EAccessibleWidgetType::ComboBox;
		if (bSays && Item.Value != AtValue) { Say(Item.Value); }
		AtValue = Item.Value;
		return;
	}
	At = Item.Node;
	AtValue = Item.Value;
	if (At == PageFocus) { return; }
	Act(At, RUIN_ACCESS_ACTION_SCROLL_INTO_VIEW);
#if PLATFORM_DESKTOP
	// Keys go to what's being read, so it has the page's focus. On a phone that would open the keyboard over each field the
	// user passes.
	if (Item.Actions & RUIN_ACCESS_CAN_FOCUS)
	{
		Followed = At;
		Act(At, RUIN_ACCESS_ACTION_FOCUS);
		if (!Root.HasAnyUserFocus()) { FSlateApplication::Get().SetUserFocus(0, Root.AsShared()); }
	}
#endif
}

/** The page's focus has moved, by Tab or the page's own doing: the reader goes there too, while keys go to the page. */
void FRuinPageReader::FollowPage()
{
	if (PageFocus == Followed || !Root.HasAnyUserFocus()) { return; }
	const TSharedRef<SRuinNode>* Node = Widgets.Find(PageFocus);
	if (!Node || PageFocus == At)
	{
		Followed = PageFocus;
		return;
	}
	// Unreal places a new widget in its tree some frames later, and a reader asks at once what it's in.
	const TSharedPtr<FSlateAccessibleWidget> Told = (*Node)->Told.Pin();
	if (!Told || !Told->GetParent()) { return; }
	Followed = At = PageFocus;
	AtValue = (*Node)->Item.Value;
	FSlateApplication::Get().GetAccessibleMessageHandler()->OnWidgetEventRaised(
		FSlateAccessibleMessageHandler::FSlateWidgetAccessibleEventArgs(*Node, EAccessibleEvent::FocusChange, false, true));
}

bool FRuinPageReader::Act(RuinNode Node, uint32 Action, const FString& Value) const
{
	if (!Open || Open != Reading) { return false; }
	const FTCHARToUTF8 Bytes(*Value, Value.Len());
	return ruin_document_access_action(Open, ReaderUser, Node, Action, RuinText(Bytes.Get(), (size_t)Bytes.Length())) != RUIN_OUTCOME_IGNORED;
}

#undef LOCTEXT_NAMESPACE

#endif
