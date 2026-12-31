// What happens in each scene of the film, by the narrator's lines.

#include "Making.h"

#include "Components/InstancedStaticMeshComponent.h"
#include "Components/PointLightComponent.h"
#include "Components/StaticMeshComponent.h"
#include "Materials/MaterialInstanceDynamic.h"
#include "NiagaraComponent.h"

#include "Effector/CEEffectorActor.h"
#include "Ferreal/RuinView.h"
#include "FireflyMeadow.h"
#include "FireflyMenu.h"
#include "FireflyPlayer.h"
#include "RuinControlComponent.h"
#include "RuinPanelComponent.h"

namespace
{
	const FLinearColor Teal(0.2f, 0.85f, 0.75f);
	const FVector Middle(0, 0, 147);
	const FKey& Down = EKeys::Gamepad_DPad_Down;
	const FKey& Up = EKeys::Gamepad_DPad_Up;
	const FKey& Less = EKeys::Gamepad_DPad_Left;
	const FKey& More = EKeys::Gamepad_DPad_Right;
	const FKey& Press = EKeys::Gamepad_FaceButton_Bottom;
	const TCHAR* const Ids[] = { TEXT("name"), TEXT("under"), TEXT("begin"), TEXT("continue"), TEXT("settings"), TEXT("leave") };

	FLinearColor Linear(const FLinearColor& C) { return FLinearColor(FMath::Pow(C.R, 2.2f), FMath::Pow(C.G, 2.2f), FMath::Pow(C.B, 2.2f)); }
	bool IsEmber(const FLinearColor& C) { return C.R > 0.93f && C.B < 0.5f; }
	/** How near the front of the page's stack something is. */
	float Layer(const FRuinShape& Shape)
	{
		if (Shape.Element.StartsWith(TEXT("h1"))) { return 3; }
		if (Shape.Element.StartsWith(TEXT("p#"))) { return 2; }
		return Shape.Element.StartsWith(TEXT("span")) || Shape.Element == TEXT("i") ? 1 : 0;
	}
}

void AMaking::Play01()
{
	const float End = Total;
	Shoot({ { 0, FVector(330, 60, 120), FVector(0, 0, 140), 60 }, { End * 0.55, FVector(262, 10, 146), Middle, 60 }, { End, FVector(150, 24, 132), FVector(0, 5, 131), 54 } });
	if (Clock > Starts(1) - 0.3 && Clock < Ends(1) - 0.8) { PointTo(Clock < Starts(1) + 1.1 ? TEXT("begin") : TEXT("settings"), 4); }
	else if (At(Ends(1) - 0.8)) { Menu->Unpoint(); }
}

void AMaking::Play02()
{
	if (At(-5))
	{
		Studio(true);
		Panel(TEXT("html.html"), FIntPoint(900, 860), 104, FVector(20, 60, 150), FRotator(0, -12, 0));
		Panel(TEXT("css.html"), FIntPoint(900, 860), 104, FVector(20, -60, 150), FRotator(0, 12, 0));
		Menu->Call(false, 0.1f);
	}
	if (Clock < -4.5) { return; }
	Swarm->SetVisibility(false);
	const float Go = Ease(Starts(2) - 0.3, Starts(2) + 1.1);
	Fade(Panels[0], Ease(Starts(0) + 0.6, Starts(0) + 1.5) * (1 - Go));
	Fade(Panels[1], Ease(Starts(1) + 1.2, Starts(1) + 2.0) * (1 - Go));
	for (int32 I = 0; I < 6; ++I)
	{
		const double When = Starts(2) + 0.9 + I * 0.28;
		Frame(Ids[I], 0, Ease(When, When + 0.3) * 0.8f, Teal);
	}
	ShowPage(Ease(Starts(2) + 2.4, Starts(2) + 3.4));
	Shoot({ { 0, FVector(250, 0, 150), FVector(0, 0, 150), 60 }, { Starts(2), FVector(232, 0, 150), FVector(0, 0, 150), 60 }, { Total, FVector(240, 0, 147), Middle, 60 } });
}

