#include "RuinViews.h"
#include "RuinShaders.h"
#include "CommonRenderResources.h"
#include "GlobalRenderResources.h"
#include "PipelineStateCache.h"
#include "RenderGraphBuilder.h"
#include "RenderGraphUtils.h"
#include "RHIStaticStates.h"

namespace
{
	/** The pipelines, by the contract's numbers (RUIN_PIPELINE3D_BLOCK to RUIN_PIPELINE3D_HIDDEN). */
	enum : uint32
	{
		PipelineBlock,
		PipelineRound,
		PipelineMesh,
		PipelineFadedBlock,
		PipelineFadedRound,
		PipelineFadedMesh,
		PipelineFlat,
		PipelineHidden,
		PipelineCount
	};

	/** The vectors of a call's uniforms (RUIN_UNIFORMS3D_FLOATS, four at a time). */
	constexpr int32 CameraRows = 10;
	constexpr int32 CallWords = 10;
	constexpr int32 PassWords = 6;

	constexpr uint32 Strides[2][PipelineCount] = {
		{ 24, 16, 24, 24, 16, 24, 160, 160 },
		{ 96, 64, 0, 96, 64, 0, 0, 0 },
	};
}

/** What a draw of a view binds beside its vertices: its camera and the place of what it draws. */
BEGIN_SHADER_PARAMETER_STRUCT(FRuinViewParameters, )
	SHADER_PARAMETER_ARRAY(FVector4f, RuinCamera, [CameraRows])
END_SHADER_PARAMETER_STRUCT()

/** What a hidden line's color takes too: where solids end. */
BEGIN_SHADER_PARAMETER_STRUCT(FRuinHiddenParameters, )
	SHADER_PARAMETER_ARRAY(FVector4f, RuinCamera, [CameraRows])
	SHADER_PARAMETER_TEXTURE(Texture2D<float>, RuinFarSides)
END_SHADER_PARAMETER_STRUCT()

#define RUIN_VIEW_SHADER(Name, Entry, Frequency, Parameters_) \
	class Name : public FGlobalShader \
	{ \
	public: \
		DECLARE_GLOBAL_SHADER(Name); \
		using FParameters = Parameters_; \
		SHADER_USE_PARAMETER_STRUCT(Name, FGlobalShader); \
		static bool ShouldCompilePermutation(const FGlobalShaderPermutationParameters& Parameters) \
		{ \
			return IsFeatureLevelSupported(Parameters.Platform, ERHIFeatureLevel::SM5); \
		} \
		static void ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters&, FShaderCompilerEnvironment& Out) \
		{ \
			RuinCompilationEnvironment(Out); \
		} \
	}; \
	IMPLEMENT_GLOBAL_SHADER(Name, "/Plugin/RuinUnreal/Private/RuinView3D.usf", Entry, Frequency)

RUIN_VIEW_SHADER(FRuinBlockVS, "BlockVS", SF_Vertex, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinRoundVS, "RoundVS", SF_Vertex, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinMeshVS, "MeshVS", SF_Vertex, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinFlatVS, "FlatVS", SF_Vertex, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinHiddenVS, "HiddenVS", SF_Vertex, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinLitPS, "LitPS", SF_Pixel, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinFlatPS, "FlatPS", SF_Pixel, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinHiddenPS, "HiddenPS", SF_Pixel, FRuinHiddenParameters);
RUIN_VIEW_SHADER(FRuinBlockFarVS, "BlockFarVS", SF_Vertex, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinMeshFarVS, "MeshFarVS", SF_Vertex, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinFarPS, "FarPS", SF_Pixel, FRuinViewParameters);
RUIN_VIEW_SHADER(FRuinMeshFarPS, "MeshFarPS", SF_Pixel, FRuinViewParameters);

namespace
{
	/** How the pipelines' vertices are laid out: stream 0 has the vertices and stream 1 the instances, at Ruin's strides. */
	class FRuinViewLayouts : public FRenderResource
	{
	public:
		FVertexDeclarationRHIRef Block, Round, Mesh, Flat;

