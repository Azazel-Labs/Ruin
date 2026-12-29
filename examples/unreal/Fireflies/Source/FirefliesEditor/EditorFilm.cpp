#include "EditorFilm.h"

#include "AssetRegistry/AssetRegistryModule.h"
#include "Async/Async.h"
#include "Components/ActorComponent.h"
#include "Editor.h"
#include "Editor/EditorPerformanceSettings.h"
#include "EditorViewportClient.h"
#include "EngineUtils.h"
#include "Framework/Application/SlateApplication.h"
#include "Framework/Docking/TabManager.h"
#include "HAL/FileManager.h"
#include "IAssetViewport.h"
#include "Interfaces/IMainFrameModule.h"
#include "LevelEditor.h"
#include "LevelEditorViewport.h"
#include "Misc/App.h"
#include "Misc/CommandLine.h"
#include "Misc/FileHelper.h"
#include "NiagaraComponent.h"
#include "PlayInEditorDataTypes.h"
#include "RenderingThread.h"
#include "ShaderCompiler.h"
#include "UnrealEdGlobals.h"
#include "Editor/UnrealEdEngine.h"
#include "Widgets/SWindow.h"

#include "FireflyMenu.h"
#include "RuinPanelComponent.h"

static constexpr int32 Rate = 30;

bool UEditorFilm::ShouldCreateSubsystem(UObject* Outer) const
{
	FString Set;
	return FParse::Value(FCommandLine::Get(), TEXT("EditorFilm="), Set);
}

TStatId UEditorFilm::GetStatId() const
{
	RETURN_QUICK_DECLARE_CYCLE_STAT(UEditorFilm, STATGROUP_Tickables);
}

void UEditorFilm::Initialize(FSubsystemCollectionBase& Collection)
{
	Super::Initialize(Collection);
	FString Cues, Wanted;
	FParse::Value(FCommandLine::Get(), TEXT("EditorFilm="), Folder);
	FParse::Value(FCommandLine::Get(), TEXT("MakingCues="), Cues);
	IFileManager::Get().MakeDirectory(*Folder, true);
	TArray<FString> Rows;
	FFileHelper::LoadFileToStringArray(Rows, *Cues);
	for (const FString& Row : Rows)
	{
		TArray<FString> Cells;
		Row.ParseIntoArray(Cells, TEXT("\t"));
		if (Cells.Num() < 2 || Cells[0] != TEXT("11-unreal")) { continue; }
		if (Cells.Num() < 4) { Total = FCString::Atof(*Cells[1]); continue; }
		Starts.Add(FCString::Atof(*Cells[1]));
		Ends.Add(FCString::Atof(*Cells[2]));
	}
	if (FParse::Value(FCommandLine::Get(), TEXT("MakingShots="), Wanted, false))
	{
		TArray<FString> Each;
		Wanted.ParseIntoArray(Each, TEXT(","));
		for (const FString& Time : Each) { Shots.Add(FCString::Atof(*Time)); }
	}
}

bool UEditorFilm::Ready()
{
	IMainFrameModule* Main = FModuleManager::GetModulePtr<IMainFrameModule>(TEXT("MainFrame"));
	if (!Main || !Main->IsWindowInitialized() || !Main->GetParentWindow()) { return false; }
	const FAssetRegistryModule& Assets = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
	if (Assets.Get().IsLoadingAssets() || (GShaderCompilingManager && GShaderCompilingManager->IsCompiling())) { return false; }
	Window = Main->GetParentWindow();
	return ++Waited > 60;
}

void UEditorFilm::SetUp()
{
	FApp::SetUseFixedTimeStep(true);
	GetMutableDefault<UEditorPerformanceSettings>()->bThrottleCPUWhenNotForeground = false;
	FApp::SetFixedDeltaTime(1.0 / Rate);
	FSlateApplication::Get().SetApplicationScale(1.5f);
	const TSharedPtr<SWindow> Main = Window.Pin();
	Main->ReshapeWindow(FVector2D::ZeroVector, FVector2D(3840, 2160));

	FLevelEditorModule& Level = FModuleManager::LoadModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
	for (const TCHAR* Name : { TEXT("LevelEditorSceneOutliner"), TEXT("LevelEditorSelectionDetails") })
	{
		Level.GetLevelEditorTabManager()->TryInvokeTab(FName(Name));
	}
	FRequestPlaySessionParams Params;
	Params.WorldType = EPlaySessionWorldType::SimulateInEditor;
	Params.DestinationSlateViewport = Level.GetFirstActiveViewport();
	GEditor->RequestPlaySession(Params);
}

