// The render-graph backend of Ruin's RenderCore: it keeps a core's buffers and atlases on the GPU between frames,
// copies what each frame's writes changed, and draws the frame's passes with Ruin's paint shader. It implements
// the backend's contract in crates/ruin-capi/src/records.rs (steps 1 to 4); the game thread fills an FRuinFrame
// from the core (the Rust in Plugins/RuinUnreal/Rust/src/frame.rs) and the render thread draws it.

#pragma once

#include "CoreMinimal.h"
#include "RenderGraphDefinitions.h"
#include "RenderGraphResources.h"
#include "RuinCanvas.h"

/** Ruin's buffers, in the contract's order (RUIN_BUFFER_INSTANCES to RUIN_BUFFER_EFFECT_GLOBALS). */
namespace RuinBuffer
{
	enum : uint32
	{
		Instances,
		Colors,
		Colds,
		Clips,
		Stops,
		Xforms,
		Globals,
		Effects,
		EffectGlobals,
		Count
	};
}

/** What a pass item is, as FRuinFrame::Passes holds it (PassItem in ruin::render). */
namespace RuinItem
{
	enum : uint32
	{
		Instances,
		Layer,
		Masked,
		Host,
		Effect,
		Backdrop,
		Textured
	};

	/** No pass: a masked item whose mask drew nothing. */
	constexpr uint32 NoPass = MAX_uint32;
}

/** One frame of a RenderCore, from the game thread to the render thread: what to grow, what to copy, what to draw. */
struct RUINRENDER_API FRuinFrame
{
	/** The size of the frame's own target, in pixels. */
	FIntPoint Size = FIntPoint(1, 1);
	/** The bytes each buffer must hold at least (RenderCore::capacity). */
	uint64 Capacities[RuinBuffer::Count] = {};
	/** The sides of the atlas (R8, an array of AtlasLayers) and image atlas (RGBA8) textures. */
	uint32 AtlasSize = 1;
	uint32 AtlasLayers = 1;
	uint32 ImageAtlasSize = 1;
	/** The layer targets' sizes (RenderCore::targets): target T is Targets[T - 1]. */
	TArray<FIntPoint> Targets;

	/** The bytes of every write, each 16-byte aligned. */
	TArray<uint8> Bytes;
	/** A buffer write: Size bytes at At in Bytes, to Offset in Buffer. Writes never overlap. */
	struct FBufferWrite
	{
		uint32 Buffer;
		uint64 Offset;
		uint32 Size;
		uint32 At;
	};
	TArray<FBufferWrite> BufferWrites;
	/** Texels for a layer of the atlas (bImage false, one byte each) or the image atlas (four bytes each), rows tightly packed. */
	struct FTexelWrite
	{
		bool bImage;
		uint32 Layer, X, Y, Width, Height;
		uint32 At;
	};
	TArray<FTexelWrite> TexelWrites;
	/**
	 * A picture with a texture of its own to make (RenderCore::texture_writes): Size bytes at At in Bytes, rows tightly
	 * packed. With a Key it's the texture the game gave under that one, at the mip level that's Extent big.
	 */
	struct FPictureWrite
	{
		uint32 Id;
		FIntPoint Extent;
		EPixelFormat Format;
		uint64 Key;
		uint32 Size;
		uint32 At;
	};
	TArray<FPictureWrite> PictureWrites;
	/** Pictures whose textures nothing draws any more, let go of before the writes (RenderCore::texture_drops). */
	TArray<uint32> PictureDrops;
	/** A texture of the game's: the reference follows it as it's made again, but shows a new one only some commands later. */
	struct FGameTexture
	{
		FTextureReferenceRHIRef Reference;
		FTextureRHIRef Texture;
	};
	/** The game's textures that pages draw from in place, by their keys. */
	TMap<uint64, FGameTexture> GameTextures;

