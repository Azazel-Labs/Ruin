#include "RuinViewBase.h"
#include "RuinPages.h"

#include "Engine/GameViewportClient.h"
#include "Engine/Texture2D.h"
#include "Engine/TextureRenderTarget2D.h"
#include "Dom/JsonObject.h"
#include "GameFramework/InputDeviceSubsystem.h"
#include "GameFramework/InputSettings.h"
#include "GameFramework/PlayerController.h"
#include "GenerateMips.h"
#include "HAL/FileManager.h"
#include "JsonObjectConverter.h"
#include "MaterialValueType.h"
#include "Misc/FileHelper.h"
#include "Misc/Paths.h"
#include "RenderGraphBuilder.h"
#include "RenderGraphUtils.h"
#include "RenderingThread.h"
#include "Serialization/JsonReader.h"
#include "Serialization/JsonSerializer.h"
#include "TextureResource.h"
#include "UObject/StrongObjectPtr.h"
#include "Widgets/SWeakWidget.h"

#include "ProfilingDebugging/RealtimeGPUProfiler.h"
#include "Ferreal/RuinView.h"
#include "RuinByName.h"
#include "RuinRenderer.h"
#include "RuinLanguage.h"
#include "SRuinView.h"

DEFINE_LOG_CATEGORY_STATIC(LogRuin, Log, All);
DECLARE_GPU_STAT(RuinPage);

URuinViewBase::URuinViewBase(const FObjectInitializer& ObjectInitializer)
	: Super(ObjectInitializer)
{
}

void URuinViewBase::BeginFrame(int32 Slot, int32 Width, int32 Height, TConstArrayView<uint32> Capacities, int32 AtlasSize,
	int32 AtlasLayers, int32 ImageAtlasSize, TConstArrayView<uint32> LayerTargets)
{
	Width = FMath::Max(Width, 1);
	Height = FMath::Max(Height, 1);
	FrameSizes.Add(Slot, FIntPoint(Width, Height));
	if (!bDirectSlate || Slot > 1) { PrepareTexture(Slot); }

	Pending = MakeShared<FRuinFrame>();
	PendingSlot = Slot;
	Pending->Size = FIntPoint(Width, Height);
	for (int32 B = 0; B < FMath::Min<int32>(Capacities.Num(), ERuinBuffer::Count); ++B)
	{
		Pending->Capacities[B] = Capacities[B];
	}
	Pending->AtlasSize = (uint32)FMath::Max(AtlasSize, 1);
	Pending->AtlasLayers = (uint32)FMath::Max(AtlasLayers, 1);
	Pending->ImageAtlasSize = (uint32)FMath::Max(ImageAtlasSize, 1);
	for (int32 I = 0; I + 1 < LayerTargets.Num(); I += 2)
	{
		Pending->Targets.Add(FIntPoint((int32)LayerTargets[I], (int32)LayerTargets[I + 1]));
	}
}

void URuinViewBase::SetDirectSlate(bool bEnabled)
{
	check(IsInGameThread());
	if (!Renderers.IsEmpty())
	{
		UE_LOG(LogRuin, Warning, TEXT("Choose Ruin presentation before submitting frames"));
		return;
	}
	bDirectSlate = bEnabled;
	if (Widget) { Widget->ForceVolatile(bEnabled); }
}

UTextureRenderTarget2D* URuinViewBase::PrepareTexture(int32 Slot)
{
	check(IsInGameThread());
	const FIntPoint Size = FrameSizes.FindRef(Slot);
	if (Size.X <= 0 || Size.Y <= 0) { return nullptr; }
	const int32 Width = Size.X, Height = Size.Y;
	TObjectPtr<UTextureRenderTarget2D>& Target = RenderTargets.FindOrAdd(Slot);
	if (!Target)
	{
		Target = NewObject<UTextureRenderTarget2D>(this, NAME_None, RF_Transient);
		Target->ClearColor = FLinearColor::Transparent;
		// On a screen each texel is a pixel. In the world it's filtered like any other texture.
		Target->Filter = bMipmaps ? TF_Default : TF_Nearest;
		Target->LODGroup = bMipmaps ? TEXTUREGROUP_World : TEXTUREGROUP_RenderTarget;
		Target->bAutoGenerateMips = bMipmaps;
		Target->MipsSamplerFilter = TF_Bilinear;
		Target->bCanCreateUAV = bMipmaps;
		Target->AddressX = TA_Clamp;
		Target->AddressY = TA_Clamp;
		// Not sRGB: Ruin blends sRGB-encoded values, as browsers do, so the hardware mustn't convert.
		Target->InitCustomFormat(Width, Height, PF_R8G8B8A8, true);
	}
	else if (Target->SizeX != Width || Target->SizeY != Height)
	{
		Target->ResizeTarget(Width, Height);
	}

	return Target;
}

void URuinViewBase::WriteBuffer(int32 Buffer, uint32 Offset, TConstArrayView<uint8> Data)
{
	if (Pending && Buffer >= 0)
	{
		Pending->AddBufferWrite((uint32)Buffer, Offset, Data);
	}
}

