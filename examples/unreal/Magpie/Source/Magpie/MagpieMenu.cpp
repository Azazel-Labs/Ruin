#include "MagpieMenu.h"

#include "Engine/World.h"
#include "Ferreal/RuinView.h"
#include "Dom/JsonValue.h"
#include "HAL/FileManager.h"
#include "InputCoreTypes.h"
#include "MagpieMeshes.h"
#include "MagpiePage.h"
#include "Misc/CommandLine.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"

namespace
{
	/** cm for each of a page's CSS pixels: the deck is 1.8 m wide, so that nothing near the camera is too small for shadows. */
	constexpr double Cm = 0.15625;
	const FVector2D Bay(60 + 52 + 282, 40 + 142 + 192);
	constexpr double BayFloor = 110 + 3;
	const FIntPoint TapeSize(500, 320);
	constexpr double Lean = 28;
	constexpr int32 Letters = 12;
	/** The rule on the card: what deck.css makes the keys by. */
	const TCHAR* const Rule = TEXT("#keys button {\n  --depth: 62;\n  --bevel: 11;\n  --metal: 0;\n  border-radius: 20px;\n  background: #efe6d2;\n}");
	const TCHAR* const Colors[] = { TEXT("red"), TEXT("sea"), TEXT("sand"), TEXT("smoke") };
}

AMagpieMenu::AMagpieMenu()
{
	PrimaryActorTick.bCanEverTick = true;
	RootComponent = CreateDefaultSubobject<USceneComponent>(TEXT("Root"));
}

FString AMagpieMenu::Hours(int32 Minutes) { return FString::Printf(TEXT("%d h %02d min"), Minutes / 60, Minutes % 60); }

// The game's own saves would be here. These are kept in a text file, a line for each tape.
// A film always starts with the same tapes, and leaves the player's own alone.
static bool IsFilm()
{
	FString Folder;
	return FParse::Param(FCommandLine::Get(), TEXT("MagpieDry")) || FParse::Value(FCommandLine::Get(), TEXT("MagpieOut="), Folder);
}

void AMagpieMenu::Load()
{
	const TCHAR* First =
		TEXT("FIRST TRY\tred\t2\tHangar, crane 2|148\tMedbay, ward B|251\tDeck 4, coolant lock|372\n")
		TEXT("NO DEATHS\tsea\t1\tAirlock 1|38\tMess hall|97\n")
		TEXT("SAM\tsand\t3\tAirlock 1|52\tHangar, crane 2|190\tMedbay, ward B|333\tCrew quarters|665\n")
		TEXT("LAST CHANCE\tsmoke\t1\tReactor, floor 3|1068\tReactor, core|1127\n")
		TEXT("SPEEDRUN\tred\t0\tMedbay, ward B|31\n")
		TEXT("\tblank\t0\n");
	FString Text;
	if (IsFilm() || !FFileHelper::LoadFileToString(Text, *(FPaths::ProjectSavedDir() / TEXT("Tapes.txt")))) { Text = First; }
	TArray<FString> Lines;
	Text.ParseIntoArrayLines(Lines);
	for (const FString& Line : Lines)
	{
		TArray<FString> Part;
		Line.ParseIntoArray(Part, TEXT("\t"), false);
		if (Part.Num() < 3 || Tapes.Num() == 6) { continue; }
		FMagpieTape& Tape = Tapes.AddDefaulted_GetRef();
		Tape.Name = Part[0];
		Tape.Color = Part[1];
		for (int32 I = 3; I < Part.Num(); ++I)
		{
			if (FString Place, Minutes; Part[I].Split(TEXT("|"), &Place, &Minutes)) { Tape.Saves.Add({ Place, FCString::Atoi(*Minutes) }); }
		}
		Tape.At = FMath::Clamp(FCString::Atoi(*Part[2]), 0, FMath::Max(Tape.Saves.Num() - 1, 0));
	}
}

void AMagpieMenu::Store() const
{
	if (IsFilm()) { return; }
	FString Text;
	for (const FMagpieTape& Tape : Tapes)
	{
		Text += FString::Printf(TEXT("%s\t%s\t%d"), *Tape.Name, *Tape.Color, Tape.At);
		for (const FMagpieSave& Save : Tape.Saves) { Text += FString::Printf(TEXT("\t%s|%d"), *Save.Place, Save.Minutes); }
		Text += TEXT("\n");
	}
	FFileHelper::SaveStringToFile(Text, *(FPaths::ProjectSavedDir() / TEXT("Tapes.txt")), FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM);
}

