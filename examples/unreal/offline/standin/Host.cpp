// What ../src/main.rs calls for the plugin's Rust, as RuinViewBase.cpp's functions of the same names do in Unreal.

#include "RuinViewBase.h"
#include "RuinDemoCanvas.h"

namespace
{
	URuinViewBase Base;
	FRuinFrame Pending;
	/** The slot of ../src/world.rs: host_world draws it, into a scene. */
	constexpr int32 WorldSlot = 1000;
	/** As ../src/world.rs has it. */
	struct FHostWorldView
	{
		int32 Rect[4];
		FMatrix44f PanelToClip;
		FVector3f Eye, Ray, RayX, RayY;
		FVector4f DepthMap, DepthDecode, Glow, Wear, Mark, MarkColor;
	};
	int32 PendingSlot = 0;
	/** The one texture the self-test gives a page, its key, and what the page was last told of it. */
	FTextureRHIRef Given;
	uint64 GivenKey = 0;

	EPixelFormat PictureFormat(int32 Format)
	{
		switch (Format)
		{
		case 1: return PF_DXT1;
		case 2: return PF_DXT3;
		case 3: return PF_DXT5;
		case 4: return PF_BC4;
		case 5: return PF_BC5;
		case 6: return PF_BC6H;
		case 7: return PF_BC7;
		default: return PF_R8G8B8A8;
		}
	}
}

FRHICommandListImmediate& StandInCommands()
{
	static FRHICommandListImmediate Commands;
	static const bool bReady = []
	{
		for (FRenderResource* Resource : StandInResources()) { Resource->InitRHI(Commands); }
		return true;
	}();
	(void)bReady;
	return Commands;
}

TArray<uint8> URuinViewBase::ReadPixels(int32 Slot)
{
	TArray<uint8> Pixels;
	if (FRHITexture* Target = GetTarget(Slot))
	{
		Pixels.SetNumUninitialized(Target->Desc.Extent.X * Target->Desc.Extent.Y * 4);
		standin_texture_read(Target->Id, Pixels.GetData());
	}
	return Pixels;
}