void URuinViewBase::WriteTexels(bool bImage, int32 Layer, int32 X, int32 Y, int32 Width, int32 Height,
	TConstArrayView<uint8> Pixels)
{
	if (Pending && Layer >= 0 && X >= 0 && Y >= 0 && Width > 0 && Height > 0)
	{
		Pending->AddTexelWrite(bImage, (uint32)Layer, (uint32)X, (uint32)Y, (uint32)Width, (uint32)Height, Pixels);
	}
}

/** WritePicture's formats: 0 is RGBA8, the others BC1 to BC7 by their numbers. */
static EPixelFormat PictureFormat(int32 Format)
{
	switch (Format)
	{
	case 0: return PF_R8G8B8A8;
	case 1: return PF_DXT1;
	case 2: return PF_DXT3;
	case 3: return PF_DXT5;
	case 4: return PF_BC4;
	case 5: return PF_BC5;
	case 7: return PF_BC7;
	default: return PF_Unknown;
	}
}

void URuinViewBase::WritePicture(uint32 Id, int32 Width, int32 Height, int32 Format, uint64 Key, TConstArrayView<uint8> Pixels)
{
	const EPixelFormat Pixel = PictureFormat(Format);
	if (Pending && Pixel != PF_Unknown)
	{
		Pending->AddPictureWrite(Id, FIntPoint(Width, Height), Pixel, Key, Pixels);
	}
}

void URuinViewBase::DropPictures(TConstArrayView<uint32> Ids)
{
	if (Pending) { Pending->PictureDrops.Append(Ids.GetData(), Ids.Num()); }
}

void URuinViewBase::WriteViewBuffer(uint32 Buffer, uint32 Size, bool bIndex, uint32 Offset, TConstArrayView<uint8> Data)
{
	if (Pending) { Pending->Views.AddWrite(Buffer, Size, bIndex, Offset, Data); }
}

void URuinViewBase::SetViews(TConstArrayView<uint32> Drops, TConstArrayView<float> Uniforms, TConstArrayView<uint32> Views)
{
	if (!Pending) { return; }
	Pending->Views.Drops.Append(Drops.GetData(), Drops.Num());
	Pending->Views.Uniforms.Append(Uniforms.GetData(), Uniforms.Num());
	Pending->Views.Passes.Append(Views.GetData(), Views.Num());
}

uint32 URuinViewBase::ViewsDrawn(int32 Slot)
{
	uint32 Drawn = 0;
	if (const auto Renderer = Renderers.FindRef(Slot))
	{
		ENQUEUE_RENDER_COMMAND(RuinViewsDrawn)([Renderer, &Drawn](FRHICommandListImmediate&) { Drawn = Renderer->ViewsDrawn(); });
		FlushRenderingCommands();
	}
	return Drawn;
}

bool URuinViewBase::ReadsBlocks()
{
	for (const int32 Format : { 1, 2, 3, 4, 5, 7 })
	{
		if (!GPixelFormats[PictureFormat(Format)].Supported) { return false; }
	}
	return true;
}

void URuinViewBase::SetImageTexture(const FString& Src, UTexture* Texture, ERuinAlpha Alpha)
{
	const bool bTransparent = Alpha == ERuinAlpha::Transparent;
	check(IsInGameThread());
	if (!Texture)
	{
		if (GivenTextures.Remove(Src) > 0)
		{
			Given.Remove(Src);
			TakenBack.Add(Src);
		}
		return;
	}
	if (Texture->IsCurrentlyVirtualTextured() || Texture->GetMaterialType() != MCT_Texture2D)
	{
		UE_LOG(LogRuin, Warning, TEXT("Ruin can't draw %s as the picture %s: it takes 2D textures that aren't virtual"), *Texture->GetName(), *Src);
		return;
	}
	if (GivenTextures.FindRef(Src) == Texture && Given.FindChecked(Src).bTransparent == bTransparent) { return; }
	GivenTextures.Add(Src, Texture);
	Given.Add(Src, { ++LastKey, bTransparent, FString() });
	TakenBack.Remove(Src);
}

FString URuinViewBase::ImageTextures(bool bAll)
{
	FString Lines;
	for (const FString& Src : TakenBack) { Lines += FString::Printf(TEXT("0 0 0 0 0 %s\n"), *Src); }
	TakenBack.Reset();
	for (const TPair<FString, TObjectPtr<UTexture>>& Pair : GivenTextures)
	{
		UTexture* Texture = Pair.Value;
		FGiven& Entry = Given.FindChecked(Pair.Key);
		const FIntPoint Size((int32)Texture->GetSurfaceWidth(), (int32)Texture->GetSurfaceHeight());
		if (Size.X <= 0 || Size.Y <= 0) { continue; }
		int32 Levels = 1;
		// As the hardware gives its texels to a shader: decoded from sRGB, or never encoded.
		bool bLinear = Texture->SRGB;
		bool bStraight = true;
		bool bOpaque = !Entry.bTransparent;
		if (UTexture2D* Still = Cast<UTexture2D>(Texture))
		{
			// The page reads one mip level, and the streamer can't tell which.
			Still->SetForceMipLevelsToBeResident(30.0f);
			Levels = Still->GetNumMips();
			bLinear |= IsFloatFormat(Still->GetPixelFormat()) || Still->GetPixelFormat() == PF_BC6H;
			bOpaque &= !Still->HasAlphaChannel();
		}
		else if (UTextureRenderTarget2D* Target = Cast<UTextureRenderTarget2D>(Texture))
		{
			Levels = Target->GetNumMips();
			bLinear = Target->IsSRGB() || IsFloatFormat(Target->GetFormat());
			bStraight = false;
		}
		const int32 Flags = (bLinear ? 1 : 0) + (bStraight ? 2 : 0) + (bOpaque ? 4 : 0);
		FString Line = FString::Printf(TEXT("%llu %d %d %d %d %s\n"), Entry.Key, Size.X, Size.Y, FMath::Max(Levels, 1), Flags, *Pair.Key);
		if (bAll || Line != Entry.Told) { Lines += Line; }
		Entry.Told = MoveTemp(Line);
	}
	return Lines;
}