		virtual void InitRHI(FRHICommandListBase&) override
		{
			const auto Row = [](FVertexDeclarationElementList& Into, uint32 Stream, uint32 At, EVertexElementType Type, uint32 Stride)
			{
				Into.Add(FVertexElement((uint8)Stream, (uint8)At, Type, (uint8)Into.Num(), (uint16)Stride, Stream == 1));
			};
			FVertexDeclarationElementList Elements;
			Row(Elements, 0, 0, VET_Float3, Strides[0][PipelineBlock]);
			Row(Elements, 0, 12, VET_Float3, Strides[0][PipelineBlock]);
			for (uint32 At = 0; At < Strides[1][PipelineBlock]; At += 16)
			{
				Row(Elements, 1, At, VET_Float4, Strides[1][PipelineBlock]);
			}
			Block = PipelineStateCache::GetOrCreateVertexDeclaration(Elements);

			Elements.Reset();
			Row(Elements, 0, 0, VET_Float4, Strides[0][PipelineRound]);
			for (uint32 At = 0; At < Strides[1][PipelineRound]; At += 16)
			{
				Row(Elements, 1, At, VET_Float4, Strides[1][PipelineRound]);
			}
			Round = PipelineStateCache::GetOrCreateVertexDeclaration(Elements);

			// A color of four bytes, red first, and two directions of four signed ones.
			Elements.Reset();
			Row(Elements, 0, 0, VET_Float3, Strides[0][PipelineMesh]);
			Row(Elements, 0, 12, VET_UByte4N, Strides[0][PipelineMesh]);
			Row(Elements, 0, 16, VET_PackedNormal, Strides[0][PipelineMesh]);
			Row(Elements, 0, 20, VET_PackedNormal, Strides[0][PipelineMesh]);
			Mesh = PipelineStateCache::GetOrCreateVertexDeclaration(Elements);

			// The last sixteen bytes are integers, which Unreal has no type of four for.
			Elements.Reset();
			for (uint32 At = 0; At < 144; At += 16) { Row(Elements, 0, At, VET_Float4, Strides[0][PipelineFlat]); }
			for (uint32 At = 144; At < 160; At += 4) { Row(Elements, 0, At, VET_UInt, Strides[0][PipelineFlat]); }
			Flat = PipelineStateCache::GetOrCreateVertexDeclaration(Elements);
		}

		virtual void ReleaseRHI() override
		{
			Block.SafeRelease();
			Round.SafeRelease();
			Mesh.SafeRelease();
			Flat.SafeRelease();
		}
	};

	TGlobalResource<FRuinViewLayouts> GRuinViewLayouts;
}

TArray<FRuinViewPass> ReadRuinViews(const FRuinViewFrame& Frame)
{
	TArray<FRuinViewPass> Views;
	const TArray<uint32>& Data = Frame.Passes;
	const uint32 Cameras = Frame.Uniforms.Num() / (CameraRows * 4);
	int32 At = 0;
	while (At < Data.Num())
	{
		if (Data.Num() - At < PassWords) { return {}; }
		const uint32* D = Data.GetData() + At;
		FRuinViewPass View;
		View.Picture = D[0];
		View.Extent = FIntPoint((int32)D[1], (int32)D[2]);
		View.Samples = D[3];
		const uint32 Count = D[4], FarCount = D[5], Room = uint32((Data.Num() - At - PassWords) / CallWords);
		At += PassWords;
		if (View.Extent.X <= 0 || View.Extent.Y <= 0 || Count > Room || FarCount > Room - Count) { return {}; }
		for (uint32 C = 0; C < Count + FarCount; ++C, At += CallWords)
		{
			const uint32* E = Data.GetData() + At;
			const bool bFar = C >= Count;
			if (E[0] >= (bFar ? PipelineFadedBlock : PipelineCount) || E[1] >= Cameras) { return {}; }
			(bFar ? View.FarCalls : View.Calls).Add({ E[0], E[1], E[2], E[3], E[4], E[5], E[6], E[7], E[8], E[9] });
		}
		Views.Add(MoveTemp(View));
	}
	return Views;
}

BEGIN_SHADER_PARAMETER_STRUCT(FRuinViewCopyParameters, )
	RDG_BUFFER_ACCESS(Upload, ERHIAccess::CopySrc)
	RDG_BUFFER_ACCESS_ARRAY(Buffers)