void AMagpieMenu::BeginPlay()
{
	Super::BeginPlay();
	Clicks.Start(this);
	// Lying back on the table, as a machine's front does: the shelf, the deck and the label maker in a row, on one slope.
	const FQuat Slope = FRotator(62, 0, 0).Quaternion();
	const FVector Right = Slope.RotateVector(FVector(0, -1, 0)), Middle(0, 0, 38);
	const auto Beside = [&](double Pixels) { return FTransform(Slope, Middle + Right * Pixels * Cm); };
	Deck = AMagpiePage::Open(GetWorld(), TEXT("Pages/deck.html"), FIntPoint(1280, 960), Cm, Beside(0), &Clicks);
	Shelf = AMagpiePage::Open(GetWorld(), TEXT("Pages/shelf.html"), FIntPoint(620, 960), Cm, Beside(-910), nullptr);
	Maker = AMagpiePage::Open(GetWorld(), TEXT("Pages/maker.html"), FIntPoint(900, 620), Cm, Beside(1060), &Clicks);
	Maker->SetActorLocation(Maker->GetActorLocation() - Slope.RotateVector(FVector(0, 0, 1)) * 150 * Cm);
	Deck->OnCall = [this](const FString&, const FString& What) { Pushed(What); };
	// The sliders' first values: a slider changes only what the game has given one.
	Deck->GetView()->SetData(TEXT("sound"), TEXT("70"));
	Deck->GetView()->SetData(TEXT("light"), FString::Printf(TEXT("%.0f"), Light * 100));
	Deck->GetView()->SetData(TEXT("warm"), FString::Printf(TEXT("%.0f"), Warm * 100));
	Maker->OnCall = [this](const FString& Name, const FString& What) { Name == TEXT("type") ? Typed(What) : Named(true); };
	Maker->SetClass(TEXT("maker"), TEXT("off"), true);
	Maker->SetText(TEXT("text"), TEXT("LABELS"));
	Card = AMagpiePage::Open(GetWorld(), TEXT("Pages/card.html"), FIntPoint(860, 470), Cm, Beside(0), nullptr);
	Card->GetView()->SetText(TEXT("css"), FString());
	Card->SetActorHiddenInGame(true);
	Pages = { Deck, Shelf, Maker, Card };
	Load();
	for (int32 I = 0; I < Tapes.Num(); ++I)
	{
		const FPose At = OnShelf(I);
		Tapes[I].Page = AMagpiePage::Open(GetWorld(), TEXT("Pages/cassette.html"), TapeSize, Cm, FTransform(At.Turn, At.At), &Clicks);
		Pages.Add(Tapes[I].Page);
		ShowTape(Tapes[I]);
	}
	Deck->SetText(TEXT("says"), TEXT("Pick a tape, or a blank one for a new game"));
}

// They lean on each other as cards in a box do, each with its name above the next one's edge.
AMagpieMenu::FPose AMagpieMenu::OnShelf(int32 I) const
{
	const double Out = 60 + 160 * FMath::Sin(FMath::DegreesToRadians(Lean));
	const FQuat Turn = Shelf->GetActorQuat() * FRotator(-Lean, 0, 0).Quaternion();
	const double Pulled = Tapes[I].Pulled;
	const FVector Up = Turn.RotateVector(FVector(0, 0, 1));
	return { Shelf->PlaceOf(FVector2D(310, 268 + I * 110), Out + 14 * Pulled) + Up * 22 * Pulled * Cm, Turn };
}

AMagpieMenu::FPose AMagpieMenu::InBay(double High) const { return { Deck->PlaceOf(Bay, BayFloor + High), Deck->GetActorQuat() }; }

