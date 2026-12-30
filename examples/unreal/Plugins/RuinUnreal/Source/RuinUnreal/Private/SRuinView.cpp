#include "SRuinView.h"

#include "Engine/GameViewportClient.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Framework/Application/SlateApplication.h"
#include "Framework/Application/SlateUser.h"
#include "Input/HittestGrid.h"
#include "Layout/ArrangedChildren.h"
#include "Misc/App.h"
#include "Rendering/DrawElements.h"

#include "RuinInputMethod.h"
#include "RuinPages.h"
#include "RuinViewBase.h"
#include "RuinSlateDraw.h"
#include "Widgets/SWindow.h"

void SRuinView::Construct(const FArguments& InArgs, URuinViewBase* InOwner)
{
	Owner = InOwner;
	Brush.DrawAs = ESlateBrushDrawType::Image;
	Brush.Tiling = ESlateBrushTileType::NoTile;
#if RUIN_INSPECTOR
	InspectorBrush = Brush;
#endif
	SetCanTick(true);
	ForceVolatile(InOwner->IsDirectSlate());
	InputMethod = MakeShared<FRuinInputMethod>(InOwner);
	RuinPages::Add(SharedThis(this));
}

SRuinView::~SRuinView()
{
	if (InputMethod)
	{
		InputMethod->Stop();
	}
}

void SRuinView::Tick(const FGeometry& AllottedGeometry, const double InCurrentTime, const float InDeltaTime)
{
	URuinViewBase* View = Owner.Get();
	if (!View)
	{
		return;
	}
	// Slate's time is the real one, so that a page over a paused game still moves. With a fixed time step, as in a
	// recording, a frame is a step long however long it took.
	if (LastTick >= 0.0)
	{
		Clock += FApp::UseFixedTimeStep() ? FApp::GetFixedDeltaTime() : InCurrentTime - LastTick;
	}
	LastTick = InCurrentTime;
	// Slate's units are CSS pixels; its scale (the DPI scale) is Ruin's pixels per CSS pixel.
	const float Scale = FMath::Max(AllottedGeometry.Scale, 0.01f);
	const FVector2D Local = AllottedGeometry.GetLocalSize();
	const int32 Width = FMath::Max(1, FMath::RoundToInt(Local.X * Scale));
	const int32 Height = FMath::Max(1, FMath::RoundToInt(Local.Y * Scale));
	View->Frame(Width, Height, Scale, Clock);
	View->RunHandlers();
	View->PlayTouch();
	InputMethod->Follow(SharedThis(this), AllottedGeometry);
#if WITH_ACCESSIBILITY
	// Now that no call into the page is under way. A handler may have opened another.
	Reader.Tick(reinterpret_cast<RuinDocument*>(View->PageAddress()), Scale);
#endif
	Invalidate(EInvalidateWidgetReason::Paint);
}

FChildren* SRuinView::GetChildren()
{
#if WITH_ACCESSIBILITY
	return &Nodes;
#else
	return &FNoChildren::NoChildrenInstance;
#endif
}

void SRuinView::OnArrangeChildren(const FGeometry& AllottedGeometry, FArrangedChildren& ArrangedChildren) const
{
#if WITH_ACCESSIBILITY
	SRuinNode::ArrangeAll(Nodes, FVector2f::ZeroVector, AllottedGeometry, ArrangedChildren);
#endif
}