void URuinViewBase::TestTexture(const FString& Src, int32 Slot, int32 Width, int32 Height, TConstArrayView<uint8> Pixels)
{
	if (Pixels.IsEmpty())
	{
		SetImageTexture(Src, Slot < 0 ? nullptr : PrepareTexture(Slot), ERuinAlpha::Transparent);
		return;
	}
	UTexture2D* Texture = UTexture2D::CreateTransient(Width, Height, PF_B8G8R8A8);
	if (!Texture || Pixels.Num() != Width * Height * 4) { return; }
	Texture->SRGB = true;
	FTexturePlatformData* Data = Texture->GetPlatformData();
	constexpr int32 Levels = 3;
	for (int32 Mip = 1; Mip < Levels; ++Mip) { Data->Mips.Add(new FTexture2DMipMap(Width >> Mip, Height >> Mip, 1)); }
	for (int32 Mip = 0; Mip < Levels; ++Mip)
	{
		const int32 W = Width >> Mip, H = Height >> Mip;
		FByteBulkData& Bulk = Data->Mips[Mip].BulkData;
		Bulk.Lock(LOCK_READ_WRITE);
		uint32* Into = reinterpret_cast<uint32*>(Bulk.Realloc(W * H * 4));
		for (int32 I = 0; I < W * H; ++I)
		{
			// The test's pixels are the same in fours, so every other one is the next level.
			FMemory::Memcpy(Into + I, Pixels.GetData() + (((I / W) << Mip) * Width + ((I % W) << Mip)) * 4, 4);
		}
		Bulk.Unlock();
	}
	Texture->UpdateResource();
	SetImageTexture(Src, Texture, ERuinAlpha::Transparent);
}

void URuinViewBase::SetPasses(TConstArrayView<uint32> Passes)
{
	if (Pending)
	{
		Pending->Passes = TArray<uint32>(Passes.GetData(), Passes.Num());
	}
}

void URuinViewBase::SetCanvasRenderer(int32 Slot, TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> Renderer)
{
	check(IsInGameThread());
	if (Renderer)
	{
		CanvasRenderers.Add(Slot, MoveTemp(Renderer));
	}
	else
	{
		CanvasRenderers.Remove(Slot);
	}
}

void URuinViewBase::SubmitFrame()
{
	if (!Pending)
	{
		return;
	}
	const bool bDirect = bDirectSlate && PendingSlot <= 1;
	UTextureRenderTarget2D* Target = bDirect ? nullptr : RenderTargets.FindRef(PendingSlot);
	FTextureRenderTargetResource* Resource = Target ? Target->GameThread_GetRenderTargetResource() : nullptr;
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe>& Renderer = Renderers.FindOrAdd(PendingSlot);
	if (!Renderer)
	{
		Renderer = MakeShared<FRuinRenderer, ESPMode::ThreadSafe>();
	}
	Pending->CanvasRenderer = CanvasRenderers.FindRef(PendingSlot);
	// Read on the render thread, as a new texture has none here yet. A texture that goes waits for the commands before it.
	TArray<TTuple<uint64, const FTextureReference*, const FTextureResource*>> Textures;
	for (const TPair<FString, TObjectPtr<UTexture>>& Pair : GivenTextures)
	{
		Textures.Emplace(Given.FindChecked(Pair.Key).Key, &Pair.Value->TextureReference, Pair.Value->GetResource());
	}
	ENQUEUE_RENDER_COMMAND(RuinDraw)(
		[Renderer = Renderer, Resource, Frame = MoveTemp(*Pending), Textures = MoveTemp(Textures)](FRHICommandListImmediate& RHICmdList) mutable
		{
			for (const auto& [Key, Reference, Texture] : Textures)
			{
				Frame.GameTextures.Add(Key, { Reference->TextureReferenceRHI, Texture ? Texture->TextureRHI : nullptr });
			}
			FRDGBuilder GraphBuilder(RHICmdList);
			const uint32 Before = Renderer->Unsupported();
			Renderer->Upload(GraphBuilder, MoveTemp(Frame));
			if (Resource)
			{
				RDG_EVENT_SCOPE_STAT(GraphBuilder, RuinPage, "RuinPage");
				FRDGTextureRef Into = RegisterExternalTexture(GraphBuilder, Resource->GetRenderTargetTexture(), TEXT("Ruin.Target"));
				Renderer->Draw(GraphBuilder, Into, {});
				if (Into->Desc.NumMips > 1)
				{
					FGenerateMips::Execute(GraphBuilder, GMaxRHIFeatureLevel, Into, FGenerateMipsParams{ SF_Bilinear });
				}
				GraphBuilder.SetTextureAccessFinal(Into, ERHIAccess::SRVMask);
			}
			GraphBuilder.Execute();
			if (Before == 0 && Renderer->Unsupported() > 0)
			{
				UE_LOG(LogRuin, Warning, TEXT("Ruin: a host canvas has no renderer, or its renderer declined the draw"));
			}
		});
	Pending.Reset();
}

