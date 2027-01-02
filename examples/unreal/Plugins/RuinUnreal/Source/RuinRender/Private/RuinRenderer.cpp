#include "RuinRenderer.h"

#include "CommonRenderResources.h"
#include "GlobalShader.h"
#include "PipelineStateCache.h"
#include "RenderGraphBuilder.h"
#include "RenderGraphUtils.h"
#include "RHIStaticStates.h"

#include "RuinShaders.h"
#include "RuinEffects.h"
#include "RuinViews.h"

void FRuinFrame::AddBufferWrite(uint32 Buffer, uint64 Offset, TConstArrayView<uint8> Data)
{
	if (Data.Num() == 0 || Buffer >= ERuinBuffer::Count)
	{
		return;
	}
	const uint32 At = Bytes.Num();
	Bytes.Append(Data.GetData(), Data.Num());
	Bytes.SetNumZeroed(Align(Bytes.Num(), 16));
	BufferWrites.Add({ Buffer, Offset, (uint32)Data.Num(), At });
}

void FRuinFrame::AddTexelWrite(bool bImage, uint32 Layer, uint32 X, uint32 Y, uint32 Width, uint32 Height, TConstArrayView<uint8> Pixels)
{
	const uint64 Expected = uint64(Width) * Height * (bImage ? 4 : 1);
	if (Width == 0 || Height == 0 || uint64(Pixels.Num()) < Expected)
	{
		return;
	}
	const uint32 At = Bytes.Num();
	Bytes.Append(Pixels.GetData(), (int32)Expected);
	Bytes.SetNumZeroed(Align(Bytes.Num(), 16));
	TexelWrites.Add({ bImage, Layer, X, Y, Width, Height, At });
}

void FRuinFrame::AddPictureWrite(uint32 Id, FIntPoint Extent, EPixelFormat Format, uint64 Key, TConstArrayView<uint8> Pixels)
{
	const uint64 Expected = GPixelFormats[Format].Get2DImageSizeInBytes(Extent.X, Extent.Y);
	if (Extent.X <= 0 || Extent.Y <= 0 || (Key == 0 && uint64(Pixels.Num()) < Expected))
	{
		return;
	}
	const uint32 Taken = Key == 0 ? (uint32)Expected : 0;
	const uint32 At = Bytes.Num();
	Bytes.Append(Pixels.GetData(), (int32)Taken);
	Bytes.SetNumZeroed(Align(Bytes.Num(), 16));
	PictureWrites.Add({ Id, Extent, Format, Key, Taken, At });
}

void FRuinViewFrame::AddWrite(uint32 Buffer, uint32 BufferSize, bool bIndex, uint32 Offset, TConstArrayView<uint8> Data)
{
	const uint32 Size = (uint32)Data.Num();
	if (Size == 0 || (Size | Offset | BufferSize) % 4 != 0 || uint64(Offset) + Size > BufferSize) { return; }
	const uint32 At = Bytes.Num();
	Bytes.Append(Data.GetData(), Data.Num());
	Writes.Add({ Buffer, BufferSize, bIndex, Offset, Size, At });
}

uint64 FRuinFrame::UploadBytes() const
{
	uint64 Total = Views.Bytes.Num();
	for (const FBufferWrite& W : BufferWrites)
	{
		Total += W.Size;
	}
	for (const FTexelWrite& W : TexelWrites)
	{
		Total += uint64(W.Width) * W.Height * (W.bImage ? 4 : 1);
	}
	for (const FPictureWrite& W : PictureWrites)
	{
		Total += W.Size;
	}
	return Total;
}

namespace
{
	/** A pass as FRuinFrame::Passes holds it. */
	struct FRuinPass
	{
		bool bComposited = false;
		/** Drawn at a backdrop item, not with the other passes of its target. */
		bool bLate = false;
		uint32 Target = 0;
		FIntRect Rect;
		const uint32* Items = nullptr;
		uint32 ItemCount = 0;
	};

	/** A backdrop item's copy and late passes (RenderCore::backdrop_copy). */
	struct FRuinBackdrop
	{
		bool bCopies = false;
		FUintVector4 Source;
		uint32 CopyPass = RuinItem::NoPass;
		FUintVector2 Dest;
		uint32 FirstLate = 0;
		uint32 EndLate = 0;
		/** The transform its pixels are found in the view through, for a page in the scene. */
		uint32 Through = RuinItem::NoPass;
	};

	/** The passes of Data and the backdrops they name, or none when it doesn't parse (a frame cut short draws nothing rather than garbage). */
	bool ReadPasses(const TArray<uint32>& Data, TArray<FRuinPass>& Passes, TArray<FRuinBackdrop>& Backdrops, TArray<FRuinEffect>& Effects, TArray<FRuinCanvasPlace>& Canvases)
	{
		if (Data.Num() == 0)
		{
			return false;
		}
		const uint32 Count = Data[0];
		int32 At = 1;
		for (uint32 P = 0; P < Count; ++P)
		{
			if (At + 7 > Data.Num())
			{
				return false;
			}
			FRuinPass Pass;
			Pass.bComposited = (Data[At] & 1) != 0;
			Pass.bLate = (Data[At] & 2) != 0;
			Pass.Target = Data[At + 1];
			const int32 X = (int32)Data[At + 2];
			const int32 Y = (int32)Data[At + 3];
			Pass.Rect = FIntRect(X, Y, X + (int32)Data[At + 4], Y + (int32)Data[At + 5]);
			Pass.ItemCount = Data[At + 6];
			At += 7;
			if (Pass.ItemCount > uint32((Data.Num() - At) / 4))
			{
				return false;
			}
			Pass.Items = Data.GetData() + At;
			At += Pass.ItemCount * 4;
			Passes.Add(Pass);
		}
		if (At >= Data.Num() || Data[At] > uint32((Data.Num() - At - 1) / 11))
		{
			return false;
		}
		const uint32 BackdropCount = Data[At++];
		for (uint32 B = 0; B < BackdropCount; ++B, At += 11)
		{
			const uint32* E = Data.GetData() + At;
			FRuinBackdrop Backdrop;
			Backdrop.bCopies = E[0] != 0;
			Backdrop.Source = FUintVector4(E[1], E[2], E[3], E[4]);
			Backdrop.CopyPass = E[5];
			Backdrop.Dest = FUintVector2(E[6], E[7]);
			Backdrop.FirstLate = E[8];
			Backdrop.EndLate = E[9];
			Backdrop.Through = E[10];
			Backdrops.Add(Backdrop);
		}
		if (At >= Data.Num() || Data[At] > uint32((Data.Num() - At - 1) / 7))
		{
			return false;
		}
		const uint32 EffectCount = Data[At++];
		for (uint32 E = 0; E < EffectCount; ++E, At += 7)
		{
			const uint32* D = Data.GetData() + At;
			if (D[1] < D[0] || uint64(D[3]) + D[5] > MAX_int32 || uint64(D[4]) + D[6] > MAX_int32)
			{
				return false;
			}
			Effects.Add({ D[0], D[1] - D[0], D[2], FIntRect(D[3], D[4], D[3] + D[5], D[4] + D[6]) });
		}
		if (At >= Data.Num() || Data[At] > uint32((Data.Num() - At - 1) / 18))
		{
			return false;
		}
		const uint32 CanvasCount = Data[At++];
		for (uint32 C = 0; C < CanvasCount; ++C, At += 18)
		{
			const uint32* D = Data.GetData() + At;
			float Values[10];
			FMemory::Memcpy(Values, D + 4, sizeof(Values));
			for (float Value : Values)
			{
				if (!FMath::IsFinite(Value)) { return false; }
			}
			if (D[2] > MAX_int32 || D[3] > MAX_int32 || uint64(D[14]) + D[16] > D[2] || uint64(D[15]) + D[17] > D[3])
			{
				return false;
			}
			FRuinCanvasPlace Place;
			Place.Node = uint64(D[0]) | (uint64(D[1]) << 32);
			Place.TargetSize = FIntPoint(D[2], D[3]);
			Place.Origin = FVector2f(Values[0], Values[1]);
			Place.Rect = FVector4f(Values[2], Values[3], Values[4], Values[5]);
			Place.Radii = FVector4f(Values[6], Values[7], Values[8], Values[9]);
			Place.Scissor = FIntRect(D[14], D[15], D[14] + D[16], D[15] + D[17]);
			Canvases.Add(Place);
		}
		return At == Data.Num();
	}