END_SHADER_PARAMETER_STRUCT()

void AddRuinViewCopies(FRDGBuilder& GraphBuilder, const FRuinViewFrame& Frame, FRuinViewBuffers& Buffers)
{
	for (const uint32 Id : Frame.Drops) { Buffers.Remove(Id); }
	if (Frame.Writes.Num() == 0) { return; }
	FRDGBufferRef Upload = CreateUploadBuffer(GraphBuilder, TEXT("Ruin.ViewUpload"), sizeof(uint32), Frame.Bytes.Num() / sizeof(uint32),
		Frame.Bytes.GetData(), Frame.Bytes.Num(), ERDGInitialDataFlags::NoCopy);
	FRuinViewCopyParameters* Parameters = GraphBuilder.AllocParameters<FRuinViewCopyParameters>();
	Parameters->Upload = Upload;
	TArray<FRDGBufferRef> Dests;
	TArray<FRDGBufferRef> Written;
	for (const FRuinViewFrame::FWrite& W : Frame.Writes)
	{
		TRefCountPtr<FRDGPooledBuffer>& Had = Buffers.FindOrAdd(W.Buffer);
		FRDGBufferRef Dest;
		if (Had.IsValid())
		{
			Dest = GraphBuilder.RegisterExternalBuffer(Had);
		}
		else
		{
			// Ruin writes a new buffer whole, or what's drawn of it, so it isn't cleared. Nothing writes it as an unordered
			// one, but on Direct3D 12 Unreal keeps those that can't be in one big buffer that's only read, the upload's bytes
			// with them, and a buffer can't be copied to itself.
			FRDGBufferDesc Desc = FRDGBufferDesc::CreateBufferDesc(sizeof(uint32), W.BufferSize / sizeof(uint32));
			Desc.Usage = EBufferUsageFlags::Static | EBufferUsageFlags::UnorderedAccess | (W.bIndex ? EBufferUsageFlags::IndexBuffer : EBufferUsageFlags::VertexBuffer);
			Dest = GraphBuilder.CreateBuffer(Desc, W.bIndex ? TEXT("Ruin.ViewIndices") : TEXT("Ruin.ViewVertices"));
			Had = GraphBuilder.ConvertToExternalBuffer(Dest);
		}
		Dests.Add(Dest);
		if (!Written.Contains(Dest))
		{
			Written.Add(Dest);
			Parameters->Buffers.Emplace(Dest, ERHIAccess::CopyDest);
		}
	}
	GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.ViewCopy"), Parameters, ERDGPassFlags::Copy | ERDGPassFlags::NeverCull,
		[Parameters, &Frame, Dests = MoveTemp(Dests)](FRHICommandList& RHICmdList)
		{
			FRHIBuffer* Source = Parameters->Upload->GetRHI();
			for (int32 I = 0; I < Dests.Num(); ++I)
			{
				const FRuinViewFrame::FWrite& W = Frame.Writes[I];
				RHICmdList.CopyBufferRegion(Dests[I]->GetRHI(), W.Offset, Source, W.At, W.Size);
			}
		});
}

BEGIN_SHADER_PARAMETER_STRUCT(FRuinViewDrawParameters, )
	RDG_BUFFER_ACCESS_ARRAY(Buffers)
	RDG_TEXTURE_ACCESS(FarSides, ERHIAccess::SRVGraphics)
	RENDER_TARGET_BINDING_SLOTS()
END_SHADER_PARAMETER_STRUCT()

namespace
{
	/** A call with the graph's buffers. */
	struct FDraw
	{
		FRuinViewPass::FCall Call;
		FRDGBufferRef Vertices;
		FRDGBufferRef Instances;
		FRDGBufferRef Indices;
	};

