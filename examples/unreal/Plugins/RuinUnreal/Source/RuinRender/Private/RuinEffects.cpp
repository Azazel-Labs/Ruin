#include "RuinEffects.h"
#include "RuinShaders.h"
#include "CommonRenderResources.h"
#include "PipelineStateCache.h"
#include "RenderGraphBuilder.h"
#include "RHIStaticStates.h"

BEGIN_SHADER_PARAMETER_STRUCT(FRuinFxParameters, )
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinEffects)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinEffectGlobals)
	SHADER_PARAMETER(uint32, RuinFirstEffect)
	SHADER_PARAMETER(uint32, RuinEffectGlobalsOffset)
	SHADER_PARAMETER(FVector4f, RuinSurfaceTransform)
	SHADER_PARAMETER(FVector2f, RuinSurfaceOrigin)
END_SHADER_PARAMETER_STRUCT()

class FRuinFxVS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinFxVS);
	SHADER_USE_PARAMETER_STRUCT(FRuinFxVS, FGlobalShader);
	using FParameters = FRuinFxParameters;
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		RuinCompilationEnvironment(Out);
	}
};

class FRuinFxPS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinFxPS);
	SHADER_USE_PARAMETER_STRUCT(FRuinFxPS, FGlobalShader);
	using FParameters = FRuinFxParameters;
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		RuinCompilationEnvironment(Out);
	}
};

IMPLEMENT_GLOBAL_SHADER(FRuinFxVS, "/Plugin/RuinUnreal/Private/RuinFx.usf", "MainVS", SF_Vertex);
IMPLEMENT_GLOBAL_SHADER(FRuinFxPS, "/Plugin/RuinUnreal/Private/RuinFx.usf", "MainPS", SF_Pixel);

BEGIN_SHADER_PARAMETER_STRUCT(FRuinFxDrawParameters, )
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Instances)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Globals)
	RENDER_TARGET_BINDING_SLOTS()
END_SHADER_PARAMETER_STRUCT()

void AddRuinEffectPass(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, FRDGBufferRef Instances,
	FRDGBufferRef Globals, const FRuinEffect& Draw, const FVector4f& SurfaceTransform, const FVector2f& SurfaceOrigin)
{
	if (Draw.Count == 0 || Draw.Scissor.IsEmpty())
	{
		return;
	}
	FRuinFxDrawParameters* Parameters = GraphBuilder.AllocParameters<FRuinFxDrawParameters>();
	Parameters->Instances = GraphBuilder.CreateSRV(Instances);
	Parameters->Globals = GraphBuilder.CreateSRV(Globals);
	Parameters->RenderTargets[0] = FRenderTargetBinding(Target, ERenderTargetLoadAction::ELoad);
	const FIntPoint Size = Target->Desc.Extent;
	const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
	TShaderMapRef<FRuinFxVS> VertexShader(ShaderMap);
	TShaderMapRef<FRuinFxPS> PixelShader(ShaderMap);
	GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.Effect"), Parameters, ERDGPassFlags::Raster,
		[Parameters, Size, Draw, VertexShader, PixelShader, SurfaceTransform, SurfaceOrigin](FRHICommandList& RHICmdList)
		{
			RHICmdList.SetViewport(0, 0, 0, (float)Size.X, (float)Size.Y, 1);
			RHICmdList.SetScissorRect(true, Draw.Scissor.Min.X, Draw.Scissor.Min.Y, Draw.Scissor.Max.X, Draw.Scissor.Max.Y);
			FGraphicsPipelineStateInitializer Pipeline;
			RHICmdList.ApplyCachedRenderTargets(Pipeline);
			Pipeline.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI();
			Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI();
			Pipeline.DepthStencilState = TStaticDepthStencilState<false, CF_Always>::GetRHI();
			Pipeline.BoundShaderState.VertexDeclarationRHI = GEmptyVertexDeclaration.VertexDeclarationRHI;
			Pipeline.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader();
			Pipeline.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader();
			Pipeline.PrimitiveType = PT_TriangleList;
			SetGraphicsPipelineState(RHICmdList, Pipeline, 0);
			FRuinFxParameters Shader;
			Shader.RuinEffects = Parameters->Instances->GetRHI();
			Shader.RuinEffectGlobals = Parameters->Globals->GetRHI();
			Shader.RuinFirstEffect = Draw.First;
			Shader.RuinEffectGlobalsOffset = Draw.GlobalsOffset;
			Shader.RuinSurfaceTransform = SurfaceTransform;
			Shader.RuinSurfaceOrigin = SurfaceOrigin;
			SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Shader);
			SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Shader);
			RHICmdList.DrawPrimitive(0, 2, Draw.Count);
		});
}