int32 SRuinView::OnPaint(const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect,
	FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) const
{
	URuinViewBase* View = Owner.Get();
	if (!View) { return LayerId; }
	static uint64 Paints = 0;
	Painted = ++Paints;
	PaintedFrame = GFrameCounter;
	Grid = &Args.GetHittestGrid();
	GridLayer = LayerId;
	GridUser = Grid->GetUserIndex();
	if (FSlateApplication::IsInitialized() && !HasMouseCapture()
		&& !Takes(AllottedGeometry, FVector2D(FSlateApplication::Get().GetCursorPos())))
	{
		// Slate looks at what's under a mouse that stands still too.
		Grid->RemoveWidget(this);
	}
	const FVector2f Size(AllottedGeometry.GetLocalSize());
	const FVector2f Origin(AllottedGeometry.LocalToAbsolute(FVector2f::ZeroVector));
	const FVector2f Right(AllottedGeometry.LocalToAbsolute(FVector2f(Size.X, 0)));
	const FVector2f Down(AllottedGeometry.LocalToAbsolute(FVector2f(0, Size.Y)));
	const FIntPoint Pixels = View->GetFrameSize(0);
	const auto ClipState = OutDrawElements.GetClippingState();
	const SWindow* Window = OutDrawElements.GetRenderWindow();
	// Slate owns transformed/stencil clipping and HDR conversion in texture mode. Keep that path for those
	// cases; ordinary translated, DPI-scaled widgets can draw directly with a rectangular scissor.
	const bool bFallback = (Window && Window->GetIsHDR())
		|| (ClipState.IsSet() && ClipState->GetClippingMethod() != EClippingMethod::Scissor)
		|| !FMath::IsNearlyEqual(Right.Y, Origin.Y, .01f) || !FMath::IsNearlyEqual(Down.X, Origin.X, .01f)
		|| !FMath::IsNearlyEqual(Right.X - Origin.X, (float)Pixels.X, .51f)
		|| !FMath::IsNearlyEqual(Down.Y - Origin.Y, (float)Pixels.Y, .51f);
	FSlateRect Clip = MyCullingRect;
	if (ClipState.IsSet() && ClipState->ScissorRect.IsSet())
	{
		Clip = Clip.IntersectionWith(ClipState->ScissorRect->GetBoundingBox());
	}
	auto PaintSlot = [&](int32 Slot, FSlateBrush& SlotBrush)
	{
		if (View->IsDirectSlate())
		{
			const auto Renderer = View->GetRenderer(Slot);
			if (!Renderer) { SlotBrush.SetResourceObject(nullptr); return; }
			if (!bFallback)
			{
				SlotBrush.SetResourceObject(nullptr);
				FSlateDrawElement::MakeCustom(OutDrawElements, LayerId++, MakeRuinSlateDraw(Renderer, Origin, Clip));
				return;
			}
			UTextureRenderTarget2D* Texture = View->PrepareTexture(Slot);
			if (!Texture) { return; }
			FSlateDrawElement::MakeCustom(OutDrawElements, LayerId++, MakeRuinSlateDraw(Renderer, Origin, Clip,
				Texture));
		}
		if (UTextureRenderTarget2D* Target = View->GetTarget(Slot))
		{
			SlotBrush.SetResourceObject(Target);
			SlotBrush.ImageSize = Size;
			FSlateDrawElement::MakeBox(OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), &SlotBrush,
				ESlateDrawEffect::PreMultipliedAlpha | ESlateDrawEffect::NoGamma, FLinearColor::White);
		}
		else { SlotBrush.SetResourceObject(nullptr); }
	};
	PaintSlot(0, Brush);
#if RUIN_INSPECTOR
	PaintSlot(1, InspectorBrush);
#endif
#if WITH_ACCESSIBILITY
	LayerId = SRuinNode::PaintAll(Nodes, FVector2f::ZeroVector, *this, Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId,
		InWidgetStyle, bParentEnabled);
#endif
	return LayerId;
}

bool SRuinView::Takes(const FGeometry& Geometry, const FVector2D& Place) const
{
	URuinViewBase* View = Owner.Get();
	if (!View || !Geometry.IsUnderLocation(Place)) { return false; }
	const FVector2D At = Geometry.AbsoluteToLocal(Place);
	return View->PointerMeets((float)At.X, (float)At.Y);
}

bool SRuinView::IsShownIn(const FViewport* Viewport) const
{
	const URuinViewBase* View = Owner.Get();
	const UGameViewportClient* Shown = View ? View->GetShownIn() : nullptr;
	return Shown && Shown->Viewport == Viewport && GFrameCounter - PaintedFrame <= 1;
}