	/** Calls with the graph's buffers, which Parameters is told of. */
	TArray<FDraw> ReadDraws(FRDGBuilder& GraphBuilder, const FRuinViewBuffers& Buffers, const TArray<FRuinViewPass::FCall>& Calls,
		FRuinViewDrawParameters* Parameters)
	{
		TArray<FDraw> Draws;
		TArray<FRDGBufferRef> Read;
		auto Reads = [&](uint32 Id) -> FRDGBufferRef
		{
			const TRefCountPtr<FRDGPooledBuffer>* Buffer = Buffers.Find(Id);
			if (!Buffer) { return nullptr; }
			FRDGBufferRef Registered = GraphBuilder.RegisterExternalBuffer(*Buffer);
			if (!Read.Contains(Registered))
			{
				Read.Add(Registered);
				Parameters->Buffers.Emplace(Registered, ERHIAccess::VertexOrIndexBuffer);
			}
			return Registered;
		};
		for (const FRuinViewPass::FCall& Call : Calls)
		{
			const bool bInstanced = Strides[1][Call.Pipeline] != 0;
			FDraw Draw = { Call, Reads(Call.Vertices), bInstanced ? Reads(Call.Instances) : nullptr, Reads(Call.Indices) };
			if (Draw.Vertices && Draw.Indices && (Draw.Instances || !bInstanced) && Call.IndexCount >= 3) { Draws.Add(Draw); }
		}
		return Draws;
	}

	/** The camera a call is drawn with, into Shader. */
	template <typename TParameters>
	void SetCamera(TParameters& Shader, const FRuinViewFrame& Frame, uint32 Uniforms)
	{
		const float* Camera = Frame.Uniforms.GetData() + Uniforms * CameraRows * 4;
		for (int32 Row = 0; Row < CameraRows; ++Row, Camera += 4)
		{
			Shader.RuinCamera[Row] = FVector4f(Camera[0], Camera[1], Camera[2], Camera[3]);
		}
	}

	void DrawIndexed(FRHICommandList& RHICmdList, const FDraw& Draw)
	{
		const FRuinViewPass::FCall& Call = Draw.Call;
		RHICmdList.SetStreamSource(0, Draw.Vertices->GetRHI(), Call.VerticesAt);
		if (Draw.Instances) { RHICmdList.SetStreamSource(1, Draw.Instances->GetRHI(), Call.InstancesAt); }
		const uint32 Vertices = (uint32(Draw.Vertices->Desc.GetSize()) - Call.VerticesAt) / Strides[0][Call.Pipeline];
		RHICmdList.DrawIndexedPrimitive(Draw.Indices->GetRHI(), 0, 0, Vertices, Call.FirstIndex, Call.IndexCount / 3, Call.InstanceCount);
	}