void AMagpieMenu::ShowTape(FMagpieTape& Tape)
{
	const bool bBlank = Tape.Name.IsEmpty(), bB = bSideB && In() == &Tape;
	for (const TCHAR* Color : { TEXT("red"), TEXT("sea"), TEXT("sand"), TEXT("smoke"), TEXT("blank") }) { Tape.Page->SetClass(TEXT("shell"), Color, Tape.Color == Color); }
	Tape.Page->SetClass(TEXT("shell"), TEXT("b"), bB);
	Tape.Page->SetText(TEXT("side"), bB ? TEXT("B") : TEXT("A"));
	Tape.Page->SetText(TEXT("name"), bB ? TEXT("SETTINGS") : bBlank ? TEXT("- - - -") : *Tape.Name);
	Tape.Page->SetText(TEXT("place"), bBlank ? TEXT("Blank: a new game") : Tape.Saves.IsEmpty() ? TEXT("Not saved yet") : *Tape.Saves[Tape.At].Place);
	Tape.Page->SetText(TEXT("time"), Tape.Saves.IsEmpty() ? TEXT("") : *Hours(Tape.Saves[Tape.At].Minutes));
}

void AMagpieMenu::ShowDeck()
{
	FMagpieTape* Tape = bSeated ? In() : nullptr;
	Deck->SetClass(TEXT("case"), TEXT("empty"), !Tape);
	Deck->SetClass(TEXT("case"), TEXT("b"), Tape && bSideB);
	Deck->SetClass(TEXT("play"), TEXT("down"), bPlaying);
	CountTo = Tape && !Tape->Saves.IsEmpty() ? Tape->Saves[Tape->At].Minutes : 0;
	FString Says = TEXT("Pick a tape, or a blank one for a new game");
	if (Tape && bNaming) { Says = TEXT("Give the new game a name"); }
	else if (Tape && bSideB) { Says = TEXT("Side B: settings"); }
	else if (Tape && bPlaying) { Says = Tape->Saves.IsEmpty() ? TEXT("A new game begins") : FString::Printf(TEXT("Back to: %s"), *Tape->Saves[Tape->At].Place); }
	else if (Tape && Tape->Saves.IsEmpty()) { Says = TEXT("Press Play, or hold Save"); }
	else if (Tape) { Says = FString::Printf(TEXT("Save %d of %d"), Tape->At + 1, Tape->Saves.Num()); }
	Deck->SetText(TEXT("says"), Says);
}

void AMagpieMenu::Pushed(const FString& Which)
{
	FMagpieTape* Tape = bSeated && Moves.IsEmpty() ? In() : nullptr;
	if (Which == TEXT("service")) { Service(); }
	else if (Which == TEXT("stop")) { if (Tape) { Eject(); } }
	else if (Tape && !bNaming && Which == TEXT("play"))
	{
		bPlaying = !bPlaying;
		ShowDeck();
	}
	else if (Tape && !bNaming && Which == TEXT("back")) { Wind(-1); }
	else if (Tape && !bNaming && Which == TEXT("on")) { Wind(1); }
}

void AMagpieMenu::Wind(int32 Way)
{
	FMagpieTape* Tape = In();
	if (bSideB || Tape->Saves.Num() < 2) { return; }
	const int32 To = FMath::Clamp(Tape->At + Way, 0, Tape->Saves.Num() - 1);
	if (To == Tape->At) { return; }
	Tape->At = To;
	bPlaying = false;
	ShowTape(*Tape);
	ShowDeck();
	Store();
}

// Held for as long as it takes to write the tape, so that nobody saves over a game by brushing a key.
void AMagpieMenu::Saved()
{
	FMagpieTape* Tape = In();
	FMagpieSave Now = Tape->Saves.IsEmpty() ? FMagpieSave{ TEXT("Airlock 1"), 0 } : Tape->Saves.Last();
	Now.Minutes += 7;
	Tape->At = Tape->Saves.Add(Now);
	ShowTape(*Tape);
	ShowDeck();
	Deck->SetText(TEXT("says"), FString::Printf(TEXT("Saved. %s"), *Hours(Now.Minutes)));
	Store();
}

void AMagpieMenu::Go(EWhere To)
{
	Where = To;
	Deck->Focus(To == EWhere::Deck ? (bSeated ? TEXT("play") : TEXT("service")) : TEXT(""));
	Maker->Focus(To == EWhere::Maker ? TEXT("done") : TEXT(""));
	if (To != EWhere::Shelf) { Picked = -1; }
	else if (Picked < 0) { Picked = Loaded == 0 ? 1 : 0; }
}