void SRuinView::PointedAt(const FPointerEvent& Event, ERuinPointed What, bool bHeld)
{
	URuinViewBase* View = Owner.Get();
	// One that's hidden keeps its last place. One that's out of its window has no grid any more.
	if (!View || !Grid || GFrameCounter - PaintedFrame > 1 || !FSlateApplication::Get().FindWidgetWindow(AsShared())) { return; }
	const FGeometry& Geometry = GetTickSpaceGeometry();
	const FVector2D Place(Event.GetScreenSpacePosition());
	const bool bTakes = Takes(Geometry, Place);
	if (bTakes != Grid->ContainsWidget(this))
	{
		if (bTakes)
		{
			const int32 User = Grid->GetUserIndex();
			Grid->SetUserIndex(GridUser);
			Grid->AddWidget(this, 0, GridLayer, GetProxyHandle().GetWidgetSortOrder());
			Grid->SetUserIndex(User);
		}
		else { Grid->RemoveWidget(this); }
	}
	const FVector2D At = Geometry.AbsoluteToLocal(Place);
	const bool bWatches = View->GetTakes() == ERuinTakes::Nothing;
	const bool bThere = !bHeld && !bTakes && Geometry.IsUnderLocation(Place);
	if (Event.IsTouchEvent())
	{
		const int32 Finger = (int32)Event.GetPointerIndex();
		if (What == ERuinPointed::Down && bThere)
		{
			View->TouchInput(1, Finger, (float)At.X, (float)At.Y, Event.GetTouchForce());
			if (bWatches) { Watched.Add(Finger); }
			// The game's, wherever it goes from here.
			else { View->TouchInput(3, Finger, (float)At.X, (float)At.Y, 0.0f); }
		}
		else if (Watched.Contains(Finger) && What != ERuinPointed::Down)
		{
			View->TouchInput(What == ERuinPointed::Up ? 2 : 0, Finger, (float)At.X, (float)At.Y, Event.GetTouchForce());
			if (What == ERuinPointed::Up) { Watched.Remove(Finger); }
		}
		return;
	}
	const uint32 Bit = 1u << MouseButton(Event.GetEffectingButton());
	switch (What)
	{
	case ERuinPointed::Moved:
		if (bThere) { Tell(0, At, FKey()); }
		break;
	case ERuinPointed::Down:
		if (bThere)
		{
			PressedBeside |= Bit;
			Tell(1, At, Event.GetEffectingButton());
		}
		break;
	case ERuinPointed::Up:
		// The game may hold the mouse since.
		if (PressedBeside & Bit)
		{
			PressedBeside &= ~Bit;
			Tell(2, At, Event.GetEffectingButton());
		}
		break;
	case ERuinPointed::Wheel:
		if (bThere && bWatches) { Wheel(At, Event); }
		break;
	}
}

/** Its number for the page: 0 for the left one, and for none. */
int32 SRuinView::MouseButton(const FKey& Button)
{
	return Button == EKeys::RightMouseButton ? 1
		: Button == EKeys::MiddleMouseButton ? 2
		: Button == EKeys::ThumbMouseButton ? 3
		: Button == EKeys::ThumbMouseButton2 ? 4
		: 0;
}

bool SRuinView::Tell(int32 Phase, const FVector2D& At, const FKey& Button)
{
	URuinViewBase* View = Owner.Get();
	return View && View->PointerInput(Phase, (float)At.X, (float)At.Y, MouseButton(Button));
}

bool SRuinView::Wheel(const FVector2D& At, const FPointerEvent& Event)
{
	URuinViewBase* View = Owner.Get();
	if (!View) { return false; }
	View->PointerInput(0, (float)At.X, (float)At.Y, 0);
	// Slate's wheel delta is positive away from the user (scrolling up); Ruin's dy is positive scrolling down.
	const float Lines = -Event.GetWheelDelta();
	const bool bSideways = Event.IsShiftDown();
	return View->WheelInput(bSideways ? Lines : 0.0f, bSideways ? 0.0f : Lines);
}

