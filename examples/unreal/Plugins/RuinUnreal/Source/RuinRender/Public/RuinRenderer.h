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
namespace ERuinBuffer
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

	/** An item's kind, and above it the part of the shader that draws it in the world (RUIN_PART). */
	constexpr uint32 Kind(uint32 Word) { return Word & 0xff; }
	constexpr uint32 Part(uint32 Word) { return Word >> 8; }

	/** No pass: a masked item whose mask drew nothing. */
	constexpr uint32 NoPass = MAX_uint32;
}

/** The 3D views of a frame to draw again, and what's new in the buffers they're drawn from (ruin::render::Passes3d). */
struct RUINRENDER_API FRuinViewFrame
{
	/** The bytes of every write, each a multiple of 4. */
	TArray<uint8> Bytes;
	/** Size bytes at At in Bytes, to Offset in Buffer, which is made BufferSize bytes big the first time. Writes never overlap. */
	struct FWrite
	{
		uint32 Buffer;
		uint32 BufferSize;
		/** Whether it holds indices, of 32 bits, or else vertices and instances. */
		bool bIndex;
		uint32 Offset;
		uint32 Size;
		uint32 At;
	};
	TArray<FWrite> Writes;
	/** Buffers nothing draws with any more, let go of before the writes. An id never comes again. */
	TArray<uint32> Drops;
	/** The cameras and places the draws name, forty numbers each. */
	TArray<float> Uniforms;
	/**
	 * For each view `picture, width, height, samples, draw count, count of those that say where its solids end`, and ten
	 * numbers per draw: `pipeline, uniforms, vertices' buffer, byte they start at, instances' buffer (or 0), byte they start
	 * at, instance count, indices' buffer, first index, index count`, all of the first, then the others.
	 */
	TArray<uint32> Passes;

	void AddWrite(uint32 Buffer, uint32 BufferSize, bool bIndex, uint32 Offset, TConstArrayView<uint8> Data);
};

/** The buffers 3D views are drawn from, by Ruin's ids for them. They stay on the graphics card between frames. */
using FRuinViewBuffers = TMap<uint32, TRefCountPtr<FRDGPooledBuffer>>;

/** One frame of a RenderCore, from the game thread to the render thread: what to grow, what to copy, what to draw. */
struct RUINRENDER_API FRuinFrame
{
	/** The size of the frame's own target, in pixels. */
	FIntPoint Size = FIntPoint(1, 1);
	/** The bytes each buffer must hold at least (RenderCore::capacity). */
	uint64 Capacities[ERuinBuffer::Count] = {};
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
	/** The 3D views to draw, each into the picture it's shown as. */
	FRuinViewFrame Views;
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
	 * the backdrops: their count, and eleven numbers each, `copies, x, y, width, height` of the target to copy,
	 * `copy pass, x, y` where it goes, the late passes `first, end` (RenderCore::backdrop_copy), and for a page in the
	 * scene the transform its pixels are found in the view through, or NoPass (RenderCore::backdrop_in_world).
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
	/** The bytes of buffer, texel, picture and 3D views' writes the frame copies. */
	uint64 UploadBytes() const;
};

/**
 * A page as a panel in the scene, seen by one view (docs/world.md). It's drawn into linear light, each pixel compared with
 * the scene's depth. The page has to know it's in one: Document::set_in_world. Panel space is the page's pixels from its middle: x right, y down, z to the reader.
 */
struct FRuinWorldView
{
	/** The view in the target, and what takes panel space to its clip space. */
	FIntRect View;
	FMatrix44f PanelToClip;
	/** The camera in panel space, and the way its pixel (0, 0) looks for one cm of view depth, with what a pixel right and down add. */
	FVector3f Eye, Ray, RayX, RayY;
	/** The radius of the panel's bend in the page's pixels, 0 for flat. */
	float Radius = 0;
	/** The scene's depth: from the view's pixels to its own (scale, offset), and what makes a depth in cm of it. */
	FRDGTextureRef Depth = nullptr;
	FVector4f DepthMap, DepthDecode;
	/** Brightness, opacity, how much of hidden text shows, and the cm it fades over before what's behind it. */
	FVector4f Glow;
	/** Scan lines, the flicker's light now, the time, and how much of the page shows from behind. */
	FVector4f Wear;
	/** Where the pointer is on the page and how wide its ring, in the page's pixels: 0 for none; W is which way the panel
	 * bends (`World` in world.wgsl): for 1, PanelToClip, Eye and the rays have x and y in each other's places. Its color, premultiplied. */
	FVector4f Mark = FVector4f::Zero(), MarkColor = FVector4f::Zero();
	/** CSS pixels to a pixel of the page. */
	float Css = 1;
};

/** Placement in an existing, sRGB-encoded (non-sRGB-view) surface. Layers retain page-local coordinates. */
struct FRuinSurface
{
	FIntPoint Origin = FIntPoint::ZeroValue;
	TOptional<FIntRect> Clip;
	bool bClear = true;
	/** Set for a panel in the scene, whose frame the target is, readable by shaders. Origin and Clip aren't used then. */
	const FRuinWorldView* World = nullptr;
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
	/** The 3D views drawn since this backend was made. Render thread only, for tests. */
	uint32 ViewsDrawn() const { return DrawnViews; }
	/** Render thread only; used by the native presentation selftest. */
	bool HasSurfaceDraw() const { return bSurfaceDrawn; }
	bool HasTextureDraw() const { return bTextureDrawn; }

private:
	TOptional<FRuinFrame> Current;
	TRefCountPtr<FRDGPooledBuffer> Buffers[ERuinBuffer::Count];
	uint64 BufferSizes[ERuinBuffer::Count] = {};
	TRefCountPtr<IPooledRenderTarget> Atlas;
	TRefCountPtr<IPooledRenderTarget> Images;
	/** A picture's own texture, the one a 3D view was drawn into, or the key of the game's that it reads, and the size it's read at. */
	struct FPicture
	{
		FTextureRHIRef Texture;
		TRefCountPtr<IPooledRenderTarget> View;
		uint64 Key = 0;
		FIntPoint Extent = FIntPoint::ZeroValue;
	};
	TMap<uint32, FPicture> Pictures;
	FRuinViewBuffers ViewBuffers;
	/** The 1 by 1 transparent texture an item without a picture, layer or mask binds. */
	TRefCountPtr<IPooledRenderTarget> Empty;
	uint32 UnsupportedItems = 0;
	uint32 DrawnViews = 0;
	bool bSurfaceDrawn = false;
	bool bTextureDrawn = false;
};