void AMaking::Play03()
{
	if (At(-5))
	{
		Studio(true);
		Grid(TileMesh(), TEXT("M_Relief"), FTransform(Menu->GetPanel()->GetComponentLocation()), FVector2D(240, 135), 0);
		Label(TEXT("bright"), 46, FVector(40, 0, 118));
		Label(TEXT("dark"), 46, FVector(40, 62, 118));
		Menu->Call(false, 0.1f);
	}
	if (Clock < -4.5) { return; }
	if (At(Starts(1) + 1.2)) { Menu->Call(true, 1.4f); }
	const float Hide = Ease(Starts(1) + 0.7, Starts(1) + 1.6), Over = Ease(Starts(2) - 0.2, Starts(2) + 0.8);
	ShowPage((Ease(0.2, 1) - Hide * 0.86f) * (1 - Over));
	Swarm->SetVisibility(Clock > Starts(1) && Over < 0.6f);
	UMaterialInstanceDynamic* Relief = Cast<UMaterialInstanceDynamic>(Grids[0]->GetMaterial(0));
	Relief->SetScalarParameterValue(TEXT("Rise"), 9 * Ease(Starts(2), Starts(2) + 1.4));
	Relief->SetScalarParameterValue(TEXT("Gray"), Ease(Starts(2) + 1.6, Starts(2) + 2.8));
	Relief->SetScalarParameterValue(TEXT("Glow"), 0.9f);
	Grids[0]->SetVisibility(Over > 0.02f);
	const FVector Here = Menu->Find(TEXT("begin"));
	Panels[0]->SetRelativeLocation(Here + FVector(14, 0, 11));
	Panels[1]->SetRelativeLocation(Here + FVector(4, 38, 0));
	const double Asks = Starts(3) + 3.1;
	Fade(Panels[0], Ease(Asks, Asks + 0.3));
	Fade(Panels[1], Ease(Asks + 0.7, Asks + 1));
	Shoot({ { 0, FVector(262, 0, 147), Middle, 60 }, { Starts(2) - 0.2, FVector(240, 0, 147), Middle, 60 }, { Starts(3), FVector(130, 150, 215), FVector(0, 6, 136), 56 }, { Asks - 0.2, Here + FVector(104, 62, 34), Here + FVector(0, 13, -4), 50 }, { Total, Here + FVector(98, 54, 30), Here + FVector(0, 13, -4), 50 } });
}