void AMagpieMenu::Pick(int32 I)
{
	if (Picked == I) { return; }
	Picked = I;
	if (I >= 0) { Clicks.Play(EMagpieSound::Tick, Tapes[I].Page->GetActorLocation(), 0.5f, TEXT("tape")); }
}

void AMagpieMenu::Insert(int32 I)
{
	if (!Moves.IsEmpty() || bNaming) { return; }
	if (Loaded >= 0)
	{
		Eject([this, I] { Insert(I); });
		return;
	}
	Loaded = Flying = I;
	Picked = -1;
	const FPose Now{ Tapes[I].Page->GetActorLocation(), Tapes[I].Page->GetActorQuat() };
	const FVector Up = Now.Turn.RotateVector(FVector(0, 0, 1));
	// Out of the shelf, over the bay, and down into it.
	Moves.Add({ { Now.At + Up * 170 * Cm + Now.Turn.GetForwardVector() * 60 * Cm, Now.Turn }, 0.28 });
	Moves.Add({ InBay(190), 0.55, 90 });
	Moves.Add({ InBay(0), 0.2, 0, [this]
	{
		bSeated = true;
		Clicks.Play(EMagpieSound::Down, InBay(0).At, 1.5f, TEXT("bay"));
		if (In()->Name.IsEmpty()) { Name(); } else { ShowDeck(); }
		if (bFocus && !bNaming) { Go(EWhere::Deck); }
	} });
	From = Now;
	Moved = 0;
}

void AMagpieMenu::Eject(TFunction<void()> Then)
{
	if (!Moves.IsEmpty() || !bSeated) { return; }
	if (bNaming) { Named(false); }
	const int32 I = Loaded;
	bSeated = bPlaying = false;
	ShowDeck();
	Tapes[I].Page->bRunning = false;
	Tapes[I].Page->SetClass(TEXT("shell"), TEXT("running"), false);
	Clicks.Play(EMagpieSound::Up, InBay(0).At, 1.5f, TEXT("bay"));
	Flying = I;
	From = InBay(0);
	Moved = 0;
	Tapes[I].Pulled = 0;
	const FPose To = OnShelf(I);
	Moves.Add({ InBay(190), 0.22 });
	if (bSideB) { TurnOver(); }
	Moves.Add({ { To.At + To.Turn.RotateVector(FVector(0, 0, 1)) * 170 * Cm + To.Turn.GetForwardVector() * 60 * Cm, To.Turn }, 0.5, 90 });
	Moves.Add({ To, 0.25, 0, [this, I, Then]
	{
		Loaded = -1;
		Clicks.Play(EMagpieSound::Tick, Tapes[I].Page->GetActorLocation(), 1, TEXT("shelf"));
		if (bFocus) { Go(EWhere::Shelf); Picked = I; }
		if (Then) { Then(); }
	} });
}

// Half a turn about the way up. At its thinnest it shows the other side, so the game only ever draws one.
void AMagpieMenu::TurnOver()
{
	const FPose Flat = InBay(190);
	const FQuat Edge(FVector(0, 0, 1), UE_DOUBLE_HALF_PI * 0.999), Other(FVector(0, 0, 1), -UE_DOUBLE_HALF_PI * 0.999);
	Moves.Add({ { Flat.At, Flat.Turn * Edge }, 0.22, 0, [this, Flat, Other]
	{
		bSideB = !bSideB;
		ShowTape(*In());
		From = { Flat.At, Flat.Turn * Other };
	} });
	Moves.Add({ Flat, 0.22 });
}

void AMagpieMenu::Name()
{
	bNaming = true;
	Typing.Reset();
	Maker->SetClass(TEXT("maker"), TEXT("off"), false);
	Maker->SetText(TEXT("text"), TEXT(""));
	ShowDeck();
	if (bFocus) { Go(EWhere::Maker); }
	Maker->bRunning = true;
}

void AMagpieMenu::Typed(const FString& Letter)
{
	if (!bNaming) { return; }
	if (Letter == TEXT("del")) { Typing.LeftChopInline(1); }
	else if (Typing.Len() < Letters && !(Letter == TEXT(" ") && Typing.IsEmpty())) { Typing += Letter; }
	Maker->SetText(TEXT("text"), Typing);
	// The tape gets it at once.
	In()->Page->SetText(TEXT("name"), Typing.IsEmpty() ? TEXT("- - - -") : *Typing);
}

