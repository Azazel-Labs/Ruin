#include "SRuinPage.h"

#include "Engine/TextureRenderTarget2D.h"
#include "Input/Events.h"
#include "Rendering/DrawElements.h"

#include "RuinPage.h"

void SRuinPage::Construct(const FArguments& InArgs)
{
	Page = InArgs._Page;
	check(Page.IsValid());
	Brush.DrawAs = ESlateBrushDrawType::Image;
	Brush.Tiling = ESlateBrushTileType::NoTile;
	SetCanTick(true);
}

void SRuinPage::Tick(const FGeometry& AllottedGeometry, const double InCurrentTime, const float InDeltaTime)
{
	if (LastTick >= 0.0 && !bPaused) { Clock += InCurrentTime - LastTick; }
	LastTick = InCurrentTime;
	// Slate's units are CSS pixels, and its scale (the DPI scale) is Ruin's pixels to a CSS pixel.
	const float Scale = FMath::Max(AllottedGeometry.Scale, 0.01f);
	const FVector2D Local = AllottedGeometry.GetLocalSize();
	Page->Update(FIntPoint(FMath::RoundToInt(Local.X * Scale), FMath::RoundToInt(Local.Y * Scale)), Scale, Clock);
	Invalidate(EInvalidateWidgetReason::Paint);
}

int32 SRuinPage::OnPaint(const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect,
	FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) const
{
	UTextureRenderTarget2D* Texture = Page->GetTexture();
	Brush.SetResourceObject(Texture);
	if (Texture)
	{
		Brush.ImageSize = AllottedGeometry.GetLocalSize();
		FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), &Brush,
			ESlateDrawEffect::PreMultipliedAlpha | ESlateDrawEffect::NoGamma, FLinearColor::White);
	}
	return LayerId + 1;
}

/** Slate's users count from 0, and Ruin's players from 1. */
static int32 Player(const FInputEvent& Event)
{
	return Event.GetUserIndex() + 1;
}

FVector2f SRuinPage::At(const FGeometry& MyGeometry, const FPointerEvent& Event) const
{
	return FVector2f(MyGeometry.AbsoluteToLocal(Event.GetScreenSpacePosition()) * MyGeometry.Scale);
}

FReply SRuinPage::Button(const FGeometry& MyGeometry, const FPointerEvent& Event, bool bDown)
{
	const FKey Is = Event.GetEffectingButton();
	const int32 Index = Is == EKeys::RightMouseButton ? 1 : Is == EKeys::MiddleMouseButton ? 2 : Is == EKeys::ThumbMouseButton ? 3 : Is == EKeys::ThumbMouseButton2 ? 4 : 0;
	const bool bTook = Page->PointerButton(Player(Event), At(MyGeometry, Event), Index, bDown ? FRuinPage::EPress::Down : FRuinPage::EPress::Up);
	if (bDown && bTook)
	{
		return FReply::Handled().CaptureMouse(SharedThis(this)).SetUserFocus(SharedThis(this), EFocusCause::Mouse);
	}
	if (!bDown && HasMouseCapture()) { return FReply::Handled().ReleaseMouseCapture(); }
	return bTook ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinPage::OnMouseMove(const FGeometry& MyGeometry, const FPointerEvent& Event)
{
	return Page->PointerMove(Player(Event), At(MyGeometry, Event)) || HasMouseCapture() ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinPage::OnMouseButtonDown(const FGeometry& MyGeometry, const FPointerEvent& Event)
{
	return Button(MyGeometry, Event, true);
}

FReply SRuinPage::OnMouseButtonUp(const FGeometry& MyGeometry, const FPointerEvent& Event)
{
	return Button(MyGeometry, Event, false);
}

FReply SRuinPage::OnMouseButtonDoubleClick(const FGeometry& MyGeometry, const FPointerEvent& Event)
{
	// Slate sends a double click in place of the second press. Ruin counts clicks itself.
	return Button(MyGeometry, Event, true);
}

void SRuinPage::OnMouseLeave(const FPointerEvent& Event)
{
	if (!HasMouseCapture()) { Page->PointerLeave(Player(Event)); }
}

FReply SRuinPage::OnMouseWheel(const FGeometry& MyGeometry, const FPointerEvent& Event)
{
	Page->PointerMove(Player(Event), At(MyGeometry, Event));
	// Slate's wheel is positive away from the player, which scrolls up.
	const float Notches = -Event.GetWheelDelta();
	return Page->Wheel(Player(Event), Event.IsShiftDown() ? FVector2f(Notches, 0) : FVector2f(0, Notches)) ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinPage::Key(const FKeyEvent& Event, bool bDown)
{
	const uint32 Char = Event.GetCharacter();
	FString Character;
	if (Char >= 32 && Char != 127 && Char < 0xD800) { Character.AppendChar(TCHAR(Char)); }
	const FRuinPage::EPress Press = !bDown ? FRuinPage::EPress::Up : Event.IsRepeat() ? FRuinPage::EPress::Held : FRuinPage::EPress::Down;
	return Page->Key(Player(Event), Event.GetKey(), Character, Press, Event.GetModifierKeys()) ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinPage::OnKeyDown(const FGeometry& MyGeometry, const FKeyEvent& Event)
{
	return Key(Event, true);
}

FReply SRuinPage::OnKeyUp(const FGeometry& MyGeometry, const FKeyEvent& Event)
{
	return Key(Event, false);
}

FReply SRuinPage::OnAnalogValueChanged(const FGeometry& MyGeometry, const FAnalogInputEvent& Event)
{
	return Page->Axis(Player(Event), Event.GetKey(), Event.GetAnalogValue()) ? FReply::Handled() : FReply::Unhandled();
}

FReply SRuinPage::OnKeyChar(const FGeometry& MyGeometry, const FCharacterEvent& Event)
{
	const TCHAR Char = Event.GetCharacter();
	if (Char < 32 || Char == 127) { return FReply::Unhandled(); }
	if (Char >= 0xD800 && Char < 0xDC00)
	{
		HighSurrogate = Char;
		return FReply::Handled();
	}
	FString Text;
	if (Char >= 0xDC00 && Char < 0xE000)
	{
		if (HighSurrogate == 0) { return FReply::Unhandled(); }
		Text.AppendChar(HighSurrogate);
	}
	HighSurrogate = 0;
	Text.AppendChar(Char);
	return Page->Text(Player(Event), Text) ? FReply::Handled() : FReply::Unhandled();
}

void SRuinPage::OnFocusLost(const FFocusEvent& Event)
{
	Page->LetGo(int32(Event.GetUser()) + 1);
}