void AMaking::Play04()
{
	if (At(-5))
	{
		Studio(true);
		for (const TCHAR* Name : { TEXT("h1"), TEXT("p"), TEXT("button"), TEXT("button"), TEXT("button"), TEXT("button") }) { Label(Name, 62, Middle); }
		Label(TEXT("focus: continue"), 90, Middle);
		Menu->Call(false, 0.1f);
	}
	if (Clock < -4.5) { return; }
	Swarm->SetVisibility(false);
	const float Apart = Ease(Starts(0) + 1.6, Starts(1) + 0.6) * (1 - Ease(Starts(3) - 0.5, Starts(3) + 0.8));
	const float Curves = Ease(Starts(2) + 1.4, Starts(2) + 2.4) * (1 - Ease(Starts(3) - 0.5, Starts(3)));
	const float Thick = Ease(Starts(4) + 1.6, Starts(4) + 3);
	const float Boxes = Ease(Starts(1), Starts(1) + 0.8) * (1 - Ease(Starts(2) + 0.2, Starts(2) + 1.2));
	const FRuinShape* B = LetterOf(TEXT("begin"));
	Shapes(TEXT("M_Solid"), [&](const FRuinShape& Shape, FMakingPiece& Piece)
	{
		const FLinearColor Color = Linear(Shape.Color);
		Piece.Deep = 0.25f + Thick * (Shape.Kind == ERuinShapeKind::Letter ? 0.04f * Shape.X.Size() : 1.5f);
		Piece.Off = Layer(Shape) * 26 * Apart;
		Piece.Look->SetVectorParameterValue(TEXT("Color"), Color * (0.5f - 0.44f * Curves));
		Piece.Look->SetVectorParameterValue(TEXT("Shine"), Color);
		Piece.Look->SetScalarParameterValue(TEXT("Glow"), 0.75f - 0.6f * Thick - 0.7f * Curves);
		Piece.Look->SetScalarParameterValue(TEXT("Rough"), 0.4f);
		Piece.Look->SetScalarParameterValue(TEXT("Metal"), 0.f);
		return &Shape != B || Curves < 0.05f;
	});
	for (int32 I = 0; I < 6; ++I)
	{
		const float Off = (I == 0 ? 3 : I == 1 ? 2 : 1) * 26 * Apart;
		Frame(Ids[I], Off, Boxes * 0.8f, Teal);
		FBox2D Where;
		if (Menu->GetPanel()->GetView()->GetElementRect(Ids[I], Where))
		{
			Panels[I]->SetRelativeLocation(Menu->GetPanel()->PointInWorld(FVector2D(Where.Max.X, Where.GetCenter().Y)) + FVector(Off, -13, 0));
		}
		Fade(Panels[I], Boxes);
	}
	if (B && Parts.IsEmpty())
	{
		FRuinOutline Bare = Menu->GetPanel()->GetView()->GetOutline(B->Index);
		UMaterialInstanceDynamic* Line = Look(TEXT("M_Glow"));
		UMaterialInstanceDynamic* Points = Look(TEXT("M_Glow"));
		Line->SetVectorParameterValue(TEXT("Color"), FLinearColor(1, 0.8f, 0.35f));
		Points->SetVectorParameterValue(TEXT("Color"), Teal);
		for (int32 I = 0; I < 2; ++I) { Parts.Add(Put(TEXT("Cube"), I ? Points : Line, FVector::ZeroVector, FVector::OneVector)); }
		Parts[1]->SetStaticMesh(Handles(Bare, 0.011f));
		Bare.Stroke = 0.009f;
		Parts[0]->SetStaticMesh(Solidify(Bare, 0));
		Parts[0]->SetMaterial(0, Line);
		Parts[1]->SetMaterial(0, Points);
	}
	if (B)
	{
		const float Off = 26 * Apart;
		for (int32 I = 0; I < 2; ++I)
		{
			Parts[I]->SetWorldTransform(PlaceOf(*B, 0.12f, Off + I * 0.05f));
			Parts[I]->SetVisibility(Curves > 0.05f && (!I || Clock > Starts(2) + 2.3));
			Cast<UMaterialInstanceDynamic>(Parts[I]->GetMaterial(0))->SetScalarParameterValue(TEXT("Glow"), Curves * (I ? 0.8f * Ease(Starts(2) + 2.3, Starts(2) + 3) : 1.f));
		}
	}
	// What has the focus, and how far a slider is.
	Tap(Starts(3) + 0.2, Down);
	Tap(Starts(3) + 0.8, Down);
	Tap(Starts(3) + 1.5, Down);
	Tap(Starts(3) + 2.1, Press);
	for (int32 I = 0; I < 5; ++I) { Tap(Starts(3) + 2.9 + I * 0.28, More); }
	URuinView* View = Menu->GetPanel()->GetView();
	const FString Now = Clock > Starts(3) + 2.4 ? FString::Printf(TEXT("moon = %d"), FMath::RoundToInt(FCString::Atof(*View->GetData(TEXT("moon")))))
		: Clock > Starts(3) + 1.6 ? TEXT("focus: settings") : Clock > Starts(3) + 0.9 ? TEXT("focus: continue") : TEXT("focus: begin");
	Panels[6]->GetView()->SetText(TEXT("text"), Now);
	Panels[6]->SetRelativeLocation(FVector(20, 0, 86));
	Fade(Panels[6], Ease(Starts(3) + 0.4, Starts(3) + 0.8) * (1 - Ease(Starts(4) - 0.4, Starts(4))));
	const FVector Close = B ? PlaceOf(*B, 1, 26).TransformPosition(FVector(0, 0.32, 0.33)) : FVector(26, 0, 125);
	Shoot({ { 0, FVector(262, 0, 147), Middle, 60 }, { Starts(0) + 1.4, FVector(250, 0, 147), Middle, 60 }, { Starts(1) + 1.2, FVector(225, -165, 180), FVector(26, 0, 147), 64 },
		{ Starts(2) + 0.6, FVector(230, -135, 170), FVector(26, 0, 146), 62 }, { Starts(2) + 2.2, Close + FVector(24, -3, 0), Close - FVector(0, 0, 1), 36 }, { Starts(3) - 0.4, Close + FVector(23, 3, 0), Close - FVector(0, 0, 1), 36 },
		{ Starts(3) + 0.5, FVector(250, 0, 140), FVector(0, 0, 137), 60 }, { Starts(4), FVector(245, 0, 140), FVector(0, 0, 137), 60 }, { Total, FVector(215, 115, 160), FVector(0, 0, 143), 60 } });
}

