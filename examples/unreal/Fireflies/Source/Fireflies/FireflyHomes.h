// Where each firefly lives: a point on one of the page's shapes, on a letter of a button, say. The page tells its shapes
// (URuinView::GetShapes): each has curves around it, and a place, a size and a color that a style can change. So a firefly
// knows which word it's in, and when that word grows, moves or turns gold, it goes along.

#pragma once

#include "CoreMinimal.h"
#include "RuinViewBase.h"

class UTexture2D;

/** A shape's outline as fireflies see it: points to sit at, spread evenly, in the outline's own units. */
struct FFireflyPerches
{
	TArray<FVector2f> Points;
	/** How much there is to sit on, in its own units squared. */
	float Area = 0;
};

class FFireflyHomes
{
public:
	/** Every firefly has an entry here: 200 across and 200 down. */
	static constexpr int32 Side = 200;
	static constexpr int32 Many = Side * Side;
	static constexpr int32 MostShapes = 512;

	FFireflyHomes();

	/** Follows the page as its last frame has it. */
	void Follow(URuinViewBase& Page, float DeltaTime);

	/** For each firefly: its place in its shape's own units (two numbers), its shape, and whether it has one. */
	UTexture2D* GetHomes() const { return Homes.Get(); }
	/** For each shape, a row: its two axes on the page; where its origin is, and how far out it is; its color. Places are from 0 to 1. */
	UTexture2D* GetShapes() const { return Shapes.Get(); }

	/** The shapes that fireflies go to, and a name for each that stays the same while its style changes it. */
	const TArray<FRuinShape>& Lit() const { return Now; }
	const TArray<FString>& LitNames() const { return Names; }
	/** How far out of the page a shape's element is, in CSS pixels: its `--lift`, as it is this frame of a transition. */
	float LiftOf(int32 LitShape) const { return Lifts[LitShape]; }
	const FFireflyPerches& PerchesOf(int32 LitShape) const { return *Perches[LitShape]; }
	/** The shape a firefly lives on, or -1, and its place on the page in CSS pixels. */
	int32 ShapeOf(int32 Firefly, FVector2D& OnPage) const;

	/** The curves of a contour as short lines. */
	static TArray<FVector2D> Flat(const FRuinOutline::FContour& Contour, int32 Steps = 8);
	static FFireflyPerches PerchesOf(const FRuinOutline& Outline);

private:
	struct FHome { int32 Shape = -1; int32 Perch = 0; };

	void Share(TConstArrayView<float> Room);

	TArray<FRuinShape> Now;
	TArray<FString> Names;
	TArray<float> Lifts;
	TArray<const FFireflyPerches*> Perches;
	TMap<uint32, TUniquePtr<FFireflyPerches>> Known;
	TArray<FHome> Of;
	/** Everyone in an order of no meaning, so that no part of a word is given up first. */
	TArray<int32> Order;
	TArray<int32> Wanted;
	FRandomStream Dice{ 3 };
	TStrongObjectPtr<UTexture2D> Homes;
	TStrongObjectPtr<UTexture2D> Shapes;
};
