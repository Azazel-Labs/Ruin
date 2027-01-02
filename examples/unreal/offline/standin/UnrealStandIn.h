// What RuinRender's C++ uses of Unreal Engine 5.8, enough of it to run the plugin's drawing without the engine: containers
// and math, the render graph, and the graphics commands, which go to ../src/gpu.rs. build.rs gives it the names of the
// engine's headers.
//
// It's written from how the engine's API is used, not from the engine's source. The render graph is strict where Unreal's is
// in a development build: a pass reaches only what its parameters name, in the way they say, and what nothing wrote reads as
// garbage. That it compiles here doesn't show that it compiles in Unreal.

#pragma once

#include <algorithm>
#include <array>
#include <climits>
#include <cmath>
#include <cstdarg>
#include <concepts>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <deque>
#include <functional>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <type_traits>
#include <typeinfo>
#include <utility>
#include <vector>

using uint8 = uint8_t;
using uint16 = uint16_t;
using int16 = int16_t;
using int32 = int32_t;
using uint32 = uint32_t;
using int64 = int64_t;
using uint64 = uint64_t;
using TCHAR = char;
#define TEXT(Text) Text
#define MAX_int32 INT32_MAX
#define MAX_uint32 UINT32_MAX
#define RUINRENDER_API
#define UE_LOG(Category, Level, ...) (std::printf(__VA_ARGS__), std::printf("\n"))

[[noreturn]] inline void StandInFail(const char* What, const char* Name, const char* File, int Line)
{
	std::fprintf(stderr, "%s:%d: %s%s%s\n", File, Line, What, Name[0] ? ": " : "", Name);
	std::abort();
}
#define check(Condition) ((Condition) ? void() : StandInFail("check(" #Condition ")", "", __FILE__, __LINE__))
#define StandInCheck(Condition, What, Name) ((Condition) ? void() : StandInFail(What, Name, __FILE__, __LINE__))

// The graphics card, by the numbers its things have there: ../src/gpu.rs.
extern "C"
{
	uint32 standin_buffer(uint64 Size);
	void standin_buffer_write(uint32 Buffer, uint64 Offset, const void* Data, uint64 Size);
	void standin_buffer_copy(uint32 To, uint64 ToOffset, uint32 From, uint64 FromOffset, uint64 Size);
	void standin_buffer_free(uint32 Buffer);
	uint32 standin_texture(uint32 Width, uint32 Height, uint32 Layers, uint32 Mips, uint32 Samples, uint32 Format, bool bSRGB, bool bTarget);
	void standin_texture_write(uint32 Texture, uint32 Mip, uint32 X, uint32 Y, uint32 Width, uint32 Height, const void* Data, uint32 Pitch);
	void standin_texture_copy(uint32 From, uint32 To, const uint32* FromXYSlice, const uint32* ToXYSlice, const uint32* SizeSlices);
	void standin_texture_read(uint32 Texture, uint8* Into);
	void standin_texture_free(uint32 Texture);
	struct FStandInPass
	{
		uint32 Color, Slice, Resolve, Depth;
		bool bClear, bClearDepth;
		float ClearColor[4];
	};
	void standin_pass_begin(const FStandInPass* Pass);
	void standin_pass_end();
	void standin_viewport(float X, float Y, float Width, float Height);
	void standin_scissor(bool bEnable, uint32 X, uint32 Y, uint32 Width, uint32 Height);
	struct FStandInAttribute
	{
		uint32 Stream, Offset, Type, Stride;
		bool bInstance;
	};
	struct FStandInPipeline
	{
		const char* Vertex;
		const char* Pixel;
		const FStandInAttribute* Attributes;
		uint32 AttributeCount;
		bool bStrip, bBlend, bDepthWrite;
		uint32 DepthTest, Cull;
	};
	void standin_pipeline(const FStandInPipeline* Pipeline);
	void standin_value(bool bPixel, const char* Name, const void* Data, uint64 Size);
	void standin_bind(bool bPixel, const char* Name, bool bTexture, uint32 Id);
	/** The one sampler it has: the nearest texel, held to the edges. */
	void standin_sampler(bool bPixel, const char* Name);
	void standin_stream(uint32 Stream, uint32 Buffer, uint32 Offset);
	void standin_draw(uint32 Vertices, uint32 Instances);
	void standin_draw_indexed(uint32 Indices, uint32 First, uint32 Count, uint32 Instances);
}

// Containers.

template <int32 N> struct TInlineAllocator {};
struct FDefaultAllocator {};

template <typename T> struct TConstArrayView
{
	const T* Data = nullptr;
	int32 Count = 0;
	TConstArrayView() = default;
	TConstArrayView(const T* InData, int32 InCount) : Data(InData), Count(InCount) {}
	template <typename A> requires requires(const A& Of) { { Of.GetData() } -> std::same_as<const T*>; Of.Num(); }
	TConstArrayView(const A& Of) : TConstArrayView(Of.GetData(), Of.Num()) {}
	const T* begin() const { return Data; }
	const T* end() const { return Data + Count; }
	const T* GetData() const { return Data; }
	int32 Num() const { return Count; }
	bool IsEmpty() const { return Count == 0; }
};

template <typename T, typename Allocator = FDefaultAllocator> class TArray
{
public:
	TArray() = default;
	TArray(const T* Data, int32 Count) : All(Data, Data + Count) {}
	TArray(std::initializer_list<T> Items) : All(Items) {}
	int32 Num() const { return int32(All.size()); }
	bool IsEmpty() const { return All.empty(); }
	T* GetData() { return All.data(); }
	const T* GetData() const { return All.data(); }
	T& operator[](int32 I) { check(I >= 0 && I < Num()); return All[I]; }
	const T& operator[](int32 I) const { check(I >= 0 && I < Num()); return All[I]; }
	T& Last() { check(!IsEmpty()); return All.back(); }
	const T& Last() const { check(!IsEmpty()); return All.back(); }
	int32 Add(const T& Item) { All.push_back(Item); return Num() - 1; }
	int32 Add(T&& Item) { All.push_back(std::move(Item)); return Num() - 1; }
	template <typename... A> int32 Emplace(A&&... Args) { All.emplace_back(std::forward<A>(Args)...); return Num() - 1; }
	int32 AddUnique(const T& Item)
	{
		const auto At = std::find(All.begin(), All.end(), Item);
		return At != All.end() ? int32(At - All.begin()) : Add(Item);
	}
	bool Contains(const T& Item) const { return std::find(All.begin(), All.end(), Item) != All.end(); }
	void Append(const T* Data, int32 Count) { All.insert(All.end(), Data, Data + Count); }
	void Reset() { All.clear(); }
	void SetNumZeroed(int32 Count) { All.resize(Count, T{}); }
	void SetNumUninitialized(int32 Count) { All.resize(Count); }
	auto begin() { return All.begin(); }
	auto end() { return All.end(); }
	auto begin() const { return All.begin(); }
	auto end() const { return All.end(); }

private:
	std::vector<T> All;
};

enum EInPlace { InPlace };
template <typename T, uint32 N> class TStaticArray
{
public:
	TStaticArray() = default;
	/** Each of them from Args. */
	template <typename... A> explicit TStaticArray(EInPlace, A&&... Args) { All.fill(T(std::forward<A>(Args)...)); }
	T& operator[](uint32 I) { check(I < N); return All[I]; }
	const T& operator[](uint32 I) const { check(I < N); return All[I]; }
	static constexpr int32 Num() { return int32(N); }

private:
	std::array<T, N> All{};
};

template <typename K, typename V> class TMap
{
public:
	V& FindOrAdd(const K& Key) { return All[Key]; }
	V* Find(const K& Key) { const auto At = All.find(Key); return At == All.end() ? nullptr : &At->second; }
	const V* Find(const K& Key) const { const auto At = All.find(Key); return At == All.end() ? nullptr : &At->second; }
	V FindRef(const K& Key) const { const V* Had = Find(Key); return Had ? *Had : V{}; }
	V& Add(const K& Key, V Value) { return All[Key] = std::move(Value); }
	int32 Remove(const K& Key) { return int32(All.erase(Key)); }

private:
	std::map<K, V> All;
};

template <typename T> class TOptional
{
public:
	TOptional() = default;
	TOptional(T Value) : Held(std::move(Value)) {}
	bool IsSet() const { return Held.has_value(); }
	explicit operator bool() const { return IsSet(); }
	const T& operator*() const { return GetValue(); }
	const T& GetValue() const { check(IsSet()); return *Held; }
	const T& Get(const T& Default) const { return Held ? *Held : Default; }

private:
	std::optional<T> Held;
};

template <typename Allocator = FDefaultAllocator> class TBitArray
{
public:
	TBitArray(bool bValue, int32 Count) : All(Count, bValue) {}
	std::vector<bool>::reference operator[](int32 I) { return All.at(I); }

private:
	std::vector<bool> All;
};

