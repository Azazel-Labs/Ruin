#include "RuinCoreFrame.h"

#include "PixelFormat.h"
#include "RHI.h"

#include "RuinRenderer.h"

THIRD_PARTY_INCLUDES_START
#include "ruin.h"
THIRD_PARTY_INCLUDES_END

static_assert(ERuinBuffer::Count == RUIN_BUFFER_COUNT, "RuinRender and ruin.h have the same buffers");
static_assert(ERuinBuffer::Globals == RUIN_BUFFER_GLOBALS && ERuinBuffer::EffectGlobals == RUIN_BUFFER_EFFECT_GLOBALS, "in the same order");
static_assert(RuinItem::NoPass == RUIN_NO_PASS, "RuinRender and ruin.h say no pass alike");

static EPixelFormat PictureFormat(uint32 Format)
{
	switch (Format)
	{
	case RUIN_TEXEL_RGBA8: return PF_R8G8B8A8;
	case RUIN_TEXEL_BC1: return PF_DXT1;
	case RUIN_TEXEL_BC2: return PF_DXT3;
	case RUIN_TEXEL_BC3: return PF_DXT5;
	case RUIN_TEXEL_BC4: return PF_BC4;
	case RUIN_TEXEL_BC5: return PF_BC5;
	case RUIN_TEXEL_BC7: return PF_BC7;
	default: return PF_Unknown;
	}
}

bool ReadsRuinBlocks()
{
	for (const uint32 Format : { RUIN_TEXEL_BC1, RUIN_TEXEL_BC2, RUIN_TEXEL_BC3, RUIN_TEXEL_BC4, RUIN_TEXEL_BC5, RUIN_TEXEL_BC7 })
	{
		if (!GPixelFormats[PictureFormat(Format)].Supported) { return false; }
	}
	return true;
}

/**
 * Adds the core's buffer writes to Frame as writes that don't overlap. The core's go in order, a later one over an earlier,
 * but the render graph may copy them in any order. Those that touch or overlap become one.
 */
static void MergeWrites(TConstArrayView<RuinBufferWrite> Writes, FRuinFrame& Frame)
{
	TArray<int32> Order;
	for (int32 I = 0; I < Writes.Num(); ++I)
	{
		if (Writes[I].len > 0) { Order.Add(I); }
	}
	Order.StableSort([&Writes](int32 A, int32 B)
	{
		return Writes[A].buffer != Writes[B].buffer ? Writes[A].buffer < Writes[B].buffer : Writes[A].offset < Writes[B].offset;
	});
	struct FSpan { uint32 Buffer; uint64 Start, End; TArray<int32> Writes; };
	TArray<FSpan> Spans;
	for (const int32 I : Order)
	{
		const RuinBufferWrite& W = Writes[I];
		const uint64 End = W.offset + W.len;
		if (Spans.Num() == 0 || Spans.Last().Buffer != W.buffer || W.offset > Spans.Last().End)
		{
			Spans.Add({ W.buffer, W.offset, End, {} });
		}
		FSpan& Span = Spans.Last();
		Span.End = FMath::Max(Span.End, End);
		Span.Writes.Add(I);
	}
	TArray<uint8> Bytes;
	for (FSpan& Span : Spans)
	{
		Bytes.Reset();
		Bytes.SetNumZeroed(int32(Span.End - Span.Start));
		// As the core ordered them: later ones over earlier ones.
		Span.Writes.Sort();
		for (const int32 I : Span.Writes)
		{
			FMemory::Memcpy(Bytes.GetData() + (Writes[I].offset - Span.Start), Writes[I].data, Writes[I].len);
		}
		Frame.AddBufferWrite(Span.Buffer, Span.Start, Bytes);
	}
}

