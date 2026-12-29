// The surface a panel's page is on, flat or bent, in the panel's own space and in cm: WorldPanel in ruin's
// render/world_panel.rs, with y to the page's left and z up, and x out of it toward its reader.

#pragma once

#include "CoreMinimal.h"
#include "RuinPanelComponent.h"

struct FRuinPanelShape
{
	double Width, Height;
	ERuinBend Bend;
	/** The radius of the cylinder or ball it goes around, less than 0 when it bulges toward its reader: 0 for a flat one. */
	double Radius = 0;

	FRuinPanelShape(double InWidth, double InHeight, ERuinBend InBend, double Degrees)
		: Width(InWidth), Height(InHeight), Bend(InBend)
	{
		const double Most = Bend == ERuinBend::Dome ? 180 : 350;
		const double Angle = FMath::DegreesToRadians(FMath::Clamp(Degrees, -Most, Most));
		// The side that goes as far around as it says.
		const double Long = Bend == ERuinBend::Dome ? FMath::Max(Width, Height) : Bend == ERuinBend::TopToBottom ? Height : Width;
		if (FMath::Abs(Angle) >= 1e-3) { Radius = Long / Angle; }
	}

	/** A point of the page, from (-0.5, -0.5) at its top left to (0.5, 0.5), and which way the page faces there. */
	FVector Place(double U, double V, FVector* OutNormal = nullptr) const
	{
		const double Across = U * Width, Down = V * Height;
		FVector Normal = FVector::ForwardVector, At(0, -Across, -Down);
		if (Radius != 0 && Bend == ERuinBend::Dome)
		{
			// How far it is from the middle and which way say where it is on the ball.
			const double Far = FMath::Sqrt(Across * Across + Down * Down), Angle = Far / Radius;
			const double Out = Far > 0 ? FMath::Sin(Angle) / Far : 0;
			Normal = FVector(FMath::Cos(Angle), Across * Out, Down * Out);
		}
		else if (Radius != 0 && Bend == ERuinBend::TopToBottom)
		{
			const double Angle = Down / Radius;
			Normal = FVector(FMath::Cos(Angle), 0, FMath::Sin(Angle));
		}
		else if (Radius != 0)
		{
			const double Angle = Across / Radius;
			Normal = FVector(FMath::Cos(Angle), FMath::Sin(Angle), 0);
		}
		if (Radius != 0)
		{
			// Around a point in front of the panel's middle, or behind it when it bulges.
			const FVector Round = (FVector::ForwardVector - Normal) * Radius;
			At = FVector(Round.X, Bend == ERuinBend::TopToBottom ? At.Y : Round.Y, Bend == ERuinBend::SideToSide ? At.Z : Round.Z);
		}
		if (OutNormal) { *OutNormal = Normal; }
		return At;
	}

	/** The point of the page that P is in front of or behind, as Place has it. */
	FVector2D Point(const FVector& P) const
	{
		double Across = -P.Y, Down = -P.Z;
		if (Radius != 0)
		{
			const double X = Across / Radius, Y = Down / Radius, Up = 1 - P.X / Radius;
			if (Bend == ERuinBend::Dome)
			{
				const double Sine = FMath::Sqrt(X * X + Y * Y);
				const double Wider = Sine > 0 ? FMath::Atan2(Sine, Up) / Sine : 1;
				Across *= Wider;
				Down *= Wider;
			}
			else if (Bend == ERuinBend::TopToBottom) { Down = FMath::Atan2(Y, Up) * Radius; }
			else { Across = FMath::Atan2(X, Up) * Radius; }
		}
		return FVector2D(Across / Width, Down / Height);
	}

	/** Where a ray from S along D meets the front of the page: the point of it, and how many times D away it is. */
	bool Trace(const FVector& S, const FVector& D, FVector2D& OutPoint, double& OutTimes) const
	{
		auto Meets = [&](double T)
		{
			if (!(T >= 0)) { return false; }
			const FVector2D At = Point(S + D * T);
			FVector Normal;
			Place(At.X, At.Y, &Normal);
			if (FMath::Abs(At.X) > 0.5 || FMath::Abs(At.Y) > 0.5 || FVector::DotProduct(Normal, D) >= 0) { return false; }
			OutPoint = At;
			OutTimes = T;
			return true;
		};
		if (Radius == 0) { return FMath::Abs(D.X) > UE_DOUBLE_SMALL_NUMBER && Meets(-S.X / D.X); }
		// A line and a ball, or a circle, seen along the axis the panel bends about.
		FVector C(S.X - Radius, S.Y, S.Z), W = D;
		if (Bend == ERuinBend::SideToSide) { C.Z = W.Z = 0; }
		if (Bend == ERuinBend::TopToBottom) { C.Y = W.Y = 0; }
		const double A = W.SizeSquared(), B = FVector::DotProduct(C, W), Under = B * B - A * (C.SizeSquared() - Radius * Radius);
		if (A < UE_DOUBLE_SMALL_NUMBER || Under < 0) { return false; }
		const double Root = FMath::Sqrt(Under);
		return Meets((-B - Root) / A) || Meets((-B + Root) / A);
	}
};
