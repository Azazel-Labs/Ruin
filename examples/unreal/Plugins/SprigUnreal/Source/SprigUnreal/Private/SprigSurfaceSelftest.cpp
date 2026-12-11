#include "SprigViewBase.h"
#include "SprigRenderer.h"
#include "RenderGraphBuilder.h"
#include "RenderGraphUtils.h"
#include "RenderingThread.h"

bool USprigViewBase::CheckDirectPresentation(bool bTextureFallback)
{
	const auto Renderer = GetRenderer(0);
	if (!IsDirectSlate() || (GetTarget(0) != nullptr) != bTextureFallback || !Renderer) { return false; }
	bool bDrawn = false;
	ENQUEUE_RENDER_COMMAND(SprigDirectCheck)([Renderer, bTextureFallback, &bDrawn](FRHICommandListImmediate&)
	{
		bDrawn = bTextureFallback ? Renderer->HasTextureDraw() : Renderer->HasSurfaceDraw();
	});
	FlushRenderingCommands();
	return bDrawn;
}

bool USprigViewBase::CheckSurface(int32 Slot)
{
	const auto Renderer = GetRenderer(Slot);
	const FIntPoint Size = GetFrameSize(Slot);
	const TArray<uint8> Baseline = ReadPixels(Slot);
	if (!Renderer || Baseline.Num() != Size.X * Size.Y * 4 || Size.X < 40 || Size.Y < 40) { return false; }
	const FIntPoint Offset(31, 17);
	const FIntPoint Extent = Size + FIntPoint(79, 53);
	const FIntRect Clip(Offset + FIntPoint(7, 9), Offset + Size - FIntPoint(13, 11));
	const FColor Background(17, 31, 47, 255);
	// The reference uses the SAME host clip and background. Cropping an already rendered texture is not
	// equivalent at a backdrop blur's edge: direct drawing samples host pixels where the page was clipped.
	auto Capture = [&](EPixelFormat Format, FIntPoint TargetSize, FIntPoint At, FIntRect Scissor)
	{
		TArray<FColor> Pixels;
		ENQUEUE_RENDER_COMMAND(SprigSurfaceCheck)([Renderer, TargetSize, At, Scissor, Format, Background, &Pixels](FRHICommandListImmediate& Cmd)
		{
			const FLinearColor Clear(Background.R / 255.f, Background.G / 255.f, Background.B / 255.f, 1);
			const auto Desc = FRHITextureCreateDesc::Create2D(TEXT("Sprig.SurfaceCheck"), TargetSize, Format)
				.SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource)
				.SetClearValue(FClearValueBinding(Clear)).SetInitialState(ERHIAccess::RTV);
			FTextureRHIRef Texture = Cmd.CreateTexture(Desc);
			FRDGBuilder Graph(Cmd);
			auto* Into = RegisterExternalTexture(Graph, Texture, TEXT("Sprig.SurfaceCheck"));
			AddClearRenderTargetPass(Graph, Into, Clear);
			FSprigSurface Surface;
			Surface.Origin = At;
			Surface.Clip = Scissor;
			Surface.bClear = false;
			Renderer->Draw(Graph, Into, Surface);
			Graph.SetTextureAccessFinal(Into, ERHIAccess::CopySrc);
			Graph.Execute();
			FReadSurfaceDataFlags Flags(RCM_UNorm);
			Flags.SetLinearToGamma(false);
			Cmd.ReadSurfaceData(Texture, FIntRect(FIntPoint::ZeroValue, TargetSize), Pixels, Flags);
		});
		FlushRenderingCommands();
		return Pixels;
	};
	const TArray<FColor> Reference = Capture(PF_R8G8B8A8, Size, FIntPoint::ZeroValue, Clip - Offset);
	if (Reference.Num() != Size.X * Size.Y) { return false; }
	for (EPixelFormat Format : { PF_R8G8B8A8, PF_B8G8R8A8 })
	{
		const TArray<FColor> Pixels = Capture(Format, Extent, Offset, Clip);
		if (Pixels.Num() != Extent.X * Extent.Y) { return false; }
		for (int32 Y = 0; Y < Extent.Y; ++Y)
		{
			for (int32 X = 0; X < Extent.X; ++X)
			{
				FColor Expected = Background;
				const bool bInside = Clip.Contains(FIntPoint(X, Y));
				if (bInside)
				{
					Expected = Reference[(Y - Offset.Y) * Size.X + X - Offset.X];
				}
				const FColor Actual = Pixels[Y * Extent.X + X];
				if ((!bInside && Actual != Expected) || FMath::Abs(int32(Expected.R) - Actual.R) > 3 || FMath::Abs(int32(Expected.G) - Actual.G) > 3
					|| FMath::Abs(int32(Expected.B) - Actual.B) > 3 || Actual.A != 255)
				{
					UE_LOG(LogTemp, Error, TEXT("Sprig surface check slot %d format %d at %d,%d: expected %s, got %s"),
						Slot, int32(Format), X, Y, *Expected.ToString(), *Actual.ToString());
					return false;
				}
			}
		}
	}
	return true;
}