	/** One paint draw: instances First to First + Count, with a pass's globals and scissor and an item's textures. */
	struct FRuinDraw
	{
		uint32 First;
		uint32 Count;
		uint32 GlobalsOffset;
		FIntRect Scissor;
		FRDGTextureRef Layer;
		FRDGTextureRef Mask;
		/** A picture's texture, and the mip level read. The draw keeps it until the graph is done with it. */
		FTextureRHIRef Picture;
		uint32 PictureLevel = 0;
		/** The part of the shader that draws it (FRuinPartDim). */
		uint32 Part = 0;
		/** The texture a 3D view was drawn into, in place of a picture's. */
		FRDGTextureRef View = nullptr;
	};

	/** The mip level of the game's Texture that's Extent big: none while it isn't streamed in, or before it's made. */
	TOptional<uint32> LevelOf(const FRHITexture* Texture, FIntPoint Extent)
	{
		if (!Texture || Texture->GetDesc().Dimension != ETextureDimension::Texture2D) { return {}; }
		for (uint32 Level = 0; Level < Texture->GetNumMips(); ++Level)
		{
			const FIntVector Size = Texture->GetMipDimensions(uint8(Level));
			if (Size.X == Extent.X && Size.Y == Extent.Y) { return Level; }
		}
		return {};
	}
}

BEGIN_SHADER_PARAMETER_STRUCT(FRuinCopyParameters, )
	RDG_BUFFER_ACCESS(Upload, ERHIAccess::CopySrc)
	RDG_BUFFER_ACCESS_ARRAY(Buffers)
END_SHADER_PARAMETER_STRUCT()

BEGIN_SHADER_PARAMETER_STRUCT(FRuinTexelParameters, )
	RDG_TEXTURE_ACCESS(Texture, ERHIAccess::CopyDest)
END_SHADER_PARAMETER_STRUCT()

BEGIN_SHADER_PARAMETER_STRUCT(FRuinSliceParameters, )
	RDG_TEXTURE_ACCESS(From, ERHIAccess::CopySrc)
	RDG_TEXTURE_ACCESS(Atlas, ERHIAccess::CopyDest)
END_SHADER_PARAMETER_STRUCT()

BEGIN_SHADER_PARAMETER_STRUCT(FRuinDrawParameters, )
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Instances)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Colors)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Colds)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Clips)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Stops)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Xforms)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Globals)
	SHADER_PARAMETER_RDG_TEXTURE(Texture2DArray, Atlas)
	SHADER_PARAMETER_RDG_TEXTURE(Texture2D, Images)
	SHADER_PARAMETER_RDG_TEXTURE(Texture2D, Empty)
	RDG_TEXTURE_ACCESS_ARRAY(Layers)
	RENDER_TARGET_BINDING_SLOTS()
END_SHADER_PARAMETER_STRUCT()

/** What the shaders of a raster pass bind, as the graph has it when the pass runs, but for the textures each draw has its own of. */
static FRuinPaintParameters BoundParameters(const FRuinDrawParameters& Parameters, const FRuinWorldView* In, FVector2f Page)
{
	FRuinPaintParameters Shader;
	Shader.RuinInstances = Parameters.Instances->GetRHI();
	Shader.RuinColors = Parameters.Colors->GetRHI();
	Shader.RuinColds = Parameters.Colds->GetRHI();
	Shader.RuinClips = Parameters.Clips->GetRHI();
	Shader.RuinStops = Parameters.Stops->GetRHI();
	Shader.RuinXforms = Parameters.Xforms->GetRHI();
	Shader.RuinGlobals = Parameters.Globals->GetRHI();
	Shader.RuinAtlas = Parameters.Atlas->GetRHI();
	Shader.RuinImages = Parameters.Images->GetRHI();
	if (In)
	{
		// Unreal's matrices take rows: a clip coordinate is a column.
		const FMatrix44f& M = In->PanelToClip;
		const auto Column = [&M](int32 C) { return FVector4f(M.M[0][C], M.M[1][C], M.M[2][C], M.M[3][C]); };
		const FVector4f Rows[RuinWorldRows] = {
			Column(0), Column(1), Column(3),
			FVector4f(In->Eye, In->Radius),
			// WORLD_PERSPECTIVE in ruin::paint, in the page's pixels.
			FVector4f(In->Ray, 10000 / In->Css),
			FVector4f(In->RayX, 1), // cm
			FVector4f(In->RayY, In->Css),
			FVector4f(Page.X, Page.Y, In->View.Width(), In->View.Height()),
			// What makes a depth in cm of the scene's, seen in perspective.
			FVector4f(In->View.Min.X, In->View.Min.Y, In->DepthDecode.Z, -In->DepthDecode.W),
			In->DepthMap, In->Glow, In->Wear, In->Mark, In->MarkColor,
		};
		for (int32 Row = 0; Row < RuinWorldRows; ++Row) { Shader.RuinWorldPanel[Row] = Rows[Row]; }
		Shader.RuinWorldDepth = In->Depth->GetRHI();
		Shader.RuinWorldDepthSampler = TStaticSamplerState<SF_Point, AM_Clamp, AM_Clamp>::GetRHI();
	}
	return Shader;
}