	/**
	 * The passes, flattened: their count, then for each pass `flags (composited 1, late 2), target, offset x,
	 * offset y, width, height, item count`, and four numbers per item: `kind, a, b, c` (instances: first, end;
	 * textured: first, end, picture;
	 * layer: pass, instance; masked: pass, mask pass or NoPass, instance; host, effect and backdrop: index). Then
	 * the backdrops: their count, and ten numbers each, `copies, x, y, width, height` of the target to copy,
	 * `copy pass, x, y` where it goes, and the late passes `first, end` (RenderCore::backdrop_copy).
	 * Finally effects: count, then seven words each, instance first/end, globals byte offset, scissor x/y/width/height.
	 * Effect items index that table, or NoPass when no shapes are visible (RenderCore::effect_place).
	 * Then canvases: count and eighteen words each: node low/high, target width/height, float bits for origin(2),
	 * rect(4), radii(4), then scissor x/y/width/height. Host items index this table, or NoPass when not visible.
	 */
	TArray<uint32> Passes;
	/** Snapshot for this frame, retained by the graph until all its draw commands have been recorded. */
	TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> CanvasRenderer;

	void AddBufferWrite(uint32 Buffer, uint64 Offset, TConstArrayView<uint8> Data);
	void AddTexelWrite(bool bImage, uint32 Layer, uint32 X, uint32 Y, uint32 Width, uint32 Height, TConstArrayView<uint8> Pixels);
	void AddPictureWrite(uint32 Id, FIntPoint Extent, EPixelFormat Format, uint64 Key, TConstArrayView<uint8> Pixels);
	/** The bytes of buffer, texel and picture writes the frame copies. */
	uint64 UploadBytes() const;
};

/** Placement in an existing, sRGB-encoded (non-sRGB-view) surface. Layers retain page-local coordinates. */
struct FRuinSurface
{
	FIntPoint Origin = FIntPoint::ZeroValue;
	TOptional<FIntRect> Clip;
	bool bClear = true;
};

/**
 * Draws one RenderCore's frames. Its buffers and atlases persist between frames, so each frame copies only what
 * the core's writes say changed. Used on the render thread only.
 */
class RUINRENDER_API FRuinRenderer
{
public:
	/**
	 * Adds the passes that grow the buffers and atlases, copy Frame's writes and draw its passes into Target, which
	 * is cleared only when Surface.bClear is true (the default). A load preserves the host surface.
	 * Origin and Clip are target pixels. Clearing affects the whole target. The graph owns the frame.
	 */
	void Render(FRDGBuilder& GraphBuilder, FRuinFrame&& Frame, FRDGTextureRef Target, const FRuinSurface& Surface = {});
	/** Apply every delta in order even when Slate does not paint. No page-sized target is allocated or drawn. */
	void Upload(FRDGBuilder& GraphBuilder, FRuinFrame&& Frame);
	/** Replay the latest uploaded records in a host render graph. Upload must precede Draw in this graph or an already executed one. */
	void Draw(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, const FRuinSurface& Surface);

	/** Canvases not handled by a registered renderer, since this backend was made. */
	uint32 Unsupported() const { return UnsupportedItems; }
	/** Render thread only; used by the native presentation selftest. */
	bool HasSurfaceDraw() const { return bSurfaceDrawn; }
	bool HasTextureDraw() const { return bTextureDrawn; }

private:
	TOptional<FRuinFrame> Current;
	TRefCountPtr<FRDGPooledBuffer> Buffers[RuinBuffer::Count];
	uint64 BufferSizes[RuinBuffer::Count] = {};
	TRefCountPtr<IPooledRenderTarget> Atlas;
	TRefCountPtr<IPooledRenderTarget> Images;
	/** A picture's own texture, or the key of the game's that it reads, and the size it's read at. */
	struct FPicture
	{
		FTextureRHIRef Texture;
		uint64 Key = 0;
		FIntPoint Extent = FIntPoint::ZeroValue;
	};
	TMap<uint32, FPicture> Pictures;
	/** The 1 by 1 transparent texture an item without a picture, layer or mask binds. */
	TRefCountPtr<IPooledRenderTarget> Empty;
	uint32 UnsupportedItems = 0;
	bool bSurfaceDrawn = false;
	bool bTextureDrawn = false;
};