	/** The pass that draws where View's solids end, for the lines they hide: into a depth texture of its size, or null when it has none. */
	FRDGTextureRef AddFarPass(FRDGBuilder& GraphBuilder, const FRuinViewFrame& Frame, const FRuinViewBuffers& Buffers, const FRuinViewPass& View)
	{
		if (View.FarCalls.Num() == 0) { return nullptr; }
		FRuinViewDrawParameters* Parameters = GraphBuilder.AllocParameters<FRuinViewDrawParameters>();
		TArray<FDraw> Draws = ReadDraws(GraphBuilder, Buffers, View.FarCalls, Parameters);
		FRDGTextureRef Depth = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(View.Extent, PF_DepthStencil, FClearValueBinding::DepthFar,
			TexCreate_DepthStencilTargetable | TexCreate_ShaderResource), TEXT("Ruin.ViewFarSides"));
		Parameters->RenderTargets.DepthStencil = FDepthStencilBinding(Depth, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear,
			FExclusiveDepthStencil::DepthWrite_StencilWrite);
		const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
		TShaderMapRef<FRuinBlockFarVS> BlockVS(ShaderMap);
		TShaderMapRef<FRuinRoundVS> RoundVS(ShaderMap);
		TShaderMapRef<FRuinMeshFarVS> MeshVS(ShaderMap);
		TShaderMapRef<FRuinFarPS> FarPS(ShaderMap);
		TShaderMapRef<FRuinMeshFarPS> MeshPS(ShaderMap);
		const FIntPoint Size = View.Extent;
		GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.ViewFarSides %dx%d", Size.X, Size.Y), Parameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull,
			[&Frame, Draws = MoveTemp(Draws), Size, BlockVS, RoundVS, MeshVS, FarPS, MeshPS](FRHICommandList& RHICmdList)
			{
				RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)Size.X, (float)Size.Y, 1.0f);
				RHICmdList.SetScissorRect(false, 0, 0, 0, 0);
				FGraphicsPipelineStateInitializer Pipeline;
				RHICmdList.ApplyCachedRenderTargets(Pipeline);
				Pipeline.PrimitiveType = PT_TriangleList;
				Pipeline.BlendState = TStaticBlendState<>::GetRHI();
				Pipeline.DepthStencilState = TStaticDepthStencilState<true, CF_Greater>::GetRHI();
				for (const FDraw& Draw : Draws)
				{
					const uint32 Kind = Draw.Call.Pipeline;
					// A round's front faces, which are its near side. The shaders leave out those of the others.
					if (Kind == PipelineRound) { Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_CCW>::GetRHI(); }
					else { Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); }
					FRuinViewParameters Shader;
					SetCamera(Shader, Frame, Draw.Call.Uniforms);
					auto Bind = [&](FRHIVertexDeclaration* Layout, const auto& VertexShader, const auto& PixelShader)
					{
						Pipeline.BoundShaderState.VertexDeclarationRHI = Layout;
						Pipeline.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader();
						Pipeline.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader();
						SetGraphicsPipelineState(RHICmdList, Pipeline, 0);
						SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Shader);
					};
					switch (Kind)
					{
					case PipelineBlock: Bind(GRuinViewLayouts.Block, BlockVS, FarPS); break;
					case PipelineRound: Bind(GRuinViewLayouts.Round, RoundVS, FarPS); break;
					default: Bind(GRuinViewLayouts.Mesh, MeshVS, MeshPS); break;
					}
					DrawIndexed(RHICmdList, Draw);
				}
			});
		return Depth;
	}
}