TArray<uint8> URuinViewBase::ReadPixels(int32 Slot)
{
	TArray<uint8> Pixels;
	UTextureRenderTarget2D* Target = PrepareTexture(Slot);
	if (bDirectSlate && Slot <= 1 && Target)
	{
		const auto Renderer = Renderers.FindRef(Slot);
		auto* Capture = Target->GameThread_GetRenderTargetResource();
		if (Renderer)
		{
			ENQUEUE_RENDER_COMMAND(RuinCapture)([Renderer, Capture](FRHICommandListImmediate& Cmd)
			{
				FRDGBuilder Graph(Cmd);
				auto* Into = RegisterExternalTexture(Graph, Capture->GetRenderTargetTexture(), TEXT("Ruin.Capture"));
				Renderer->Draw(Graph, Into, {});
				Graph.SetTextureAccessFinal(Into, ERHIAccess::SRVMask);
				Graph.Execute();
			});
		}
	}
	FTextureRenderTargetResource* Resource = Target ? Target->GameThread_GetRenderTargetResource() : nullptr;
	if (!Resource)
	{
		return Pixels;
	}
	TArray<FColor> Colors;
	FReadSurfaceDataFlags Flags(RCM_UNorm, CubeFace_MAX);
	Flags.SetLinearToGamma(false);
	// Supply the requested size: the resource's size can still describe the previous texture until the
	// queued resize executes. ReadPixels drains that queue, but chooses its default rectangle beforehand.
	if (!Resource->ReadPixels(Colors, Flags, FIntRect(0, 0, Target->SizeX, Target->SizeY)))
	{
		return Pixels;
	}
	Pixels.SetNumUninitialized(Colors.Num() * 4);
	for (int32 I = 0; I < Colors.Num(); ++I)
	{
		Pixels[I * 4 + 0] = Colors[I].R;
		Pixels[I * 4 + 1] = Colors[I].G;
		Pixels[I * 4 + 2] = Colors[I].B;
		Pixels[I * 4 + 3] = Colors[I].A;
	}
	return Pixels;
}

void URuinViewBase::ReleaseSlot(int32 Slot)
{
	CanvasRenderers.Remove(Slot);
	FrameSizes.Remove(Slot);
	RenderTargets.Remove(Slot);
	TSharedPtr<FRuinRenderer, ESPMode::ThreadSafe> Renderer;
	if (Renderers.RemoveAndCopyValue(Slot, Renderer) && Renderer)
	{
		// Its GPU buffers go on the render thread, after the frames that use them.
		ENQUEUE_RENDER_COMMAND(RuinRelease)([Renderer = MoveTemp(Renderer)](FRHICommandListImmediate&) mutable { Renderer.Reset(); });
	}
}

void URuinViewBase::SetCursor(int32 Shape)
{
	static const EMouseCursor::Type Shapes[] = {
		EMouseCursor::Default,
		EMouseCursor::Hand,
		EMouseCursor::TextEditBeam,
		EMouseCursor::Crosshairs,
		EMouseCursor::CardinalCross,
		EMouseCursor::SlashedCircle,
		EMouseCursor::ResizeLeftRight,
		EMouseCursor::ResizeUpDown,
		EMouseCursor::GrabHandClosed,
		EMouseCursor::None,
	};
	Cursor = Shape >= 0 && Shape < UE_ARRAY_COUNT(Shapes) ? Shapes[Shape] : EMouseCursor::Default;
}

void URuinViewBase::HandlerCalled(const FString& Name, const FString& Args)
{
	Called.Emplace(Name, Args);
}

void URuinViewBase::Said(const FString& Text, bool bInterrupts, const FString& Language)
{
	ToSay.Add({Text, Language, bInterrupts});
}

TArray<uint8> URuinViewBase::ReadFile(const FString& Path)
{
	TArray<uint8> Bytes;
	FFileHelper::LoadFileToArray(Bytes, *Path, FILEREAD_Silent);
	return Bytes;
}

uint64 URuinViewBase::FileTime(const FString& Path)
{
	return (uint64)FMath::Max<int64>(IFileManager::Get().GetTimeStamp(*Path).GetTicks(), 0);
}