/** The passes as FRuinFrame::Passes has them. */
static TArray<uint32> EncodePasses(RuinCore* Core)
{
	TArray<uint32> Backdrops, Effects, Canvases;
	uint32 BackdropCount = 0, EffectCount = 0, CanvasCount = 0;
	const uint32 PassCount = ruin_core_pass_count(Core);
	TArray<uint32> Out = { PassCount };
	for (uint32 P = 0; P < PassCount; ++P)
	{
		RuinPass Pass = {};
		ruin_core_pass(Core, P, &Pass);
		size_t ItemCount = 0;
		const RuinPassItem* Items = ruin_core_pass_items(Core, P, &ItemCount);
		const uint32 Flags = (Pass.composited != 0 ? 1 : 0) | (Pass.composited == 2 ? 2 : 0);
		Out.Append({ Flags, Pass.target, Pass.offset[0], Pass.offset[1], Pass.size[0], Pass.size[1], uint32(ItemCount) });
		for (size_t I = 0; I < ItemCount; ++I)
		{
			const RuinPassItem& Item = Items[I];
			switch (Item.kind)
			{
			case RUIN_ITEM_INSTANCES:
				Out.Append({ RuinItem::Instances, Item.first, Item.end, 0u });
				break;
			case RUIN_ITEM_IMAGE:
				Out.Append({ RuinItem::Textured, Item.first, Item.end, Item.texture });
				break;
			case RUIN_ITEM_LAYER:
				Out.Append({ RuinItem::Layer, Item.pass, Item.first, 0u });
				break;
			case RUIN_ITEM_MASKED:
				Out.Append({ RuinItem::Masked, Item.pass, Item.mask_pass, Item.first });
				break;
			case RUIN_ITEM_HOST:
			{
				RuinHostPlace Place = {};
				uint32 At = RuinItem::NoPass;
				if (ruin_core_host_place(Core, P, Item.index, &Place) == RUIN_OK && Place.visible)
				{
					At = CanvasCount++;
					Canvases.Append({ uint32(Place.node), uint32(Place.node >> 32), Place.target_size[0], Place.target_size[1] });
					for (const float Value : Place.origin) { Canvases.Add(FMath::AsUInt(Value)); }
					for (const float Value : Place.rect) { Canvases.Add(FMath::AsUInt(Value)); }
					for (const float Value : Place.radii) { Canvases.Add(FMath::AsUInt(Value)); }
					Canvases.Append(Place.scissor, 4);
				}
				Out.Append({ RuinItem::Host, At, 0u, 0u });
				break;
			}
			case RUIN_ITEM_EFFECT:
			{
				RuinEffectPlace Place = {};
				uint32 At = RuinItem::NoPass;
				if (ruin_core_effect_place(Core, P, Item.index, &Place) == RUIN_OK && Place.visible)
				{
					At = EffectCount++;
					Effects.Append({ Place.first, Place.end, Place.globals_offset });
					Effects.Append(Place.scissor, 4);
				}
				Out.Append({ RuinItem::Effect, At, 0u, 0u });
				break;
			}
			case RUIN_ITEM_BACKDROP:
			{
				RuinBackdropCopy Copy = {};
				uint32 At = RuinItem::NoPass;
				if (ruin_core_backdrop_copy(Core, P, Item.index, &Copy) == RUIN_OK)
				{
					At = BackdropCount++;
					Backdrops.Add(Copy.src[2] > 0 && Copy.src[3] > 0 ? 1 : 0);
					Backdrops.Append(Copy.src, 4);
					Backdrops.Append({ Copy.pass, Copy.dst[0], Copy.dst[1], Copy.first_pass, Copy.end_pass, RuinItem::NoPass });
				}
				Out.Append({ RuinItem::Backdrop, At, 0u, 0u });
				break;
			}
			default:
				// A kind that's newer than this file. An item that draws nothing keeps the count right.
				Out.Append({ RuinItem::Instances, 0u, 0u, 0u });
				break;
			}
		}
	}
	Out.Add(BackdropCount);
	Out.Append(Backdrops);
	Out.Add(EffectCount);
	Out.Append(Effects);
	Out.Add(CanvasCount);
	Out.Append(Canvases);
	return Out;
}

void TakeRuinFrame(RuinCore* Core, const TSet<uint64>& GameKeys, FRuinFrame& Frame)
{
	for (uint32 B = 0; B < ERuinBuffer::Count; ++B) { Frame.Capacities[B] = ruin_core_capacity(Core, B); }
	Frame.AtlasSize = FMath::Max(ruin_core_atlas_size(Core), 1u);
	Frame.AtlasLayers = FMath::Max(ruin_core_atlas_layers(Core), 1u);
	Frame.ImageAtlasSize = FMath::Max(ruin_core_image_atlas_size(Core), 1u);
	size_t Count = 0;
	const RuinSize* Targets = ruin_core_targets(Core, &Count);
	for (size_t I = 0; I < Count; ++I) { Frame.Targets.Add(FIntPoint(Targets[I].width, Targets[I].height)); }

	auto Texels = [&Frame](bool bImage, const RuinAtlasWrite* Writes, size_t WriteCount)
	{
		for (size_t I = 0; I < WriteCount; ++I)
		{
			const RuinAtlasWrite& W = Writes[I];
			Frame.AddTexelWrite(bImage, W.layer, W.x, W.y, W.width, W.height, MakeArrayView(W.pixels, int32(W.len)));
		}
	};
	const RuinAtlasWrite* Masks = ruin_core_atlas_writes(Core, &Count);
	Texels(false, Masks, Count);
	const RuinAtlasWrite* Images = ruin_core_image_writes(Core, &Count);
	Texels(true, Images, Count);

	const uint32* Drops = ruin_core_texture_drops(Core, &Count);
	Frame.PictureDrops.Append(Drops, int32(Count));
	const RuinTextureWrite* Pictures = ruin_core_texture_writes(Core, &Count);
	for (size_t I = 0; I < Count; ++I)
	{
		const RuinTextureWrite& W = Pictures[I];
		const EPixelFormat Format = PictureFormat(W.format);
		if (Format == PF_Unknown) { continue; }
		// A 3D view has a key too, which the game never gave: its pixels are Ruin's.
		const uint64 Key = GameKeys.Contains(W.key) ? W.key : 0;
		FIntPoint Extent(int32(W.width), int32(W.height));
		if (W.format != RUIN_TEXEL_RGBA8) { Extent = FIntPoint(Align(Extent.X, 4), Align(Extent.Y, 4)); }
		Frame.AddPictureWrite(W.id, Extent, Format, Key, MakeArrayView(W.pixels, Key == 0 ? int32(W.len) : 0));
	}

	const RuinBufferWrite* Writes = ruin_core_writes(Core, &Count);
	MergeWrites(MakeArrayView(Writes, int32(Count)), Frame);
	Frame.Passes = EncodePasses(Core);
	ruin_core_clear_writes(Core);
}