void AMagpieMenu::Named(bool bKeep)
{
	if (!bNaming) { return; }
	Typing.TrimEndInline();
	if (bKeep && Typing.IsEmpty()) { return; }
	bNaming = false;
	Maker->bRunning = false;
	Maker->SetClass(TEXT("maker"), TEXT("off"), true);
	Maker->SetText(TEXT("text"), TEXT("LABELS"));
	FMagpieTape& Tape = *In();
	if (bKeep)
	{
		Tape.Name = Typing;
		int32 Most = 0;
		for (const FMagpieTape& Each : Tapes) { Most += &Each != &Tape ? 1 : 0; }
		Tape.Color = Colors[(Most + 2) % UE_ARRAY_COUNT(Colors)];
		Clicks.Play(EMagpieSound::Down, InBay(0).At, 1, TEXT("label"));
		Store();
	}
	ShowTape(Tape);
	ShowDeck();
	if (bFocus) { Go(EWhere::Deck); }
}

void AMagpieMenu::Service()
{
	Serviced = (Serviced + 1) % 3;
	const bool bApart = Serviced == 1;
	Deck->SetClass(TEXT("service"), TEXT("down"), Serviced > 0);
	// Each key's column of the deck stops at a step of its own.
	Deck->Bands = { 60 + 52 + 207, 60 + 266 + 207, 60 + 480 + 207, 60 + 694 + 207 };
	const TCHAR* const Steps[] = { TEXT("1 Page"), TEXT("2 Curves"), TEXT("3 Triangles"), TEXT("4 Thickness"), TEXT("5 Bevel") };
	const TCHAR* const Keys[] = { TEXT("Earlier"), TEXT("Continue"), TEXT("Eject"), TEXT("Later"), TEXT("Save") };
	for (int32 I = 0; I < 5; ++I) { Deck->SetText(FString::Printf(TEXT("c%d"), I + 1), bApart ? Steps[I] : Keys[I]); }
	if (Serviced == 2)
	{
		// The card always comes with what deck.css says.
		Styled = Rule;
		Card->GetView()->SetText(TEXT("css"), Rule);
		Card->Focus(TEXT("css"));
	}
	else if (Serviced == 0)
	{
		Card->Focus(TEXT(""));
		Deck->GetView()->SetStylesheet(TEXT("card"), TEXT(""));
		Deck->Wake();
	}
}

void AMagpieMenu::Type(const FString& Text)
{
	if (IsStyling()) { Card->Type(Text); }
}

// The card's way in and out, and what's on it: each letter typed there makes a new style sheet of the deck's.
void AMagpieMenu::Style(float DeltaTime)
{
	CardAt = FMath::FInterpConstantTo(CardAt, IsStyling() ? 1.0 : 0.0, DeltaTime, 1 / 0.9);
	Card->SetActorHiddenInGame(CardAt <= 0);
	if (CardAt <= 0)
	{
		// What was typed goes, so that the rule is a new value for the box the next time.
		if (!Styled.IsEmpty()) { Styled.Reset(); Card->GetView()->SetText(TEXT("css"), FString()); }
		return;
	}
	const double S = FMath::InterpEaseInOut(0.0, 1.0, CardAt, 2.2);
	const FVector In = Deck->PlaceOf(FVector2D(545, 350), 190), Away = Deck->PlaceOf(FVector2D(545, -900), 420);
	Card->SetActorLocation(FMath::Lerp(Away, In, S));
	if (!IsStyling()) { return; }
	FString Now;
	const TSharedRef<TJsonReader<>> Json = TJsonReaderFactory<>::Create(TEXT("[") + Card->GetView()->GetData(TEXT("css")) + TEXT("]"));
	if (TArray<TSharedPtr<FJsonValue>> Read; !FJsonSerializer::Deserialize(Json, Read) || Read.IsEmpty() || !Read[0]->TryGetString(Now) || Now == Styled) { return; }
	Styled = Now;
	Deck->GetView()->SetStylesheet(TEXT("card"), Styled);
	Deck->Wake();
	Clicks.Play(EMagpieSound::Tick, Card->GetActorLocation(), 1, TEXT("letter"));
}