void UEditorFilm::Play(AFireflyMenu& Menu)
{
	const auto Tap = [&](double When, const FKey& Key)
	{
		if (At(When)) { Menu.Key(Key, true); }
		if (At(When + 0.12)) { Menu.Key(Key, false); }
	};
	if (GCurrentLevelEditingViewportClient)
	{
		FLevelEditorViewportClient& View = *GCurrentLevelEditingViewportClient;
		View.SetViewLocation(FVector(285, 0, 146));
		View.SetViewRotation(FRotator(0, 180, 0));
		View.ViewFOV = 60;
		View.SetRealtime(true);
		View.EngineShowFlags.SetGrid(false);
		View.EngineShowFlags.SetSelectionOutline(false);
		View.EngineShowFlags.SetBillboardSprites(false);
		View.EngineShowFlags.SetLightRadius(false);
		View.EngineShowFlags.SetModeWidgets(false);
	}
	Tap(-5, EKeys::Gamepad_DPad_Down);
	Tap(Starts[0] + 0.9, EKeys::Gamepad_DPad_Down);
	Tap(Starts[0] + 2.1, EKeys::Gamepad_DPad_Down);
	Tap(Starts[4] + 2.6, EKeys::Gamepad_DPad_Up);
	if (At(Starts[1] + 0.1))
	{
		GEditor->SelectNone(false, true, false);
		GEditor->SelectActor(&Menu, true, true);
	}
	if (At(Starts[1] + 1.3)) { GEditor->SelectComponent(Menu.GetPanel(), true, true); }
	if (At(Starts[4] - 1)) { GEditor->SelectNone(false, true, false); GEditor->SelectActor(&Menu, true, true); }
	if (At(Starts[4] + 0.6)) { GEditor->SelectComponent(Menu.FindComponentByClass<UNiagaraComponent>(), true, true); }
}

void UEditorFilm::Keep(int32 Frame)
{
	TArray<FColor> Colors;
	FIntVector Size;
	// The window shows what the viewport drew last, once that's done.
	if (GCurrentLevelEditingViewportClient && GCurrentLevelEditingViewportClient->Viewport)
	{
		GCurrentLevelEditingViewportClient->Viewport->Draw(false);
	}
	FlushRenderingCommands();
	if (!Window.IsValid() || !FSlateApplication::Get().TakeScreenshot(Window.Pin().ToSharedRef(), Colors, Size)) { return; }
	while (Saving > 8) { FPlatformProcess::Sleep(0.002f); }
	++Saving;
	Async(EAsyncExecution::ThreadPool, [this, Size, Colors = MoveTemp(Colors), Name = FString::Printf(TEXT("%s/%05d.bmp"), *Folder, Frame)]
	{
		const int32 Bytes = Size.X * Size.Y * 4;
		TArray64<uint8> File;
		File.Reserve(54 + Bytes);
		const auto Add = [&File](uint32 Value, int32 Count) { for (int32 I = 0; I < Count; ++I) { File.Add(uint8(Value >> I * 8)); } };
		Add('B' | 'M' << 8, 2);
		for (const uint32 Value : { uint32(54 + Bytes), 0u, 54u, 40u, uint32(Size.X), uint32(-Size.Y), 1u | 32u << 16, 0u, uint32(Bytes), 0u, 0u, 0u, 0u }) { Add(Value, 4); }
		File.Append(reinterpret_cast<const uint8*>(Colors.GetData()), Bytes);
		if (!FFileHelper::SaveArrayToFile(File, *Name)) { UE_LOG(LogTemp, Error, TEXT("EditorFilm: %s wasn't saved"), *Name); }
		--Saving;
	});
}

void UEditorFilm::Tick(float DeltaTime)
{
	if (Step == 0)
	{
		if (Starts.Num() == 5 && Ready()) { ++Step; SetUp(); }
		return;
	}
	AFireflyMenu* Menu = nullptr;
	if (GEditor->PlayWorld)
	{
		for (TActorIterator<AFireflyMenu> It(GEditor->PlayWorld); It; ++It) { Menu = *It; }
	}
	if (!Menu || !Menu->HasActorBegunPlay()) { return; }
	if (Step == 1)
	{
		++Step;
		UE_LOG(LogTemp, Display, TEXT("EditorFilm: the menu plays"));
	}
	Before = Clock;
	Clock += 1.0 / Rate;
	Play(*Menu);
	if (Shots.Num())
	{
		for (const float Shot : Shots) { if (At(Shot)) { Keep(FMath::RoundToInt(Shot * Rate)); } }
	}
	else
	{
		// The rest of the scene is in the studio.
		const int32 Frame = FMath::RoundToInt(Clock * Rate);
		if (Frame >= 0 && Clock <= Total && (Clock < Starts[2] + 0.6 || Clock > Starts[4] - 0.6)) { Keep(Frame); }
	}
	if (Clock > (Shots.Num() ? Shots.Last() + 0.2 : Total) && !Saving)
	{
		UE_LOG(LogTemp, Display, TEXT("EditorFilm: done"));
		FPlatformMisc::RequestExit(true);
	}
}
