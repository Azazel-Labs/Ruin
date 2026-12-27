// Ruin's paint pipeline as Unreal global shaders: Shaders/Private/RuinPaint.usf, its vertex and pixel entry
// points sharing one parameter struct.

#pragma once

#include "CoreMinimal.h"
#include "GlobalShader.h"
#include "ShaderCompilerCore.h"
#include "ShaderParameterStruct.h"

/** How many float4s the World of ruin_world.hlsl is. */
constexpr int32 RuinWorldRows = 14;

/** What a paint draw binds: Ruin's buffers and textures as RHI resources, set per draw inside a raster pass. */
BEGIN_SHADER_PARAMETER_STRUCT(FRuinPaintParameters, )
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinInstances)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinColors)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinColds)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinClips)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinStops)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinXforms)
	SHADER_PARAMETER_SRV(ByteAddressBuffer, RuinGlobals)
	SHADER_PARAMETER_TEXTURE(Texture2DArray, RuinAtlas)
	SHADER_PARAMETER_TEXTURE(Texture2D, RuinImages)
	SHADER_PARAMETER_TEXTURE(Texture2D, RuinPicture)
	SHADER_PARAMETER_TEXTURE(Texture2D, RuinLayer)
	SHADER_PARAMETER_TEXTURE(Texture2D, RuinMaskLayer)
	SHADER_PARAMETER(uint32, RuinPictureLevel)
	SHADER_PARAMETER(uint32, RuinFirstInstance)
	SHADER_PARAMETER(uint32, RuinGlobalsOffset)
	SHADER_PARAMETER(FVector4f, RuinSurfaceTransform)
	SHADER_PARAMETER(FVector2f, RuinSurfaceOrigin)
	// With FRuinWorldDim alone: the panel's World, in the order ruin_world.hlsl has it, and the scene's depth.
	SHADER_PARAMETER_ARRAY(FVector4f, RuinWorldPanel, [RuinWorldRows])
	SHADER_PARAMETER_TEXTURE(Texture2D, RuinWorldDepth)
	SHADER_PARAMETER_SAMPLER(SamplerState, RuinWorldDepthSampler)
	// The transform a backdrop's pixels are found in the view through.
	SHADER_PARAMETER(uint32, RuinWorldThrough)
END_SHADER_PARAMETER_STRUCT()

/** Ruin's math is naga's HLSL, which Ruin checks with dxc (HLSL 2018 and 2021), not fxc: compiled with dxc. */
inline void RuinCompilationEnvironment(FShaderCompilerEnvironment& OutEnvironment)
{
	OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC);
}

/** The page is a panel in the scene, drawn straight into the frame. */
class FRuinWorldDim : SHADER_PERMUTATION_BOOL("RUIN_WORLD");

/** The part of the paint shader a panel's run draws with (part_of in frame.rs): all of it, boxes, gradients, pictures, paths, or the boxes and text that no clip cuts. */
constexpr int32 RuinPartCount = 7;
class FRuinPartDim : SHADER_PERMUTATION_INT("RUIN_PART", RuinPartCount);

class FRuinPaintVS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinPaintVS);
	using FParameters = FRuinPaintParameters;
	SHADER_USE_PARAMETER_STRUCT(FRuinPaintVS, FGlobalShader);
	using FPermutationDomain = TShaderPermutationDomain<FRuinWorldDim>;

	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}

	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters& Parameters, FShaderCompilerEnvironment& OutEnvironment)
	{
		RuinCompilationEnvironment(OutEnvironment);
	}
};

/** What a panel in the scene draws besides its instances: what's under its glass, into a layer, or with FRuinMarkDim the pointer's mark. */
class FRuinMarkDim : SHADER_PERMUTATION_BOOL("RUIN_MARK");

class FRuinWorldShader : public FGlobalShader
{
public:
	using FParameters = FRuinPaintParameters;
	using FPermutationDomain = TShaderPermutationDomain<FRuinMarkDim>;
	FRuinWorldShader() = default;
	FRuinWorldShader(const ShaderMetaType::CompiledShaderInitializerType& Initializer) : FGlobalShader(Initializer) {}

	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}

	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters& Parameters, FShaderCompilerEnvironment& OutEnvironment)
	{
		RuinCompilationEnvironment(OutEnvironment);
		OutEnvironment.SetDefine(TEXT("RUIN_WORLD"), 1);
	}
};

class FRuinWorldVS : public FRuinWorldShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinWorldVS);
	SHADER_USE_PARAMETER_STRUCT(FRuinWorldVS, FRuinWorldShader);
};

class FRuinWorldPS : public FRuinWorldShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinWorldPS);
	SHADER_USE_PARAMETER_STRUCT(FRuinWorldPS, FRuinWorldShader);
};

class FRuinPaintPS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinPaintPS);
	using FParameters = FRuinPaintParameters;
	SHADER_USE_PARAMETER_STRUCT(FRuinPaintPS, FGlobalShader);
	using FPermutationDomain = TShaderPermutationDomain<FRuinWorldDim, FRuinPartDim>;

	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		const FPermutationDomain Permutation(Parameters.PermutationId);
		return (Permutation.Get<FRuinWorldDim>() || Permutation.Get<FRuinPartDim>() == 0) && IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}

	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters& Parameters, FShaderCompilerEnvironment& OutEnvironment)
	{
		RuinCompilationEnvironment(OutEnvironment);
	}
};