void AMaking::Play05()
{
	if (At(-5))
	{
		Studio(true);
		MakeFirefly();
		Label(TEXT("letter B, of Begin"), 12, Middle);
		Menu->Call(false, 0.1f);
	}
	const FRuinShape* B = LetterOf(TEXT("begin"));
	if (Clock < -4.5 || !B) { return; }
	Swarm->SetVisibility(false);
	const float There = Ease(Starts(1), Starts(1) + 1.1);
	Shapes(TEXT("M_Solid"), [&](const FRuinShape& Shape, FMakingPiece& Piece)
	{
		const bool bOwn = Shape.Id == B->Id;
		const FLinearColor Color = Linear(Shape.Color);
		Piece.Deep = 0.4f;
		Piece.Look->SetVectorParameterValue(TEXT("Color"), Color * 0.05f);
		Piece.Look->SetVectorParameterValue(TEXT("Shine"), Color);
		Piece.Look->SetScalarParameterValue(TEXT("Metal"), 0.f);
		Piece.Look->SetScalarParameterValue(TEXT("Glow"), &Shape == B ? 0.05f + 0.3f * There : bOwn ? 0.05f + 0.16f * Ease(Starts(2) + 1.6, Starts(2) + 2.4) : 0.04f);
		return true;
	});
	const FTransform Place = PlaceOf(*B, 1);
	const FVector Home = Place.TransformPosition(FVector(0.5, 0.17, 0.34)) + FVector(0.9f, 0, 0);
	// It wanders, and then it knows.
	const float Way = Ease(Starts(1) + 0.4, Starts(2) + 0.9);
	const float T = Clock;
	const FVector Loose = Home + FVector(5 + 1.5f * FMath::Sin(T * 1.3f), 5.5f * FMath::Sin(T * 0.9f + 1), 4.2f * FMath::Sin(T * 1.4f) + 1);
	const float Lands = Ease(Starts(2) + 0.5, Starts(2) + 1.1);
	Bug->SetWorldScale3D(FVector(0.62f));
	const float Yaw = FMath::Lerp(90 + 40 * FMath::Cos(T * 0.9f + 1), 90.f, Way);
	MoveFirefly(FMath::Lerp(Loose, Home, Way), FRotator(FMath::Lerp(8.f, 62.f, Lands), Yaw, 0), Lands > 0.9f ? 0 : 0.5f + 0.5f * FMath::Sin(T * 75), Linear(B->Color) * 1.5f, 0.35f + 0.65f * FMath::Square(FMath::Sin(T * 1.6f)) + Lands);
	Panels[0]->SetRelativeLocation(Place.TransformPosition(FVector(0, 0.3, 0.77)) + FVector(1, 0, 0));
	Fade(Panels[0], Ease(Starts(1) + 0.5, Starts(1) + 1) * (1 - Ease(Starts(2) + 2, Starts(2) + 2.8)));
	const FVector Close = Place.TransformPosition(FVector(0, 0.3, 0.36));
	const FVector Button = Menu->Find(TEXT("begin"));
	Frame(TEXT("begin"), 0.5f, 0.8f * Ease(Starts(2) + 3.4, Starts(2) + 4), Teal);
	Shoot({ { 0, Close + FVector(28, 9, 3), Close + FVector(3, 0, 0.3), 42 }, { Starts(1), Close + FVector(26, 1, 2.4), Close + FVector(0, 0, 0.3), 42 }, { Starts(2) + 1.2, Close + FVector(25, -5, 2), Close + FVector(0, 0, 0.3), 42 }, { Starts(2) + 2.2, Close + FVector(26, -5, 2), Close + FVector(0, 0, 0.3), 42 }, { Total, Button + FVector(78, -6, 2), Button + FVector(0, 0, -2), 44 } });
}