extern "C"
{
	void host_begin_frame(int32 Slot, int32 Width, int32 Height, const uint32* Capacities, uint32 AtlasSize, uint32 AtlasLayers,
		uint32 ImageAtlasSize, const uint32* Targets, int32 TargetCount)
	{
		const FIntPoint Size(Width, Height);
		Base.FrameSizes.Add(Slot, Size);
		FTextureRHIRef& Target = Base.Targets.FindOrAdd(Slot);
		if (!Target || !(Target->Desc.Extent == Size))
		{
			auto Desc = FRHITextureCreateDesc::Create2D(TEXT("Target"), Size, PF_R8G8B8A8);
			Desc.SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource);
			Target = new FRHITexture(Desc);
		}
		Pending = FRuinFrame();
		PendingSlot = Slot;
		Pending.Size = Size;
		for (uint32 B = 0; B < ERuinBuffer::Count; ++B) { Pending.Capacities[B] = Capacities[B]; }
		Pending.AtlasSize = AtlasSize;
		Pending.AtlasLayers = AtlasLayers;
		Pending.ImageAtlasSize = ImageAtlasSize;
		for (int32 I = 0; I + 1 < TargetCount; I += 2) { Pending.Targets.Add(FIntPoint(Targets[I], Targets[I + 1])); }
	}
	void host_write_buffer(uint32 Buffer, uint32 Offset, const uint8* Data, int32 Size) { Pending.AddBufferWrite(Buffer, Offset, { Data, Size }); }
	void host_write_texels(bool bImage, uint32 Layer, uint32 X, uint32 Y, uint32 Width, uint32 Height, const uint8* Data, int32 Size)
	{
		Pending.AddTexelWrite(bImage, Layer, X, Y, Width, Height, { Data, Size });
	}
	void host_write_picture(uint32 Id, int32 Width, int32 Height, int32 Format, uint64 Key, const uint8* Data, int32 Size)
	{
		Pending.AddPictureWrite(Id, FIntPoint(Width, Height), PictureFormat(Format), Key, { Data, Size });
	}
	void host_drop_pictures(const uint32* Ids, int32 Count) { Pending.PictureDrops.Append(Ids, Count); }
	void host_write_view_buffer(uint32 Buffer, uint32 Size, bool bIndex, uint32 Offset, const uint8* Data, int32 Count)
	{
		Pending.Views.AddWrite(Buffer, Size, bIndex, Offset, { Data, Count });
	}
	void host_set_views(const uint32* Drops, int32 DropCount, const float* Uniforms, int32 UniformCount, const uint32* Views, int32 ViewCount)
	{
		Pending.Views.Drops.Append(Drops, DropCount);
		Pending.Views.Uniforms.Append(Uniforms, UniformCount);
		Pending.Views.Passes.Append(Views, ViewCount);
	}
	uint32 host_views_drawn(int32 Slot)
	{
		const auto Renderer = Base.GetRenderer(Slot);
		return Renderer ? Renderer->ViewsDrawn() : 0;
	}
	void host_set_passes(const uint32* Passes, int32 Count) { Pending.Passes = TArray<uint32>(Passes, Count); }
	void host_submit_frame()
	{
		auto& Renderer = Base.Renderers.FindOrAdd(PendingSlot);
		if (!Renderer) { Renderer = MakeShared<FRuinRenderer>(); }
		// The self-test's canvases are in these slots.
		if (PendingSlot == 180 || PendingSlot == 181) { Pending.CanvasRenderer = MakeRuinDemoCanvasRenderer(); }
		if (Given)
		{
			FRuinFrame::FGameTexture Game;
			Game.Reference = new FRHITextureReference;
			Game.Reference->Texture = Given;
			Pending.GameTextures.Add(GivenKey, Game);
		}
		FRDGBuilder GraphBuilder(StandInCommands());
		Renderer->Upload(GraphBuilder, MoveTemp(Pending));
		if (PendingSlot != WorldSlot)
		{
			Renderer->Draw(GraphBuilder, RegisterExternalTexture(GraphBuilder, Base.GetTarget(PendingSlot), TEXT("Ruin.Target")), {});
		}
		GraphBuilder.Execute();
		StandInCheck(Renderer->Unsupported() == 0, "a canvas nothing draws", "");
	}
	/** Draws a slot's page into a scene, as RuinWorldDraw.cpp does: the light it had, and how far away it is, a number a pixel. */
	void host_world(int32 Slot, const FHostWorldView* In, int32 Width, int32 Height, const uint16* Under, const float* Depths, uint16* Into)
	{
		const FIntPoint Size(Width, Height);
		auto ColorDesc = FRHITextureCreateDesc::Create2D(TEXT("SceneColor"), Size, PF_FloatRGBA);
		ColorDesc.SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource);
		const FTextureRHIRef Color = new FRHITexture(ColorDesc);
		standin_texture_write(Color->Id, 0, 0, 0, Width, Height, reinterpret_cast<const uint8*>(Under), Width * 8);
		auto DepthDesc = FRHITextureCreateDesc::Create2D(TEXT("SceneDepth"), Size, PF_R32_FLOAT);
		DepthDesc.SetFlags(ETextureCreateFlags::ShaderResource);
		const FTextureRHIRef Depth = new FRHITexture(DepthDesc);
		standin_texture_write(Depth->Id, 0, 0, 0, Width, Height, reinterpret_cast<const uint8*>(Depths), Width * 4);

		FRDGBuilder GraphBuilder(StandInCommands());
		FRuinWorldView World;
		World.View = FIntRect(In->Rect[0], In->Rect[1], In->Rect[2], In->Rect[3]);
		World.PanelToClip = In->PanelToClip;
		World.Eye = In->Eye;
		World.Ray = In->Ray;
		World.RayX = In->RayX;
		World.RayY = In->RayY;
		World.Depth = RegisterExternalTexture(GraphBuilder, Depth, TEXT("SceneDepth"));
		World.DepthMap = In->DepthMap;
		World.DepthDecode = In->DepthDecode;
		World.Glow = In->Glow;
		World.Wear = In->Wear;
		World.Mark = In->Mark;
		World.MarkColor = In->MarkColor;
		FRuinSurface Surface;
		Surface.bClear = false;
		Surface.World = &World;
		Base.GetRenderer(Slot)->Draw(GraphBuilder, RegisterExternalTexture(GraphBuilder, Color, TEXT("SceneColor")), Surface);
		GraphBuilder.Execute();
		standin_texture_read(Color->Id, reinterpret_cast<uint8*>(Into));
	}
	int32 host_read_pixels(int32 Slot, uint8* Into, int32 Room)
	{
		const TArray<uint8> Pixels = Base.ReadPixels(Slot);
		if (Into && Room >= Pixels.Num()) { std::memcpy(Into, Pixels.GetData(), Pixels.Num()); }
		return Pixels.Num();
	}
	bool host_check_surface(int32 Slot) { return Base.CheckSurface(Slot); }
	void host_release_slot(int32 Slot)
	{
		Base.Renderers.Remove(Slot);
		Base.FrameSizes.Remove(Slot);
		Base.Targets.Remove(Slot);
	}
	/** Pixels of BGRA8 in sRGB with three mip levels, or what a slot drew, or nothing. Returns its key. */
	uint64 host_test_texture(int32 Slot, int32 Width, int32 Height, const uint8* Pixels)
	{
		Given = nullptr;
		if (Pixels)
		{
			auto Desc = FRHITextureCreateDesc::Create2D(TEXT("Given"), FIntPoint(Width, Height), PF_B8G8R8A8);
			Desc.SetFlags(ETextureCreateFlags::ShaderResource | ETextureCreateFlags::SRGB);
			Desc.NumMips = 3;
			Given = new FRHITexture(Desc);
			for (int32 Mip = 0; Mip < 3; ++Mip)
			{
				const int32 W = Width >> Mip, H = Height >> Mip;
				std::vector<uint8> Level(size_t(W) * H * 4);
				// The test's pixels are the same in fours, so every other one is the next level.
				for (int32 I = 0; I < W * H; ++I) { std::memcpy(&Level[I * 4], Pixels + (((I / W) << Mip) * Width + ((I % W) << Mip)) * 4, 4); }
				standin_texture_write(Given->Id, Mip, 0, 0, W, H, Level.data(), W * 4);
			}
		}
		else if (Slot >= 0) { Given = Base.GetTarget(Slot); }
		return Given ? ++GivenKey : 0;
	}
	void host_end()
	{
		Base = URuinViewBase();
		Given = nullptr;
		for (FRenderResource* Resource : StandInResources()) { Resource->ReleaseRHI(); }
	}
	/** Every variant of every shader the plugin has, a line each. */
	const char* host_shaders() { return StandInShaderList().c_str(); }
}
