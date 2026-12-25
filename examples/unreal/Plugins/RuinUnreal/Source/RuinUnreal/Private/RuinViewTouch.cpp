// The page's touch controls (docs/touch-controls.md) as a gamepad of the game's. They go in where a real gamepad's
// buttons and sticks do, through Slate to the viewport, as the engine's own virtual joystick does.

#include "RuinViewBase.h"

#include "Framework/Application/SlateApplication.h"
#include "GenericPlatform/GenericPlatformInputDeviceMapper.h"

/** Slate calls the widgets before it returns, so this says whose button they're told of. */
static bool bPlayingTouch = false;

bool URuinViewBase::IsPlayingTouch()
{
	return bPlayingTouch;
}

FVector2D URuinViewBase::TakeLook()
{
	const TArray<float> Moved = LookedAround();
	return Moved.Num() == 2 ? FVector2D(Moved[0], Moved[1]) : FVector2D::ZeroVector;
}

void URuinViewBase::PlayTouch()
{
	const TArray<float> Pad = bTouchGamepad ? TouchPad() : TArray<float>();
	if (Pad.Num() == 5)
	{
		SendTouchPad((uint32)Pad[0], FVector2D(Pad[1], Pad[2]), FVector2D(Pad[3], Pad[4]));
	}
	else
	{
		SendTouchPad(0, FVector2D::ZeroVector, FVector2D::ZeroVector);
	}
}

void URuinViewBase::SendTouchPad(uint32 Held, const FVector2D& Left, const FVector2D& Right)
{
	const FVector2D* Sticks[2] = { &Left, &Right };
	const bool bOff[2] = { !Left.IsZero(), !Right.IsZero() };
	const bool bSticks = bOff[0] || bOff[1] || bTouchSticks[0] || bTouchSticks[1];
	if ((Held == TouchHeld && !bSticks) || !FSlateApplication::IsInitialized())
	{
		return;
	}
	// In the W3C standard gamepad's order. The last, the maker's own button, is the system's here.
	static const FKey Buttons[] = {
		EKeys::Gamepad_FaceButton_Bottom, EKeys::Gamepad_FaceButton_Right, EKeys::Gamepad_FaceButton_Left, EKeys::Gamepad_FaceButton_Top,
		EKeys::Gamepad_LeftShoulder, EKeys::Gamepad_RightShoulder, EKeys::Gamepad_LeftTrigger, EKeys::Gamepad_RightTrigger,
		EKeys::Gamepad_Special_Left, EKeys::Gamepad_Special_Right, EKeys::Gamepad_LeftThumbstick, EKeys::Gamepad_RightThumbstick,
		EKeys::Gamepad_DPad_Up, EKeys::Gamepad_DPad_Down, EKeys::Gamepad_DPad_Left, EKeys::Gamepad_DPad_Right,
	};
	static const FKey Axes[2][2] = { { EKeys::Gamepad_LeftX, EKeys::Gamepad_LeftY }, { EKeys::Gamepad_RightX, EKeys::Gamepad_RightY } };

	FSlateApplication& Slate = FSlateApplication::Get();
	const IPlatformInputDeviceMapper& Mapper = IPlatformInputDeviceMapper::Get();
	const FPlatformUserId User = Mapper.GetPrimaryPlatformUser();
	const FInputDeviceId Device = Mapper.GetPrimaryInputDeviceForUser(User);
	// A game that a finger just started has nothing with the focus yet, and gamepads go to what has it.
	if (!Slate.GetUserFocusedWidget(0).IsValid())
	{
		Slate.SetAllUserFocusToGameViewport();
	}
	const uint32 Was = TouchHeld;
	const bool bWasOff[2] = { bTouchSticks[0], bTouchSticks[1] };
	// Before it's told: what the game does about a press may take the page away, which lets go of everything. The rest of
	// this isn't told then.
	TouchHeld = Held;
	bTouchSticks[0] = bOff[0];
	bTouchSticks[1] = bOff[1];
	TGuardValue<bool> Playing(bPlayingTouch, true);
	for (int32 Button = 0; Button < UE_ARRAY_COUNT(Buttons); ++Button)
	{
		const uint32 Bit = 1u << Button;
		if ((Was & Bit) == (Held & Bit) || TouchHeld != Held)
		{
			continue;
		}
		const FName Name = Buttons[Button].GetFName();
		// A trigger is an axis as well: games map either.
		const FName Pull = Button == 6 ? EKeys::Gamepad_LeftTriggerAxis.GetFName() : Button == 7 ? EKeys::Gamepad_RightTriggerAxis.GetFName() : NAME_None;
		if (!Pull.IsNone())
		{
			Slate.OnControllerAnalog(Pull, User, Device, (Held & Bit) ? 1.0f : 0.0f);
		}
		if (Held & Bit)
		{
			Slate.OnControllerButtonPressed(Name, User, Device, false);
		}
		else
		{
			Slate.OnControllerButtonReleased(Name, User, Device, false);
		}
	}
	for (int32 Stick = 0; Stick < 2; ++Stick)
	{
		// Each frame while it's off its middle, as a gamepad does, and once as it's back.
		if ((bOff[Stick] || bWasOff[Stick]) && bTouchSticks[Stick] == bOff[Stick])
		{
			Slate.OnControllerAnalog(Axes[Stick][0].GetFName(), User, Device, (float)Sticks[Stick]->X);
			// Unreal's sticks go up, Ruin's go down as pages do.
			Slate.OnControllerAnalog(Axes[Stick][1].GetFName(), User, Device, (float)-Sticks[Stick]->Y);
		}
	}
}