enum class ESPMode { NotThreadSafe, ThreadSafe };
template <typename T, ESPMode Mode = ESPMode::ThreadSafe> class TSharedPtr : public std::shared_ptr<T>
{
public:
	using std::shared_ptr<T>::shared_ptr;
	TSharedPtr(std::shared_ptr<T> In) : std::shared_ptr<T>(std::move(In)) {}
	bool IsValid() const { return this->get() != nullptr; }
};
template <typename T, ESPMode Mode = ESPMode::ThreadSafe, typename... A> std::shared_ptr<T> MakeShared(A&&... Args)
{
	return std::make_shared<T>(std::forward<A>(Args)...);
}
template <typename T> std::remove_reference_t<T>&& MoveTemp(T&& Value) { return std::move(Value); }

// Math.

struct FMath
{
	template <typename T> static T Max(T A, T B) { return A > B ? A : B; }
	template <typename T> static T Min(T A, T B) { return A < B ? A : B; }
	template <typename T> static T Min3(T A, T B, T C) { return Min(A, Min(B, C)); }
	template <typename T> static T Abs(T A) { return A < 0 ? -A : A; }
	static bool IsFinite(float A) { return std::isfinite(A); }
};
struct FMemory
{
	static void Memcpy(void* To, const void* From, size_t Size) { std::memcpy(To, From, Size); }
};
template <typename T> T Align(T Value, uint64 To) { return T((uint64(Value) + To - 1) / To * To); }

struct FIntPoint
{
	int32 X = 0, Y = 0;
	FIntPoint() = default;
	FIntPoint(int32 InX, int32 InY) : X(InX), Y(InY) {}
	static const FIntPoint ZeroValue;
	bool operator==(const FIntPoint&) const = default;
	FIntPoint operator+(FIntPoint B) const { return { X + B.X, Y + B.Y }; }
	FIntPoint operator-(FIntPoint B) const { return { X - B.X, Y - B.Y }; }
	FIntPoint ComponentMin(FIntPoint B) const { return { std::min(X, B.X), std::min(Y, B.Y) }; }
	FIntPoint ComponentMax(FIntPoint B) const { return { std::max(X, B.X), std::max(Y, B.Y) }; }
};
inline const FIntPoint FIntPoint::ZeroValue;
struct FIntVector
{
	int32 X = 0, Y = 0, Z = 0;
	FIntVector() = default;
	FIntVector(int32 InX, int32 InY, int32 InZ) : X(InX), Y(InY), Z(InZ) {}
	static const FIntVector ZeroValue;
};
inline const FIntVector FIntVector::ZeroValue;
struct FIntRect
{
	FIntPoint Min, Max;
	FIntRect() = default;
	FIntRect(FIntPoint InMin, FIntPoint InMax) : Min(InMin), Max(InMax) {}
	FIntRect(int32 X0, int32 Y0, int32 X1, int32 Y1) : Min(X0, Y0), Max(X1, Y1) {}
	int32 Width() const { return Max.X - Min.X; }
	int32 Height() const { return Max.Y - Min.Y; }
	bool IsEmpty() const { return Max.X <= Min.X || Max.Y <= Min.Y; }
	bool Contains(FIntPoint P) const { return P.X >= Min.X && P.X < Max.X && P.Y >= Min.Y && P.Y < Max.Y; }
	void Clip(const FIntRect& R)
	{
		Min = { std::clamp(Min.X, R.Min.X, R.Max.X), std::clamp(Min.Y, R.Min.Y, R.Max.Y) };
		Max = { std::clamp(Max.X, R.Min.X, R.Max.X), std::clamp(Max.Y, R.Min.Y, R.Max.Y) };
	}
	FIntRect& operator+=(FIntPoint By) { Min = Min + By; Max = Max + By; return *this; }
	FIntRect operator-(FIntPoint By) const { return { Min - By, Max - By }; }
	bool operator==(const FIntRect& R) const { return Min == R.Min && Max == R.Max; }
};
struct FUintVector2 { uint32 X = 0, Y = 0; FUintVector2() = default; FUintVector2(uint32 A, uint32 B) : X(A), Y(B) {} };
struct FUintVector4
{
	uint32 X = 0, Y = 0, Z = 0, W = 0;
	FUintVector4() = default;
	FUintVector4(uint32 A, uint32 B, uint32 C, uint32 D) : X(A), Y(B), Z(C), W(D) {}
};
struct FVector2f
{
	float X = 0, Y = 0;
	FVector2f() = default;
	FVector2f(float A, float B) : X(A), Y(B) {}
	explicit FVector2f(FIntPoint P) : X(float(P.X)), Y(float(P.Y)) {}
	static const FVector2f ZeroVector;
	FVector2f operator/(FVector2f B) const { return { X / B.X, Y / B.Y }; }
	FVector2f& operator-=(FVector2f B) { X -= B.X; Y -= B.Y; return *this; }
};
inline const FVector2f FVector2f::ZeroVector;
struct FVector3f
{
	float X = 0, Y = 0, Z = 0;
	FVector3f() = default;
	FVector3f(float A, float B, float C) : X(A), Y(B), Z(C) {}
};
struct FVector4f
{
	float X = 0, Y = 0, Z = 0, W = 0;
	FVector4f() = default;
	FVector4f(float A, float B, float C, float D) : X(A), Y(B), Z(C), W(D) {}
	explicit FVector4f(const FVector3f& V, float D = 1) : FVector4f(V.X, V.Y, V.Z, D) {}
	static FVector4f Zero() { return {}; }
};
/** One that takes rows, as Unreal's do. */
struct FMatrix44f { float M[4][4] = {}; };
struct FLinearColor
{
	float R = 0, G = 0, B = 0, A = 0;
	constexpr FLinearColor(float InR, float InG, float InB, float InA = 1) : R(InR), G(InG), B(InB), A(InA) {}
	static const FLinearColor Transparent;
};
inline const FLinearColor FLinearColor::Transparent(0, 0, 0, 0);
struct FColor
{
	uint8 R = 0, G = 0, B = 0, A = 0;
	FColor() = default;
	FColor(uint8 InR, uint8 InG, uint8 InB, uint8 InA = 255) : R(InR), G(InG), B(InB), A(InA) {}
	bool operator==(const FColor&) const = default;
	struct FText
	{
		char Text[40];
		const char* operator*() const { return Text; }
	};
	FText ToString() const
	{
		FText Out;
		std::snprintf(Out.Text, sizeof(Out.Text), "(R=%d,G=%d,B=%d,A=%d)", R, G, B, A);
		return Out;
	}
};

// What the graphics commands are of.

class FRefCounted
{
public:
	virtual ~FRefCounted() = default;
	void AddRef() const { ++Count; }
	void Release() const { if (--Count == 0) { delete this; } }

private:
	mutable int32 Count = 0;
};
template <typename T> class TRefCountPtr
{
public:
	TRefCountPtr() = default;
	TRefCountPtr(std::nullptr_t) {}
	TRefCountPtr(T* In) : Held(In) { if (Held) { Held->AddRef(); } }
	TRefCountPtr(const TRefCountPtr& In) : TRefCountPtr(In.Held) {}
	TRefCountPtr(TRefCountPtr&& In) noexcept : Held(std::exchange(In.Held, nullptr)) {}
	~TRefCountPtr() { if (Held) { Held->Release(); } }
	TRefCountPtr& operator=(TRefCountPtr In) noexcept { std::swap(Held, In.Held); return *this; }
	T* operator->() const { return Held; }
	operator T*() const { return Held; }
	T* GetReference() const { return Held; }
	bool IsValid() const { return Held != nullptr; }
	void SafeRelease() { *this = nullptr; }

private:
	T* Held = nullptr;
};

enum EPixelFormat { PF_Unknown, PF_R8G8B8A8, PF_B8G8R8A8, PF_G8, PF_DepthStencil, PF_DXT1, PF_DXT3, PF_DXT5, PF_BC4, PF_BC5, PF_BC7, PF_FloatRGBA, PF_R32_FLOAT, PF_BC6H, PF_MAX };
struct FPixelFormatInfo
{
	uint32 BlockSize, BlockBytes;
	bool Supported = true;
	uint64 GetBlockCountForHeight(uint32 H) const { return (H + BlockSize - 1) / BlockSize; }
	uint64 GetBlockCountForWidth(uint32 W) const { return (W + BlockSize - 1) / BlockSize; }
	uint64 Get2DImageSizeInBytes(uint32 W, uint32 H) const { return GetBlockCountForWidth(W) * GetBlockCountForHeight(H) * BlockBytes; }
};
inline const FPixelFormatInfo GPixelFormats[PF_MAX] = { { 1, 0 }, { 1, 4 }, { 1, 4 }, { 1, 1 }, { 1, 8 }, { 4, 8 }, { 4, 16 }, { 4, 16 }, { 4, 8 }, { 4, 16 }, { 4, 16 }, { 1, 8 }, { 1, 4 }, { 4, 16 } };