void AMaking::Play06()
{
	if (At(-5.5)) { Menu->Call(false, 0.1f); }
	if (At(Starts(0) + 0.3)) { Menu->Call(true, 3.2f); }
	Tap(Starts(2) + 0.1, Down);
	Tap(Starts(2) + 1.7, Down);
	Tap(Starts(3) + 1.6, Down);
	Tap(Starts(3) + 3.0, Up);
	const FVector Word = Menu->Find(TEXT("continue"));
	Shoot({ { 0, FVector(300, 170, 95), FVector(-20, 0, 130), 62 }, { Starts(1) + 1.5, FVector(270, 60, 130), Middle, 60 }, { Starts(2) + 0.4, FVector(190, 0, 130), FVector(0, 0, 122), 54 },
		{ Starts(3) + 1.2, Word + FVector(128, 16, 4), Word - FVector(0, 0, 10), 52 }, { Total, Word + FVector(112, -14, 2), Word - FVector(0, 0, 9), 52 } });
}

void AMaking::Play07()
{
	for (const double When : { -3.0, -2.5, -2.0 }) { Tap(When, Down); }
	Tap(Starts(0) + 0.7, Press);
	for (int32 I = 0; I < 8; ++I) { Tap(Starts(2) + 1.3 + I * 0.2, Less); }
	for (int32 I = 0; I < 16; ++I) { Tap(Starts(2) + 2.9 + I * 0.14, More); }
	Shoot({ { 0, FVector(250, 0, 142), FVector(0, 0, 146), 60 }, { Starts(1), FVector(225, 40, 140), FVector(0, 0, 147), 60 }, { Starts(2) + 0.8, FVector(285, -10, 150), FVector(0, 0, 150), 62 }, { Total, FVector(300, -20, 152), FVector(0, 0, 155), 64 } });
}

