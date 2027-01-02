#include "RuinCook.h"

#if WITH_EDITOR

#include "HAL/FileManager.h"
#include "Interfaces/ITargetPlatform.h"
#include "Misc/App.h"
#include "Misc/ConfigCacheIni.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "UObject/CookEnums.h"
#include "UObject/ICookInfo.h"
#include "UObject/Package.h"
#include "UObject/StrongObjectPtr.h"

#include "Ferreal/RuinView.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuinCook, Log, All);

namespace
{
	FDelegateHandle Finished;

	/** The pages in the folders of the project's that are packaged for Platform, by their whole paths. */
	TArray<FString> Pages(const ITargetPlatform& Platform)
	{
		TArray<FString> Folders;
		if (FConfigCacheIni* Config = Platform.GetConfigSystem())
		{
			// As the packaging reads them: (Path="../Pages"), from the Content folder.
			// Pages that are packaged as loose files do too: what's cooked of them is in the package, where it's found first.
			for (const TCHAR* Setting : { TEXT("DirectoriesToAlwaysStageAsUFS"), TEXT("DirectoriesToAlwaysStageAsNonUFS") })
			{
				TArray<FString> More;
				Config->GetArray(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), Setting, More, GGameIni);
				Folders.Append(More);
			}
		}
		TSet<FString> Found;
		for (const FString& Folder : Folders)
		{
			TArray<FString> Parts;
			Folder.ParseIntoArray(Parts, TEXT("\""), false);
			if (Parts.Num() != 1 && Parts.Num() != 3) { continue; }
			const FString Path = FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir(), Parts[Parts.Num() / 2]);
			TArray<FString> Here;
			IFileManager::Get().FindFilesRecursive(Here, *Path, TEXT("*.html"), true, false);
			Found.Append(Here);
		}
		TArray<FString> Sorted = Found.Array();
		Sorted.Sort();
		return Sorted;
	}

	void CookPages(UE::Cook::ICookInfo& Cook)
	{
		// A worker cooks some of what the director does, which does this once. On the fly, pages come from the project.
		if (Cook.GetCookType() != UE::Cook::ECookType::ByTheBook || Cook.GetProcessType() == UE::Cook::EProcessType::Worker
			|| Cook.GetCookingDLC() == UE::Cook::ECookingDLC::Yes)
		{
			return;
		}
		const TStrongObjectPtr<URuinView> View(NewObject<URuinView>(GetTransientPackage(), NAME_None, RF_Transient));
		const FString Project = FPaths::ConvertRelativePathToFull(FPaths::ProjectDir());
		// A page is the same on every platform, and what's wrong with it is said once.
		TMap<FString, TArray<uint8>> Cooked;
		for (const ITargetPlatform* Platform : Cook.GetSessionPlatforms())
		{
			int32 Written = 0;
			for (const FString& Page : Pages(*Platform))
			{
				FString Place = Page;
				if (!FPaths::IsUnderDirectory(Page, Project) || !FPaths::MakePathRelativeTo(Place, *Project)) { continue; }
				if (!Cooked.Contains(Page))
				{
					// By the path the game will open it with, which is what its problems are said to be in.
					Cooked.Add(Page, View->CookPage(FPaths::ProjectDir() / Place));
				}
				const TArray<uint8>& Bytes = Cooked[Page];
				const FString Out = Cook.GetCookOutputFolder(Platform) / FApp::GetProjectName() / Place + TEXT(".cooked");
				if (Bytes.IsEmpty())
				{
					// One from the last cook, say.
					IFileManager::Get().Delete(*Out, false, true, true);
				}
				else if (FFileHelper::SaveArrayToFile(Bytes, *Out))
				{
					++Written;
				}
				else
				{
					UE_LOG(LogRuinCook, Warning, TEXT("Ruin: can't write %s: the game will parse that page"), *Out);
				}
			}
			UE_LOG(LogRuinCook, Display, TEXT("Ruin: cooked %d pages for %s"), Written, *Platform->PlatformName());
		}
	}
}

void RuinCook::Start()
{
	Finished = UE::Cook::FDelegates::CookFinished.AddStatic(&CookPages);
}

void RuinCook::Stop()
{
	UE::Cook::FDelegates::CookFinished.Remove(Finished);
}

#else

void RuinCook::Start() {}
void RuinCook::Stop() {}

#endif