enum class ERHIAccess : uint32
{
	Unknown = 0, VertexOrIndexBuffer = 1, SRVGraphics = 2, SRVCompute = 4, SRVMask = 6, CopySrc = 8, CopyDest = 16, RTV = 32, UAV = 64,
	ResolveDst = 128, DSVWrite = 256
};
enum class ETextureCreateFlags : uint32
{
	None = 0, RenderTargetable = 1, ResolveTargetable = 2, DepthStencilTargetable = 4, ShaderResource = 8, SRGB = 16, TargetArraySlicesIndependently = 32
};
enum class EBufferUsageFlags : uint32
{
	None = 0, Static = 1, UnorderedAccess = 2, ShaderResource = 4, VertexBuffer = 8, IndexBuffer = 16, ByteAddressBuffer = 32
};
enum class ERDGPassFlags : uint32 { None = 0, Raster = 1, Copy = 2, NeverCull = 4 };
enum class ERDGInitialDataFlags : uint32 { None = 0, NoCopy = 1 };
template <typename E> constexpr bool StandInFlags = std::is_same_v<E, ERHIAccess> || std::is_same_v<E, ETextureCreateFlags>
	|| std::is_same_v<E, EBufferUsageFlags> || std::is_same_v<E, ERDGPassFlags>;
template <typename E, std::enable_if_t<StandInFlags<E>, int> = 0> constexpr E operator|(E A, E B) { return E(uint32(A) | uint32(B)); }
template <typename E, std::enable_if_t<StandInFlags<E>, int> = 0> constexpr bool StandInHas(E A, E B) { return (uint32(A) & uint32(B)) != 0; }
template <typename E> constexpr bool EnumHasAnyFlags(E Flags, E Any) { return StandInHas(Flags, Any); }
constexpr auto TexCreate_ShaderResource = ETextureCreateFlags::ShaderResource;
constexpr auto TexCreate_RenderTargetable = ETextureCreateFlags::RenderTargetable;
constexpr auto TexCreate_ResolveTargetable = ETextureCreateFlags::ResolveTargetable;
constexpr auto TexCreate_DepthStencilTargetable = ETextureCreateFlags::DepthStencilTargetable;
constexpr auto TexCreate_TargetArraySlicesIndependently = ETextureCreateFlags::TargetArraySlicesIndependently;

struct FClearValueBinding
{
	FLinearColor Color{ 0, 0, 0, 0 };
	float Depth = -1;
	FClearValueBinding() = default;
	explicit FClearValueBinding(FLinearColor InColor) : Color(InColor) {}
	explicit FClearValueBinding(float InDepth, uint32) : Depth(InDepth) {}
	static const FClearValueBinding None, Transparent, DepthFar;
};
inline const FClearValueBinding FClearValueBinding::None, FClearValueBinding::Transparent, FClearValueBinding::DepthFar(0.0f, 0);

enum class ETextureDimension : uint8 { Texture2D, Texture2DArray };
struct FStandInTextureDesc
{
	ETextureDimension Dimension = ETextureDimension::Texture2D;
	FIntPoint Extent;
	EPixelFormat Format = PF_Unknown;
	FClearValueBinding ClearValue;
	ETextureCreateFlags Flags = ETextureCreateFlags::None;
	uint8 NumMips = 1;
	uint8 NumSamples = 1;
	uint16 ArraySize = 1;
};

class FRHITexture : public FRefCounted
{
public:
	explicit FRHITexture(const FStandInTextureDesc& In) : Desc(In)
	{
		const auto Target = ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ResolveTargetable | ETextureCreateFlags::DepthStencilTargetable;
		Id = standin_texture(Desc.Extent.X, Desc.Extent.Y, Desc.ArraySize, Desc.NumMips, Desc.NumSamples, Desc.Format,
			StandInHas(Desc.Flags, ETextureCreateFlags::SRGB), StandInHas(Desc.Flags, Target));
	}
	~FRHITexture() override { standin_texture_free(Id); }
	const FStandInTextureDesc& GetDesc() const { return Desc; }
	uint32 GetNumMips() const { return Desc.NumMips; }
	FIntVector GetMipDimensions(uint8 Mip) const { return { std::max(Desc.Extent.X >> Mip, 1), std::max(Desc.Extent.Y >> Mip, 1), 1 }; }
	const FStandInTextureDesc Desc;
	uint32 Id;
};
using FTextureRHIRef = TRefCountPtr<FRHITexture>;
class FRHITextureReference : public FRefCounted
{
public:
	FTextureRHIRef Texture;
	FRHITexture* GetReferencedTexture() const { return Texture; }
};
using FTextureReferenceRHIRef = TRefCountPtr<FRHITextureReference>;

class FRHIBuffer : public FRefCounted
{
public:
	FRHIBuffer(uint64 InSize, EBufferUsageFlags InUsage, uint32 InStride) : Size(InSize), Usage(InUsage), Stride(InStride), Id(standin_buffer(InSize)) {}
	~FRHIBuffer() override { standin_buffer_free(Id); }
	const uint64 Size;
	const EBufferUsageFlags Usage;
	const uint32 Stride;
	const uint32 Id;
};
struct FRHIShaderResourceView { FRHIBuffer* Buffer = nullptr; };
struct FRHIUnorderedAccessView {};

struct FRHITextureCreateDesc : FStandInTextureDesc
{
	static FRHITextureCreateDesc Create2D(const TCHAR*, FIntPoint Size, EPixelFormat Format)
	{
		FRHITextureCreateDesc Desc;
		Desc.Extent = Size;
		Desc.Format = Format;
		return Desc;
	}
	FRHITextureCreateDesc& SetFlags(ETextureCreateFlags In) { Flags = In; return *this; }
	FRHITextureCreateDesc& SetClearValue(FClearValueBinding In) { ClearValue = In; return *this; }
	FRHITextureCreateDesc& SetInitialState(ERHIAccess) { return *this; }
	FRHITextureCreateDesc& SetInitActionInitializer() { return *this; }
};
struct FRHITextureSubresourceInitializer { void* Data; uint64 Stride; uint64 Size; };
class FRHITextureInitializer
{
public:
	explicit FRHITextureInitializer(const FRHITextureCreateDesc& In) : Desc(In)
	{
		// Rows further apart than their bytes, as graphics cards want them.
		Stride = Align(GPixelFormats[Desc.Format].GetBlockCountForWidth(Desc.Extent.X) * GPixelFormats[Desc.Format].BlockBytes + 1, 256);
		Bytes.resize(Stride * GPixelFormats[Desc.Format].GetBlockCountForHeight(Desc.Extent.Y));
	}
	FRHITextureSubresourceInitializer GetTexture2DSubresource(int32 Mip) { check(Mip == 0); return { Bytes.data(), Stride, Bytes.size() }; }
	FTextureRHIRef Finalize()
	{
		FTextureRHIRef Texture = new FRHITexture(Desc);
		standin_texture_write(Texture->Id, 0, 0, 0, Desc.Extent.X, Desc.Extent.Y, Bytes.data(), uint32(Stride));
		return Texture;
	}

private:
	FRHITextureCreateDesc Desc;
	uint64 Stride;
	std::vector<uint8> Bytes;
};

struct FUpdateTextureRegion2D
{
	uint32 DestX, DestY;
	int32 SrcX, SrcY;
	uint32 Width, Height;
	FUpdateTextureRegion2D(uint32 InDestX, uint32 InDestY, int32 InSrcX, int32 InSrcY, uint32 InWidth, uint32 InHeight)
		: DestX(InDestX), DestY(InDestY), SrcX(InSrcX), SrcY(InSrcY), Width(InWidth), Height(InHeight) {}
};
struct FRHICopyTextureInfo
{
	FIntVector Size, SourcePosition, DestPosition;
	uint32 SourceSliceIndex = 0, DestSliceIndex = 0, NumSlices = 1;
};

// Pipelines.

enum EColorWriteMask { CW_NONE, CW_RGBA = 15 };
enum EBlendOperation { BO_Add };
enum EBlendFactor { BF_Zero, BF_One, BF_InverseSourceAlpha };
enum ERasterizerFillMode { FM_Solid };
enum ERasterizerCullMode { CM_None, CM_CW, CM_CCW };
enum ECompareFunction { CF_Less, CF_LessEqual, CF_Greater, CF_GreaterEqual, CF_Equal, CF_NotEqual, CF_Never, CF_Always };
enum EPrimitiveType { PT_TriangleList, PT_TriangleStrip };
enum EVertexElementType { VET_Float3, VET_Float4, VET_UByte4N, VET_PackedNormal, VET_UInt };

struct FRHIBlendState { bool bBlend; };
template <EColorWriteMask Mask = CW_RGBA, EBlendOperation Op = BO_Add, EBlendFactor From = BF_One, EBlendFactor To = BF_Zero,
	EBlendOperation AlphaOp = BO_Add, EBlendFactor AlphaFrom = BF_One, EBlendFactor AlphaTo = BF_Zero>
