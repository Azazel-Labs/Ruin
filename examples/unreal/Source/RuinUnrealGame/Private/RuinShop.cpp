#include "RuinShop.h"

#include "Engine/World.h"
#include "Misc/CommandLine.h"
#include "RuinViewBase.h"

bool URuinShop::ShouldCreateSubsystem(UObject* Outer) const
{
	return Super::ShouldCreateSubsystem(Outer) && FParse::Param(FCommandLine::Get(), TEXT("RuinShop"));
}

bool URuinShop::DoesSupportWorldType(const EWorldType::Type WorldType) const
{
	return WorldType == EWorldType::Game || WorldType == EWorldType::PIE;
}

void URuinShop::OnWorldBeginPlay(UWorld& InWorld)
{
	Super::OnWorldBeginPlay(InWorld);
	Items = { { TEXT("Lamp"), 12 }, { TEXT("Rope"), 5 }, { TEXT("Map"), 8 }, { TEXT("Spyglass"), 40 } };
	Page = URuinViewBase::ShowPage(this, TEXT("Pages/shop.html"), ERuinShowAs::Menu);
}

void URuinShop::Buy(int32 Row)
{
	Gold -= Items[Row].Price;
	Items.RemoveAt(Row);
}

void URuinShop::Leave()
{
	Page->Close();
}