void AddRuinViewPass(FRDGBuilder& GraphBuilder, const FRuinViewFrame& Frame, const FRuinViewBuffers& Buffers,
	FRuinViewPass&& View, FRDGTextureRef Target)
{
	FRDGTextureRef FarSides = AddFarPass(GraphBuilder, Frame, Buffers, View);
	FRuinViewDrawParameters* Parameters = GraphBuilder.AllocParameters<FRuinViewDrawParameters>();
	Parameters->FarSides = FarSides;
	TArray<FDraw> Draws = ReadDraws(GraphBuilder, Buffers, View.Calls, Parameters);

	const uint8 Samples = View.TargetSamples();
	FRDGTextureRef Color = Target;
	if (Samples > 1)
	{
		Color = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(View.Extent, PF_R8G8B8A8, FClearValueBinding::Transparent,
			TexCreate_RenderTargetable, 1, Samples), TEXT("Ruin.ViewSamples"));
		Parameters->RenderTargets[0] = FRenderTargetBinding(Color, Target, ERenderTargetLoadAction::EClear);
	}
	else
	{
		Parameters->RenderTargets[0] = FRenderTargetBinding(Target, ERenderTargetLoadAction::EClear);
	}
	// Depth is 1 at the near plane and 0 far away, as Unreal's own is, so far is what it's cleared to.
	FRDGTextureRef Depth = GraphBuilder.CreateTexture(FRDGTextureDesc::Create2D(View.Extent, PF_DepthStencil, FClearValueBinding::DepthFar,
		TexCreate_DepthStencilTargetable, 1, Samples), TEXT("Ruin.ViewDepth"));
	Parameters->RenderTargets.DepthStencil = FDepthStencilBinding(Depth, ERenderTargetLoadAction::EClear, ERenderTargetLoadAction::EClear,
		FExclusiveDepthStencil::DepthWrite_StencilWrite);

	const FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
	TShaderMapRef<FRuinBlockVS> BlockVS(ShaderMap);
	TShaderMapRef<FRuinRoundVS> RoundVS(ShaderMap);
	TShaderMapRef<FRuinMeshVS> MeshVS(ShaderMap);
	TShaderMapRef<FRuinFlatVS> FlatVS(ShaderMap);
	TShaderMapRef<FRuinHiddenVS> HiddenVS(ShaderMap);
	TShaderMapRef<FRuinLitPS> LitPS(ShaderMap);
	TShaderMapRef<FRuinFlatPS> FlatPS(ShaderMap);
	TShaderMapRef<FRuinHiddenPS> HiddenPS(ShaderMap);
	const FIntPoint Size = View.Extent;
	GraphBuilder.AddPass(RDG_EVENT_NAME("Ruin.View %dx%d", Size.X, Size.Y), Parameters, ERDGPassFlags::Raster | ERDGPassFlags::NeverCull,
		[&Frame, Draws = MoveTemp(Draws), Size, FarSides, BlockVS, RoundVS, MeshVS, FlatVS, HiddenVS, LitPS, FlatPS, HiddenPS](FRHICommandList& RHICmdList)
		{
			RHICmdList.SetViewport(0.0f, 0.0f, 0.0f, (float)Size.X, (float)Size.Y, 1.0f);
			RHICmdList.SetScissorRect(false, 0, 0, 0, 0);
			FGraphicsPipelineStateInitializer Pipeline;
			RHICmdList.ApplyCachedRenderTargets(Pipeline);
			Pipeline.PrimitiveType = PT_TriangleList;
			for (const FDraw& Draw : Draws)
			{
				const uint32 Kind = Draw.Call.Pipeline;
				if (Kind <= PipelineMesh) { Pipeline.BlendState = TStaticBlendState<>::GetRHI(); }
				else { Pipeline.BlendState = TStaticBlendState<CW_RGBA, BO_Add, BF_One, BF_InverseSourceAlpha, BO_Add, BF_One, BF_InverseSourceAlpha>::GetRHI(); }
				// What's flat leaves depth as it is, and hidden lines are drawn where something nearer is.
				if (Kind == PipelineHidden) { Pipeline.DepthStencilState = TStaticDepthStencilState<false, CF_Less>::GetRHI(); }
				else if (Kind == PipelineFlat) { Pipeline.DepthStencilState = TStaticDepthStencilState<false, CF_Greater>::GetRHI(); }
				else { Pipeline.DepthStencilState = TStaticDepthStencilState<true, CF_Greater>::GetRHI(); }
				// Front faces wind counterclockwise on the screen. A round's others would show through it when it's faded.
				if (Kind == PipelineRound || Kind == PipelineFadedRound) { Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_CW>::GetRHI(); }
				else { Pipeline.RasterizerState = TStaticRasterizerState<FM_Solid, CM_None>::GetRHI(); }

				FRuinViewParameters Shader;
				SetCamera(Shader, Frame, Draw.Call.Uniforms);
				auto Bind = [&](FRHIVertexDeclaration* Layout, const auto& VertexShader, const auto& PixelShader, const auto& PixelParameters)
				{
					Pipeline.BoundShaderState.VertexDeclarationRHI = Layout;
					Pipeline.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader();
					Pipeline.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader();
					SetGraphicsPipelineState(RHICmdList, Pipeline, 0);
					SetShaderParameters(RHICmdList, VertexShader, VertexShader.GetVertexShader(), Shader);
					SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), PixelParameters);
				};
				switch (Kind)
				{
				case PipelineBlock:
				case PipelineFadedBlock: Bind(GRuinViewLayouts.Block, BlockVS, LitPS, Shader); break;
				case PipelineRound:
				case PipelineFadedRound: Bind(GRuinViewLayouts.Round, RoundVS, LitPS, Shader); break;
				case PipelineMesh:
				case PipelineFadedMesh: Bind(GRuinViewLayouts.Mesh, MeshVS, LitPS, Shader); break;
				case PipelineFlat: Bind(GRuinViewLayouts.Flat, FlatVS, FlatPS, Shader); break;
				default:
				{
					FRuinHiddenParameters Hidden;
					SetCamera(Hidden, Frame, Draw.Call.Uniforms);
					// Black where no solid ends.
					Hidden.RuinFarSides = FarSides ? FarSides->GetRHI() : GBlackTexture->TextureRHI.GetReference();
					Bind(GRuinViewLayouts.Flat, HiddenVS, HiddenPS, Hidden);
					break;
				}
				}
				DrawIndexed(RHICmdList, Draw);
			}
		});
}