void AMaking::Play08()
{
	if (At(-5))
	{
		Studio(true);
		Menu->Call(false, 0.1f);
		Panel(TEXT("rule.html"), FIntPoint(620, 270), 56, FVector(16, -80, 154), FRotator(0, -22, 0));
		Panels[0]->GetView()->SetNumber(TEXT("lift"), 70);
		Panels[0]->GetView()->SetBool(TEXT("on"), false);
	}
	if (Clock < -4.5) { return; }
	const double ToBeads = Starts(2) - 0.2, ToFlowers = Starts(4) - 0.2;
	const double Asks = During(3, 0.48f), Turns = During(3, 0.8f);
	Swarm->SetVisibility(false);
	if (Clock < ToBeads)
	{
		const float Pour = Ease(Starts(0) + 1.2, Starts(1) + 0.9);
		Shapes(TEXT("M_Solid"), [&](const FRuinShape& Shape, FMakingPiece& Piece)
		{
			Piece.Deep = FMath::Lerp(0.2f, Shape.Kind == ERuinShapeKind::Letter ? 0.04f * Shape.X.Size() : 1.6f, Pour);
			Piece.Look->SetVectorParameterValue(TEXT("Color"), FMath::Lerp(Linear(Shape.Color), FLinearColor(0.86f, 0.53f, 0.19f), Pour));
			Piece.Look->SetVectorParameterValue(TEXT("Shine"), Linear(Shape.Color));
			Piece.Look->SetScalarParameterValue(TEXT("Glow"), FMath::Lerp(0.6f, IsEmber(Shape.Color) ? 0.35f : 0.0f, Pour));
			Piece.Look->SetScalarParameterValue(TEXT("Rough"), 0.34f);
			Piece.Look->SetScalarParameterValue(TEXT("Metal"), Pour);
			return true;
		});
	}
	else { NoShapes(); }
	if (Clock < ToFlowers)
	{
		// They're strung before they're seen, and drawn before the film starts, for their shaders to be there.
		Beads(Clock < -1 || Clock >= ToBeads);
	}
	// The effector's box, from the page to where it has pushed the word.
	const float Seen = Ease(Starts(3), Starts(3) + 0.5) * (Clock < ToFlowers ? 1 : 0);
	for (int32 I = 2; I < 6; ++I)
	{
		float Deep = 0;
		for (int32 S = 0; S < Menu->GetHomes().Lit().Num(); ++S)
		{
			if (Menu->GetHomes().Lit()[S].Id == Ids[I] && Menu->GetHomes().Lit()[S].Kind == ERuinShapeKind::Letter) { Deep = LiftOf(S); break; }
		}
		Frame(Ids[I], 0, Deep > 0.3f ? Seen * 0.8f : 0, Teal, FMath::Max(Deep, 0.01f));
	}
	Fade(Panels[0], Ease(Asks, Asks + 0.35) * (Clock < ToFlowers ? 1 : 0));
	Panels[0]->GetView()->SetBool(TEXT("on"), Clock > During(3, 0.62f));
	const float To = FMath::Lerp(70.f, 140.f, Ease(Turns, Turns + 0.5));
	Panels[0]->GetView()->SetNumber(TEXT("lift"), FMath::RoundToInt(To));
	if (At(Turns + 0.1)) { Menu->GetPanel()->GetView()->SetBool(TEXT("far"), true); }
	Tap(-3, Down);
	Tap(Starts(1) + 0.9, Down);
	Tap(During(3, 0.3f), Down);
	if (At(ToFlowers))
	{
		NoBeads();
		Menu->GetPanel()->GetView()->SetBool(TEXT("far"), false);
		Menu->GetPanel()->GetView()->FocusElement(FString());
		Studio(false);
		Flowers();
		// The moon alone leaves the grass black from above.
		UPointLightComponent* Glade = NewObject<UPointLightComponent>(this);
		Glade->SetupAttachment(RootComponent);
		Glade->SetRelativeLocation(FVector(40, 60, 330));
		Glade->SetIntensityUnits(ELightUnits::Candelas);
		Glade->SetIntensity(70);
		Glade->SetVolumetricScatteringIntensity(0);
		Glade->SetAttenuationRadius(1600);
		Glade->SetLightColor(FLinearColor(0.62f, 0.8f, 1));
		Glade->SetCastShadows(false);
		Glade->RegisterComponent();
	}
	if (Clock >= ToFlowers)
	{
		Bloom(Starts(4) - 0.3, Starts(4) + 1.0);
		if (At(Starts(5) + 0.4)) { Menu->GetPanel()->GetView()->FocusElement(TEXT("settings")); }
		Tap(Starts(6) + 1.6, Up);
		Tap(Starts(6) + 2.6, Down);
		Shoot({ { ToFlowers, FVector(400, 60, 400), FVector(-90, 0, 0), 62 }, { Starts(5), FVector(330, 90, 430), FVector(-100, 0, 0), 57 }, { Ends(5) + 0.3, FVector(290, 60, 470), FVector(-100, 0, 0), 56 }, { Total, FVector(205, -30, 660), FVector(-98, 0, 0), 60 } });
	}
	else if (Clock < ToBeads)
	{
		Shoot({ { 0, FVector(250, 0, 147), Middle, 58 }, { Starts(1), FVector(225, 80, 158), FVector(0, 0, 146), 60 }, { ToBeads, FVector(195, 135, 165), FVector(0, 0, 146), 60 } });
	}
	else
	{
		Shoot({ { ToBeads, FVector(165, -95, 160), FVector(0, -4, 152), 66 }, { Starts(3) - 0.3, FVector(205, -80, 158), FVector(0, 0, 148), 60 }, { Starts(3) + 1.4, FVector(150, -125, 165), FVector(7, -25, 130), 58 }, { ToFlowers, FVector(158, -128, 168), FVector(8, -27, 130), 58 } });
	}
}

void AMaking::Play09()
{
	if (At(-5))
	{
		Studio(true);
		Menu->Call(false, 0.1f);
		Panel(TEXT("lever.html"), FIntPoint(720, 560), 96, FVector(0, 52, 130), FRotator(0, -8, 0));
		Panels[0]->GetView()->SetNumber(TEXT("moon"), 20);
		MakeLever();
	}
	if (Clock < -4.5) { return; }
	Swarm->SetVisibility(false);
	Fade(Panels[0], 1);
	const float To = 20 + 75 * Ease(Starts(0) + 2.4, Starts(0) + 4) - 45 * Ease(Starts(0) + 4.4, Starts(0) + 5.2);
	Panels[0]->GetView()->SetNumber(TEXT("moon"), FMath::RoundToInt(To));
	Shoot({ { 0, FVector(235, 24, 168), FVector(0, 0, 149), 62 }, { Total, FVector(212, -30, 162), FVector(0, 0, 149), 61 } });
}

