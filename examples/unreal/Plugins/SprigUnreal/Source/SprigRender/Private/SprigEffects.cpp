#include "SprigEffects.h"
#include "SprigShaders.h"
#include "CommonRenderResources.h"
#include "PipelineStateCache.h"
#include "RenderGraphBuilder.h"
#include "RHIStaticStates.h"

BEGIN_SHADER_PARAMETER_STRUCT(FSprigFxParameters, )
	SHADER_PARAMETER_SRV(ByteAddressBuffer, SprigEffects)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, SprigEffectGlobals)
	SHADER_PARAMETER(uint32, SprigFirstEffect)
	SHADER_PARAMETER(uint32, SprigEffectGlobalsOffset)
	SHADER_PARAMETER(FVector4f, SprigSurfaceTransform)
	SHADER_PARAMETER(FVector2f, SprigSurfaceOrigin)
END_SHADER_PARAMETER_STRUCT()

class FSprigFxVS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FSprigFxVS);
	SHADER_USE_PARAMETER_STRUCT(FSprigFxVS, FGlobalShader);
	using FParameters = FSprigFxParameters;
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		SprigCompilationEnvironment(Out);
	}
};

class FSprigFxPS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FSprigFxPS);
	SHADER_USE_PARAMETER_STRUCT(FSprigFxPS, FGlobalShader);
	using FParameters = FSprigFxParameters;
	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}
	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out)
	{
		SprigCompilationEnvironment(Out);
	}
};

IMPLEMENT_GLOBAL_SHADER(FSprigFxVS, "/Plugin/SprigUnreal/Private/SprigFx.usf", "MainVS", SF_Vertex);
IMPLEMENT_GLOBAL_SHADER(FSprigFxPS, "/Plugin/SprigUnreal/Private/SprigFx.usf", "MainPS", SF_Pixel);

BEGIN_SHADER_PARAMETER_STRUCT(FSprigFxDrawParameters, )
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Instances)
	SHADER_PARAMETER_RDG_BUFFER_SRV(ByteAddressBuffer, Globals)
	RENDER_TARGET_BINDING_SLOTS()
END_SHADER_PARAMETER_STRUCT()

void AddSprigEffectPass(FRDGBuilder& GraphBuilder, FRDGTextureRef Target, FRDGBufferRef Instances,
	FRDGBufferRef Globals, const FSprigEffect& Draw, const FVector4f& SurfaceTransform, const FVector2f& SurfaceOrigin)
{
	if (Draw.Count == 0 || Draw.Scissor.IsEmpty())
	{
		return;
	}
	FSprigFxDrawParameters* Parameters = GraphBuilder.AllocParameters<FSprigFxDrawParameters>();
	Parameters->Instances = GraphBuilder.CreateSRV(Instances);
	Parameters->Globals = GraphBuilder.CreateSRV(Globals);
	Parameters->RenderTargets[0] = FRenderTargetBinding(Target, ERenderTargetLoadAction::ELoad);
	const FIntPoint Size = Target->Desc.Extent;
	const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
	TShaderMapRef<FSprigFxVS> VertexShader(ShaderMap);
	TShaderMapRef<FSprigFxPS> PixelShader(ShaderMap);
	GraphBuilder.AddPass(RDG_EVENT_NAME("Sprig.Effect"), Parameters, ERDGPassFlags::Raster,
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
			FSprigFxParameters Shader;
			Shader.SprigEffects = Parameters->Instances->GetRHI();
			Shader.SprigEffectGlobals = Parameters->Globals->GetRHI();
			Shader.SprigFirstEffect = Draw.First;
			Shader.SprigEffectGlobalsOffset = Draw.GlobalsOffset;
			Shader.SprigSurfaceTransform = SurfaceTransform;
			Shader.SprigSurfaceOrigin = SurfaceOrigin;
			SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Shader);
			SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), Shader);
			RHICmdList.DrawPrimitive(0, 2, Draw.Count);
		});
}
