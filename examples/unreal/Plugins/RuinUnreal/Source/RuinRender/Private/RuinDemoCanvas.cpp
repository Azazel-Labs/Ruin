#include "RuinDemoCanvas.h"
#include "RuinShaders.h"
#include "CommonRenderResources.h"
#include "PipelineStateCache.h"
#include "RenderGraphBuilder.h"
#include "RHIStaticStates.h"

BEGIN_SHADER_PARAMETER_STRUCT(FRuinDemoCanvasParameters, )
	SHADER_PARAMETER(FVector2f, RuinCanvasOrigin)
	SHADER_PARAMETER(uint32, RuinCanvasNode)
	RENDER_TARGET_BINDING_SLOTS()
END_SHADER_PARAMETER_STRUCT()

class FRuinDemoCanvasVS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinDemoCanvasVS);
	using FParameters = FRuinDemoCanvasParameters;
	SHADER_USE_PARAMETER_STRUCT(FRuinDemoCanvasVS, FGlobalShader);
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& P)
	{
		return IsFeatureLevelSupported(P.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		RuinCompilationEnvironment(Out);
	}
};
class FRuinDemoCanvasPS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinDemoCanvasPS);
	using FParameters = FRuinDemoCanvasParameters;
	SHADER_USE_PARAMETER_STRUCT(FRuinDemoCanvasPS, FGlobalShader);
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& P)
	{
		return IsFeatureLevelSupported(P.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		RuinCompilationEnvironment(Out);
	}
};
IMPLEMENT_GLOBAL_SHADER(FRuinDemoCanvasVS, "/Plugin/RuinUnreal/Private/RuinDemoCanvas.usf", "MainVS", SF_Vertex);
IMPLEMENT_GLOBAL_SHADER(FRuinDemoCanvasPS, "/Plugin/RuinUnreal/Private/RuinDemoCanvas.usf", "MainPS", SF_Pixel);

class FRuinDemoCanvasRenderer final : public IRuinCanvasRenderer
{
public:
	explicit FRuinDemoCanvasRenderer(uint64 InNode) : Node(InNode) {}
	virtual bool Draw(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, const FRuinCanvasPlace& Place) const override
	{
		if (Node != 0 && Node != Place.Node) { return false; }
		FRuinDemoCanvasParameters* Parameters = GraphBuilder.AllocParameters<FRuinDemoCanvasParameters>();
		Parameters->RuinCanvasOrigin = Place.Origin;
		Parameters->RuinCanvasNode = (uint32)Place.Node;
		Parameters->RenderTargets[0] = FRenderTargetBinding(Target, ERenderTargetLoadAction::ELoad);
		const FIntPoint Size = Target->Desc.Extent;
		const FIntRect Scissor = Place.Scissor;
		const FGlobalShaderMap* Map = GetGlobalShaderMap(GMaxRHIFeatureLevel);
		TShaderMapRef<FRuinDemoCanvasVS> VS(Map);
		TShaderMapRef<FRuinDemoCanvasPS> PS(Map);
		GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.DemoCanvas"), Parameters, ERDGPassFlags::Raster,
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

TSharedPtr<const IRuinCanvasRenderer, ESPMode::ThreadSafe> MakeRuinDemoCanvasRenderer(uint64 Node)
{
	return MakeShared<FRuinDemoCanvasRenderer, ESPMode::ThreadSafe>(Node);
}