void AMaking::Play10()
{
	Tap(-3, Down);
	for (const double When : { 0.2, 0.9, 1.6 }) { Tap(Starts(1) + When, Down); }
	Tap(Ends(2) + 0.1, Press);
	if (At(Ends(3) + 1.6)) { Caption->SetBool(TEXT("end"), true); }
	Shoot({ { 0, FVector(262, 0, 146), Middle, 60 }, { Starts(2), FVector(225, 10, 140), FVector(0, 0, 138), 58 }, { Total, FVector(330, 40, 120), FVector(-40, 0, 182), 64 } });
}

// Between two looks at the editor (FirefliesEditor/EditorFilm.h): what the game asks the page, and what it's told.
void AMaking::Play11()
{
	if (At(-5))
	{
		Studio(true);
		Menu->Call(false, 0.1f);
		Panel(TEXT("asks.html"), FIntPoint(900, 400), 104, FVector(50, 106, 142), FRotator(0, -20, 0));
		Panel(TEXT("shape.html"), FIntPoint(500, 420), 15.5f, Middle, FRotator::ZeroRotator);
		Panels[1]->Resolution = 1;
	}
	const FRuinShape* B = LetterOf(TEXT("begin"));
	if (Clock < -4.5 || !B) { return; }
	Swarm->SetVisibility(false);
	const float Near = Ease(Starts(3) - 0.5, Starts(3) + 0.8);
	Shapes(TEXT("M_Solid"), [&](const FRuinShape& Shape, FMakingPiece& Piece)
	{
		const bool bOwn = Shape.Id == B->Id;
		if (Near > 0.5f && Shape.Kind != ERuinShapeKind::Letter) { return false; }
		const FLinearColor Color = Linear(Shape.Color) * (bOwn ? 1 : 1 - 0.88f * Near);
		// Each lights up as it's asked for, down the page.
		const double When = Starts(2) + 1.6 + (Shape.At.Y / 720 + Shape.At.X / 1280 * 0.25) * 1.4;
		const float Asked = Ease(When, When + 0.15) * (1 - Ease(When + 0.3, When + 1));
		Piece.Deep = Shape.Kind == ERuinShapeKind::Letter ? 0.04f * Shape.X.Size() : 1;
		Piece.Look->SetVectorParameterValue(TEXT("Color"), Color * 0.4f);
		Piece.Look->SetVectorParameterValue(TEXT("Shine"), Color);
		Piece.Look->SetScalarParameterValue(TEXT("Rough"), 0.4f);
		Piece.Look->SetScalarParameterValue(TEXT("Metal"), 0.f);
		Piece.Look->SetScalarParameterValue(TEXT("Glow"), 0.1f + 1.1f * Asked + (&Shape == B ? 0.35f * Near : 0));
		return true;
	});
	Fade(Panels[0], Ease(Starts(2) - 0.3, Starts(2) + 0.4) * (1 - Ease(Starts(3) - 0.5, Starts(3) + 0.1)));
	URuinView* Says = Panels[1]->GetView();
	Says->SetText(TEXT("id"), B->Id);
	Says->SetText(TEXT("at"), FString::Printf(TEXT("%.1f, %.1f"), B->At.X, B->At.Y));
	Says->SetText(TEXT("y"), FString::Printf(TEXT("%.1f, %.1f"), B->Y.X, B->Y.Y));
	Says->SetText(TEXT("color"), TEXT("#") + B->Color.ToFColor(false).ToHex().Left(6).ToLower());
	Says->SetNumber(TEXT("on"), Clock > During(3, 0.72f) ? 3 : Clock > During(3, 0.52f) ? 2 : Clock > During(3, 0.25f) ? 1 : 0);
	const FVector Close = Menu->Find(TEXT("begin"));
	Panels[1]->SetRelativeLocationAndRotation(Close + FVector(14, 27.5f, 1.5f), FRotator(0, -12, 0));
	Fade(Panels[1], Ease(Starts(3), Starts(3) + 0.5));
	// It gets the focus, and all of it changes.
	Tap(During(3, 0.6f), Down);
	Shoot({ { Starts(2) - 1, FVector(272, 20, 146), FVector(0, 44, 143), 62 }, { Starts(3) - 0.4, FVector(256, 14, 144), FVector(0, 44, 142), 62 }, { Starts(3) + 1, Close + FVector(82, 6, 5), Close + FVector(0, 9.5, -1.6), 44 }, { Starts(4) + 0.4, Close + FVector(77, 10, 5), Close + FVector(0, 9.5, -1.6), 44 } });
}