FReply SRuinView::Pointer(int32 Phase, const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
{
	URuinViewBase* View = Owner.Get();
	// Slate tells a touch nobody took again, as the mouse: the page has had it.
	if (!View || MouseEvent.IsTouchEvent())
	{
		return FReply::Unhandled();
	}
	const FVector2D At = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
	const bool bTaken = Tell(Phase, At, MouseEvent.GetEffectingButton());
	const bool bCaptured = HasMouseCapture();
	if (Phase == 1 && bTaken)
	{
		return FReply::Handled().CaptureMouse(SharedThis(this)).SetUserFocus(SharedThis(this), EFocusCause::Mouse);
	}
	if (Phase == 2 && bCaptured)
	{
		return FReply::Handled().ReleaseMouseCapture();
	}
	// Honor consumed hover events too (including the inspector), and retain a captured gesture.
	return bTaken || bCaptured ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinView::OnMouseMove(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
{
	return Pointer(0, MyGeometry, MouseEvent);
}

FReply SRuinView::OnMouseButtonDown(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
{
	// Before the click moves the caret.
	InputMethod->Finish();
	return Pointer(1, MyGeometry, MouseEvent);
}

FReply SRuinView::OnMouseButtonUp(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
{
	return Pointer(2, MyGeometry, MouseEvent);
}

FReply SRuinView::OnMouseButtonDoubleClick(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
{
	// Slate sends a double click in place of the second press; Ruin counts clicks itself.
	return Pointer(1, MyGeometry, MouseEvent);
}

void SRuinView::OnMouseLeave(const FPointerEvent& MouseEvent)
{
	if (URuinViewBase* View = Owner.Get(); View && !HasMouseCapture() && !MouseEvent.IsTouchEvent())
	{
		View->PointerInput(3, 0.0f, 0.0f, 0);
	}
}

bool SRuinView::Touch(int32 Phase, const FGeometry& MyGeometry, const FPointerEvent& TouchEvent)
{
	URuinViewBase* View = Owner.Get();
	const FVector2D At = MyGeometry.AbsoluteToLocal(TouchEvent.GetScreenSpacePosition());
	return View && View->TouchInput(Phase, (int32)TouchEvent.GetPointerIndex(), (float)At.X, (float)At.Y, TouchEvent.GetTouchForce());
}

FReply SRuinView::OnTouchStarted(const FGeometry& MyGeometry, const FPointerEvent& TouchEvent)
{
	const int32 Finger = (int32)TouchEvent.GetPointerIndex();
	if (!Touch(1, MyGeometry, TouchEvent))
	{
		// The game's, wherever it goes from here.
		Touch(3, MyGeometry, TouchEvent);
		return FReply::Unhandled();
	}
	Fingers.Add(Finger);
	// Slate captures each finger by itself. The focus stays: a thumb on a stick takes no keys from the game.
	return FReply::Handled().CaptureMouse(SharedThis(this));
}

FReply SRuinView::OnTouchMoved(const FGeometry& MyGeometry, const FPointerEvent& TouchEvent)
{
	if (!Fingers.Contains((int32)TouchEvent.GetPointerIndex()))
	{
		return FReply::Unhandled();
	}
	Touch(0, MyGeometry, TouchEvent);
	return FReply::Handled();
}

FReply SRuinView::OnTouchEnded(const FGeometry& MyGeometry, const FPointerEvent& TouchEvent)
{
	// Out of the list first: letting go of the capture tells OnMouseCaptureLost.
	if (Fingers.Remove((int32)TouchEvent.GetPointerIndex()) == 0)
	{
		return FReply::Unhandled();
	}
	Touch(2, MyGeometry, TouchEvent);
	FReply Reply = FReply::Handled().ReleaseMouseCapture();
	if (URuinViewBase* View = Owner.Get(); View && View->WantsKeys())
	{
		Reply.SetUserFocus(SharedThis(this), EFocusCause::Mouse);
	}
	return Reply;
}

void SRuinView::OnMouseCaptureLost(const FCaptureLostEvent& CaptureLostEvent)
{
	// A finger something else took over, a dialog say.
	if (Fingers.Remove(CaptureLostEvent.PointerIndex) > 0)
	{
		if (URuinViewBase* View = Owner.Get())
		{
			View->TouchInput(3, CaptureLostEvent.PointerIndex, 0.0f, 0.0f, 0.0f);
		}
	}
}

FReply SRuinView::OnMouseWheel(const FGeometry& MyGeometry, const FPointerEvent& MouseEvent)
{
	return Wheel(MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()), MouseEvent) ? FReply::Handled() : FReply::Unhandled();
}

bool SRuinView::Key(const FKeyEvent& InKeyEvent, bool bDown)
{
	URuinViewBase* View = Owner.Get();
	if (!View || URuinViewBase::IsPlayingTouch())
	{
		return false;
	}
	const FModifierKeysState& Mods = InKeyEvent.GetModifierKeys();
	const int32 ModBits = (Mods.IsShiftDown() ? 1 : 0) | (Mods.IsControlDown() ? 2 : 0) | (Mods.IsAltDown() ? 4 : 0)
		| (Mods.IsCommandDown() ? 8 : 0);
	const uint32 Char = InKeyEvent.GetCharacter();
	FString Character;
	if (Char >= 32 && Char != 127 && Char < 0xD800)
	{
		Character.AppendChar((TCHAR)Char);
	}
	const ERuinPress Press = !bDown ? ERuinPress::Up : InKeyEvent.IsRepeat() ? ERuinPress::Held : ERuinPress::Down;
	return View->KeyOrPadInput(InKeyEvent.GetKey(), Character, Press, ModBits);
}

FReply SRuinView::OnKeyDown(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)
{
	return Key(InKeyEvent, true) ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinView::OnKeyUp(const FGeometry& MyGeometry, const FKeyEvent& InKeyEvent)
{
	return Key(InKeyEvent, false) ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinView::OnAnalogValueChanged(const FGeometry& MyGeometry, const FAnalogInputEvent& InEvent)
{
	URuinViewBase* View = Owner.Get();
	return View && !URuinViewBase::IsPlayingTouch() && View->StickInput(InEvent.GetKey(), InEvent.GetAnalogValue()) ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinView::OnKeyChar(const FGeometry& MyGeometry, const FCharacterEvent& InCharacterEvent)
{
	URuinViewBase* View = Owner.Get();
	const TCHAR Char = InCharacterEvent.GetCharacter();
	if (!View || Char < 32 || Char == 127)
	{
		return FReply::Unhandled();
	}
	FString Text;
	if (Char >= 0xD800 && Char < 0xDC00)
	{
		HighSurrogate = Char;
		return FReply::Handled();
	}
	if (Char >= 0xDC00 && Char < 0xE000)
	{
		if (HighSurrogate == 0)
		{
			return FReply::Unhandled();
		}
		Text.AppendChar(HighSurrogate);
		HighSurrogate = 0;
	}
	Text.AppendChar(Char);
	return View->TextInput(Text) ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinView::OnFocusReceived(const FGeometry& MyGeometry, const FFocusEvent& InFocusEvent)
{
	if (URuinViewBase* View = Owner.Get())
	{
		View->FocusChanged(true);
	}
#if WITH_ACCESSIBILITY
	Reader.Focused();
#endif
	return FReply::Handled();
}

void SRuinView::OnFocusLost(const FFocusEvent& InFocusEvent)
{
	// What it was composing is typed, as when leaving any other field.
	InputMethod->Stop();
	if (URuinViewBase* View = Owner.Get())
	{
		View->FocusChanged(false);
	}
}

FCursorReply SRuinView::OnCursorQuery(const FGeometry& MyGeometry, const FPointerEvent& CursorEvent) const
{
	URuinViewBase* View = Owner.Get();
	return View ? FCursorReply::Cursor(View->GetCursor()) : FCursorReply::Unhandled();
}