void FRuinRenderer::Upload(FRDGBuilder& GraphBuilder, FRuinFrame&& Frame)
{
	// Keep only replay metadata. The graph owns upload bytes until its copy passes execute.
	FRuinFrame Next;
	Next.Size = Frame.Size;
	for (uint32 B = 0; B < ERuinBuffer::Count; ++B) { Next.Capacities[B] = Frame.Capacities[B]; }
	Next.AtlasSize = Frame.AtlasSize;
	Next.AtlasLayers = Frame.AtlasLayers;
	Next.ImageAtlasSize = Frame.ImageAtlasSize;
	Next.Targets = Frame.Targets;
	Next.Passes = Frame.Passes;
	Next.CanvasRenderer = Frame.CanvasRenderer;
	Next.GameTextures = Frame.GameTextures;
	Current = MoveTemp(Next);
	Render(GraphBuilder, MoveTemp(Frame), nullptr);
}

void FRuinRenderer::Draw(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, const FRuinSurface& Surface)
{
	if (Current.IsSet()) { Render(GraphBuilder, FRuinFrame(Current.GetValue()), Target, Surface); }
}

void FRuinRenderer::Render(FRDGBuilder& GraphBuilder, FRuinFrame&& InFrame, FRDGTextureRef Target, const FRuinSurface& Surface)
{
	RDG_EVENT_SCOPE(GraphBuilder, "Ruin");
	// The graph owns the frame: its passes run when the graph executes, maybe after this returns.
	const FRuinFrame* Frame = GraphBuilder.AllocObject<FRuinFrame>(MoveTemp(InFrame));

	// Step 1: buffers big enough. Ruin writes a grown buffer whole again, so a new one starts empty.
	FRDGBufferRef Buffer[ERuinBuffer::Count];
	for (uint32 B = 0; B < ERuinBuffer::Count; ++B)
	{
		const uint64 Need = Align(FMath::Max<uint64>(Frame->Capacities[B], 256), 16);
		if (!Buffers[B] || Need > BufferSizes[B])
		{
			Buffer[B] = GraphBuilder.CreateBuffer(FRDGBufferDesc::CreateByteAddressDesc((uint32)Need), TEXT("Ruin.Buffer"));
			AddClearUAVPass(GraphBuilder, GraphBuilder.CreateUAV(Buffer[B]), 0u);
			Buffers[B] = GraphBuilder.ConvertToExternalBuffer(Buffer[B]);
			BufferSizes[B] = Need;
		}
		else
		{
			Buffer[B] = GraphBuilder.RegisterExternalBuffer(Buffers[B]);
		}
	}

	// The atlases: a new one starts empty, and the core sends everything in it again.
	auto Persistent = [&GraphBuilder](TRefCountPtr<IPooledRenderTarget>& Pooled, uint32 Side, EPixelFormat Format, const TCHAR* Name)
	{
		Side = FMath::Max(Side, 1u);
		if (Pooled.IsValid() && Pooled->GetDesc().Extent == FIntPoint(Side, Side))
		{
			return GraphBuilder.RegisterExternalTexture(Pooled);
		}
		const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(FIntPoint(Side, Side), Format, FClearValueBinding::Transparent,
			TexCreate_ShaderResource | TexCreate_RenderTargetable);
		FRDGTextureRef Made = GraphBuilder.CreateTexture(Desc, Name);
		AddClearRenderTargetPass(GraphBuilder, Made, FLinearColor::Transparent);
		Pooled = GraphBuilder.ConvertToExternalTexture(Made);
		return Made;
	};
	bool bImageWrites = false;
	for (const FRuinFrame::FTexelWrite& W : Frame->TexelWrites)
	{
		bImageWrites |= W.bImage;
	}
	// The mask atlas is an array. One with more layers keeps what's in the others: the core sends only new masks.
	auto Masks = [&]() -> FRDGTextureRef
	{
		const FIntPoint Side((int32)Frame->AtlasSize, (int32)Frame->AtlasSize);
		const uint16 Layers = (uint16)Frame->AtlasLayers;
		const bool bSame = Atlas.IsValid() && Atlas->GetDesc().Extent == Side;
		const uint16 Had = bSame ? Atlas->GetDesc().ArraySize : 0;
		if (Had == Layers) { return GraphBuilder.RegisterExternalTexture(Atlas); }
		const FRDGTextureDesc Desc = FRDGTextureDesc::Create2DArray(Side, PF_G8, FClearValueBinding::Transparent,
			TexCreate_ShaderResource | TexCreate_RenderTargetable | TexCreate_TargetArraySlicesIndependently, Layers);
		FRDGTextureRef Made = GraphBuilder.CreateTexture(Desc, TEXT("Ruin.Atlas"));
		const uint16 Kept = Had < Layers ? Had : 0;
		if (Kept > 0)
		{
			FRHICopyTextureInfo Copy;
			Copy.NumSlices = Kept;
			AddCopyTexturePass(GraphBuilder, GraphBuilder.RegisterExternalTexture(Atlas), Made, Copy);
		}
		for (uint16 Layer = Kept; Layer < Layers; ++Layer)
		{
			FRDGTextureClearInfo Clear;
			Clear.ClearColor = FLinearColor::Transparent;
			Clear.FirstSliceIndex = Layer;
			AddClearRenderTargetPass(GraphBuilder, Made, Clear);
		}
		Atlas = GraphBuilder.ConvertToExternalTexture(Made);
		return Made;
	};
	FRDGTextureRef AtlasTexture = Masks();
	// The image atlas is 1 by 1 until there's an image in it.
	const uint32 ImageSide = (bImageWrites || Images.IsValid()) ? Frame->ImageAtlasSize : 1;
	FRDGTextureRef ImageTexture = (Images.IsValid() && !bImageWrites)
		? GraphBuilder.RegisterExternalTexture(Images)
		: Persistent(Images, ImageSide, PF_R8G8B8A8, TEXT("Ruin.Images"));
	FRDGTextureRef EmptyTexture = Persistent(Empty, 1, PF_R8G8B8A8, TEXT("Ruin.Empty"));

	// Step 2: the writes, in order. The game thread merged overlapping buffer writes, so the copies can't race.
	auto Texels = [&](FRDGTextureRef Dest, bool bImage, uint32 Layer, FIntPoint Origin)
	{
		FRuinTexelParameters* Parameters = GraphBuilder.AllocParameters<FRuinTexelParameters>();
		Parameters->Texture = Dest;
		GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.Texels"), Parameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull,
			[Parameters, Frame, bImage, Layer, Origin](FRHICommandList& RHICmdList)
			{
				for (const FRuinFrame::FTexelWrite& W : Frame->TexelWrites)
				{
					if (W.bImage != bImage || W.Layer != Layer) { continue; }
					const FUpdateTextureRegion2D Region(W.X - Origin.X, W.Y - Origin.Y, 0, 0, W.Width, W.Height);
					RHICmdList.UpdateTexture2D(Parameters->Texture->GetRHI(), 0, Region, W.Width * (bImage ? 4 : 1), Frame->Bytes.GetData() + W.At);
				}
			});
	};
	if (bImageWrites) { Texels(ImageTexture, true, 0, FIntPoint::ZeroValue); }
	// The RHI updates a texture's first slice only, so a layer's masks go to a texture that covers them, then across.
	for (uint32 Layer = 0; Layer < Frame->AtlasLayers; ++Layer)
	{
		FIntPoint Min(MAX_int32, MAX_int32), Max(0, 0);
		for (const FRuinFrame::FTexelWrite& W : Frame->TexelWrites)
		{
			if (W.bImage || W.Layer != Layer) { continue; }
			Min = Min.ComponentMin(FIntPoint((int32)W.X, (int32)W.Y));
			Max = Max.ComponentMax(FIntPoint((int32)(W.X + W.Width), (int32)(W.Y + W.Height)));
		}
		if (Max.X == 0) { continue; }
		FRDGTextureRef From = GraphBuilder.CreateTexture(
			FRDGTextureDesc::Create2D(Max - Min, PF_G8, FClearValueBinding::None, TexCreate_ShaderResource), TEXT("Ruin.Masks"));
		Texels(From, false, Layer, Min);
		FRuinSliceParameters* Parameters = GraphBuilder.AllocParameters<FRuinSliceParameters>();
		Parameters->From = From;
		Parameters->Atlas = AtlasTexture;
		GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.Masks"), Parameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull,
			[Parameters, Frame, Layer, Min](FRHICommandList& RHICmdList)
			{
				for (const FRuinFrame::FTexelWrite& W : Frame->TexelWrites)
				{
					if (W.bImage || W.Layer != Layer) { continue; }
					FRHICopyTextureInfo Copy;
					Copy.Size = FIntVector((int32)W.Width, (int32)W.Height, 1);
					Copy.SourcePosition = FIntVector((int32)W.X - Min.X, (int32)W.Y - Min.Y, 0);
					Copy.DestPosition = FIntVector((int32)W.X, (int32)W.Y, 0);
					Copy.DestSliceIndex = Layer;
					RHICmdList.CopyTexture(Parameters->From->GetRHI(), Parameters->Atlas->GetRHI(), Copy);
				}
			});
	}
	if (Frame->BufferWrites.Num() > 0)
	{
		FRDGBufferRef Upload = CreateUploadBuffer(GraphBuilder, TEXT("Ruin.Upload"), sizeof(uint32), Frame->Bytes.Num() / sizeof(uint32),
			Frame->Bytes.GetData(), Frame->Bytes.Num(), ERDGInitialDataFlags::NoCopy);
		FRuinCopyParameters* Parameters = GraphBuilder.AllocParameters<FRuinCopyParameters>();
		Parameters->Upload = Upload;
		bool bWritten[ERuinBuffer::Count] = {};
		for (const FRuinFrame::FBufferWrite& W : Frame->BufferWrites)
		{
			bWritten[W.Buffer] = true;
		}
		TStaticArray<FRDGBufferRef, ERuinBuffer::Count> Dests;
		for (uint32 B = 0; B < ERuinBuffer::Count; ++B)
		{
			Dests[B] = Buffer[B];
			if (bWritten[B])
			{
				Parameters->Buffers.Emplace(Buffer[B], ERHIAccess::CopyDest);
			}
		}
		GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.Copy"), Parameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull,
			[Parameters, Frame, Dests](FRHICommandList& RHICmdList)
			{
				FRHIBuffer* Source = Parameters->Upload->GetRHI();
				for (const FRuinFrame::FBufferWrite& W : Frame->BufferWrites)
				{
					RHICmdList.CopyBufferRegion(Dests[W.Buffer]->GetRHI(), W.Offset, Source, W.At, W.Size);
				}
			});
	}

	// Pictures' own textures: those let go of, then the new ones, which nothing in the graph has used yet.
	for (const uint32 Id : Frame->PictureDrops) { Pictures.Remove(Id); }
	for (const FRuinFrame::FPictureWrite& W : Frame->PictureWrites)
	{
		FPicture& Picture = Pictures.FindOrAdd(W.Id);
		Picture = { nullptr, nullptr, W.Key, W.Extent };
		if (W.Key != 0) { continue; }
		const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("Ruin.Picture"), W.Extent, W.Format)
			.SetFlags(ETextureCreateFlags::ShaderResource)
			.SetInitialState(ERHIAccess::SRVMask)
			.SetInitActionInitializer();
		FRHITextureInitializer Initializer = GraphBuilder.RHICmdList.CreateTextureInitializer(Desc);
		const FRHITextureSubresourceInitializer Into = Initializer.GetTexture2DSubresource(0);
		const uint32 Rows = GPixelFormats[W.Format].GetBlockCountForHeight(W.Extent.Y);
		const uint32 Pitch = W.Size / Rows;
		for (uint32 Row = 0; Row < Rows; ++Row)
		{
			FMemory::Memcpy(static_cast<uint8*>(Into.Data) + Row * Into.Stride, Frame->Bytes.GetData() + W.At + Row * Pitch, Pitch);
		}
		Picture.Texture = Initializer.Finalize();
	}

	// The 3D views that changed, each into the texture its picture has: with the writes, so that they're drawn whether or not
	// the page is this frame.
	AddRuinViewCopies(GraphBuilder, Frame->Views, ViewBuffers);
	for (FRuinViewPass& View : ReadRuinViews(Frame->Views))
	{
		FPicture& Picture = Pictures.FindOrAdd(View.Picture);
		FRDGTextureRef Into = nullptr;
		if (Picture.View.IsValid() && Picture.Extent == View.Extent) { Into = GraphBuilder.RegisterExternalTexture(Picture.View); }
		// Another size needs another texture, and so does another way of drawing into it, when a view's samples change.
		if (!Into || !EnumHasAnyFlags(Into->Desc.Flags, View.TargetFlag()))
		{
			Into = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(View.Extent, PF_R8G8B8A8, FClearValueBinding::Transparent,
				TexCreate_ShaderResource | View.TargetFlag()), TEXT("Ruin.View"));
			Picture = { nullptr, GraphBuilder.ConvertToExternalTexture(Into), 0, View.Extent };
		}
		AddRuinViewPass(GraphBuilder, Frame->Views, ViewBuffers, MoveTemp(View), Into);
		++DrawnViews;
	}

	if (!Target) { return; }
	bSurfaceDrawn |= !Surface.bClear;
	bTextureDrawn |= Surface.bClear;
	const FIntRect TargetBounds(FIntPoint::ZeroValue, Target->Desc.Extent);
	FIntRect RootClip = Surface.Clip.Get(TargetBounds);
	RootClip.Clip(TargetBounds);
	FIntRect PageBounds(Surface.Origin, Surface.Origin + Frame->Size);
	RootClip.Clip(PageBounds);
	const FRuinWorldView* World = Surface.World ? GraphBuilder.AllocObject<FRuinWorldView>(*Surface.World) : nullptr;
	if (World) { RootClip = World->View; }
	auto SurfaceOrigin = [&](FRDGTextureRef Into) -> FVector2f
	{
		return Into == Target ? FVector2f(Surface.Origin) : FVector2f::ZeroVector;
	};
	auto SurfaceTransform = [&](FRDGTextureRef Into) -> FVector4f
	{
		if (Into != Target) { return FVector4f(1, 1, 0, 0); }
		const FVector2f Scale = FVector2f(Frame->Size) / FVector2f(Target->Desc.Extent);
		const FVector2f At = FVector2f(Surface.Origin) / FVector2f(Target->Desc.Extent);
		return FVector4f(Scale.X, Scale.Y, 2 * At.X + Scale.X - 1, 1 - 2 * At.Y - Scale.Y);
	};
	auto PlaceScissor = [&](FIntRect Rect, bool bRoot)
	{
		if (bRoot) { Rect += Surface.Origin; Rect.Clip(RootClip); }
		return Rect;
	};

	// Step 3: a texture for each layer target, of its size, cleared to transparent when its pass begins.
	TArray<FRuinPass> Passes;
	TArray<FRuinBackdrop> Backdrops;
	TArray<FRuinEffect> Effects;
	TArray<FRuinCanvasPlace> Canvases;
	if (!ReadPasses(Frame->Passes, Passes, Backdrops, Effects, Canvases))
	{
		Passes.Reset();
		Backdrops.Reset();
		Effects.Reset();
		Canvases.Reset();
	}
	TArray<FRDGTextureRef> Layers;
	for (const FIntPoint& Size : Frame->Targets)
	{
		const FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(FIntPoint(FMath::Max(Size.X, 1), FMath::Max(Size.Y, 1)), PF_R8G8B8A8,
			FClearValueBinding::Transparent, TexCreate_ShaderResource | TexCreate_RenderTargetable);
		Layers.Add(GraphBuilder.CreateTexture(Desc, TEXT("Ruin.Layer")));
	}
	// The texture pass P draws into, if it has one.
	auto PassTexture = [&Passes, &Layers](uint32 P) -> FRDGTextureRef
	{
		if (P == RuinItem::NoPass || P >= (uint32)Passes.Num())
		{
			return nullptr;
		}
		const FRuinPass& Pass = Passes[P];
		if (!Pass.bComposited || Pass.Target == 0 || Pass.Target > (uint32)Layers.Num())
		{
			return nullptr;
		}
		return Layers[Pass.Target - 1];
	};
	// Targets that late passes draw into are drawn at their backdrops, not with the others.
	TBitArray<> LateTarget(false, Layers.Num() + 1);
	for (const FRuinPass& Pass : Passes)
	{
		if (Pass.bLate && Pass.Target > 0 && Pass.Target <= (uint32)Layers.Num())
		{
			LateTarget[Pass.Target] = true;
		}
	}

	// The frame's own target starts transparent: the page's canvas color, when it has one, is pass 0's first
	// instance. A host that wants the page over its own drawing would load it instead.
	if (Surface.bClear) { AddClearRenderTargetPass(GraphBuilder, Target, FLinearColor::Transparent); }

	const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
	TShaderMapRef<FRuinPaintVS> VertexShader(ShaderMap, FRuinPaintVS::FPermutationDomain());
	TShaderMapRef<FRuinPaintPS> PixelShader(ShaderMap, FRuinPaintPS::FPermutationDomain());
	FRuinPaintVS::FPermutationDomain InWorld;
	InWorld.Set<FRuinWorldDim>(true);

	// The draws of one raster pass into one texture, and the layer textures they read.
	struct FSegment
	{
		FRDGTextureRef Into = nullptr;
		TArray<FRuinDraw>* Draws = nullptr;
		TArray<FRDGTextureRef, TInlineAllocator<8>> Read;
	};
	auto Begin = [&GraphBuilder](FRDGTextureRef Into)
	{
		FSegment Segment;
		Segment.Into = Into;
		Segment.Draws = GraphBuilder.AllocObject<TArray<FRuinDraw>>();
		return Segment;
	};
	// Adds an instances, layer or masked item to Segment; false for any other kind.
	auto AddItem = [&PassTexture, &GraphBuilder, this, Frame, World, Target](FSegment& Segment, const uint32* Item, uint32 GlobalsOffset, const FIntRect& Scissor)
	{
		auto Reads = [&Segment](FRDGTextureRef Source)
		{
			if (!Source || Source == Segment.Into)
			{
				return false;
			}
			Segment.Read.AddUnique(Source);
			return true;
		};
		const bool bInWorld = World && Segment.Into == Target;
		const uint32 Part = bInWorld ? RuinItem::Part(Item[0]) : 0;
		// What draws pictures draws layers too.
		const uint32 LayerPart = bInWorld ? 3 : 0;
		switch (RuinItem::Kind(Item[0]))
		{
		case RuinItem::Instances:
			if (Item[2] > Item[1])
			{
				// Runs that one shader draws go together.
				FRuinDraw* Last = Segment.Draws->Num() > 0 ? &Segment.Draws->Last() : nullptr;
				if (Last && Last->Part == Part && Last->First + Last->Count == Item[1] && Last->GlobalsOffset == GlobalsOffset
					&& Last->Scissor == Scissor && !Last->Layer && !Last->Mask && !Last->Picture && !Last->View)
				{
					Last->Count += Item[2] - Item[1];
					return true;
				}
				Segment.Draws->Add({ Item[1], Item[2] - Item[1], GlobalsOffset, Scissor, nullptr, nullptr, nullptr, 0, Part });
			}
			return true;
		case RuinItem::Textured:
			if (Item[2] > Item[1])
			{
				FRuinDraw Draw = { Item[1], Item[2] - Item[1], GlobalsOffset, Scissor, nullptr, nullptr, nullptr, 0, Part };
				if (const FPicture* Picture = Pictures.Find(Item[3]))
				{
					Draw.Picture = Picture->Texture;
					if (Picture->View.IsValid())
					{
						Draw.View = GraphBuilder.RegisterExternalTexture(Picture->View);
						Reads(Draw.View);
					}
					if (const FRuinFrame::FGameTexture* Game = Picture->Key != 0 ? Frame->GameTextures.Find(Picture->Key) : nullptr)
					{
						FRHITexture* Referenced = Game->Reference ? Game->Reference->GetReferencedTexture() : nullptr;
						for (FRHITexture* Texture : { Referenced, Game->Texture.GetReference() })
						{
							if (const TOptional<uint32> Level = LevelOf(Texture, Picture->Extent))
							{
								Draw.Picture = Texture;
								Draw.PictureLevel = *Level;
								break;
							}
						}
					}
				}
				Segment.Draws->Add(MoveTemp(Draw));
			}
			return true;
		case RuinItem::Layer:
			if (FRDGTextureRef Layer = PassTexture(Item[1]); Reads(Layer))
			{
				Segment.Draws->Add({ Item[2], 1, GlobalsOffset, Scissor, Layer, nullptr, nullptr, 0, LayerPart });
			}
			return true;
		case RuinItem::Masked:
			if (FRDGTextureRef Layer = PassTexture(Item[1]); Reads(Layer))
			{
				FRDGTextureRef Mask = PassTexture(Item[2]);
				Segment.Draws->Add({ Item[3], 1, GlobalsOffset, Scissor, Layer, Reads(Mask) ? Mask : nullptr, nullptr, 0, LayerPart });
			}
			return true;
		default:
			return false;
		}
	};
	// What a raster pass into Into reads: Ruin's buffers and textures, Read, and in the world the scene's depth.
	auto Reading = [&](FRDGTextureRef Into, ERenderTargetLoadAction Load, TConstArrayView<FRDGTextureRef> Read, const FRuinWorldView* In)
	{
		FRuinDrawParameters* Parameters = GraphBuilder.AllocParameters<FRuinDrawParameters>();
		Parameters->Instances = GraphBuilder.CreateSRV(Buffer[ERuinBuffer::Instances]);
		Parameters->Colors = GraphBuilder.CreateSRV(Buffer[ERuinBuffer::Colors]);
		Parameters->Colds = GraphBuilder.CreateSRV(Buffer[ERuinBuffer::Colds]);
		Parameters->Clips = GraphBuilder.CreateSRV(Buffer[ERuinBuffer::Clips]);
		Parameters->Stops = GraphBuilder.CreateSRV(Buffer[ERuinBuffer::Stops]);
		Parameters->Xforms = GraphBuilder.CreateSRV(Buffer[ERuinBuffer::Xforms]);
		Parameters->Globals = GraphBuilder.CreateSRV(Buffer[ERuinBuffer::Globals]);
		Parameters->Atlas = AtlasTexture;
		Parameters->Images = ImageTexture;
		Parameters->Empty = EmptyTexture;
		for (FRDGTextureRef Source : Read)
		{
			Parameters->Layers.Emplace(Source, ERHIAccess::SRVGraphics);
		}
		if (In) { Parameters->Layers.Emplace(In->Depth, ERHIAccess::SRVGraphics); }
		Parameters->RenderTargets[0] = FRenderTargetBinding(Into, Load);
		return Parameters;
	};
	// A draw for a panel in the world that's no instance: the pointer's mark, or what's under a backdrop, into its copy pass.
	auto DrawWorld = [&](bool bMark, FRDGTextureRef Into, ERenderTargetLoadAction Load, FRDGTextureRef Under, const FIntRect& Scissor, uint32 GlobalsOffset, uint32 Through)
	{
		TArray<FRDGTextureRef, TInlineAllocator<1>> Read;
		if (Under) { Read.Add(Under); }
		FRuinDrawParameters* Parameters = Reading(Into, Load, Read, World);
		FRuinWorldShader::FPermutationDomain Permutation;
		Permutation.Set<FRuinMarkDim>(bMark);
		const TShaderMapRef<FRuinWorldVS> Vertex(ShaderMap, Permutation);
		const TShaderMapRef<FRuinWorldPS> Pixel(ShaderMap, Permutation);
		const FIntRect Port = bMark ? World->View : FIntRect(FIntPoint::ZeroValue, Into->Desc.Extent);
		GraphBuilder.AddPass(
			RDG_EVENT_NAME("Ruin.World %s", bMark ? TEXT("pointer") : TEXT("backdrop")),
			Parameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull,
			[Parameters, Vertex, Pixel, Port, Under, Scissor, GlobalsOffset, Through, bMark, In = World, Page = FVector2f(Frame->Size)](FRHICommandList& RHICmdList)
			{
				RHICmdList.SetViewport((float)Port.Min.X, (float)Port.Min.Y, 0.0f, (float)Port.Max.X, (float)Port.Max.Y, 1.0f);
				RHICmdList.SetScissorRect(true, Scissor.Min.X, Scissor.Min.Y, Scissor.Max.X, Scissor.Max.Y);
				FGraphicsPipelineStateInitializer Pipeline;
				RHICmdList.ApplyCachedRenderTargets(Pipeline);
				Pipeline.BlendState = bMark ? TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI() : TStaticBlendState<>::GetRHI();
				Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI();
				Pipeline.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI();
				Pipeline.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI;
				Pipeline.BoundShaderState.VertexShaderRHI = Vertex.GetVertexShader();
				Pipeline.BoundShaderState.PixelShaderRHI = Pixel.GetPixelShader();
				Pipeline.PrimitiveType = bMark ? PT_TriangleStrip : PT_TriangleList;
				SetGraphicsPipelineState(RHICmdList, Pipeline, 0);
				FRuinPaintParameters Shader = BoundParameters(*Parameters, In, Page);
				FRHITexture* Empty = Parameters->Empty->GetRHI();
				Shader.RuinLayer = Under ? Under->GetRHI() : Empty;
				Shader.RuinMaskLayer = Empty;
				Shader.RuinPicture = Empty;
				Shader.RuinPictureLevel = 0;
				Shader.RuinFirstInstance = 0;
				Shader.RuinGlobalsOffset = GlobalsOffset;
				Shader.RuinWorldThrough = Through;
				SetShaderParameters(RHICmdList, Vertex, Vertex.GetVertexShader(), Shader);
				SetShaderParameters(RHICmdList, Pixel, Pixel.GetPixelShader(), Shader);
				RHICmdList.DrawPrimitive(0, bMark ? 2 : 1, 1);
			});
	};
	// The raster pass that draws Segment, loading or clearing its texture first.
	auto Flush = [&](const FSegment& Segment, ERenderTargetLoadAction Load)
	{
		const FRuinWorldView* In = Segment.Into == Target ? World : nullptr;
		FRuinDrawParameters* Parameters = Reading(Segment.Into, Load, Segment.Read, In);
		const TShaderRef<FRuinPaintVS> Vertex = In ? TShaderRef<FRuinPaintVS>(TShaderMapRef<FRuinPaintVS>(ShaderMap, InWorld)) : TShaderRef<FRuinPaintVS>(VertexShader);
		TStaticArray<TShaderRef<FRuinPaintPS>, RuinPartCount> Pixels{ InPlace, TShaderRef<FRuinPaintPS>(PixelShader) };
		for (int32 Part = 0; In && Part < RuinPartCount; ++Part)
		{
			FRuinPaintPS::FPermutationDomain Permutation;
			Permutation.Set<FRuinWorldDim>(true);
			Permutation.Set<FRuinPartDim>(Part);
			Pixels[Part] = TShaderMapRef<FRuinPaintPS>(ShaderMap, Permutation);
		}
		const FVector2f Page(Frame->Size);
		const FIntRect Port = In ? In->View : FIntRect(FIntPoint::ZeroValue, Segment.Into->Desc.Extent);
		TArray<FRuinDraw>* DrawList = Segment.Draws;
		const FVector4f Transform = SurfaceTransform(Segment.Into);
		const FVector2f Origin = SurfaceOrigin(Segment.Into);

		GraphBuilder.AddPass(
			RDG_EVENT_NAME("Ruin.Draw %s", Segment.Into->Name),
			Parameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull,
			[Parameters, DrawList, VertexShader = Vertex, Pixels, Port, Transform, Origin, In, Page](FRHICommandList& RHICmdList)
			{
				RHICmdList.SetViewport((float)Port.Min.X, (float)Port.Min.Y, 0.0f, (float)Port.Max.X, (float)Port.Max.Y, 1.0f);
				FGraphicsPipelineStateInitializer Pipeline;
				RHICmdList.ApplyCachedRenderTargets(Pipeline);
				Pipeline.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI();
				Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI();
				Pipeline.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI();
				Pipeline.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI;
				Pipeline.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader();
				Pipeline.PrimitiveType = PT_TriangleStrip;
				uint32 Part = MAX_uint32;

				FRuinPaintParameters Shader = BoundParameters(*Parameters, In, Page);
				Shader.RuinSurfaceTransform = Transform;
				Shader.RuinSurfaceOrigin = Origin;
				FRHITexture* Empty = Parameters->Empty->GetRHI();
				for (const FRuinDraw& Draw : *DrawList)
				{
					if (Draw.Scissor.IsEmpty()) { continue; }
					const TShaderRef<FRuinPaintPS>& PixelShader = Pixels[FMath::Min(Draw.Part, uint32(RuinPartCount - 1))];
					if (Part != Draw.Part)
					{
						Part = Draw.Part;
						Pipeline.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader();
						SetGraphicsPipelineState(RHICmdList, Pipeline, 0);
					}
					RHICmdList.SetScissorRect(true, Draw.Scissor.Min.X, Draw.Scissor.Min.Y, Draw.Scissor.Max.X, Draw.Scissor.Max.Y);
					Shader.RuinLayer = Draw.Layer ? Draw.Layer->GetRHI() : Empty;
					Shader.RuinMaskLayer = Draw.Mask ? Draw.Mask->GetRHI() : Empty;
					Shader.RuinPicture = Draw.View ? Draw.View->GetRHI() : Draw.Picture ? Draw.Picture.GetReference() : Empty;
					Shader.RuinPictureLevel = Draw.PictureLevel;
					Shader.RuinFirstInstance = Draw.First;
					Shader.RuinGlobalsOffset = Draw.GlobalsOffset;
					SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Shader);
					SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Shader);
					// In the world, a strip of ten vertices (WORLD_VERTICES) goes around what a border or a shadow leaves clear.
					RHICmdList.DrawPrimitive(0, In ? 8 : 2, Draw.Count);
				}
			});
	};
	// A backdrop item (backdrop-filter) of a pass drawing into Source: copies what Source holds under the box
	// into the copy pass's texture, then draws the late passes after it, each into its own texture, for the pass
	// to composite the last one when it goes on. As `ruin::gpu`'s backdrop.rs does.
	auto DrawBackdrop = [&](uint32 Index, FRDGTextureRef Source)
	{
		if (Index >= (uint32)Backdrops.Num())
		{
			return;
		}
		const FRuinBackdrop& B = Backdrops[Index];
		FRDGTextureRef Copied = PassTexture(B.CopyPass);
		if (World && Source == Target)
		{
			if (Copied && B.Through != RuinItem::NoPass)
			{
				DrawWorld(false, Copied, ERenderTargetLoadAction::EClear, Source, Passes[B.CopyPass].Rect, B.CopyPass * 256, B.Through);
			}
			else if (Copied) { AddClearRenderTargetPass(GraphBuilder, Copied, FLinearColor::Transparent); }
		}
		else if (FRDGTextureRef Into = Copied)
		{
			const FIntPoint SourceSize = Source->Desc.Extent;
			const FIntPoint IntoSize = Into->Desc.Extent;
			int64 X = (B.bCopies ? int64(B.Source.X) : 0) + (Source == Target ? Surface.Origin.X : 0);
			int64 Y = (B.bCopies ? int64(B.Source.Y) : 0) + (Source == Target ? Surface.Origin.Y : 0);
			int64 Dx = B.bCopies ? B.Dest.X : 0;
			int64 Dy = B.bCopies ? B.Dest.Y : 0;
			int64 W = B.bCopies ? B.Source.Z : 0;
			int64 H = B.bCopies ? B.Source.W : 0;
			if (X < 0) { Dx -= X; W += X; X = 0; }
			if (Y < 0) { Dy -= Y; H += Y; Y = 0; }
			W = FMath::Max<int64>(FMath::Min3<int64>(W, SourceSize.X - X, IntoSize.X - Dx), 0);
			H = FMath::Max<int64>(FMath::Min3<int64>(H, SourceSize.Y - Y, IntoSize.Y - Dy), 0);
			const FIntRect Rect = Passes[B.CopyPass].Rect;
			// What the copy doesn't reach (past the target's edge) is clear.
			if (Dx > Rect.Min.X || Dy > Rect.Min.Y || Dx + W < Rect.Max.X || Dy + H < Rect.Max.Y)
			{
				AddClearRenderTargetPass(GraphBuilder, Into, FLinearColor::Transparent);
			}
			if (W > 0 && H > 0)
			{
				FRHICopyTextureInfo Copy;
				Copy.Size = FIntVector((int32)W, (int32)H, 1);
				Copy.SourcePosition = FIntVector((int32)X, (int32)Y, 0);
				Copy.DestPosition = FIntVector((int32)Dx, (int32)Dy, 0);
				if (Source->Desc.Format == Into->Desc.Format)
				{
					AddCopyTexturePass(GraphBuilder, Source, Into, Copy);
				}
				else
				{
					// Backbuffers need not be RGBA8 or sampleable. Copy the region into a sampleable texture
					// of the same format, then convert channels through Unreal's draw-copy shader.
					FRDGTextureDesc Desc = FRDGTextureDesc::Create2D(FIntPoint(W, H), Source->Desc.Format,
						FClearValueBinding::None, TexCreate_ShaderResource);
					FRDGTextureRef Captured = GraphBuilder.CreateTexture(Desc, TEXT("Ruin.BackdropCapture"));
					FRHICopyTextureInfo Capture = Copy;
					Capture.DestPosition = FIntVector::ZeroValue;
					AddCopyTexturePass(GraphBuilder, Source, Captured, Capture);
					FRDGDrawTextureInfo Convert;
					Convert.Size = FIntPoint(W, H);
					Convert.DestPosition = FIntPoint(Dx, Dy);
					AddDrawTexturePass(GraphBuilder, ShaderMap, Captured, Into, Convert);
				}
			}
		}
		for (uint32 L = B.FirstLate; L < B.EndLate && L < (uint32)Passes.Num(); ++L)
		{
			FRDGTextureRef LateInto = PassTexture(L);
			if (!LateInto)
			{
				continue;
			}
			const FRuinPass& Pass = Passes[L];
			FSegment Segment = Begin(LateInto);
			for (uint32 I = 0; I < Pass.ItemCount; ++I)
			{
				// A filter's passes composite the passes before them, and nothing else.
				AddItem(Segment, Pass.Items + I * 4, L * 256, Pass.Rect);
			}
			Flush(Segment, ERenderTargetLoadAction::EClear);
		}
	};

	// Step 4: the layer targets from the last to the first, then the frame's: one raster pass each, drawing the
	// passes whose target it is from the last to the first, split where a backdrop copies what it holds.
	for (int32 T = Layers.Num(); T >= 0; --T)
	{
		const bool bRoot = T == 0;
		if (!bRoot && LateTarget[T])
		{
			continue;
		}
		FRDGTextureRef Into = bRoot ? Target : Layers[T - 1];
		// Layers clear at their start, even with nothing drawn; the frame's target was cleared above.
		ERenderTargetLoadAction Load = bRoot ? ERenderTargetLoadAction::ELoad : ERenderTargetLoadAction::EClear;
		FSegment Segment = Begin(Into);
		for (int32 P = Passes.Num() - 1; P >= 0; --P)
		{
			const FRuinPass& Pass = Passes[P];
			const bool bDrawn = P == 0 ? bRoot : (!bRoot && Pass.bComposited && !Pass.bLate && Pass.Target == (uint32)T);
			if (!bDrawn)
			{
				continue;
			}
			const FIntRect Scissor = bRoot ? RootClip : Pass.Rect;
			const uint32 GlobalsOffset = uint32(P) * 256;
			for (uint32 I = 0; I < Pass.ItemCount; ++I)
			{
				const uint32* Item = Pass.Items + I * 4;
				if (AddItem(Segment, Item, GlobalsOffset, Scissor))
				{
					continue;
				}
				if (Item[0] == RuinItem::Backdrop)
				{
					Flush(Segment, Load);
					Load = ERenderTargetLoadAction::ELoad;
					DrawBackdrop(Item[1], Into);
					Segment = Begin(Into);
					continue;
				}
				if (Item[0] == RuinItem::Effect)
				{
					if (Item[1] < (uint32)Effects.Num())
					{
						// Preserve painter order: effects can sit between ordinary draws and backdrop captures.
						Flush(Segment, Load);
						Load = ERenderTargetLoadAction::ELoad;
						FRuinEffect Effect = Effects[Item[1]];
						Effect.Scissor = PlaceScissor(Effect.Scissor, bRoot);
						AddRuinEffectPass(GraphBuilder, Into, Buffer[ERuinBuffer::Effects], Buffer[ERuinBuffer::EffectGlobals], Effect,
							SurfaceTransform(Into), SurfaceOrigin(Into));
						Segment = Begin(Into);
					}
					continue;
				}
				if (Item[0] == RuinItem::Host && Item[1] < (uint32)Canvases.Num())
				{
					if (!Frame->CanvasRenderer)
					{
						++UnsupportedItems;
						continue;
					}
					// Initialize/load the target and finish preceding page draws before the callback adds passes.
					Flush(Segment, Load);
					Load = ERenderTargetLoadAction::ELoad;
					FRuinCanvasPlace Place = Canvases[Item[1]];
					if (bRoot)
					{
						Place.TargetSize = Into->Desc.Extent;
						Place.Origin -= FVector2f(Surface.Origin);
						Place.Rect.X += Surface.Origin.X;
						Place.Rect.Y += Surface.Origin.Y;
						Place.Scissor = PlaceScissor(Place.Scissor, true);
					}
					if (!Place.Scissor.IsEmpty() && !Frame->CanvasRenderer->Draw(GraphBuilder, Into, Place))
					{
						++UnsupportedItems;
					}
					Segment = Begin(Into);
				}
			}
		}
		Flush(Segment, Load);
	}
	if (World && World->Mark.Z > 0) { DrawWorld(true, Target, ERenderTargetLoadAction::ELoad, nullptr, World->View, 0, 0); }
}