struct TStaticBlendState
{
	static FRHIBlendState* GetRHI()
	{
		static_assert(Mask == CW_RGBA && From == BF_One && To != BF_One && AlphaFrom == From && AlphaTo == To, "gpu.rs hasn't this one");
		static FRHIBlendState State{ To == BF_InverseSourceAlpha };
		return &State;
	}
};
struct FRHIRasterizerState { ERasterizerCullMode Cull; };
template <ERasterizerFillMode Fill = FM_Solid, ERasterizerCullMode Cull = CM_None> struct TStaticRasterizerState
{
	static FRHIRasterizerState* GetRHI() { static FRHIRasterizerState State{ Cull }; return &State; }
};
enum ESamplerFilter { SF_Point, SF_Bilinear };
enum ESamplerAddressMode { AM_Wrap, AM_Clamp };
struct FRHISamplerState {};
template <ESamplerFilter Filter = SF_Point, ESamplerAddressMode U = AM_Clamp, ESamplerAddressMode V = AM_Clamp> struct TStaticSamplerState
{
	static FRHISamplerState* GetRHI()
	{
		static_assert(Filter == SF_Point && U == AM_Clamp && V == AM_Clamp, "gpu.rs hasn't this one");
		static FRHISamplerState State;
		return &State;
	}
};
struct FRHIDepthStencilState { bool bWrite; ECompareFunction Test; };
template <bool bWrite = true, ECompareFunction Test = CF_GreaterEqual> struct TStaticDepthStencilState
{
	static FRHIDepthStencilState* GetRHI() { static FRHIDepthStencilState State{ bWrite, Test }; return &State; }
};

struct FVertexElement
{
	uint8 StreamIndex, Offset;
	EVertexElementType Type;
	uint8 AttributeIndex;
	uint16 Stride;
	bool bUseInstanceIndex;
	FVertexElement(uint8 InStream, uint8 InOffset, EVertexElementType InType, uint8 InAttribute, uint16 InStride, bool bInstance = false)
		: StreamIndex(InStream), Offset(InOffset), Type(InType), AttributeIndex(InAttribute), Stride(InStride), bUseInstanceIndex(bInstance) {}
};
using FVertexDeclarationElementList = TArray<FVertexElement>;
class FRHIVertexDeclaration : public FRefCounted
{
public:
	FVertexDeclarationElementList Elements;
};
using FVertexDeclarationRHIRef = TRefCountPtr<FRHIVertexDeclaration>;
struct PipelineStateCache
{
	static FRHIVertexDeclaration* GetOrCreateVertexDeclaration(const FVertexDeclarationElementList& Elements)
	{
		// Unreal's list holds this many (MaxVertexElementCount).
		check(Elements.Num() <= 17);
		// Kept for as long as the program runs, as Unreal keeps them.
		auto* Made = new FRHIVertexDeclaration;
		Made->AddRef();
		Made->Elements = Elements;
		return Made;
	}
};

struct FRHICommandListBase {};
class FRenderResource
{
public:
	virtual ~FRenderResource() = default;
	virtual void InitRHI(FRHICommandListBase&) {}
	virtual void ReleaseRHI() {}
};
/** One that lasts as long as the program, made ready before the first frame and let go of at the end: Host.cpp does. */
inline std::vector<FRenderResource*>& StandInResources() { static std::vector<FRenderResource*> All; return All; }
template <typename T> class TGlobalResource : public T
{
public:
	TGlobalResource() { StandInResources().push_back(this); }
};
class FEmptyVertexDeclaration : public FRenderResource
{
public:
	FVertexDeclarationRHIRef VertexDeclarationRHI = new FRHIVertexDeclaration;
};
inline TGlobalResource<FEmptyVertexDeclaration> GEmptyVertexDeclaration;
class FTexture : public FRenderResource
{
public:
	FTextureRHIRef TextureRHI;
};
class FStandInBlackTexture : public FTexture
{
public:
	void InitRHI(FRHICommandListBase&) override
	{
		auto Desc = FRHITextureCreateDesc::Create2D(TEXT("Black"), FIntPoint(1, 1), PF_R8G8B8A8);
		Desc.SetFlags(ETextureCreateFlags::ShaderResource);
		TextureRHI = new FRHITexture(Desc);
		const uint8 Black[4] = { 0, 0, 0, 255 };
		standin_texture_write(TextureRHI->Id, 0, 0, 0, 1, 1, Black, 4);
	}
	void ReleaseRHI() override { TextureRHI.SafeRelease(); }
};
inline TGlobalResource<FStandInBlackTexture> GStandInBlackTexture;
inline FTexture* GBlackTexture = &GStandInBlackTexture;

// Shaders.

enum EShaderFrequency { SF_Vertex, SF_Pixel };
struct FRHIShader { std::string Name; EShaderFrequency Frequency; };
using FRHIVertexShader = FRHIShader;
using FRHIPixelShader = FRHIShader;

// Their variants ("permutations"): each dimension is a define in the shader, and a variant's number says what each of them is.

struct FShaderPermutationBool { using Type = bool; static constexpr int32 PermutationCount = 2; };
template <int32 Count> struct TShaderPermutationInt { using Type = int32; static constexpr int32 PermutationCount = Count; };
#define SHADER_PERMUTATION_BOOL(Define) public FShaderPermutationBool { public: static constexpr const TCHAR* DefineName = TEXT(Define); }
#define SHADER_PERMUTATION_INT(Define, Count) public TShaderPermutationInt<Count> { public: static constexpr const TCHAR* DefineName = TEXT(Define); }
template <typename... Dims> class TShaderPermutationDomain
{
public:
	static constexpr int32 PermutationCount = (1 * ... * Dims::PermutationCount);
	TShaderPermutationDomain() = default;
	explicit TShaderPermutationDomain(int32 Id)
	{
		check(Id >= 0 && Id < PermutationCount);
		((Values[At<Dims>()] = Id % Dims::PermutationCount, Id /= Dims::PermutationCount), ...);
	}
	template <typename D> void Set(typename D::Type Value)
	{
		check(int32(Value) >= 0 && int32(Value) < D::PermutationCount);
		Values[At<D>()] = int32(Value);
	}
	template <typename D> typename D::Type Get() const { return typename D::Type(Values[At<D>()]); }
	int32 ToDimensionValueId() const
	{
		int32 Id = 0, Step = 1;
		((Id += Values[At<Dims>()] * Step, Step *= Dims::PermutationCount), ...);
		return Id;
	}
	template <typename F> void StandInEach(F&& Do) const { (Do(Dims::DefineName, Values[At<Dims>()]), ...); }

private:
	template <typename D> static constexpr int32 At()
	{
		static_assert((std::is_same_v<D, Dims> || ...), "the shader hasn't this dimension");
		int32 I = 0;
		((std::is_same_v<D, Dims> ? false : (++I, true)) && ...);
		return I;
	}
	int32 Values[sizeof...(Dims) + 1] = {};
};

struct FGlobalShaderType { struct CompiledShaderInitializerType {}; };
struct FGlobalShader
{
	using ShaderMetaType = FGlobalShaderType;
	using FPermutationDomain = TShaderPermutationDomain<>;
	FGlobalShader() = default;
	explicit FGlobalShader(const ShaderMetaType::CompiledShaderInitializerType&) {}
};
struct FGlobalShaderMap {};
struct FGlobalShaderPermutationParameters { int32 Platform = 0, PermutationId = 0; };
enum { CFLAG_ForceDXC };
struct FShaderCompilerEnvironment
{
	TArray<int32> CompilerFlags;
	std::map<std::string, int32> Defines;
	void SetDefine(const TCHAR* Name, int32 Value) { Defines[Name] = Value; }
};
enum class ERHIFeatureLevel { SM5 };
inline ERHIFeatureLevel GMaxRHIFeatureLevel = ERHIFeatureLevel::SM5;
inline bool IsFeatureLevelSupported(int32, ERHIFeatureLevel) { return true; }
inline const FGlobalShaderMap* GetGlobalShaderMap(ERHIFeatureLevel) { static FGlobalShaderMap Map; return &Map; }

/** A shader class's variants, those it has compiled. */
struct FStandInShaders { std::map<int32, FRHIShader> Variants; };
/** A line for each shader any class has compiled: what run.py compiles. Its name, file, entry point, v or p, and defines. */
inline std::string& StandInShaderList() { static std::string List; return List; }
template <typename T> FStandInShaders StandInCompile(const char* File, const char* Entry, EShaderFrequency Frequency)
{
	FStandInShaders Made;
	const std::string Path(File);
	const size_t From = Path.rfind('/') + 1;
	const std::string Name = Path.substr(From, Path.rfind('.') - From);
	for (int32 Id = 0; Id < T::FPermutationDomain::PermutationCount; ++Id)
	{
		const FGlobalShaderPermutationParameters Parameters{ 0, Id };
		if (!T::ShouldCompilePermutation(Parameters)) { continue; }
		FShaderCompilerEnvironment Environment;
		typename T::FPermutationDomain(Id).StandInEach([&](const TCHAR* Define, int32 Value) { Environment.SetDefine(Define, Value); });
		T::ModifyCompilationEnvironment(Parameters, Environment);
		check(Environment.CompilerFlags.Contains(CFLAG_ForceDXC));
		FRHIShader& Shader = Made.Variants[Id] = { Name + "-" + Entry + "-" + std::to_string(Id), Frequency };
		std::string Line = Shader.Name + " " + Name + " " + Entry + (Frequency == SF_Vertex ? " v" : " p");
		for (const auto& [Define, Value] : Environment.Defines) { Line += " " + Define + "=" + std::to_string(Value); }
		StandInShaderList() += Line + "\n";
	}
	return Made;
}
#define DECLARE_GLOBAL_SHADER(Name) static FStandInShaders StandInShaders
#define SHADER_USE_PARAMETER_STRUCT(Name, Parent) \
	Name() = default; \
	Name(const ShaderMetaType::CompiledShaderInitializerType& Initializer) : Parent(Initializer) {} \
	static_assert(true)
