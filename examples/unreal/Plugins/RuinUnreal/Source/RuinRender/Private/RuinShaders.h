// Ruin's paint pipeline as Unreal global shaders: Shaders/Private/RuinPaint.usf, its vertex and pixel entry
// points sharing one parameter struct.

#pragma once

#include "CoreMinimal.h"
#include "GlobalShader.h"
#include "ShaderCompilerCore.h"
#include "ShaderParameterStruct.h"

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
END_SHADER_PARAMETER_STRUCT()

/** Ruin's math is naga's HLSL, which Ruin checks with dxc (HLSL 2018 and 2021), not fxc: compiled with dxc. */
inline void RuinCompilationEnvironment(FShaderCompilerEnvironment& OutEnvironment)
{
	OutEnvironment.CompilerFlags.Add(CFLAG_ForceDXC);
}

class FRuinPaintVS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinPaintVS);
	using FParameters = FRuinPaintParameters;
	SHADER_USE_PARAMETER_STRUCT(FRuinPaintVS, FGlobalShader);

	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}

	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters& Parameters, FShaderCompilerEnvironment& OutEnvironment)
	{
		RuinCompilationEnvironment(OutEnvironment);
	}
};

class FRuinPaintPS : public FGlobalShader
{
public:
	DECLARE_GLOBAL_SHADER(FRuinPaintPS);
	using FParameters = FRuinPaintParameters;
	SHADER_USE_PARAMETER_STRUCT(FRuinPaintPS, FGlobalShader);

	static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters)
	{
		return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5);
	}

	static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters& Parameters, FShaderCompilerEnvironment& OutEnvironment)
	{
		RuinCompilationEnvironment(OutEnvironment);
	}
};