FRuinElement::FRuinElement(URuinViewBase* InView, const FString& InName) : View(InView), Name(InName) {}
bool FRuinElement::Exists() const { return View.IsValid() && View->FindElement(Name) != 0; }
bool FRuinElement::SetText(const FString& Text) const { return View.IsValid() && View->SetElementText(Name, Text); }
bool FRuinElement::SetClass(const FString& Class, bool bOn) const { return View.IsValid() && View->SetElementClass(Name, Class, bOn); }
bool FRuinElement::SetStyle(const FString& Property, const FString& Value) const { return View.IsValid() && View->SetElementStyle(Name, Property, Value); }
bool FRuinElement::SetAttribute(const FString& Attribute, const FString& Value) const { return View.IsValid() && View->SetElementAttribute(Name, Attribute, Value); }
bool FRuinElement::Focus() const { return View.IsValid() && Exists() && View->FocusElement(Name); }
bool FRuinElement::GetRect(FBox2D& OutRect) const { return View.IsValid() && View->GetElementRect(Name, OutRect); }
bool FRuinElement::SetScene(const FString& Markup) const { return View.IsValid() && View->SetElementScene(Name, Markup); }
bool FRuinElement::SetCamera(const FVector& Eye, const FVector& Target, float Fov) const { return View.IsValid() && View->SetElementCamera(Name, Eye, Target, Fov); }
bool FRuinElement::SetSceneProperty(const FString& Node, const FString& Property, const FString& Value) const { return View.IsValid() && View->SetSceneProperty(Name, Node, Property, Value); }
bool FRuinElement::PlaceSceneNode(const FString& Node, const FVector& At, const FVector& Axis, float Degrees, const FVector& Scale) const { return View.IsValid() && View->PlaceSceneNode(Name, Node, At, Axis, Degrees, Scale); }
FString FRuinElement::SceneNodeAt(float X, float Y) const { return View.IsValid() ? View->SceneNodeAt(Name, X, Y) : FString(); }

bool URuinViewBase::GetElementRect(const FString& Id, FBox2D& OutRect)
{
	const TArray<float> Rect = DrawnRect(Id);
	if (Rect.Num() != 4)
	{
		return false;
	}
	const FVector2D Corner(Rect[0], Rect[1]);
	OutRect = FBox2D(Corner, Corner + FVector2D(Rect[2], Rect[3]));
	return true;
}

TArray<FRuinShape> URuinViewBase::GetShapes()
{
	const TArray<float> Numbers = ShapeNumbers();
	TArray<FString> Elements;
	ShapeElements().ParseIntoArray(Elements, TEXT("\n"));
	const int32 Each = 21;
	TArray<FRuinShape> Shapes;
	Shapes.Reserve(Numbers.Num() / Each);
	for (int32 I = 0; I + Each <= Numbers.Num(); I += Each)
	{
		const float* N = &Numbers[I];
		FRuinShape& Shape = Shapes.AddDefaulted_GetRef();
		if (Elements.IsValidIndex((int32)N[0]))
		{
			Elements[(int32)N[0]].Split(TEXT("\t"), &Shape.Id, &Shape.Element);
		}
		Shape.Kind = (ERuinShapeKind)(uint8)N[1];
		Shape.Index = I / Each;
		Shape.Key = (int64)((uint64)N[2] << 48 | (uint64)N[3] << 32 | (uint64)N[4] << 16 | (uint64)N[5]);
		Shape.X = FVector2D(N[6], N[7]);
		Shape.Y = FVector2D(N[8], N[9]);
		Shape.At = FVector2D(N[10], N[11]);
		Shape.Color = FLinearColor(N[12], N[13], N[14], N[15]);
		if (N[16] > 0) { Shape.Clip = FBox2D(FVector2D(N[17], N[18]), FVector2D(N[19], N[20])); }
	}
	return Shapes;
}

FRuinOutline URuinViewBase::GetOutline(int32 Shape)
{
	const TArray<float> N = ShapeOutline(Shape);
	FRuinOutline Made;
	if (N.Num() < 2) { return Made; }
	Made.Stroke = N[0];
	Made.bEvenOdd = N[1] > 0;
	for (int32 I = 2; I + 2 <= N.Num();)
	{
		FRuinContour& Contour = Made.Contours.AddDefaulted_GetRef();
		const int32 Points = (int32)N[I];
		Contour.bClosed = N[I + 1] > 0;
		Contour.Points.Reserve(Points);
		I += 2;
		for (int32 P = 0; P < Points && I + 2 <= N.Num(); ++P, I += 2)
		{
			Contour.Points.Add(FVector2D(N[I], N[I + 1]));
		}
	}
	return Made;
}