void AMagpieMenu::Point(const FVector& Eye, const FVector& Way)
{
	if (Held)
	{
		double Far;
		if (Held->Trace(Eye, Way, Far)) { Held->Point(); }
		return;
	}
	double Nearest = TNumericLimits<double>::Max();
	AMagpiePage* On = nullptr;
	for (AMagpiePage* Page : Pages)
	{
		if (double Far; !(Flying >= 0 && Tapes[Flying].Page == Page) && Page->Trace(Eye, Way, Far) && Far < Nearest)
		{
			Nearest = Far;
			On = Page;
		}
	}
	bFocus = false;
	for (AMagpiePage* Page : Pages) { if (Page != On) { Page->Unpoint(); } }
	Pointed = On;
	if (On) { On->Point(); }
	const int32 Tape = Tapes.IndexOfByPredicate([&](const FMagpieTape& Each) { return Each.Page == On; });
	Pick(Tape == Loaded || bNaming ? -1 : Tape);
}

void AMagpieMenu::Press(bool bDown)
{
	if (!bDown)
	{
		if (Held) { Held->Press(false); }
		Held = nullptr;
		return;
	}
	if (!Pointed) { return; }
	if (const int32 Tape = Tapes.IndexOfByPredicate([&](const FMagpieTape& Each) { return Each.Page == Pointed; }); Tape >= 0)
	{
		if (Tape != Loaded) { Insert(Tape); }
		else if (bSeated && !bNaming && Moves.IsEmpty())
		{
			// The one in the bay turns over.
			Flying = Loaded;
			From = InBay(0);
			Moved = 0;
			bPlaying = false;
			Clicks.Play(EMagpieSound::Up, From.At, 1.2f, TEXT("bay"));
			Moves.Add({ InBay(190), 0.2 });
			TurnOver();
			Moves.Add({ InBay(0), 0.18, 0, [this] { Clicks.Play(EMagpieSound::Down, InBay(0).At, 1.5f, TEXT("bay")); ShowDeck(); } });
		}
		return;
	}
	Held = Pointed;
	Held->Press(true);
}

void AMagpieMenu::Unpoint()
{
	for (AMagpiePage* Page : Pages) { Page->Unpoint(); }
	Pointed = Held = nullptr;
}

void AMagpieMenu::Axis(const FKey& Which, float Value)
{
	if (bFocus && Where != EWhere::Shelf) { (Where == EWhere::Deck ? Deck : Maker)->Axis(Which, Value); }
}

