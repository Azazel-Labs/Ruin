#include "RuinKeys.h"

#include "InputCoreTypes.h"

FRuinKeyNames RuinKeyNames(const FKey& Key, const FString& Character, bool bShift)
{
	// Keys that are the same on every layout.
	static const TMap<FName, FRuinKeyNames> Named = {
		{ "Enter", { "Enter", "Enter" } }, { "Escape", { "Escape", "Escape" } }, { "Tab", { "Tab", "Tab" } },
		{ "BackSpace", { "Backspace", "Backspace" } }, { "SpaceBar", { " ", "Space" } }, { "Delete", { "Delete", "Delete" } },
		{ "Insert", { "Insert", "Insert" } }, { "Home", { "Home", "Home" } }, { "End", { "End", "End" } },
		{ "PageUp", { "PageUp", "PageUp" } }, { "PageDown", { "PageDown", "PageDown" } },
		{ "Left", { "ArrowLeft", "ArrowLeft" } }, { "Right", { "ArrowRight", "ArrowRight" } },
		{ "Up", { "ArrowUp", "ArrowUp" } }, { "Down", { "ArrowDown", "ArrowDown" } },
		{ "LeftShift", { "Shift", "ShiftLeft" } }, { "RightShift", { "Shift", "ShiftRight" } },
		{ "LeftControl", { "Control", "ControlLeft" } }, { "RightControl", { "Control", "ControlRight" } },
		{ "LeftAlt", { "Alt", "AltLeft" } }, { "RightAlt", { "Alt", "AltRight" } },
		{ "LeftCommand", { "Meta", "MetaLeft" } }, { "RightCommand", { "Meta", "MetaRight" } },
	};
	// Keys that type something of their layout's: which key each is.
	static const TMap<FName, FString> Codes = {
		{ "Zero", "Digit0" }, { "One", "Digit1" }, { "Two", "Digit2" }, { "Three", "Digit3" }, { "Four", "Digit4" },
		{ "Five", "Digit5" }, { "Six", "Digit6" }, { "Seven", "Digit7" }, { "Eight", "Digit8" }, { "Nine", "Digit9" },
		{ "Semicolon", "Semicolon" }, { "Equals", "Equal" }, { "Comma", "Comma" }, { "Hyphen", "Minus" }, { "Underscore", "Minus" },
		{ "Period", "Period" }, { "Slash", "Slash" }, { "Tilde", "Backquote" }, { "LeftBracket", "BracketLeft" },
		{ "Backslash", "Backslash" }, { "RightBracket", "BracketRight" },
	};
	const FName Name = Key.GetFName();
	if (const FRuinKeyNames* Found = Named.Find(Name)) { return *Found; }
	const FString Text = Name.ToString();
	if (Text.Len() == 1 && FChar::IsAlpha(Text[0]))
	{
		return { bShift ? Text.ToUpper() : Text.ToLower(), TEXT("Key") + Text.ToUpper() };
	}
	if (Text.Len() > 1 && Text[0] == TEXT('F') && Text.Mid(1).IsNumeric()) { return { Text, Text }; }
	const FString* Code = Codes.Find(Name);
	return { Character.IsEmpty() ? FString(TEXT("Unidentified")) : Character, Code ? *Code : FString() };
}

int32 RuinPadButton(const FKey& Key)
{
	static const FKey Buttons[] = {
		EKeys::Gamepad_FaceButton_Bottom, EKeys::Gamepad_FaceButton_Right, EKeys::Gamepad_FaceButton_Left, EKeys::Gamepad_FaceButton_Top,
		EKeys::Gamepad_LeftShoulder, EKeys::Gamepad_RightShoulder, EKeys::Gamepad_LeftTrigger, EKeys::Gamepad_RightTrigger,
		EKeys::Gamepad_Special_Left, EKeys::Gamepad_Special_Right, EKeys::Gamepad_LeftThumbstick, EKeys::Gamepad_RightThumbstick,
		EKeys::Gamepad_DPad_Up, EKeys::Gamepad_DPad_Down, EKeys::Gamepad_DPad_Left, EKeys::Gamepad_DPad_Right,
	};
	for (int32 Button = 0; Button < UE_ARRAY_COUNT(Buttons); ++Button)
	{
		if (Key == Buttons[Button]) { return Button; }
	}
	return INDEX_NONE;
}