FRuinSolid URuinViewBase::MakeSolid(const FRuinOutline& Outline, float Bevel)
{
	TArray<RuinContour> Contours;
	TArray<RuinShapePoint> Points;
	for (const FRuinContour& Contour : Outline.Contours)
	{
		Contours.Add({ (uint32)Points.Num(), (uint32)Contour.Points.Num(), Contour.bClosed });
		for (const FVector2D& P : Contour.Points) { Points.Add({ (float)P.X, (float)P.Y }); }
	}
	const RuinShapeOutline Given{ Contours.GetData(), (size_t)Contours.Num(), Points.GetData(), (size_t)Points.Num(), Outline.Stroke, Outline.bEvenOdd };
	RuinSolid Solid{};
	FRuinSolid Made;
	if (ruin_shape_outline_solid(&Given, Bevel, &Solid) != RUIN_OK)
	{
		UE_LOG(LogTemp, Error, TEXT("Ruin: MakeSolid: %s"), UTF8_TO_TCHAR(ruin_last_error().ptr));
		return Made;
	}
	Made.Places.Reserve(Solid.corner_count);
	Made.Normals.Reserve(Solid.corner_count);
	for (const RuinSolidCorner& C : MakeArrayView(Solid.corners, Solid.corner_count))
	{
		Made.Places.Add(FVector(C.place[2], C.place[0], C.place[1]));
		Made.Normals.Add(FVector(C.normal[2], C.normal[0], C.normal[1]));
	}
	Made.Triangles.Reserve(Solid.index_count);
	for (size_t I = 0; I + 2 < Solid.index_count; I += 3)
	{
		// Unreal's front faces go clockwise.
		Made.Triangles.Append({ (int32)Solid.indices[I], (int32)Solid.indices[I + 2], (int32)Solid.indices[I + 1] });
	}
	ruin_solid_free(&Solid);
	return Made;
}

bool URuinViewBase::SetHandler(const FString& Name, FRuinHandler Handler)
{
	const bool bNamed = Handlers.Contains(Name) || NameHandler(Name);
	if (bNamed) { Handlers.Add(Name, MoveTemp(Handler)); }
	return bNamed;
}

void URuinViewBase::RunHandlers()
{
	if (bReloaded)
	{
		bReloaded = false;
		OnReloaded.Broadcast();
	}
	// A handler can do what calls more.
	TArray<TPair<FString, FString>> Now = MoveTemp(Called);
	for (const TPair<FString, FString>& Call : Now)
	{
		TArray<TSharedPtr<FJsonValue>> Args;
		FJsonSerializer::Deserialize(TJsonReaderFactory<>::Create(Call.Value), Args);
		const FRuinHandler Handler = Handlers.FindRef(Call.Key);
		Handler.ExecuteIfBound(Args);
	}
	const TArray<FLine> Lines = MoveTemp(ToSay);
	for (const FLine& Line : Lines)
	{
		OnSpoken.Broadcast(Line.Text, Line.bInterrupts, Line.Language);
	}
}

struct FRuinBinding
{
	explicit FRuinBinding(UObject* InGame) : Reflection(InGame->GetClass()), Game(InGame) {}

	FRuinReflection Reflection;
	TWeakObjectPtr<UObject> Game;
	/** The page's own names, once it's found them, and which page that was. */
	TUniquePtr<ruin::ByName> Names;
	uint64 Page = 0;
	/** The game's texts as they were when the page last asked for its messages. */
	uint32 Texts = 0;
	/** ShowPage's view, which stays until it's closed. */
	TStrongObjectPtr<URuinViewBase> Shown;
	FDelegateHandle Cleanup;
	/** Whose input a menu took, and whether their cursor showed before. */
	TWeakObjectPtr<APlayerController> Player;
	bool bCursor = false;
};

URuinViewBase* URuinViewBase::ShowPage(UObject* Game, const FString& Page, ERuinPage Kind)
{
	UWorld* World = Game ? Game->GetWorld() : nullptr;
	UGameViewportClient* Viewport = World ? World->GetGameViewport() : nullptr;
	if (!Viewport)
	{
		// As on a server, or in the editor with no game running.
		UE_LOG(LogRuin, Warning, TEXT("Ruin: %s has no screen to show %s on"), Game ? *Game->GetName() : TEXT("None"), *Page);
		return nullptr;
	}
	URuinView* View = NewObject<URuinView>(Game);
	if (!View->OpenPage(FPaths::ConvertRelativePathToFull(FPaths::ProjectDir(), Page))) { return nullptr; }
	View->SetDirectSlate(true);
	View->Bind(Game);
	View->Binding->Shown.Reset(View);
	View->Binding->Cleanup = FWorldDelegates::OnWorldCleanup.AddUObject(View, &URuinViewBase::WorldGone);
	View->SetTakes(Kind == ERuinPage::Menu ? ERuinTakes::Everywhere : Kind == ERuinPage::Watch ? ERuinTakes::Nothing : ERuinTakes::Shown);
	View->AddToViewport(Viewport);
	if (APlayerController* Player = Kind == ERuinPage::Menu ? World->GetFirstPlayerController() : nullptr)
	{
		View->Binding->Player = Player;
		View->Binding->bCursor = Player->bShowMouseCursor;
		Player->SetShowMouseCursor(true);
		FInputModeGameAndUI Mode;
		Mode.SetWidgetToFocus(View->TakeWidget());
		Mode.SetHideCursorDuringCapture(false);
		Mode.SetLockMouseToViewportBehavior(EMouseLockMode::DoNotLock);
		Player->SetInputMode(Mode);
	}
	return View;
}

void URuinViewBase::SetTakes(ERuinTakes InTakes)
{
	Takes = InTakes;
	TakesInput((int32)InTakes);
}

void URuinViewBase::Close()
{
	// It may hold the last of the view.
	const TStrongObjectPtr<URuinViewBase> Kept(this);
	Bind(nullptr);
	RemoveFromViewport();
}