bool AMagpieMenu::Key(const FKey& Which, bool bDown)
{
	const auto Is = [&](std::initializer_list<FKey> Any) { for (const FKey& Each : Any) { if (Which == Each) { return true; } } return false; };
	const bool bOk = Is({ EKeys::Enter, EKeys::SpaceBar, EKeys::Gamepad_FaceButton_Bottom }), bNo = Is({ EKeys::Escape, EKeys::Gamepad_FaceButton_Right });
	if (bNaming && !Which.IsGamepadKey())
	{
		// Typed on the player's own keyboard. The label maker's key goes down with it.
		FString Id, Letter;
		if (Which.GetFName().ToString().Len() == 1) { Letter = Which.GetFName().ToString(); Id = TEXT("k-") + Letter.ToLower(); }
		else if (Which == EKeys::SpaceBar) { Letter = TEXT(" "); Id = TEXT("k-space"); }
		else if (Which == EKeys::BackSpace) { Letter = TEXT("del"); Id = TEXT("k-del"); }
		else if (Which == EKeys::Enter) { Id = TEXT("done"); }
		if (!Id.IsEmpty())
		{
			if (!bDown) { return true; }
			Maker->SetClass(Id, TEXT("down"), true);
			Tapped.Add(Id, Clock + 0.09);
			Letter.IsEmpty() ? Named(true) : Typed(Letter);
			return true;
		}
	}
	if (IsStyling() && !Which.IsGamepadKey())
	{
		// The card's text box has the keyboard, until Escape puts the card away.
		if (Which == EKeys::Escape) { if (bDown) { Service(); } }
		else { Card->Input(Which, bDown); }
		return true;
	}
	if (bDown && bNo)
	{
		if (!bSeated) { return false; }
		Eject();
		return true;
	}
	if (bDown && !bFocus)
	{
		// The first press only shows where the focus is.
		bFocus = true;
		Unpoint();
		Go(bNaming ? EWhere::Maker : bSeated ? EWhere::Deck : EWhere::Shelf);
		return true;
	}
	const bool bLeft = Is({ EKeys::Left, EKeys::Gamepad_DPad_Left, EKeys::Gamepad_LeftStick_Left }), bRight = Is({ EKeys::Right, EKeys::Gamepad_DPad_Right, EKeys::Gamepad_LeftStick_Right });
	if (Where != EWhere::Shelf)
	{
		AMagpiePage* On = Where == EWhere::Deck ? Deck : Maker;
		// Side B's other way in, for a gamepad.
		if (Where == EWhere::Deck && bDown && Is({ EKeys::Tab, EKeys::Gamepad_FaceButton_Top }) && bSeated && Moves.IsEmpty())
		{
			Pointed = In()->Page;
			Press(true);
			Pointed = nullptr;
			return true;
		}
		// Enter presses a button at once, as in a browser. Only the space bar holds one down, and Save is held.
		const bool bTook = On->Input(Which == EKeys::Enter ? EKeys::SpaceBar : Which, bDown);
		if (!bTook && bDown && bLeft && Where == EWhere::Deck) { Go(EWhere::Shelf); return true; }
		return bTook;
	}
	if (!bDown) { return true; }
	const int32 Way = Is({ EKeys::Down, EKeys::Gamepad_DPad_Down, EKeys::Gamepad_LeftStick_Down }) ? 1 : Is({ EKeys::Up, EKeys::Gamepad_DPad_Up, EKeys::Gamepad_LeftStick_Up }) ? -1 : 0;
	if (Way)
	{
		int32 To = Picked;
		do { To += Way; } while (To == Loaded && Tapes.IsValidIndex(To));
		if (Tapes.IsValidIndex(To)) { Pick(To); }
	}
	else if (bRight) { Go(EWhere::Deck); }
	else if (bOk && Picked >= 0) { Insert(Picked); }
	else { return false; }
	return true;
}

bool AMagpieMenu::FrontOf(const FString& Id, FVector& At, bool bThumb) const
{
	if (Id.StartsWith(TEXT("tape")))
	{
		const int32 I = FCString::Atoi(*Id + 4);
		return Tapes.IsValidIndex(I) && Tapes[I].Page->FrontOf(TEXT("strip"), At);
	}
	return Deck->FrontOf(Id, At, bThumb) || Maker->FrontOf(Id, At, bThumb);
}

bool AMagpieMenu::IsWhole() const
{
	for (const AMagpiePage* Page : Pages) { if (!Page->IsWhole()) { return false; } }
	return Pages.Num() > 0;
}

void AMagpieMenu::Report() const
{
	double Ask = 0, Place = 0, Worst = 0;
	int32 Slabs = 0, Solids = 0, Late = 0, Frames = 1;
	for (const AMagpiePage* Page : Pages)
	{
		Ask += Page->AskMs; Place += Page->PlaceMs; Worst = FMath::Max(Worst, Page->WorstMs);
		Slabs += Page->Slabs; Solids += Page->SolidCount; Late += Page->Late;
		Frames = FMath::Max(Frames, Page->Frames);
	}
	UE_LOG(LogTemp, Display, TEXT("MAGPIE: %d pages, %d slabs, %d solids, %d meshes made; over %d frames of the busiest page, all pages: %.3f ms asking for shapes, %.3f ms placing, %.3f for a page at worst, %d showed an old piece; %d clicks"),
		Pages.Num(), Slabs, Solids, GetWorld()->GetSubsystem<UMagpieMeshes>()->Made, Frames, Ask / Frames, Place / Frames, Worst, Late, Clicks.Played);
}