#define IMPLEMENT_GLOBAL_SHADER(Name, File, Entry, Frequency) \
	FStandInShaders Name::StandInShaders = StandInCompile<Name>(File, Entry, Frequency)
template <typename T> class TShaderRef
{
public:
	using FShader = T;
	TShaderRef() = default;
	FRHIShader* GetVertexShader() const { check(Shader && Shader->Frequency == SF_Vertex); return Shader; }
	FRHIShader* GetPixelShader() const { check(Shader && Shader->Frequency == SF_Pixel); return Shader; }

protected:
	FRHIShader* Shader = nullptr;
};
template <typename T> class TShaderMapRef : public TShaderRef<T>
{
public:
	explicit TShaderMapRef(const FGlobalShaderMap* Map) : TShaderMapRef(Map, typename T::FPermutationDomain())
	{
		static_assert(T::FPermutationDomain::PermutationCount == 1, "which of its variants?");
	}
	TShaderMapRef(const FGlobalShaderMap*, const typename T::FPermutationDomain& Permutation)
	{
		const auto Found = T::StandInShaders.Variants.find(Permutation.ToDimensionValueId());
		StandInCheck(Found != T::StandInShaders.Variants.end(), "a shader's variant isn't compiled", typeid(T).name());
		this->Shader = &Found->second;
	}
};

// Parameters: each struct knows its members' names and kinds, as Unreal's do.