void URuinViewBase::WorldGone(UWorld* World, bool bSessionEnded, bool bCleanupResources)
{
	if (Binding && (!Binding->Game.IsValid() || Binding->Game->GetWorld() == World)) { Close(); }
}

void URuinViewBase::Bind(UObject* Game)
{
	check(IsInGameThread());
	if (const TSharedPtr<FRuinBinding> Old = MoveTemp(Binding))
	{
		FWorldDelegates::OnWorldCleanup.Remove(Old->Cleanup);
		// So that no more of what the page called reaches the object, when one of its handlers did this.
		Old->Names.Reset();
		if (APlayerController* Player = Old->Player.Get())
		{
			Player->SetShowMouseCursor(Old->bCursor);
			Player->SetInputMode(FInputModeGameOnly());
		}
		if (!Game) { BoundValues(false); }
	}
	Binding.Reset();
	if (Game) { Binding = MakeShared<FRuinBinding>(Game); }
}

void URuinViewBase::Frame(int32 Width, int32 Height, float Scale, double Time)
{
	FrameBound();
	TickView(Width, Height, Scale, Time);
}

void URuinViewBase::FrameBound()
{
	// A handler of the game's may let go of the view, close it or bind it to something else: this stays until the end.
	const TSharedPtr<FRuinBinding> Now = Binding;
	if (!Now) { return; }
	UObject* Game = Now->Game.Get();
	if (!Game)
	{
		if (Now->Shown.IsValid()) { Close(); }
		else { Bind(nullptr); }
		return;
	}
	if (Now->Names && BoundPage(false) == Now->Page)
	{
		Now->Names->take_events();
		if (Binding != Now || !Now->Game.IsValid()) { return; }
	}
	// Another page may be open since: the first time, once its files changed, or by a handler.
	uint64 Page = BoundPage(!Now->Names);
	if (Page != Now->Page || !Now->Names)
	{
		// It's another page than this object's names are of, if there are any.
		if (Now->Names) { Page = BoundPage(true); }
		Now->Names.Reset();
		Now->Page = Page;
		if (!Page) { return; }
		Now->Names = MakeUnique<ruin::ByName>(Now->Reflection, reinterpret_cast<RuinDocument*>(PageAddress()),
			ruin::Object{ static_cast<const UStruct*>(Game->GetClass()), Game, true },
			[](const std::string& Problem) { UE_LOG(LogRuin, Warning, TEXT("Ruin: %s"), UTF8_TO_TCHAR(Problem.c_str())); },
			&RuinLanguage::Install);
		Now->Texts = RuinLanguage::Revision();
	}
	if (const uint32 Texts = RuinLanguage::Revision(); Texts != Now->Texts)
	{
		Now->Texts = Texts;
		Now->Names->language_changed();
	}
	if (Now->Names->flush()) { BoundValues(true); }
}

uint32 URuinViewBase::TextRevision() { return RuinLanguage::Revision(); }
FString URuinViewBase::Language() { return RuinLanguage::Language(); }
FString URuinViewBase::Word(const FString& Word) { return RuinLanguage::Word(Word); }

static FString JsonText(const TSharedPtr<FJsonValue>& Value)
{
	FString Text;
	FJsonSerializer::Serialize(Value.ToSharedRef(), FString(), TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&Text));
	return Text;
}

bool URuinViewBase::SetNumber(const FString& Name, double Value)
{
	return SetData(Name, FMath::IsFinite(Value) ? FString::SanitizeFloat(Value) : TEXT("null"));
}

bool URuinViewBase::SetText(const FString& Name, const FString& Value)
{
	return SetData(Name, JsonText(MakeShared<FJsonValueString>(Value)));
}

bool URuinViewBase::SetBool(const FString& Name, bool bValue)
{
	return SetData(Name, bValue ? TEXT("true") : TEXT("false"));
}

bool URuinViewBase::SetNumbers(const FString& Name, TConstArrayView<double> Values)
{
	TArray<TSharedPtr<FJsonValue>> All;
	for (const double Value : Values) { All.Add(MakeShared<FJsonValueNumber>(Value)); }
	return SetData(Name, JsonText(MakeShared<FJsonValueArray>(All)));
}

static TSharedPtr<FJsonValue> StructValue(const UStruct* Type, const void* Value)
{
	const TSharedRef<FJsonObject> Fields = MakeShared<FJsonObject>();
	FJsonObjectConverter::UStructToJsonObject(Type, Value, Fields);
	return MakeShared<FJsonValueObject>(Fields);
}

bool URuinViewBase::SetStructs(const FString& Name, const UStruct* Type, TConstArrayView<const void*> Rows)
{
	TArray<TSharedPtr<FJsonValue>> Values;
	for (const void* Row : Rows) { Values.Add(StructValue(Type, Row)); }
	return SetData(Name, JsonText(MakeShared<FJsonValueArray>(Values)));
}

bool URuinViewBase::SetStruct(const FString& Name, const UStruct* Type, const void* Value)
{
	return SetData(Name, JsonText(StructValue(Type, Value)));
}

