#include "SprigDemoCanvas.h"
#include "SprigShaders.h"
#include "CommonRenderResources.h"
#include "PipelineStateCache.h"
#include "RenderGraphBuilder.h"
#include "RHIStaticStates.h"

BEGIN_SHADER_PARAMETER_STRUCT(FSprigDemoCanvasParameters, )
	SHADER_PARAMETER(FVector2f, SprigCanvasOrigin)
	SHADER_PARAMETER(uint32, SprigCanvasNode)
	RENDER_TARGET_BINDING_SLOTS()
END_SHADER_PARAMETER_STRUCT()

class FSprigDemoCanvasVS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FSprigDemoCanvasVS);
	using FParameters = FSprigDemoCanvasParameters;
	SHADER_USE_PARAMETER_STRUCT(FSprigDemoCanvasVS, FGlobalShader);
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& P)
	{
		return IsFeatureLevelSupported(P.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		SprigCompilationEnvironment(Out);
	}
};
class FSprigDemoCanvasPS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FSprigDemoCanvasPS);
	using FParameters = FSprigDemoCanvasParameters;
	SHADER_USE_PARAMETER_STRUCT(FSprigDemoCanvasPS, FGlobalShader);
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& P)
	{
		return IsFeatureLevelSupported(P.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		SprigCompilationEnvironment(Out);
	}
};
IMPLEMENT_GLOBAL_SHADER(FSprigDemoCanvasVS, "/Plugin/SprigUnreal/Private/SprigDemoCanvas.usf", "MainVS", SF_Vertex);
IMPLEMENT_GLOBAL_SHADER(FSprigDemoCanvasPS, "/Plugin/SprigUnreal/Private/SprigDemoCanvas.usf", "MainPS", SF_Pixel);

class FSprigDemoCanvasRenderer final : public ISprigCanvasRenderer
{
public:
	explicit FSprigDemoCanvasRenderer(uint64 InNode) : Node(InNode) {}
	virtual bool Draw(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, const FSprigCanvasPlace& Place) const override
	{
		if (Node != 0 && Node != Place.Node) { return false; }
		FSprigDemoCanvasParameters* Parameters = GraphBuilder.AllocParameters<FSprigDemoCanvasParameters>();
		Parameters->SprigCanvasOrigin = Place.Origin;
		Parameters->SprigCanvasNode = (uint32)Place.Node;
		Parameters->RenderTargets[0] = FRenderTargetBinding(Target, ERenderTargetLoadAction::ELoad);
		const FIntPoint Size = Target->Desc.Extent;
		const FIntRect Scissor = Place.Scissor;
		const FGlobalShaderMap* Map = GetGlobalShaderMap(GMaxRHIFeatureLevel);
		TShaderMapRef<FSprigDemoCanvasVS> VS(Map);
		TShaderMapRef<FSprigDemoCanvasPS> PS(Map);
		GraphBuilder.AddPass(RDG_EVENT_NAME("Sprig.DemoCanvas"), Parameters, ERDGPassFlags::Raster,
			[Parameters, Size, Scissor, VS, PS](FRHICommandList& Cmd)
			{
				Cmd.SetViewport(0, 0, 0, (float)Size.X, (float)Size.Y, 1);
				Cmd.SetScissorRect(true, Scissor.Min.X, Scissor.Min.Y, Scissor.Max.X, Scissor.Max.Y);
				FGraphicsPipelineStateInitializer Pipeline;
				Cmd.ApplyCachedRenderTargets(Pipeline);
				Pipeline.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI();
				Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI();
				Pipeline.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI();
				Pipeline.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI;
				Pipeline.BoundShaderState.VertexShaderRHI = VS.GetVertexShader();
				Pipeline.BoundShaderState.PixelShaderRHI = PS.GetPixelShader();
				Pipeline.PrimitiveType = PT_TriangleList;
				SetGraphicsPipelineState(Cmd, Pipeline, 0);
				SetShaderParameters(Cmd, VS, VS.GetVertexShader(), *Parameters);
				SetShaderParameters(Cmd, PS, PS.GetPixelShader(), *Parameters);
				Cmd.DrawPrimitive(0, 1, 1);
			});
		return true;
	}
private:
	const uint64 Node;
};

TSharedPtr<const ISprigCanvasRenderer, ESPMode::ThreadSafe> MakeSprigDemoCanvasRenderer(uint64 Node)
{
	return MakeShared<FSprigDemoCanvasRenderer, ESPMode::ThreadSafe>(Node);
}
