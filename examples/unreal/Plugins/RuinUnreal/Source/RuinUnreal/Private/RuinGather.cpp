#include "RuinGather.h"

#if WITH_EDITOR

#include "Commandlets/GatherTextCommandletBase.h"
#include "HAL/FileManager.h"
#include "Misc/ConfigCacheIni.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "UObject/Package.h"
#include "UObject/StrongObjectPtr.h"

#include "Ferreal/RuinView.h"
#include "RuinCook.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinGather, Log, All);

namespace
{
	FDelegateHandle Asked;

	bool Write(const FString& Folder, const FString& Name, const FString& Text)
	{
		// With its mark, so that it's read as UTF-8.
		const FString File = Folder / Name + TEXT(".h");
		if (FFileHelper::SaveStringToFile(Text, *File, FFileHelper::EEncodingOptions::ForceUTF8)) { return true; }
		UE_LOG(LogRuinGather, Error, TEXT("Ruin: can't write %s: the words of that page aren't gathered"), *File);
		return false;
	}

	void AddPages(const FString& Target, const FGatherTextContext& Context, TArray<FString>& Include, TArray<FString>& Exclude)
	{
		// The other steps read assets.
		if (Context.CommandletClass.GetAssetName() != TEXT("GatherTextFromSourceCommandlet")) { return; }
		const FString Project = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
		const FString Folder = Project / TEXT("Intermediate/Ruin/Localization");
		// A page that's gone leaves nothing.
		IFileManager::Get().DeleteDirectory(*Folder, false, true);
		const TStrongObjectPtr<URuinView> View(NewObject<URuinView>(GetTransientPackage(), NAME_None, RF_Transient));
		int32 Written = 0;
		const TArray<FString> Pages = RuinCook::Pages(GConfig);
		for (const FString& Page : Pages)
		{
			FString Place = Page;
			if (!FPaths::IsUnderDirectory(Page, Project) || !FPaths::MakePathRelativeTo(Place, *(Project / TEXT("")))) { continue; }
			const FString Text = View->GatherPage(FPaths::ProjectDir() / Place, Place);
			if (!Text.IsEmpty() && Write(Folder, Place, Text)) { ++Written; }
		}
		// Unreal says so when it's to look in a folder that isn't there.
		if (Pages.IsEmpty() || !Write(Folder, TEXT("RuinWords"), View->GatherWords())) { return; }
		Include.Add(Folder / TEXT("*"));
		UE_LOG(LogRuinGather, Display, TEXT("Ruin: %d of the game's %d pages have words for %s"), Written, Pages.Num(), *Target);
	}
}

void RuinGather::Start()
{
	Asked = FGatherTextDelegates::GetAdditionalGatherPathsForContext.AddStatic(&AddPages);
}

void RuinGather::Stop()
{
	FGatherTextDelegates::GetAdditionalGatherPathsForContext.Remove(Asked);
}

#else

void RuinGather::Start() {}
void RuinGather::Stop() {}

#endif