/**
 * What Unreal's input plugin calls the gamepad in use, such as "DualSense" or "XboxOne": the page shows its buttons. Empty
 * when what was used last isn't one, as when a game or a test presses the buttons itself: the page keeps the one it knows.
 */
static FString DeviceInUse()
{
	const UInputDeviceSubsystem* Devices = UInputDeviceSubsystem::Get();
	if (!Devices) { return FString(); }
	const FHardwareDeviceIdentifier Id = Devices->GetMostRecentlyUsedHardwareDevice(FPlatformMisc::GetPlatformUserForUserIndex(0));
	if (Id.PrimaryDeviceType != EHardwareDevicePrimaryType::Gamepad) { return FString(); }
	return Id.InputClassName.ToString() + TEXT(" ") + Id.HardwareDeviceIdentifier.ToString();
}

/** A gamepad button's number in the W3C standard gamepad's order, or INDEX_NONE. */
static int32 PadButton(const FKey& Key)
{
	static const FKey Buttons[] = {
		EKeys::Gamepad_FaceButton_Bottom, EKeys::Gamepad_FaceButton_Right, EKeys::Gamepad_FaceButton_Left, EKeys::Gamepad_FaceButton_Top,
		EKeys::Gamepad_LeftShoulder, EKeys::Gamepad_RightShoulder, EKeys::Gamepad_LeftTrigger, EKeys::Gamepad_RightTrigger,
		EKeys::Gamepad_Special_Left, EKeys::Gamepad_Special_Right, EKeys::Gamepad_LeftThumbstick, EKeys::Gamepad_RightThumbstick,
		EKeys::Gamepad_DPad_Up, EKeys::Gamepad_DPad_Down, EKeys::Gamepad_DPad_Left, EKeys::Gamepad_DPad_Right,
	};
	return MakeArrayView(Buttons).Find(Key);
}

bool URuinViewBase::KeyOrPadInput(const FKey& Key, const FString& Character, ERuinPress Press, int32 Mods)
{
	const bool bDown = Press != ERuinPress::Up, bRepeat = Press == ERuinPress::Held;
	if (!Key.IsGamepadKey())
	{
		return KeyInput(Key.GetFName().ToString(), Character, bDown, bRepeat, Mods);
	}
	if (bDown && !bRepeat) { PadDevice(DeviceInUse()); }
	const int32 Button = PadButton(Key);
	// Ruin repeats a held direction itself.
	return Button != INDEX_NONE && (bRepeat || PadInput(Button, bDown));
}

bool URuinViewBase::AccessKey(const FKey& Key, int32 Mods)
{
	const int32 Button = Key.IsGamepadKey() ? PadButton(Key) : INDEX_NONE;
	return Key.IsGamepadKey() == (Button != INDEX_NONE) && AccessKeyInput(Key.GetFName().ToString(), Button, Mods);
}

bool URuinViewBase::StickInput(const FKey& Key, float Value)
{
	// Not for a stick that only drifts.
	if (FMath::Abs(Value) >= 0.5f) { PadDevice(DeviceInUse()); }
	// Unreal's sticks go up, Ruin's go down as pages do.
	return Key == EKeys::Gamepad_LeftX ? AxisInput(0, Value)
		: Key == EKeys::Gamepad_LeftY ? AxisInput(1, -Value)
		: Key == EKeys::Gamepad_RightX ? AxisInput(2, Value)
		: Key == EKeys::Gamepad_RightY ? AxisInput(3, -Value)
		: false;
}

void URuinViewBase::UseGamepad(const FString& Device)
{
	PadDevice(Device.IsEmpty() ? DeviceInUse() : Device);
}

TSharedRef<SWidget> URuinViewBase::TakeWidget()
{
	if (!Widget.IsValid())
	{
		Widget = SNew(SRuinView, this);
	}
	return Widget.ToSharedRef();
}

void URuinViewBase::AddToViewport(UGameViewportClient* Viewport, int32 ZOrder)
{
	if (!Viewport)
	{
		return;
	}
	RemoveFromViewport();
	Viewport->AddViewportWidgetContent(TakeWidget(), ZOrder);
	ShownIn = Viewport;
	RuinPages::Hear(Viewport);
}

void URuinViewBase::RemoveFromViewport()
{
	// A page that's gone holds nothing down. One that's being destroyed no longer tells the game anything.
	if (!HasAnyFlags(RF_BeginDestroyed))
	{
		SendTouchPad(0, FVector2D::ZeroVector, FVector2D::ZeroVector);
	}
	if (UGameViewportClient* Viewport = ShownIn.Get(); Viewport && Widget.IsValid())
	{
		Viewport->RemoveViewportWidgetContent(Widget.ToSharedRef());
	}
	ShownIn.Reset();
}

UTextureRenderTarget2D* URuinViewBase::GetTarget(int32 Slot) const
{
	return RenderTargets.FindRef(Slot);
}

void URuinViewBase::BeginDestroy()
{
	Binding.Reset();
	RemoveFromViewport();
	Widget.Reset();
	TArray<int32> Slots;
	Renderers.GetKeys(Slots);
	for (int32 Slot : Slots)
	{
		ReleaseSlot(Slot);
	}
	Pending.Reset();
	CanvasRenderers.Reset();
	Super::BeginDestroy();
}