void AMagpieMenu::Fly(float DeltaTime)
{
	for (int32 I = 0; I < Tapes.Num(); ++I)
	{
		FMagpieTape& Tape = Tapes[I];
		if (I == Flying || I == Loaded) { continue; }
		Tape.Pulled = FMath::FInterpTo(Tape.Pulled, I == Picked ? 1.0 : 0.0, DeltaTime, 14.0);
		const FPose At = OnShelf(I);
		Tape.Page->SetActorLocationAndRotation(At.At, At.Turn);
	}
	if (Moves.IsEmpty()) { return; }
	Moved += DeltaTime;
	const FMove Now = Moves[0];
	const double T = FMath::Clamp(Moved / Now.Seconds, 0.0, 1.0), S = FMath::InterpEaseInOut(0.0, 1.0, T, 1.8);
	const FVector High = Deck->GetActorForwardVector() * FMath::Sin(S * UE_DOUBLE_PI) * Now.High * Cm;
	AMagpiePage* Page = Tapes[Flying].Page;
	Page->SetActorLocationAndRotation(FMath::Lerp(From.At, Now.To.At, S) + High, FQuat::Slerp(From.Turn, Now.To.Turn, S));
	if (T < 1) { return; }
	From = Now.To;
	Moved = 0;
	Moves.RemoveAt(0);
	if (Moves.IsEmpty()) { Flying = -1; }
	if (Now.Then) { Now.Then(); }
}

void AMagpieMenu::Settings()
{
	if (!bSideB || !bSeated) { return; }
	const auto Of = [&](const TCHAR* Name, double Was) { const FString Has = Deck->GetView()->GetData(Name); return Has.IsEmpty() ? Was : FMath::Clamp(FCString::Atod(*Has.TrimQuotes()) / 100, 0.0, 1.0); };
	Light = Of(TEXT("light"), Light);
	Warm = Of(TEXT("warm"), Warm);
	Clicks.Volume = (float)(Of(TEXT("sound"), 0.7) / 0.7);
}

void AMagpieMenu::Tick(float DeltaTime)
{
	Super::Tick(DeltaTime);
	Clock += DeltaTime;
	Clicks.Clock = Clock;
	Fly(DeltaTime);
	Settings();
	Style(DeltaTime);
	for (auto It = Tapped.CreateIterator(); It; ++It)
	{
		if (It.Value() < Clock) { Maker->SetClass(It.Key(), TEXT("down"), false); It.RemoveCurrent(); }
	}
	FMagpieTape* Tape = bSeated ? In() : nullptr;
	// The red key is held.
	const bool bRecording = Tape && !bSideB && !bNaming && Moves.IsEmpty() && Deck->Number(TEXT("rec"), TEXT("--lift"), 0) < -30;
	const double Before = Recorded;
	Recorded = bRecording ? Recorded + DeltaTime : 0;
	if ((Before > 0) != (Recorded > 0)) { Deck->SetClass(TEXT("case"), TEXT("saving"), bRecording); if (!bRecording && Before < 1) { ShowDeck(); } else if (bRecording) { Deck->SetText(TEXT("says"), TEXT("Keep holding...")); } }
	if (Before < 1 && Recorded >= 1) { Saved(); }
	if (bRecording && Recorded < 1) { CountTo = (Tape->Saves.IsEmpty() ? 0 : Tape->Saves.Last().Minutes) + Recorded * 7; }
	const double Rate = FMath::Max(FMath::Abs(CountTo - Count) * 5, 20.0);
	Count = FMath::FInterpConstantTo(Count, CountTo, DeltaTime, Rate);
	if (const int32 Now = FMath::RoundToInt(Count); Now != Shown)
	{
		Shown = Now;
		Deck->SetText(TEXT("count"), FString::Printf(TEXT("%04d"), Now));
	}
	if (Tape)
	{
		const bool bTurning = bPlaying || bRecording || FMath::Abs(Count - CountTo) > 0.5;
		if (bTurning != Tape->Page->bRunning)
		{
			Tape->Page->bRunning = bTurning;
			Tape->Page->SetClass(TEXT("shell"), TEXT("running"), bTurning);
		}
	}
	ServiceAt = FMath::FInterpConstantTo(ServiceAt, IsServiced() ? 1.0 : 0.0, DeltaTime, IsServiced() ? 1 / 3.2 : 1 / 1.2);
	Deck->Service = FMath::SmoothStep(0.0, 1.0, ServiceAt);
	if (bRecording) { Deck->Wake(); }
}