enum class EStandInKind { Value, BufferView, Texture, Sampler, GraphBufferView, GraphTexture, GraphBuffer, GraphTextureAccess, GraphBuffers, GraphTextures, Targets };
struct FStandInMember
{
	const char* Name;
	EStandInKind Kind;
	size_t At, Size;
	ERHIAccess Access;
};
#define BEGIN_SHADER_PARAMETER_STRUCT(StructName, Api) \
	struct StructName \
	{ \
		std::vector<FStandInMember> StandInMembers; \
		bool StandInAdd(const char* Name, EStandInKind Kind, const void* Member, size_t Size, ERHIAccess Access = ERHIAccess::Unknown) \
		{ \
			StandInMembers.push_back({ Name, Kind, size_t(static_cast<const char*>(Member) - reinterpret_cast<const char*>(this)), Size, Access }); \
			return true; \
		}
#define END_SHADER_PARAMETER_STRUCT() };
#define STANDIN_MEMBER(Type, Name, Kind, ...) Type Name{}; bool Name##Added = StandInAdd(#Name, EStandInKind::Kind, &Name, sizeof(Name), ##__VA_ARGS__);
#define SHADER_PARAMETER(Type, Name) STANDIN_MEMBER(Type, Name, Value)
#define SHADER_PARAMETER_ARRAY(Type, Name, Count) Type Name Count{}; bool Name##Added = StandInAdd(#Name, EStandInKind::Value, &Name, sizeof(Name));
#define SHADER_PARAMETER_SRV(Type, Name) STANDIN_MEMBER(FRHIShaderResourceView*, Name, BufferView)
#define SHADER_PARAMETER_TEXTURE(Type, Name) STANDIN_MEMBER(FRHITexture*, Name, Texture)
#define SHADER_PARAMETER_SAMPLER(Type, Name) STANDIN_MEMBER(FRHISamplerState*, Name, Sampler)
#define SHADER_PARAMETER_RDG_BUFFER_SRV(Type, Name) STANDIN_MEMBER(FRDGBufferSRVRef, Name, GraphBufferView)
#define SHADER_PARAMETER_RDG_TEXTURE(Type, Name) STANDIN_MEMBER(FRDGTextureRef, Name, GraphTexture)
#define RDG_BUFFER_ACCESS(Name, Access) STANDIN_MEMBER(FRDGBufferRef, Name, GraphBuffer, Access)
#define RDG_TEXTURE_ACCESS(Name, Access) STANDIN_MEMBER(FRDGTextureRef, Name, GraphTextureAccess, Access)
#define RDG_BUFFER_ACCESS_ARRAY(Name) STANDIN_MEMBER(TArray<FRDGBufferAccess>, Name, GraphBuffers)
#define RDG_TEXTURE_ACCESS_ARRAY(Name) STANDIN_MEMBER(TArray<FRDGTextureAccess>, Name, GraphTextures)
#define RENDER_TARGET_BINDING_SLOTS() STANDIN_MEMBER(FRenderTargetBindingSlots, RenderTargets, Targets)

// The render graph.

/** Something of the graph's: only a pass whose parameters name it reaches it, for what they say. */
class FRDGResource
{
public:
	const TCHAR* Name = "";
	/** What the pass that runs may do with it. */
	ERHIAccess Now = ERHIAccess::Unknown;
	bool bWritten = false;
	virtual ~FRDGResource() = default;

protected:
	void Reach() const { StandInCheck(Now != ERHIAccess::Unknown, "a pass reaches what its parameters don't name", Name); }
};
using FRDGTextureDesc_Flags = ETextureCreateFlags;
struct FRDGTextureDesc : FStandInTextureDesc
{
	static FRDGTextureDesc Create2D(FIntPoint Extent, EPixelFormat Format, FClearValueBinding Clear, ETextureCreateFlags Flags, uint8 Mips = 1, uint8 Samples = 1)
	{
		FRDGTextureDesc Desc;
		Desc.Extent = Extent;
		Desc.Format = Format;
		Desc.ClearValue = Clear;
		Desc.Flags = Flags;
		Desc.NumMips = Mips;
		Desc.NumSamples = Samples;
		return Desc;
	}
	static FRDGTextureDesc Create2DArray(FIntPoint Extent, EPixelFormat Format, FClearValueBinding Clear, ETextureCreateFlags Flags, uint16 Layers)
	{
		FRDGTextureDesc Desc = Create2D(Extent, Format, Clear, Flags);
		Desc.Dimension = ETextureDimension::Texture2DArray;
		Desc.ArraySize = Layers;
		return Desc;
	}
};
class IPooledRenderTarget : public FRefCounted
{
public:
	FTextureRHIRef Texture;
	FStandInTextureDesc GetDesc() const { return Texture->Desc; }
};
class FRDGTexture : public FRDGResource
{
public:
	FRDGTextureDesc Desc;
	FTextureRHIRef Texture;
	TRefCountPtr<IPooledRenderTarget> Pooled;
	FRHITexture* GetRHI() const { Reach(); return Texture; }
};
using FRDGTextureRef = FRDGTexture*;

struct FRDGBufferDesc
{
	uint32 BytesPerElement = 1, NumElements = 1;
	EBufferUsageFlags Usage = EBufferUsageFlags::None;
	uint64 GetSize() const { return uint64(BytesPerElement) * NumElements; }
	static FRDGBufferDesc CreateByteAddressDesc(uint32 Bytes)
	{
		check(Bytes % 4 == 0);
		return { 4, Bytes / 4, EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::ByteAddressBuffer };
	}
	static FRDGBufferDesc CreateBufferDesc(uint32 BytesPerElement, uint32 NumElements)
	{
		return { BytesPerElement, NumElements, EBufferUsageFlags::Static | EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | EBufferUsageFlags::VertexBuffer };
	}
};
class FRDGPooledBuffer : public FRefCounted
{
public:
	FRDGBufferDesc Desc;
	TRefCountPtr<FRHIBuffer> Buffer;
};
class FRDGBuffer : public FRDGResource
{
public:
	FRDGBufferDesc Desc;
	TRefCountPtr<FRHIBuffer> Buffer;
	TRefCountPtr<FRDGPooledBuffer> Pooled;
	FRHIBuffer* GetRHI() const { Reach(); return Buffer; }
};
using FRDGBufferRef = FRDGBuffer*;
class FRDGBufferSRV
{
public:
	FRDGBufferRef Parent;
	mutable FRHIShaderResourceView View;
	FRHIShaderResourceView* GetRHI() const { View.Buffer = Parent->GetRHI(); return &View; }
};
using FRDGBufferSRVRef = FRDGBufferSRV*;
struct FRDGBufferUAV { FRDGBufferRef Parent; };
using FRDGBufferUAVRef = FRDGBufferUAV*;
struct FRDGBufferAccess
{
	FRDGBufferRef Resource;
	ERHIAccess Access;
	FRDGBufferAccess(FRDGBufferRef In, ERHIAccess InAccess) : Resource(In), Access(InAccess) {}
};
struct FRDGTextureAccess
{
	FRDGTextureRef Resource;
	ERHIAccess Access;
	FRDGTextureAccess(FRDGTextureRef In, ERHIAccess InAccess) : Resource(In), Access(InAccess) {}
};

enum class ERenderTargetLoadAction : uint8 { ENoAction, ELoad, EClear };
struct FRenderTargetBinding
{
	FRDGTextureRef Texture = nullptr, Resolve = nullptr;
	ERenderTargetLoadAction Load = ERenderTargetLoadAction::ENoAction;
	uint32 Slice = 0;
	FRenderTargetBinding() = default;
	FRenderTargetBinding(FRDGTextureRef In, ERenderTargetLoadAction InLoad) : Texture(In), Load(InLoad) {}
	FRenderTargetBinding(FRDGTextureRef In, FRDGTextureRef InResolve, ERenderTargetLoadAction InLoad) : Texture(In), Resolve(InResolve), Load(InLoad) {}
};
struct FExclusiveDepthStencil { enum Type { DepthNop_StencilNop, DepthRead_StencilRead, DepthWrite_StencilWrite }; };
struct FDepthStencilBinding
{
	FRDGTextureRef Texture = nullptr;
	ERenderTargetLoadAction Load = ERenderTargetLoadAction::ENoAction;
	bool bWrite = false;
	FDepthStencilBinding() = default;
	FDepthStencilBinding(FRDGTextureRef In, ERenderTargetLoadAction InDepth, ERenderTargetLoadAction, FExclusiveDepthStencil::Type Access)
		: Texture(In), Load(InDepth), bWrite(Access == FExclusiveDepthStencil::DepthWrite_StencilWrite) {}
};
struct FRenderTargetBindingSlots
{
	FRenderTargetBinding Slots[8];
	FDepthStencilBinding DepthStencil;
	FRenderTargetBinding& operator[](int32 I) { return Slots[I]; }
};

struct FGraphicsPipelineStateInitializer
{
	struct
	{
		FRHIVertexDeclaration* VertexDeclarationRHI = nullptr;
		FRHIShader* VertexShaderRHI = nullptr;
		FRHIShader* PixelShaderRHI = nullptr;
	} BoundShaderState;
	FRHIBlendState* BlendState = nullptr;
	FRHIRasterizerState* RasterizerState = nullptr;
	FRHIDepthStencilState* DepthStencilState = nullptr;
	EPrimitiveType PrimitiveType = PT_TriangleList;
	bool bTargets = false;
};

enum ERangeCompressionMode { RCM_UNorm };
struct FReadSurfaceDataFlags
{
	explicit FReadSurfaceDataFlags(ERangeCompressionMode) {}
	void SetLinearToGamma(bool) {}
};

class FRHICommandList : public FRHICommandListBase
{
public:
	/** The depth the pass that runs may write: what a pipeline that does is held to. */
	bool bDepth = false;
	void SetViewport(float X0, float Y0, float Z0, float X1, float Y1, float Z1)
	{
		check(Z0 == 0 && Z1 == 1);
		standin_viewport(X0, Y0, X1 - X0, Y1 - Y0);
	}
	void SetScissorRect(bool bEnable, uint32 X0, uint32 Y0, uint32 X1, uint32 Y1) { standin_scissor(bEnable, X0, Y0, X1 - X0, Y1 - Y0); }
	void ApplyCachedRenderTargets(FGraphicsPipelineStateInitializer& Pipeline) { Pipeline.bTargets = true; }
	void SetStreamSource(uint32 Stream, FRHIBuffer* Buffer, uint32 Offset)
	{
		check(StandInHas(Buffer->Usage, EBufferUsageFlags::VertexBuffer));
		standin_stream(Stream, Buffer->Id, Offset);
	}
	void DrawPrimitive(uint32 First, uint32 Primitives, uint32 Instances)
	{
		check(First == 0);
		standin_draw(bStrip ? Primitives + 2 : Primitives * 3, Instances);
	}
	void DrawIndexedPrimitive(FRHIBuffer* Indices, int32 BaseVertex, uint32 FirstInstance, uint32 NumVertices, uint32 StartIndex, uint32 Primitives, uint32 Instances)
	{
		check(StandInHas(Indices->Usage, EBufferUsageFlags::IndexBuffer) && Indices->Stride == 4);
		check(BaseVertex == 0 && FirstInstance == 0 && NumVertices > 0 && !bStrip);
		standin_draw_indexed(Indices->Id, StartIndex, Primitives * 3, Instances);
	}
	void CopyBufferRegion(FRHIBuffer* To, uint64 ToOffset, FRHIBuffer* From, uint64 FromOffset, uint64 Size)
	{
		check(ToOffset + Size <= To->Size && FromOffset + Size <= From->Size);
		standin_buffer_copy(To->Id, ToOffset, From->Id, FromOffset, Size);
	}
	void UpdateTexture2D(FRHITexture* Texture, uint32 Mip, const FUpdateTextureRegion2D& R, uint32 Pitch, const uint8* Data)
	{
		check(R.SrcX == 0 && R.SrcY == 0);
		standin_texture_write(Texture->Id, Mip, R.DestX, R.DestY, R.Width, R.Height, Data, Pitch);
	}
	void CopyTexture(FRHITexture* From, FRHITexture* To, const FRHICopyTextureInfo& Copy)
	{
		check(From->Desc.Format == To->Desc.Format);
		const bool bWhole = Copy.Size.X == 0;
		const uint32 A[3] = { uint32(Copy.SourcePosition.X), uint32(Copy.SourcePosition.Y), Copy.SourceSliceIndex };
		const uint32 B[3] = { uint32(Copy.DestPosition.X), uint32(Copy.DestPosition.Y), Copy.DestSliceIndex };
		const uint32 Size[3] = { uint32(bWhole ? From->Desc.Extent.X : Copy.Size.X), uint32(bWhole ? From->Desc.Extent.Y : Copy.Size.Y), Copy.NumSlices };
		standin_texture_copy(From->Id, To->Id, A, B, Size);
	}
	FTextureRHIRef CreateTexture(const FRHITextureCreateDesc& Desc) { return new FRHITexture(Desc); }
	FRHITextureInitializer CreateTextureInitializer(const FRHITextureCreateDesc& Desc) { return FRHITextureInitializer(Desc); }
	void ReadSurfaceData(FRHITexture* Texture, FIntRect Rect, TArray<FColor>& Out, const FReadSurfaceDataFlags&)
	{
		check(Rect.Min == FIntPoint::ZeroValue && Rect.Max == Texture->Desc.Extent);
		std::vector<uint8> Bytes(size_t(Rect.Max.X) * Rect.Max.Y * 4);
		standin_texture_read(Texture->Id, Bytes.data());
		Out.Reset();
		const bool bBGRA = Texture->Desc.Format == PF_B8G8R8A8;
		for (size_t I = 0; I < Bytes.size(); I += 4) { Out.Add(FColor(Bytes[I + (bBGRA ? 2 : 0)], Bytes[I + 1], Bytes[I + (bBGRA ? 0 : 2)], Bytes[I + 3])); }
	}

private:
	friend void SetGraphicsPipelineState(FRHICommandList&, const FGraphicsPipelineStateInitializer&, uint32);
	bool bStrip = false;
};
using FRHICommandListImmediate = FRHICommandList;

inline void SetGraphicsPipelineState(FRHICommandList& Commands, const FGraphicsPipelineStateInitializer& P, uint32)
{
	check(P.bTargets && P.BlendState && P.RasterizerState && P.DepthStencilState);
	check(P.BoundShaderState.VertexDeclarationRHI && P.BoundShaderState.VertexShaderRHI && P.BoundShaderState.PixelShaderRHI);
	check(Commands.bDepth || !P.DepthStencilState->bWrite);
	std::vector<FStandInAttribute> Attributes;
	for (const FVertexElement& E : P.BoundShaderState.VertexDeclarationRHI->Elements)
	{
		check(E.AttributeIndex == Attributes.size());
		Attributes.push_back({ E.StreamIndex, E.Offset, uint32(E.Type), E.Stride, E.bUseInstanceIndex });
	}
	Commands.bStrip = P.PrimitiveType == PT_TriangleStrip;
	const FStandInPipeline Pipeline = { P.BoundShaderState.VertexShaderRHI->Name.c_str(), P.BoundShaderState.PixelShaderRHI->Name.c_str(),
		Attributes.data(), uint32(Attributes.size()), Commands.bStrip, P.BlendState->bBlend, P.DepthStencilState->bWrite,
		uint32(P.DepthStencilState->Test), uint32(P.RasterizerState->Cull) };
	standin_pipeline(&Pipeline);
}

/** What isn't set is left out, as Unreal allows where the shader doesn't read it: gpu.rs stops when it does. */
template <typename TShader, typename TParameters>
void SetShaderParameters(FRHICommandList&, const TShaderRef<TShader>&, FRHIShader* Shader, const TParameters& Parameters)
{
	static_assert(std::is_same_v<TParameters, typename TShader::FParameters>, "a shader's own parameters");
	const bool bPixel = Shader->Frequency == SF_Pixel;
	for (const FStandInMember& M : Parameters.StandInMembers)
	{
		const char* At = reinterpret_cast<const char*>(&Parameters) + M.At;
		if (M.Kind == EStandInKind::Value) { standin_value(bPixel, M.Name, At, M.Size); }
		else if (M.Kind == EStandInKind::BufferView)
		{
			const auto* View = *reinterpret_cast<FRHIShaderResourceView* const*>(At);
			if (!View) { continue; }
			StandInCheck(View->Buffer, "a shader's buffer isn't set", M.Name);
			check(StandInHas(View->Buffer->Usage, EBufferUsageFlags::ByteAddressBuffer));
			standin_bind(bPixel, M.Name, false, View->Buffer->Id);
		}
		else if (M.Kind == EStandInKind::Texture)
		{
			const auto* Texture = *reinterpret_cast<FRHITexture* const*>(At);
			if (!Texture) { continue; }
			StandInCheck(StandInHas(Texture->Desc.Flags, ETextureCreateFlags::ShaderResource), "it isn't made for shaders to read", M.Name);
			standin_bind(bPixel, M.Name, true, Texture->Id);
		}
		else if (M.Kind == EStandInKind::Sampler && *reinterpret_cast<FRHISamplerState* const*>(At)) { standin_sampler(bPixel, M.Name); }
	}
}

class FRDGBuilder
{
public:
	FRHICommandListImmediate& RHICmdList;
	explicit FRDGBuilder(FRHICommandListImmediate& Commands) : RHICmdList(Commands) {}
	~FRDGBuilder() { check(bExecuted); }

	FRDGTextureRef CreateTexture(const FRDGTextureDesc& Desc, const TCHAR* Name)
	{
		auto* Made = Own<FRDGTexture>();
		Made->Name = Name;
		Made->Desc = Desc;
		Made->Texture = new FRHITexture(Desc);
		return Made;
	}
	FRDGBufferRef CreateBuffer(const FRDGBufferDesc& Desc, const TCHAR* Name)
	{
		auto* Made = Own<FRDGBuffer>();
		Made->Name = Name;
		Made->Desc = Desc;
		Made->Buffer = new FRHIBuffer(Desc.GetSize(), Desc.Usage, Desc.BytesPerElement);
		return Made;
	}
	/** The one texture the graph has for Pooled, however often it's asked. */
	FRDGTextureRef RegisterExternalTexture(const TRefCountPtr<IPooledRenderTarget>& Pooled)
	{
		check(Pooled.IsValid());
		FRDGTextureRef& Had = Textures[Pooled->Texture.GetReference()];
		if (!Had)
		{
			Had = Own<FRDGTexture>();
			static_cast<FStandInTextureDesc&>(Had->Desc) = Pooled->Texture->Desc;
			Had->Name = "an external texture";
			Had->Texture = Pooled->Texture;
			Had->Pooled = Pooled;
			Had->bWritten = true;
		}
		return Had;
	}
	FRDGBufferRef RegisterExternalBuffer(const TRefCountPtr<FRDGPooledBuffer>& Pooled)
	{
		check(Pooled.IsValid());
		FRDGBufferRef& Had = Buffers[Pooled->Buffer.GetReference()];
		if (!Had)
		{
			Had = Own<FRDGBuffer>();
			Had->Desc = Pooled->Desc;
			Had->Name = "an external buffer";
			Had->Buffer = Pooled->Buffer;
			Had->Pooled = Pooled;
			Had->bWritten = true;
		}
		return Had;
	}
	TRefCountPtr<IPooledRenderTarget> ConvertToExternalTexture(FRDGTextureRef Texture)
	{
		if (!Texture->Pooled)
		{
			Texture->Pooled = new IPooledRenderTarget;
			Texture->Pooled->Texture = Texture->Texture;
			Textures[Texture->Texture.GetReference()] = Texture;
		}
		return Texture->Pooled;
	}
	TRefCountPtr<FRDGPooledBuffer> ConvertToExternalBuffer(FRDGBufferRef Buffer)
	{
		if (!Buffer->Pooled)
		{
			Buffer->Pooled = new FRDGPooledBuffer;
			Buffer->Pooled->Desc = Buffer->Desc;
			Buffer->Pooled->Buffer = Buffer->Buffer;
			Buffers[Buffer->Buffer.GetReference()] = Buffer;
		}
		return Buffer->Pooled;
	}
	FRDGBufferSRVRef CreateSRV(FRDGBufferRef Buffer)
	{
		check(StandInHas(Buffer->Desc.Usage, EBufferUsageFlags::ShaderResource));
		auto* Made = Own<FRDGBufferSRV>();
		Made->Parent = Buffer;
		return Made;
	}
	FRDGBufferUAVRef CreateUAV(FRDGBufferRef Buffer)
	{
		check(StandInHas(Buffer->Desc.Usage, EBufferUsageFlags::UnorderedAccess));
		auto* Made = Own<FRDGBufferUAV>();
		Made->Parent = Buffer;
		return Made;
	}
	void SetTextureAccessFinal(FRDGTextureRef, ERHIAccess) {}
	template <typename T> T* AllocParameters() { return Own<T>(); }
	template <typename T, typename... A> T* AllocObject(A&&... Args)
	{
		auto Made = std::make_shared<T>(std::forward<A>(Args)...);
		Owned.push_back(Made);
		return Made.get();
	}

	template <typename TParameters, typename TRun> void AddPass(std::string Name, const TParameters* Parameters, ERDGPassFlags Flags, TRun&& Run)
	{
		FPass Pass;
		Pass.Name = std::move(Name);
		Pass.bRaster = StandInHas(Flags, ERDGPassFlags::Raster);
		Pass.Run = std::forward<TRun>(Run);
		Read(Pass, *Parameters);
		check(Pass.bRaster == (Pass.Targets != nullptr));
		Passes.push_back(std::move(Pass));
	}
	/** One of the engine's own passes: what it writes, and what it reads if anything. */
	void StandInPass(std::string Name, FRDGResource* Reads, FRDGResource* Writes, std::function<void(FRHICommandList&)> Run)
	{
		FPass Pass;
		Pass.Name = std::move(Name);
		if (Reads) { Pass.Uses.push_back({ Reads, ERHIAccess::CopySrc }); }
		Pass.Uses.push_back({ Writes, ERHIAccess::CopyDest });
		Pass.Run = std::move(Run);
		Passes.push_back(std::move(Pass));
	}
	void Execute()
	{
		check(!bExecuted);
		bExecuted = true;
		for (FPass& Pass : Passes) { Run(Pass); }
		Passes.clear();
	}

private:
	struct FUse { FRDGResource* Resource; ERHIAccess Access; };
	struct FPass
	{
		std::string Name;
		bool bRaster = false;
		std::vector<FUse> Uses;
		const FRenderTargetBindingSlots* Targets = nullptr;
		std::function<void(FRHICommandList&)> Run;
	};

	template <typename T> T* Own() { return AllocObject<T>(); }

	template <typename TParameters> static void Read(FPass& Pass, const TParameters& Parameters)
	{
		for (const FStandInMember& M : Parameters.StandInMembers)
		{
			const char* At = reinterpret_cast<const char*>(&Parameters) + M.At;
			auto Use = [&](FRDGResource* Resource, ERHIAccess Access)
			{
				StandInCheck(Resource, "a pass's parameter isn't set", M.Name);
				Pass.Uses.push_back({ Resource, Access });
			};
			switch (M.Kind)
			{
			case EStandInKind::GraphBufferView:
			{
				const auto View = *reinterpret_cast<const FRDGBufferSRVRef*>(At);
				StandInCheck(View, "a pass's parameter isn't set", M.Name);
				Use(View->Parent, ERHIAccess::SRVGraphics);
				break;
			}
			case EStandInKind::GraphTexture: Use(*reinterpret_cast<const FRDGTextureRef*>(At), ERHIAccess::SRVGraphics); break;
			case EStandInKind::GraphBuffer: Use(*reinterpret_cast<const FRDGBufferRef*>(At), M.Access); break;
			case EStandInKind::GraphTextureAccess:
				// May be none, as in Unreal.
				if (const auto Texture = *reinterpret_cast<const FRDGTextureRef*>(At)) { Use(Texture, M.Access); }
				break;
			case EStandInKind::GraphBuffers:
				for (const FRDGBufferAccess& A : *reinterpret_cast<const TArray<FRDGBufferAccess>*>(At)) { Use(A.Resource, A.Access); }
				break;
			case EStandInKind::GraphTextures:
				for (const FRDGTextureAccess& A : *reinterpret_cast<const TArray<FRDGTextureAccess>*>(At)) { Use(A.Resource, A.Access); }
				break;
			case EStandInKind::Targets: Pass.Targets = reinterpret_cast<const FRenderTargetBindingSlots*>(At); break;
			default: break;
			}
		}
	}

	void Run(FPass& Pass)
	{
		// A pass may use a resource for one thing, or read it for several.
		std::map<FRDGResource*, ERHIAccess> Used;
		const auto Reading = ERHIAccess::SRVMask | ERHIAccess::CopySrc | ERHIAccess::VertexOrIndexBuffer;
		auto Use = [&](FRDGResource* Resource, ERHIAccess Access)
		{
			const bool bReads = StandInHas(Reading, Access);
			ERHIAccess& Had = Used[Resource];
			StandInCheck(Had == ERHIAccess::Unknown || (bReads && StandInHas(Reading, Had)), "a pass both reads and writes", Resource->Name);
			Had = Had | Access;
			StandInCheck(!bReads || Resource->bWritten, "a pass reads what nothing wrote", Resource->Name);
		};
		for (const FUse& U : Pass.Uses) { Use(U.Resource, U.Access); }
		if (Pass.Targets) { Begin(*Pass.Targets, Use); }
		for (const auto& [Resource, Access] : Used)
		{
			Resource->Now = Access;
			Resource->bWritten = true;
		}
		RHICmdList.bDepth = Pass.Targets && Pass.Targets->DepthStencil.bWrite;
		Pass.Run(RHICmdList);
		if (Pass.Targets) { standin_pass_end(); }
		for (const auto& [Resource, Access] : Used) { Resource->Now = ERHIAccess::Unknown; }
	}

	template <typename TUse> static void Begin(const FRenderTargetBindingSlots& Targets, TUse&& Use)
	{
		const FRenderTargetBinding& Color = Targets.Slots[0];
		const FDepthStencilBinding& Depth = Targets.DepthStencil;
		check(Color.Texture || (Depth.Texture && !Color.Resolve));
		FStandInPass Pass = {};
		if (Color.Texture)
		{
			check(Color.Load != ERenderTargetLoadAction::ENoAction);
			const FRDGTextureDesc& Desc = Color.Texture->Desc;
			StandInCheck(StandInHas(Desc.Flags, ETextureCreateFlags::RenderTargetable), "it isn't made to be drawn into", Color.Texture->Name);
			StandInCheck(Color.Load == ERenderTargetLoadAction::EClear || Color.Texture->bWritten, "a pass loads what nothing wrote", Color.Texture->Name);
			Use(Color.Texture, ERHIAccess::RTV);
			Pass.Color = Color.Texture->Texture->Id;
			Pass.Slice = Color.Slice;
			Pass.bClear = Color.Load == ERenderTargetLoadAction::EClear;
			std::memcpy(Pass.ClearColor, &Desc.ClearValue.Color, sizeof(Pass.ClearColor));
		}
		if (Color.Resolve)
		{
			const FRDGTextureDesc& Desc = Color.Texture->Desc;
			const FRDGTextureDesc& Into = Color.Resolve->Desc;
			StandInCheck(StandInHas(Into.Flags, ETextureCreateFlags::ResolveTargetable), "it isn't made to be resolved into", Color.Resolve->Name);
			check(Into.Extent == Desc.Extent && Into.Format == Desc.Format && Into.NumSamples == 1 && Desc.NumSamples > 1);
			Use(Color.Resolve, ERHIAccess::ResolveDst);
			Pass.Resolve = Color.Resolve->Texture->Id;
		}
		if (Depth.Texture)
		{
			const FRDGTextureDesc& With = Depth.Texture->Desc;
			StandInCheck(StandInHas(With.Flags, ETextureCreateFlags::DepthStencilTargetable), "it isn't made to be depth", Depth.Texture->Name);
			StandInCheck(Depth.Load == ERenderTargetLoadAction::EClear || Depth.Texture->bWritten, "a pass loads what nothing wrote", Depth.Texture->Name);
			check(!Color.Texture || (With.Extent == Color.Texture->Desc.Extent && With.NumSamples == Color.Texture->Desc.NumSamples));
			check(With.ClearValue.Depth == 0);
			Use(Depth.Texture, ERHIAccess::DSVWrite);
			Pass.Depth = Depth.Texture->Texture->Id;
			Pass.bClearDepth = Depth.Load == ERenderTargetLoadAction::EClear;
		}
		standin_pass_begin(&Pass);
	}

	bool bExecuted = false;
	// Freed the other way round, when the graph is done.
	std::deque<std::shared_ptr<void>> Owned;
	std::map<FRHITexture*, FRDGTextureRef> Textures;
	std::map<FRHIBuffer*, FRDGBufferRef> Buffers;
	std::vector<FPass> Passes;
};

inline std::string StandInName(const char* Format, ...)
{
	char Text[200];
	va_list Args;
	va_start(Args, Format);
	std::vsnprintf(Text, sizeof(Text), Format, Args);
	va_end(Args);
	return Text;
}
#define RDG_EVENT_NAME(...) StandInName(__VA_ARGS__)
#define RDG_EVENT_SCOPE(Builder, Name) static_assert(true)

// The engine's own passes that the plugin adds.

inline FRDGTextureRef RegisterExternalTexture(FRDGBuilder& Builder, FRHITexture* Texture, const TCHAR*)
{
	TRefCountPtr<IPooledRenderTarget> Pooled = new IPooledRenderTarget;
	Pooled->Texture = Texture;
	return Builder.RegisterExternalTexture(Pooled);
}
inline FRDGBufferRef CreateUploadBuffer(FRDGBuilder& Builder, const TCHAR* Name, uint32 BytesPerElement, uint32 NumElements, const void* Data, uint64 Size, ERDGInitialDataFlags)
{
	FRDGBufferRef Made = Builder.CreateBuffer(FRDGBufferDesc::CreateBufferDesc(BytesPerElement, NumElements), Name);
	check(Size <= Made->Desc.GetSize());
	// Read when the graph runs, as NoCopy says it may be.
	Builder.StandInPass("Upload", nullptr, Made, [=](FRHICommandList&) { standin_buffer_write(Made->GetRHI()->Id, 0, Data, Size); });
	return Made;
}
inline void AddClearUAVPass(FRDGBuilder& Builder, FRDGBufferUAVRef View, uint32 Value)
{
	check(Value == 0);
	FRDGBufferRef Buffer = View->Parent;
	Builder.StandInPass("ClearBuffer", nullptr, Buffer, [=](FRHICommandList&)
	{
		const std::vector<uint8> Zeros(Buffer->Desc.GetSize());
		standin_buffer_write(Buffer->GetRHI()->Id, 0, Zeros.data(), Zeros.size());
	});
}
struct FRDGTextureClearInfo { FLinearColor ClearColor{ 0, 0, 0, 0 }; uint32 FirstSliceIndex = 0; };
inline void AddClearRenderTargetPass(FRDGBuilder& Builder, FRDGTextureRef Texture, const FRDGTextureClearInfo& Clear)
{
	check(StandInHas(Texture->Desc.Flags, ETextureCreateFlags::RenderTargetable));
	Builder.StandInPass("Clear", nullptr, Texture, [=](FRHICommandList&)
	{
		const FStandInPass Pass = { Texture->GetRHI()->Id, Clear.FirstSliceIndex, 0, 0, true, false, { Clear.ClearColor.R, Clear.ClearColor.G, Clear.ClearColor.B, Clear.ClearColor.A } };
		standin_pass_begin(&Pass);
		standin_pass_end();
	});
}
inline void AddClearRenderTargetPass(FRDGBuilder& Builder, FRDGTextureRef Texture, const FLinearColor& Color)
{
	AddClearRenderTargetPass(Builder, Texture, FRDGTextureClearInfo{ Color, 0 });
}
inline void AddCopyTexturePass(FRDGBuilder& Builder, FRDGTextureRef From, FRDGTextureRef To, const FRHICopyTextureInfo& Copy)
{
	Builder.StandInPass("CopyTexture", From, To, [=](FRHICommandList& Commands) { Commands.CopyTexture(From->GetRHI(), To->GetRHI(), Copy); });
}
struct FRDGDrawTextureInfo { FIntPoint Size, SourcePosition, DestPosition; };
/** Between 8-bit colors in either order. */
inline void AddDrawTexturePass(FRDGBuilder& Builder, const FGlobalShaderMap*, FRDGTextureRef From, FRDGTextureRef To, const FRDGDrawTextureInfo& Draw)
{
	check(Draw.SourcePosition == FIntPoint::ZeroValue && Draw.Size == From->Desc.Extent && From->Desc.Format == PF_B8G8R8A8 && To->Desc.Format == PF_R8G8B8A8);
	Builder.StandInPass("DrawTexture", From, To, [=](FRHICommandList&)
	{
		std::vector<uint8> Pixels(size_t(Draw.Size.X) * Draw.Size.Y * 4);
		standin_texture_read(From->GetRHI()->Id, Pixels.data());
		for (size_t I = 0; I < Pixels.size(); I += 4) { std::swap(Pixels[I], Pixels[I + 2]); }
		standin_texture_write(To->GetRHI()->Id, 0, Draw.DestPosition.X, Draw.DestPosition.Y, Draw.Size.X, Draw.Size.Y, Pixels.data(), Draw.Size.X * 4);
	});
}

// The module's start, which only gives the engine's shader compiler the plugin's folder: ../run.py compiles them here.

struct IPlugin { std::string GetBaseDir() const { return ""; } };
struct IPluginManager
{
	static IPluginManager& Get() { static IPluginManager Manager; return Manager; }
	TSharedPtr<IPlugin> FindPlugin(const TCHAR*) { return MakeShared<IPlugin>(); }
};
struct FPaths { static std::string Combine(const std::string& A, const TCHAR* B) { return A + "/" + B; } };
inline void AddShaderSourceDirectoryMapping(const TCHAR*, const std::string&) {}
class IModuleInterface
{
public:
	virtual ~IModuleInterface() = default;
	virtual void StartupModule() {}
};
#define IMPLEMENT_MODULE(Class, Name) static_assert(std::is_base_of_v<IModuleInterface, Class>);

/** The render thread is the only one here. */
FRHICommandListImmediate& StandInCommands();
template <typename T> void StandInEnqueue(T&& Command) { Command(StandInCommands()); }
#define ENQUEUE_RENDER_COMMAND(Name) StandInEnqueue
inline void FlushRenderingCommands() {}
