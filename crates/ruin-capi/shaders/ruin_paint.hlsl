// Ruin's paint shader, its math: written by ruin-capi-gen from crates/ruin/src/render/paint.wgsl
// with naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.
//
// It's the math the wgpu renderer runs, so the two can't drift. It compiles as HLSL 2018 and 2021 (dxc) and as
// Slang. It reads records only through the ruin_* functions it declares, which the bindings define:
// ruin_paint_bindings.hlsl binds them as the wgpu renderer does, and an engine that binds its own way writes its
// own. Enter it through ruin_vertex and ruin_fragment. ruin.h's "The paint pipeline" says what the records hold.

#ifndef RUIN_PAINT_HLSL
#define RUIN_PAINT_HLSL

struct Globals {
    float2 size;
    float2 origin;
    uint tracks;
    int _end_pad_0;
};

struct Clip {
    float4 rect;
    float4 radii;
    float4 bounds;
    uint parent;
    uint xform;
    uint alpha;
    uint flags;
};

struct Xform {
    float4 m;
    float4 t;
    float4 im;
    float4 it;
};

struct Stop {
    float offset;
    uint color;
};

struct Instance {
    float4 rect : LOC0;
    uint4 head : LOC1;
    uint color : LOC2;
};

struct Cold {
    float4 radii;
    float4 aux0_;
    uint4 aux1_;
    uint4 tail;
};

struct Track {
    uint4 head;
    float4 ease;
    uint4 a;
    uint4 b;
};

struct Varyings {
    float4 position : SV_Position;
    nointerpolation float4 rect : LOC0;
    nointerpolation float4 radii : LOC1;
    nointerpolation float4 aux0_ : LOC2;
    nointerpolation uint4 aux1_ : LOC3;
    nointerpolation uint4 head : LOC4;
    nointerpolation uint4 tail : LOC5;
    nointerpolation float alpha : LOC6;
    nointerpolation float2 tile_gap : LOC7;
};

struct PixelFrame {
    float2 l;
    int _pad1_0;
    int _pad1_1;
    float4 j;
    float w;
    int _end_pad_0;
    int _end_pad_1;
    int _end_pad_2;
};

struct Rows {
    float3 r0_;
    int _pad1_0;
    float3 r1_;
    int _pad2_0;
    float3 r2_;
    int _end_pad_0;
};

struct Mix {
    uint4 a;
    uint4 b;
    float e;
    int _pad3_0;
    int _pad3_1;
    int _pad3_2;
    uint4 extra_a;
    uint4 extra_b;
};

struct Corners {
    float4 x;
    float4 y;
};

struct PathFrame {
    float2 p;
    int _pad1_0;
    int _pad1_1;
    float4 j;
    float smin;
    float smax;
    int _end_pad_0;
    int _end_pad_1;
};

struct Nearest {
    float d;
    int _pad1_0;
    float2 n;
    float w;
    int _end_pad_0;
};

struct Sd {
    float d;
    int _pad1_0;
    float2 n;
};

struct Hit {
    Sd sd;
    float c;
    int _pad2_0;
    float2 cn;
    bool some;
    int _end_pad_0;
};

struct JoinNormals {
    float2 n0_;
    float2 n1_;
    float2 m;
    bool2 valid;
    int _end_pad_0;
};

struct TileSamples {
    float3 points;
    int _pad1_0;
    float3 weights;
    int _end_pad_0;
};

// Whether colors go past white, for a core that keeps them (ruin_core_set_keeps_light): define RUIN_HDR as 1 before this file
// if it does.
#ifndef RUIN_HDR
#define RUIN_HDR 0
#endif
static const bool HDR = RUIN_HDR != 0;
static const uint FILL = 0u;
static const uint LINEAR = 1u;
static const uint RADIAL = 2u;
static const uint BORDER = 3u;
static const uint ONE_COLOR = 16u;
static const uint DOTTED = 32u;
static const uint REPEATING = 1u;
static const uint TILED = 2u;
static const uint TILE_X = 4u;
static const uint TILE_Y = 8u;
static const uint TILE_GAPS = 16u;
static const uint FILL_JOIN_TOP = 32u;
static const uint GRADIENT_RAMP = 512u;
static const uint SHADOW = 4u;
static const uint INSET = 5u;
static const uint GLYPH = 6u;
static const uint BARE_GLYPH = 16u;
static const uint LAYER = 7u;
static const uint HOST = 8u;
static const uint MASKED = 9u;
static const uint MASKED_BLEND = 4u;
static const uint MASKED_BLEND_SHIFT = 8u;
static const uint CONIC = 10u;
static const uint IMAGE = 11u;
static const uint BLUR = 12u;
static const uint BLUR_DOWN = 1u;
static const uint BLUR_SHRINK = 2u;
static const uint BLUR_GROW = 4u;
static const int MAX_BLUR_REACH = int(512);
static const uint BLUR_GATED = 8u;
static const uint BLUR_FLOOR = 16u;
static const uint BLUR_CEIL = 32u;
static const uint BLUR_LEVEL_SHIFT = 8u;
static const uint FIELD = 13u;
static const uint PATH = 14u;
static const float FIELD_RANGE = 8.0;
static const float INSET_CLEAR = 0.001953125;
static const uint LAYER_MATRIX = 1u;
static const uint LAYER_TINT = 2u;
static const uint LAYER_TRITONE = 16u;
static const uint LAYER_PROJECT = 4u;
static const uint LAYER_GROW = 8u;
static const float NEAR_W = 0.0001;
static const float PROJECTIVE = 2.0;
static const float MAX_PROJECTIVE_REACH = 4096.0;
static const float2 BEHIND = float2(-1000000000.0, -1000000000.0);
static const uint IMAGE_NEAREST = 1u;
static const uint IMAGE_REPEAT_X = 2u;
static const uint IMAGE_REPEAT_Y = 4u;
static const uint IMAGE_JOIN_TOP = 8u;
static const uint IMAGE_JOIN_RIGHT = 16u;
static const uint IMAGE_JOIN_BOTTOM = 32u;
static const uint IMAGE_JOIN_LEFT = 64u;
static const uint IMAGE_CUT = 128u;
static const uint IMAGE_GAPS = 256u;
static const uint IMAGE_PIXELATED = 512u;
static const uint IMAGE_GLYPH = 1024u;
static const uint IMAGE_STRAIGHT = 2048u;
static const uint IMAGE_LINEAR = 4096u;
static const uint IMAGE_OPAQUE = 8192u;
static const uint IMAGE_GRAY = 16384u;
static const uint IMAGE_READ = 30720u;
static const uint IMAGE_LEVELS = 32768u;
static const uint WORLD_GLYPH_LAST = 6u;
static const float JOIN_PAST = 1024.0;
static const float MOST_LIGHT = 128.0;
static const float TAU = 6.2831855;
static const float REACH_FAR = 1e30;
static const float CUT_AREA = 4096.0;
static const float RADIAL_HOLE = 0.25;
static const uint FADES = 1u;
static const uint INSCRIBED = 16u;
static const uint ANIMATION = 65536u;
static const uint RADIUS_TRACK = 131072u;
static const uint SEAM_UNDERLAY = 1u;
static const uint TRACK_BINDING = 262144u;
static const uint SHADOW_TRACK = 524288u;
static const uint FILTER_TRACK = 2097152u;
static const uint FILTER_TINT = 4194304u;
static const uint BORDER_COLOR_TRACK = 8388608u;
static const uint BORDER_SIDE_SHIFT = 24u;
static const uint DISCRETE_TRACK = 1048576u;
static const float RADIUS_UNIT = 0.015625;
static const float RADIUS_SAME = 0.0078125;
static const float SQRT_2_ = 1.4142135;
static const float MASK_CLIP = -1.0;
static const float EXACT_CLIP = -2.0;
static const float INSCRIBED_AREA = 8192.0;
static const uint PART_MATRIX = 256u;
static const uint PART_PROGRAM = 512u;
static const uint H_MATRIX = 4u;
static const uint H_ORIGIN = 2u;
static const uint H_INV_TILE = 3u;
static const uint H_GRID = 1u;
static const uint H_AT = 8u;
static const uint TILE_LEFT = 1024u;
static const uint MAX_TILE_ENTRIES = 64u;
static const uint H_MODE = 0u;
static const uint MODE_STROKE = 2u;
static const uint TILE_BACKDROP = 2048u;
static const int BACKDROP_BIAS = int(4096);
static const uint MODE_EVEN_ODD = 1u;
static const uint H_STROKE = 7u;
static const uint PATH_CAP_SHIFT = 2u;
static const uint PATH_JOIN_SHIFT = 4u;
static const float CULL = 0.75;
static const uint ENTRY = 16u;
static const uint ENTRY_MITER = 8u;
static const uint ENTRY_DOT = 9u;
static const uint PATH_CAP_ROUND = 1u;
static const float F32_MAX = 3.4028235e38;
static const uint ENTRY_QUAD = 1u;
static const uint PATH_CAP_SQUARE = 2u;
static const uint ENTRY_START_CAP = 2u;
static const uint ENTRY_END_CAP = 4u;
static const uint ENTRY_NEAR_END = 10u;
static const uint PATH_JOIN_ROUND = 1u;
static const uint PATH_JOIN_MITER = 0u;
static const uint ENTRY_WINDING = 2u;
static const uint PART_POLYGON = 1u;
static const uint PART_WHOLE = 8u;
static const uint PART_EVEN_ODD = 4u;
static const uint PART_ROUNDED = 3u;
static const uint PART_INVERTED = 128u;
static const float SHADOW_INNER_WEIGHT = 0.45170614;
static const float SHADOW_OUTER_WEIGHT = 0.04760948;
static const uint NO_CLIPS = 0u;
static const uint PATH_CLIPS = 2u;
static const uint WHOLE = 0u;
static const uint BOXES = 1u;
static const uint GRADIENTS = 2u;
static const uint PICTURES = 3u;
static const uint CLIPS = 1u;

static float2 pixel_center = (float2)0;

// What the bindings define: each record or texel the math reads, by its index or position.
Globals ruin_globals();
Clip ruin_clip(uint i);
Stop ruin_stop(uint i);
Xform ruin_xform(uint i);
Cold ruin_cold(uint i);
float ruin_atlas(int2 p);
float4 ruin_layer(int2 p, uint source);
float4 ruin_mask_layer(int2 p);
float4 ruin_picture(float2 p, uint source);
float4 ruin_image(int2 p, uint source);
#if RUIN_HDR
float4 ruin_light(uint i);
#endif

// Whether the target blends in linear light: define RUIN_LINEAR_BLEND as 1 before this file if it does.
#ifndef RUIN_LINEAR_BLEND
#define RUIN_LINEAR_BLEND 0
#endif
bool ruin_linear_blend() { return RUIN_LINEAR_BLEND != 0; }

float near_w(float3 r)
{
    return (NEAR_W * max(max(abs(r.x), abs(r.y)), abs(r.z)));
}

Xform ConstructXform(float4 arg0, float4 arg1, float4 arg2, float4 arg3) {
    Xform ret = (Xform)0;
    ret.m = arg0;
    ret.t = arg1;
    ret.im = arg2;
    ret.it = arg3;
    return ret;
}

Xform xform(uint x)
{
    const Xform _e1 = ruin_xform(x);
    if (_e1.it.w == 0.0) {
        const Xform xform_2 = _e1;
        return xform_2;
    }
    const Xform _e9 = ruin_xform(asuint(_e1.it.z));
    float2 d_4 = _e1.t.xy;
    float2 t_17 = float2((((_e9.m.x * d_4.x) + (_e9.m.z * d_4.y)) + _e9.t.x), (((_e9.m.y * d_4.x) + (_e9.m.w * d_4.y)) + _e9.t.y));
    const Xform xform_3 = ConstructXform(_e9.m, float4(t_17, _e9.t.zw), _e9.im, float4((_e9.it.xy - d_4), 0.0, 0.0));
    return xform_3;
}

float2 to_device(Xform f, float2 p)
{
    return float2((((f.m.x * p.x) + (f.m.z * p.y)) + f.t.x), (((f.m.y * p.x) + (f.m.w * p.y)) + f.t.y));
}

float4 device_bounds(uint x_1, float4 b)
{
    if (x_1 == 0u) {
        return b;
    }
    const Xform _e4 = xform(x_1);
    if (_e4.t.w == 0.0) {
        return (b + float4(_e4.t.xy, _e4.t.xy));
    }
    const float2 _e16 = to_device(_e4, b.xy);
    const float2 _e18 = to_device(_e4, b.zy);
    const float2 _e20 = to_device(_e4, b.xw);
    const float2 _e22 = to_device(_e4, b.zw);
    float2 lo_9 = min(min(_e16, _e18), min(_e20, _e22));
    float2 hi_9 = max(max(_e16, _e18), max(_e20, _e22));
    return float4((lo_9 - (1.0).xx), (hi_9 + (1.0).xx));
}

PixelFrame frame(Xform f_1, float2 c)
{
    PixelFrame out_ = (PixelFrame)0;

    out_.w = (((f_1.im.x * c.x) + (f_1.im.y * c.y)) + f_1.im.z);
    float _e17 = out_.w;
    if (_e17 <= 0.0) {
        PixelFrame _e20 = out_;
        const PixelFrame pixelframe = _e20;
        return pixelframe;
    }
    float _e35 = out_.w;
    float _e50 = out_.w;
    out_.l = float2(((((f_1.m.x * c.x) + (f_1.m.z * c.y)) + f_1.t.x) / _e35), ((((f_1.m.y * c.x) + (f_1.m.w * c.y)) + f_1.t.y) / _e50));
    float _e58 = out_.l.x;
    float _e64 = out_.w;
    float _e70 = out_.l.y;
    float _e76 = out_.w;
    float _e82 = out_.l.x;
    float _e88 = out_.w;
    float _e94 = out_.l.y;
    float _e100 = out_.w;
    out_.j = float4(((f_1.m.x - (_e58 * f_1.im.x)) / _e64), ((f_1.m.y - (_e70 * f_1.im.x)) / _e76), ((f_1.m.z - (_e82 * f_1.im.y)) / _e88), ((f_1.m.w - (_e94 * f_1.im.y)) / _e100));
    PixelFrame _e103 = out_;
    const PixelFrame pixelframe_1 = _e103;
    return pixelframe_1;
}

Xform tangent(uint x_2, float2 c_1)
{
    const Xform _e2 = xform(x_2);
    if (_e2.t.w != PROJECTIVE) {
        const Xform xform_4 = _e2;
        return xform_4;
    }
    const PixelFrame _e7 = frame(_e2, c_1);
    float det = ((_e7.j.x * _e7.j.w) - (_e7.j.y * _e7.j.z));
    if (_e7.w <= 0.0) {
        const Xform xform_5 = ConstructXform((0.0).xxxx, float4(0.0, 0.0, 0.0, 1.0), (0.0).xxxx, (0.0).xxxx);
        return xform_5;
    }
    if (det == 0.0) {
        const Xform xform_6 = ConstructXform((0.0).xxxx, float4(0.0, 0.0, 0.0, 1.0), (0.0).xxxx, (0.0).xxxx);
        return xform_6;
    }
    float4 m_8 = (float4(_e7.j.w, -(_e7.j.y), -(_e7.j.z), _e7.j.x) / (det).xxxx);
    float2 t_18 = (c_1 - float2(((m_8.x * _e7.l.x) + (m_8.z * _e7.l.y)), ((m_8.y * _e7.l.x) + (m_8.w * _e7.l.y))));
    float2 it = (_e7.l - float2(((_e7.j.x * c_1.x) + (_e7.j.z * c_1.y)), ((_e7.j.y * c_1.x) + (_e7.j.w * c_1.y))));
    const Xform xform_7 = ConstructXform(m_8, float4(t_18, (1.0 / sqrt(abs(det))), 1.0), _e7.j, float4(it, 0.0, 0.0));
    return xform_7;
}

Rows forward(Xform f_2)
{
    Rows out_1 = (Rows)0;

    float a_18 = f_2.m.x;
    float b_30 = f_2.m.y;
    float c_33 = f_2.m.z;
    float d_5 = f_2.m.w;
    float e_11 = f_2.t.x;
    float ff = f_2.t.y;
    float g_3 = f_2.im.x;
    float h_4 = f_2.im.y;
    float i_32 = f_2.im.z;
    float3 r0_ = float3(((d_5 * i_32) - (ff * h_4)), ((e_11 * h_4) - (c_33 * i_32)), ((c_33 * ff) - (e_11 * d_5)));
    float3 r1_ = float3(((ff * g_3) - (b_30 * i_32)), ((a_18 * i_32) - (e_11 * g_3)), ((e_11 * b_30) - (a_18 * ff)));
    float3 r2_ = float3(((b_30 * h_4) - (d_5 * g_3)), ((c_33 * g_3) - (a_18 * h_4)), ((a_18 * d_5) - (c_33 * b_30)));
    float det_1 = (((a_18 * r0_.x) + (c_33 * r1_.x)) + (e_11 * r2_.x));
    float3 m_9 = max(max(abs(r0_), abs(r1_)), abs(r2_));
    float big = max(max(m_9.x, m_9.y), m_9.z);
    float k_23 = (big * float(sign(det_1)));
    out_1.r0_ = (r0_ / (k_23).xxx);
    out_1.r1_ = (r1_ / (k_23).xxx);
    out_1.r2_ = (r2_ / (k_23).xxx);
    Rows _e79 = out_1;
    const Rows rows = _e79;
    return rows;
}

float corner_reach(Xform f_3, Rows m, float2 p_1)
{
    float w_2 = (((m.r2_.x * p_1.x) + (m.r2_.y * p_1.y)) + m.r2_.z);
    const float _e16 = near_w(m.r2_);
    if (w_2 > _e16) {
        float2 d_6 = float2(((((m.r0_.x * p_1.x) + (m.r0_.y * p_1.y)) + m.r0_.z) / w_2), ((((m.r1_.x * p_1.x) + (m.r1_.y * p_1.y)) + m.r1_.z) / w_2));
        const PixelFrame _e45 = frame(f_3, d_6);
        if (_e45.w > 0.0) {
            return sqrt(((((_e45.j.x * _e45.j.x) + (_e45.j.y * _e45.j.y)) + (_e45.j.z * _e45.j.z)) + (_e45.j.w * _e45.j.w)));
        }
    }
    return 0.0;
}

float4 pixel_axes(uint x_3)
{
    if (x_3 == 0u) {
        return float4(1.0, 0.0, 0.0, 1.0);
    }
    const Xform _e8 = xform(x_3);
    if (_e8.t.w == PROJECTIVE) {
        float2 _e14 = pixel_center;
        const PixelFrame _e15 = frame(_e8, _e14);
        return ((_e15.w > 0.0) ? _e15.j : (0.0).xxxx);
    }
    return _e8.im;
}

float pixel_scale(uint x_4)
{
    if (x_4 == 0u) {
        return 1.0;
    }
    const Xform _e4 = xform(x_4);
    if (_e4.t.w != PROJECTIVE) {
        return _e4.t.z;
    }
    const float4 _e11 = pixel_axes(x_4);
    float det_2 = abs(((_e11.x * _e11.w) - (_e11.y * _e11.z)));
    return ((det_2 > 0.0) ? (1.0 / sqrt(det_2)) : 0.0);
}

float2 local(uint x_5, float2 c_2)
{
    if (x_5 == 0u) {
        return c_2;
    }
    const Xform _e4 = xform(x_5);
    if (_e4.t.w == 0.0) {
        return (c_2 - _e4.t.xy);
    }
    if (_e4.t.w == PROJECTIVE) {
        const PixelFrame _e16 = frame(_e4, c_2);
        return ((_e16.w > 0.0) ? _e16.l : BEHIND);
    }
    return float2((((_e4.im.x * c_2.x) + (_e4.im.z * c_2.y)) + _e4.it.x), (((_e4.im.y * c_2.x) + (_e4.im.w * c_2.y)) + _e4.it.y));
}

Cold ConstructCold(float4 arg0, float4 arg1, uint4 arg2, uint4 arg3) {
    Cold ret = (Cold)0;
    ret.radii = arg0;
    ret.aux0_ = arg1;
    ret.aux1_ = arg2;
    ret.tail = arg3;
    return ret;
}

Track ConstructTrack(uint4 arg0, float4 arg1, uint4 arg2, uint4 arg3) {
    Track ret = (Track)0;
    ret.head = arg0;
    ret.ease = arg1;
    ret.a = arg2;
    ret.b = arg3;
    return ret;
}

Track track(uint k)
{
    const Globals _e1 = ruin_globals();
    const Cold _e6 = ruin_cold((_e1.tracks + (2u * k)));
    const Track track_1 = ConstructTrack(asuint(_e6.radii), _e6.aux0_, _e6.aux1_, _e6.tail);
    return track_1;
}

uint naga_div(uint lhs, uint rhs) {
    return lhs / (rhs == 0u ? 1u : rhs);
}

uint naga_mod(uint lhs, uint rhs) {
    return lhs % (rhs == 0u ? 1u : rhs);
}

float2 linear_point(uint first, uint i_2)
{
    float4 values = (float4)0;

    const Globals _e2 = ruin_globals();
    const Cold _e10 = ruin_cold(((_e2.tracks + (2u * first)) + naga_div(i_2, 8u)));
    uint lane = naga_div(naga_mod(i_2, 8u), 2u);
    values = _e10.radii;
    if (lane == 1u) {
        values = _e10.aux0_;
    } else {
        if (lane == 2u) {
            values = asfloat(_e10.aux1_);
        } else {
            if (lane == 3u) {
                values = asfloat(_e10.tail);
            }
        }
    }
    if ((i_2 & 1u) == 0u) {
        float4 _e32 = values;
        return _e32.xy;
    }
    float4 _e34 = values;
    return _e34.zw;
}

float linear_ease(Track tr, float input, bool before)
{
    bool local_1 = (bool)0;
    bool local_2 = (bool)0;
    uint lo = 0u;
    uint hi = (uint)0;

    uint first_1 = asuint(tr.ease.x);
    uint n_10 = tr.head.y;
    const float2 _e9 = linear_point(first_1, 0u);
    if (!((n_10 == 1u))) {
        if (before) {
            local_2 = (input == _e9.x);
        } else {
            local_2 = false;
        }
        bool _e20 = local_2;
        local_1 = _e20;
    } else {
        local_1 = true;
    }
    bool _e22 = local_1;
    if (_e22) {
        return _e9.y;
    }
    hi = n_10;
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        uint _e27 = lo;
        uint _e28 = hi;
        if (_e27 < _e28) {
        } else {
            break;
        }
        {
            uint _e30 = lo;
            uint _e31 = hi;
            uint _e32 = lo;
            uint mid = (_e30 + naga_div((_e31 - _e32), 2u));
            const float2 _e37 = linear_point(first_1, mid);
            if (_e37.x <= input) {
                lo = (mid + 1u);
            } else {
                hi = mid;
            }
        }
    }
    uint _e42 = lo;
    if (_e42 > 0u) {
        uint _e45 = lo;
        const float2 _e48 = linear_point(first_1, (_e45 - 1u));
        if (_e48.x == input) {
            return _e48.y;
        }
    }
    uint _e52 = lo;
    uint right_1 = clamp(_e52, 1u, (n_10 - 1u));
    const float2 _e59 = linear_point(first_1, (right_1 - 1u));
    const float2 _e60 = linear_point(first_1, right_1);
    if (_e59.x == _e60.x) {
        uint _e64 = lo;
        if (_e64 == 0u) {
            return _e59.y;
        }
        return _e60.y;
    }
    return (_e59.y + ((_e60.y - _e59.y) * ((input - _e59.x) / (_e60.x - _e59.x))));
}

float bezier(float a, float b_1, float s)
{
    float r_15 = (1.0 - s);
    return ((((((3.0 * r_15) * r_15) * s) * a) + ((((3.0 * r_15) * s) * s) * b_1)) + ((s * s) * s));
}

float ease(Track tr_1, float t0_, bool before_1)
{
    float step_ = (float)0;
    bool local_3 = (bool)0;
    float jumps = (float)0;
    bool local_4 = (bool)0;
    bool local_5 = (bool)0;
    bool local_6 = (bool)0;
    bool local_7 = (bool)0;
    float lo_1 = 0.0;
    float hi_1 = 1.0;
    uint k_1 = 0u;

    float t_19 = clamp(t0_, 0.0, 1.0);
    if ((tr_1.head.x & 255u) == 2u) {
        const float _e12 = linear_ease(tr_1, t_19, before_1);
        return _e12;
    }
    if ((tr_1.head.x & 255u) == 1u) {
        float n_11 = float(max(tr_1.head.y, 1u));
        uint position_11 = ((tr_1.head.x >> 8u) & 3u);
        step_ = floor((t_19 * n_11));
        if (!((position_11 == 0u))) {
            local_3 = (position_11 == 3u);
        } else {
            local_3 = true;
        }
        bool _e41 = local_3;
        if (_e41) {
            float _e42 = step_;
            step_ = (_e42 + 1.0);
        }
        jumps = n_11;
        if (position_11 == 2u) {
            jumps = max((n_11 - 1.0), 1.0);
        } else {
            if (position_11 == 3u) {
                jumps = (n_11 + 1.0);
            }
        }
        if (before_1) {
            local_4 = (frac((t_19 * n_11)) == 0.0);
        } else {
            local_4 = false;
        }
        bool _e63 = local_4;
        if (_e63) {
            float _e64 = step_;
            step_ = (_e64 - 1.0);
        }
        float _e67 = step_;
        float _e68 = jumps;
        float _e71 = jumps;
        return (clamp(_e67, 0.0, _e68) / _e71);
    }
    float4 p_40 = tr_1.ease;
    if (p_40.x == p_40.y) {
        local_5 = (p_40.z == p_40.w);
    } else {
        local_5 = false;
    }
    bool _e83 = local_5;
    if (!(_e83)) {
        local_6 = (t_19 == 0.0);
    } else {
        local_6 = true;
    }
    bool _e90 = local_6;
    if (!(_e90)) {
        local_7 = (t_19 == 1.0);
    } else {
        local_7 = true;
    }
    bool _e97 = local_7;
    if (_e97) {
        return t_19;
    }
    uint2 loop_bound_1 = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound_1 == uint2(0u, 0u))) { break; }
        loop_bound_1 -= uint2(loop_bound_1.y == 0u, 1u);
        if (!loop_init) {
            uint _e117 = k_1;
            k_1 = (_e117 + 1u);
        }
        loop_init = false;
        uint _e104 = k_1;
        if (_e104 < 20u) {
        } else {
            break;
        }
        {
            float _e107 = lo_1;
            float _e108 = hi_1;
            float mid_1 = (0.5 * (_e107 + _e108));
            const float _e114 = bezier(p_40.x, p_40.z, mid_1);
            if (_e114 < t_19) {
                lo_1 = mid_1;
            } else {
                hi_1 = mid_1;
            }
        }
    }
    float _e121 = lo_1;
    float _e122 = hi_1;
    const float _e126 = bezier(p_40.y, p_40.w, (0.5 * (_e121 + _e122)));
    return _e126;
}

float2 transition_time(Track tr_2)
{
    bool local_8 = (bool)0;

    const Track _e2 = track(0u);
    float time = asfloat(_e2.head.z);
    float start_7 = asfloat(tr_2.head.z);
    float duration_1 = asfloat(tr_2.head.w);
    if (time < start_7) {
        return float2(0.0, 0.0);
    }
    if (!((duration_1 <= 0.0))) {
        local_8 = (time >= (start_7 + duration_1));
    } else {
        local_8 = true;
    }
    bool _e24 = local_8;
    if (_e24) {
        return float2(1.0, 0.0);
    }
    return float2(((time - start_7) / duration_1), 1.0);
}

Cold track_extra(uint k_2)
{
    const Globals _e1 = ruin_globals();
    const Cold _e8 = ruin_cold(((_e1.tracks + (2u * k_2)) + 1u));
    const Cold cold_1 = _e8;
    return cold_1;
}

float segment_ease(uint flags, float e)
{
    if ((flags & DISCRETE_TRACK) != 0u) {
        return ((e >= 0.5) ? 1.0 : 0.0);
    }
    return e;
}

float directed(uint d, float n, float f_4)
{
    bool backward = (bool)0;

    bool odd = ((n - (2.0 * floor((n * 0.5)))) == 1.0);
    backward = (d == 1u);
    if (d == 2u) {
        backward = odd;
    } else {
        if (d == 3u) {
            backward = !(odd);
        }
    }
    bool _e21 = backward;
    return (_e21 ? (1.0 - f_4) : f_4);
}

bool animation_over(float elapsed, float duration, float iterations)
{
    bool local_9 = (bool)0;
    bool local_10 = (bool)0;

    if (duration <= 0.0) {
        return true;
    }
    if (iterations >= 0.0) {
        if (!((elapsed >= (duration * iterations)))) {
            local_10 = ((elapsed / duration) >= iterations);
        } else {
            local_10 = true;
        }
        bool _e18 = local_10;
        local_9 = _e18;
    } else {
        local_9 = false;
    }
    bool _e20 = local_9;
    return _e20;
}

float animation_progress(Track tr_3)
{
    float elapsed_1 = (float)0;
    bool local_11 = (bool)0;
    bool local_12 = (bool)0;
    bool local_13 = (bool)0;

    const Track _e2 = track(0u);
    float time_1 = asfloat(_e2.head.z);
    uint d_7 = ((tr_3.head.y >> 8u) & 3u);
    uint fill = ((tr_3.head.y >> 10u) & 3u);
    elapsed_1 = (time_1 - asfloat(tr_3.head.z));
    if ((tr_3.head.y & 4096u) != 0u) {
        elapsed_1 = tr_3.ease.y;
    }
    float _e31 = elapsed_1;
    if (_e31 < 0.0) {
        const float _e36 = directed(d_7, 0.0, 0.0);
        return (((fill & 2u) != 0u) ? _e36 : -1.0);
    }
    float duration_2 = asfloat(tr_3.head.w);
    float iterations_1 = tr_3.ease.x;
    float _e48 = elapsed_1;
    const bool _e49 = animation_over(_e48, duration_2, iterations_1);
    if (_e49) {
        if (!(((fill & 1u) == 0u))) {
            local_11 = (iterations_1 < 0.0);
        } else {
            local_11 = true;
        }
        bool _e60 = local_11;
        if (_e60) {
            const float _e63 = directed(d_7, 0.0, 1.0);
            if (iterations_1 < 0.0) {
                local_12 = ((fill & 1u) != 0u);
            } else {
                local_12 = false;
            }
            bool _e73 = local_12;
            return (_e73 ? _e63 : -1.0);
        }
        if (iterations_1 > 0.0) {
            local_13 = (frac(iterations_1) == 0.0);
        } else {
            local_13 = false;
        }
        bool whole = local_13;
        const float _e92 = directed(d_7, (whole ? (iterations_1 - 1.0) : floor(iterations_1)), (whole ? 1.0 : frac(iterations_1)));
        return _e92;
    }
    float _e93 = elapsed_1;
    float it_1 = (_e93 / duration_2);
    const float _e97 = directed(d_7, floor(it_1), frac(it_1));
    return _e97;
}

bool animation_before(Track tr_4)
{
    float elapsed_2 = (float)0;
    float last = 0.0;

    uint d_8 = ((tr_4.head.y >> 8u) & 3u);
    const Track _e8 = track(0u);
    elapsed_2 = (asfloat(_e8.head.z) - asfloat(tr_4.head.z));
    if ((tr_4.head.y & 4096u) != 0u) {
        elapsed_2 = tr_4.ease.y;
    }
    float _e25 = elapsed_2;
    if (_e25 < 0.0) {
        const float _e30 = directed(d_8, 0.0, 0.0);
        return (_e30 == 0.0);
    }
    float duration_3 = asfloat(tr_4.head.w);
    float iterations_2 = tr_4.ease.x;
    float _e38 = elapsed_2;
    const bool _e39 = animation_over(_e38, duration_3, iterations_2);
    if (_e39) {
        if (iterations_2 >= 0.0) {
            last = max((ceil(iterations_2) - 1.0), 0.0);
        }
        float _e49 = last;
        const float _e51 = directed(d_8, _e49, 0.0);
        return (_e51 == 1.0);
    }
    return false;
}

Mix ConstructMix(uint4 arg0, uint4 arg1, float arg2, uint4 arg3, uint4 arg4) {
    Mix ret = (Mix)0;
    ret.a = arg0;
    ret.b = arg1;
    ret.e = arg2;
    ret.extra_a = arg3;
    ret.extra_b = arg4;
    return ret;
}

Mix track_mix(uint k_3)
{
    uint4 xa = (0u).xxxx;
    uint4 xb = (0u).xxxx;
    uint4 a_1 = (uint4)0;
    uint4 b_2 = (uint4)0;
    Track eased = (Track)0;
    float t = 0.0;
    bool under_way = false;
    bool before_2 = false;
    uint at = 0u;
    uint i_3 = 1u;
    float e_1 = (float)0;

    const Track _e1 = track(k_3);
    bool shadow = ((_e1.head.x & 4718592u) != 0u);
    a_1 = _e1.a;
    b_2 = _e1.b;
    eased = _e1;
    if ((_e1.head.x & ANIMATION) == 0u) {
        if (shadow) {
            const Cold _e31 = track_extra(k_3);
            xa = asuint(_e31.radii);
            xb = asuint(_e31.aux0_);
        }
        const float2 _e36 = transition_time(_e1);
        t = _e36.x;
        under_way = (_e36.y != 0.0);
    } else {
        const float _e41 = animation_progress(_e1);
        if (_e41 < 0.0) {
            if (shadow) {
                const Cold _e44 = track_extra(k_3);
                xb = asuint(_e44.aux0_);
            }
            uint4 _e49 = xb;
            uint4 _e50 = xb;
            const Mix mix = ConstructMix(_e1.b, _e1.b, 0.0, _e49, _e50);
            return mix;
        }
        uint first_2 = asuint(_e1.ease.z);
        uint n_12 = ((_e1.head.y & 255u) | ((_e1.head.y >> 13u) << 8u));
        uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
        bool loop_init_1 = true;
        while(true) {
            if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
            loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
            if (!loop_init_1) {
                uint _e84 = i_3;
                i_3 = (_e84 + 1u);
            }
            loop_init_1 = false;
            uint _e71 = i_3;
            if ((_e71 + 1u) < n_12) {
            } else {
                break;
            }
            {
                uint _e75 = i_3;
                const Track _e77 = track((first_2 + _e75));
                if (asfloat(_e77.head.z) <= _e41) {
                    uint _e82 = i_3;
                    at = _e82;
                }
            }
        }
        uint _e86 = at;
        const Track _e88 = track((first_2 + _e86));
        eased = _e88;
        uint _e89 = at;
        const Track _e96 = track((first_2 + min((_e89 + 1u), (n_12 - 1u))));
        uint _e102 = eased.head.z;
        float span = (asfloat(_e96.head.z) - asfloat(_e102));
        t = 1.0;
        if (span > 0.0) {
            uint _e110 = eased.head.z;
            t = ((_e41 - asfloat(_e110)) / span);
        }
        uint4 _e115 = eased.a;
        a_1 = _e115;
        b_2 = _e96.a;
        if (shadow) {
            uint _e117 = at;
            const Cold _e119 = track_extra((first_2 + _e117));
            xa = asuint(_e119.radii);
            uint _e122 = at;
            const Cold _e129 = track_extra((first_2 + min((_e122 + 1u), (n_12 - 1u))));
            xb = asuint(_e129.radii);
        }
        uint _e134 = eased.head.x;
        if ((_e134 & 255u) != 0u) {
            const bool _e139 = animation_before(_e1);
            before_2 = _e139;
        }
        under_way = true;
    }
    float _e141 = t;
    e_1 = _e141;
    bool _e143 = under_way;
    if (_e143) {
        Track _e144 = eased;
        float _e145 = t;
        bool _e146 = before_2;
        const float _e147 = ease(_e144, _e145, _e146);
        e_1 = _e147;
    }
    uint4 _e148 = a_1;
    uint4 _e149 = b_2;
    uint _e152 = eased.head.x;
    float _e153 = e_1;
    const float _e154 = segment_ease(_e152, _e153);
    uint4 _e155 = xa;
    uint4 _e156 = xb;
    const Mix mix_1 = ConstructMix(_e148, _e149, _e154, _e155, _e156);
    return mix_1;
}

float4 premul(uint c_3)
{
    float4 v_53 = (float4(c_3 & 0xFF, c_3 >> 8 & 0xFF, c_3 >> 16 & 0xFF, c_3 >> 24) / 255.0);
#if RUIN_HDR
    if (c_3 >> 24 == 1u) {
        v_53 = ruin_light(c_3 & 0xFFFFFFu);
    }
#endif
    return float4((v_53.xyz * v_53.w), v_53.w);
}

uint mix_color(uint a_2, uint b_3, float e_2)
{
    bool local_14 = (bool)0;

    if (HDR) {
        local_14 = (a_2 == b_3);
    } else {
        local_14 = false;
    }
    bool _e8 = local_14;
    if (_e8) {
        return a_2;
    }
    const float4 _e9 = premul(a_2);
    const float4 _e10 = premul(b_3);
    float4 m_10 = clamp((_e9 + ((_e10 - _e9) * e_2)), (0.0).xxxx, (1.0).xxxx);
    if (m_10.w <= 0.0) {
        return 0u;
    }
    float4 _e31 = float4(min((m_10.xyz / (m_10.w).xxx), (1.0).xxx), m_10.w);
    return (uint(round(clamp(_e31[0], 0.0, 1.0) * 255.0)) | uint(round(clamp(_e31[1], 0.0, 1.0) * 255.0)) << 8 | uint(round(clamp(_e31[2], 0.0, 1.0) * 255.0)) << 16 | uint(round(clamp(_e31[3], 0.0, 1.0) * 255.0)) << 24);
}

float radius_ratio(float sum, float side)
{
    bool local_15 = (bool)0;

    if (sum > side) {
        local_15 = (sum > 0.0);
    } else {
        local_15 = false;
    }
    bool _e8 = local_15;
    if (_e8) {
        return (side / sum);
    }
    return 1.0;
}

bool elliptical(float4 r_1)
{
    return (min(min(r_1.x, r_1.y), min(r_1.z, r_1.w)) < 0.0);
}

float4 radii_unit(uint4 bits)
{
    return (RADIUS_UNIT * float4(((1u).xxxx << (((bits >> (14u).xxxx) & (3u).xxxx) * (2u).xxxx))));
}

float4 radii_x(float4 r_2)
{
    uint4 bits_1 = asuint(r_2);
    float4 across_2 = (float4(((bits_1 >> (16u).xxxx) & (32767u).xxxx)) - (128.0).xxxx);
    const float4 _e15 = radii_unit(bits_1);
    return (max(r_2, (0.0).xxxx) + ((across_2 * _e15) * ((1.0).xxxx - step((0.0).xxxx, r_2))));
}

float4 radii_y(float4 r_3)
{
    uint4 bits_2 = asuint(r_3);
    float4 down = float4((bits_2 & (16383u).xxxx));
    const float4 _e9 = radii_unit(bits_2);
    return (max(r_3, (0.0).xxxx) + ((down * _e9) * ((1.0).xxxx - step((0.0).xxxx, r_3))));
}

uint4 naga_f2u32(float4 value) {
    return uint4(clamp(value, 0.0, 4294967000.0));
}

float4 corner_pairs(float4 x_6, float4 y)
{
    float4 need = max((x_6 / (32511.0).xxxx), (y / (16383.0).xxxx));
    float4 s_13 = step((0.015625).xxxx, need);
    float4 t_20 = step((0.0625).xxxx, need);
    float4 u_3 = step((0.25).xxxx, need);
    float4 unit = (RADIUS_UNIT * ((((1.0).xxxx + (3.0 * s_13)) + (12.0 * t_20)) + (48.0 * u_3)));
    uint4 across_3 = (naga_f2u32(clamp(floor(((x_6 / unit) + (0.5).xxxx)), (1.0).xxxx, (32511.0).xxxx)) + (128u).xxxx);
    uint4 down_1 = naga_f2u32(clamp(floor(((y / unit) + (0.5).xxxx)), (1.0).xxxx, (16383.0).xxxx));
    return asfloat(((((2147483648u).xxxx | (across_3 << (16u).xxxx)) | (naga_f2u32(((s_13 + t_20) + u_3)) << (14u).xxxx)) | down_1));
}

float4 joined_corners(Corners c_4, float half_)
{
    float4 circle = (step(abs((c_4.x - c_4.y)), (0.0).xxxx) * step(c_4.x, ((half_ + RADIUS_SAME)).xxxx));
    float4 round_ = ((1.0).xxxx - step(min(c_4.x, c_4.y), (0.015625).xxxx));
    const float4 _e28 = corner_pairs(c_4.x, c_4.y);
    return ((c_4.x * circle) + ((_e28 * round_) * ((1.0).xxxx - circle)));
}

float4 grown_radii(float4 r_4, float4 dx, float4 dy)
{
    bool local_16 = (bool)0;

    if (all((r_4 == (0.0).xxxx))) {
        return r_4;
    }
    float4 circles = (max((r_4 + min(dx, dy)), (0.0).xxxx) * float4(sign(r_4)));
    const bool _e14 = elliptical(r_4);
    if (!(_e14)) {
        local_16 = all((abs((dx - dy)) <= (0.0078125).xxxx));
    } else {
        local_16 = false;
    }
    bool _e25 = local_16;
    if (_e25) {
        return circles;
    }
    const float4 _e26 = radii_x(r_4);
    float4 x_26 = (_e26 + dx);
    const float4 _e28 = radii_y(r_4);
    float4 y_4 = (_e28 + dy);
    float4 round_1 = (((1.0).xxxx - step(min(x_26, y_4), (0.015625).xxxx)) * abs(float4(sign(r_4))));
    float4 circle_1 = (step(abs((dx - dy)), (0.0078125).xxxx) * step((0.0).xxxx, r_4));
    const float4 _e50 = corner_pairs(x_26, y_4);
    return ((circles * circle_1) + ((_e50 * round_1) * ((1.0).xxxx - circle_1)));
}

float4 outset_radii(float4 r_5, float spread)
{
    const float4 _e4 = grown_radii(r_5, (spread).xxxx, (spread).xxxx);
    return _e4;
}

float4 scaled_radii(float4 r_6, float s_1)
{
    const bool _e2 = elliptical(r_6);
    if (!(_e2)) {
        return (r_6 * s_1);
    }
    float4 circle_2 = step((0.0).xxxx, r_6);
    const float4 _e12 = radii_x(r_6);
    const float4 _e14 = radii_y(r_6);
    const float4 _e16 = corner_pairs((_e12 * s_1), (_e14 * s_1));
    return ((max(r_6, (0.0).xxxx) * s_1) + (_e16 * ((1.0).xxxx - circle_2)));
}

Corners ConstructCorners(float4 arg0, float4 arg1) {
    Corners ret = (Corners)0;
    ret.x = arg0;
    ret.y = arg1;
    return ret;
}

Corners mixed_radii(Mix now)
{
    float4 a_19 = asfloat(now.a);
    float4 b_31 = asfloat(now.b);
    const float4 _e5 = radii_x(a_19);
    const float4 _e6 = radii_y(a_19);
    const float4 _e7 = radii_x(b_31);
    const float4 _e15 = radii_y(b_31);
    const Corners corners_1 = ConstructCorners(max((_e5 + ((_e7 - _e5) * now.e)), (0.0).xxxx), max((_e6 + ((_e15 - _e6) * now.e)), (0.0).xxxx));
    return corners_1;
}

float4 inset_radii(float4 r_7, float4 s_2)
{
    const float4 _e6 = grown_radii(r_7, -(s_2.wyyw), -(s_2.xxzz));
    return _e6;
}

float4 track_radii(uint k_4, Corners r_8, float4 base, float4 rect)
{
    float4 sums = float4((r_8.x.x + r_8.x.y), (r_8.y.y + r_8.y.z), (r_8.x.z + r_8.x.w), (r_8.y.w + r_8.y.x));
    float4 sides = base.zwzw;
    const float _e28 = radius_ratio(sums.x, sides.x);
    const float _e31 = radius_ratio(sums.y, sides.y);
    const float _e34 = radius_ratio(sums.z, sides.z);
    const float _e37 = radius_ratio(sums.w, sides.w);
    float4 ratios = float4(_e28, _e31, _e34, _e37);
    float f_11 = min(min(ratios.x, ratios.y), min(ratios.z, ratios.w));
    float4 inset = float4((rect.y - base.y), (((base.x + base.z) - rect.x) - rect.z), (((base.y + base.w) - rect.y) - rect.w), (rect.x - base.x));
    const Cold _e67 = track_extra(k_4);
    uint mask_1 = asuint(_e67.radii).x;
    float4 kept = (float4((((mask_1).xxxx >> uint4(0u, 1u, 2u, 3u)) & (1u).xxxx)) * f_11);
    const float4 _e93 = joined_corners(ConstructCorners((r_8.x * kept), (r_8.y * kept)), (min(base.z, base.w) * 0.5));
    const float4 _e94 = inset_radii(_e93, inset);
    return _e94;
}

bool radial_cuts(Varyings v_10)
{
    bool local_17 = (bool)0;
    bool local_18 = (bool)0;
    bool local_19 = (bool)0;

    if ((v_10.aux1_.x & GRADIENT_RAMP) != 0u) {
        local_17 = ((v_10.aux1_.x & 29u) == 0u);
    } else {
        local_17 = false;
    }
    bool _e16 = local_17;
    if (_e16) {
        local_18 = (v_10.aux0_.z > 0.0);
    } else {
        local_18 = false;
    }
    bool _e24 = local_18;
    if (_e24) {
        local_19 = (v_10.aux0_.w > 0.0);
    } else {
        local_19 = false;
    }
    bool _e32 = local_19;
    return _e32;
}

Stop ConstructStop(float arg0, uint arg1) {
    Stop ret = (Stop)0;
    ret.offset = arg0;
    ret.color = arg1;
    return ret;
}

float4 radial_hole(Varyings v_11)
{
    bool local_20 = (bool)0;

    const bool _e1 = radial_cuts(v_11);
    if (!(_e1)) {
        return (0.0).xxxx;
    }
    const Stop _e10 = ruin_stop((v_11.tail.y + v_11.tail.w));
    float lo_10 = _e10.offset;
    if (lo_10 >= RADIAL_HOLE) {
        local_20 = (lo_10 < REACH_FAR);
    } else {
        local_20 = false;
    }
    bool _e19 = local_20;
    if (!(_e19)) {
        return (0.0).xxxx;
    }
    float2 k_24 = (v_11.aux0_.zw * (lo_10 * 0.70710677));
    return float4((v_11.aux0_.xy - k_24), (v_11.aux0_.xy + k_24));
}

float4 hollow_round(float4 inner, float4 rx, float4 ry, float4 h)
{
    float4 kx = (rx * 0.29289323);
    float4 ky = (ry * 0.29289323);
    float4 round_2 = float4((inner.x + max(kx.x, kx.w)), (inner.y + max(ky.x, ky.y)), ((inner.x + inner.z) - max(kx.y, kx.z)), ((inner.y + inner.w) - max(ky.z, ky.w)));
    float2 o_1 = max((round_2.zw - round_2.xy), (0.0).xx);
    float2 e_12 = max((h.zw - h.xy), (0.0).xx);
    if ((o_1.x * o_1.y) > (e_12.x * e_12.y)) {
        return round_2;
    }
    return h;
}

float4 hollow(uint kind, Varyings v_12)
{
    float4 inner_1 = (0.0).xxxx;
    float4 r_9 = (0.0).xxxx;
    float4 h_1 = (float4)0;

    if (kind == BORDER) {
        float4 w_3 = v_12.aux0_;
        inner_1 = float4((v_12.rect.xy + w_3.wx), max(((v_12.rect.zw - w_3.yz) - w_3.wx), (0.0).xx));
        const float4 _e26 = inset_radii(v_12.radii, w_3);
        r_9 = _e26;
    } else {
        if (kind == SHADOW) {
            inner_1 = v_12.aux0_;
            r_9 = asfloat(v_12.aux1_);
        } else {
            if (kind == RADIAL) {
                const float4 _e34 = radial_hole(v_12);
                return _e34;
            } else {
                if (kind == INSET) {
                    float reach_2 = (5.0 * asfloat(v_12.tail.x));
                    float4 hole = v_12.aux0_;
                    float4 hr = asfloat(v_12.aux1_);
                    inner_1 = float4((hole.xy + (reach_2).xx), max((hole.zw - ((2.0 * reach_2)).xx), (0.0).xx));
                    const float4 _e57 = radii_x(hr);
                    const float4 _e58 = radii_y(hr);
                    r_9 = (max(max(max(_e57.x, _e57.y), max(_e57.z, _e57.w)), max(max(_e58.x, _e58.y), max(_e58.z, _e58.w)))).xxxx;
                } else {
                    return (0.0).xxxx;
                }
            }
        }
    }
    float4 _e77 = r_9;
    const float4 _e78 = radii_x(_e77);
    float4 _e79 = r_9;
    const float4 _e80 = radii_y(_e79);
    float _e82 = inner_1.x;
    float _e88 = inner_1.y;
    float _e90 = inner_1.x;
    float _e92 = inner_1.z;
    float _e99 = inner_1.y;
    float _e101 = inner_1.w;
    float4 across_4 = float4((_e82 + max(_e78.x, _e78.w)), _e88, ((_e90 + _e92) - max(_e78.y, _e78.z)), (_e99 + _e101));
    float _e105 = inner_1.x;
    float _e107 = inner_1.y;
    float _e113 = inner_1.x;
    float _e115 = inner_1.z;
    float _e118 = inner_1.y;
    float _e120 = inner_1.w;
    float4 down_2 = float4(_e105, (_e107 + max(_e80.x, _e80.y)), (_e113 + _e115), ((_e118 + _e120) - max(_e80.z, _e80.w)));
    float2 a_20 = max((across_4.zw - across_4.xy), (0.0).xx);
    float2 d_9 = max((down_2.zw - down_2.xy), (0.0).xx);
    h_1 = down_2;
    if ((a_20.x * a_20.y) >= (d_9.x * d_9.y)) {
        h_1 = across_4;
    }
    float4 _e147 = inner_1;
    float4 _e148 = h_1;
    const float4 _e149 = hollow_round(_e147, _e78, _e80, _e148);
    return _e149;
}

bool level(float4 m_1)
{
    bool local_21 = (bool)0;

    float along_2 = (abs(m_1.x) + abs(m_1.w));
    float across_5 = (abs(m_1.y) + abs(m_1.z));
    if (!((across_5 <= (1e-5 * along_2)))) {
        local_21 = (along_2 <= (1e-5 * across_5));
    } else {
        local_21 = true;
    }
    bool _e21 = local_21;
    return _e21;
}

float4 radial_box(Varyings v_13, uint x_7)
{
    bool local_22 = (bool)0;
    bool local_23 = (bool)0;
    float2 c_5 = (float2)0;
    float2 e_3 = (float2)0;
    bool local_24 = (bool)0;

    const bool _e2 = radial_cuts(v_13);
    if (!(_e2)) {
        return (0.0).xxxx;
    }
    const Stop _e11 = ruin_stop((v_13.tail.y + v_13.tail.w));
    float hi_10 = asfloat(_e11.color);
    if (hi_10 > 0.0) {
        local_22 = (hi_10 < REACH_FAR);
    } else {
        local_22 = false;
    }
    bool _e21 = local_22;
    if (!(!(_e21))) {
        local_23 = (_e11.offset >= RADIAL_HOLE);
    } else {
        local_23 = true;
    }
    bool _e30 = local_23;
    if (_e30) {
        return (0.0).xxxx;
    }
    c_5 = v_13.aux0_.xy;
    e_3 = (v_13.aux0_.zw * hi_10);
    if (x_7 != 0u) {
        const Xform _e42 = xform(x_7);
        if (_e42.t.w == 0.0) {
            float2 _e47 = c_5;
            c_5 = (_e47 + _e42.t.xy);
        } else {
            if (_e42.t.w == 1.0) {
                const bool _e58 = level(_e42.m);
                local_24 = _e58;
            } else {
                local_24 = false;
            }
            bool _e60 = local_24;
            if (_e60) {
                float2 _e61 = c_5;
                const float2 _e62 = to_device(_e42, _e61);
                float2 _e63 = c_5;
                float2 _e64 = e_3;
                const float2 _e66 = to_device(_e42, (_e63 + _e64));
                e_3 = abs((_e66 - _e62));
                c_5 = _e62;
            } else {
                return (0.0).xxxx;
            }
        }
    }
    float2 _e71 = c_5;
    float2 _e72 = e_3;
    return float4(_e71, (_e72 + (1.0).xx));
}

bool even(float4 m_2)
{
    bool local_25 = (bool)0;

    float a_21 = dot(m_2.xy, m_2.xy);
    float b_32 = dot(m_2.zw, m_2.zw);
    if (abs((a_21 - b_32)) <= (1e-5 * (a_21 + b_32))) {
        local_25 = (abs(dot(m_2.xy, m_2.zw)) <= (1e-5 * (a_21 + b_32)));
    } else {
        local_25 = false;
    }
    bool _e24 = local_25;
    return _e24;
}

float4 round_box(Varyings v_14, uint x_8)
{
    bool local_26 = (bool)0;
    bool local_27 = (bool)0;
    bool local_28 = (bool)0;
    float2 c_6 = (float2)0;
    float2 e_4 = (float2)0;
    bool local_29 = (bool)0;
    bool local_30 = (bool)0;

    float2 h_5 = (v_14.rect.zw * 0.5);
    float r_16 = min(min(v_14.radii.x, v_14.radii.y), min(v_14.radii.z, v_14.radii.w));
    if (!((h_5.x != h_5.y))) {
        local_26 = !((h_5.x > 0.0));
    } else {
        local_26 = true;
    }
    bool _e28 = local_26;
    if (!(_e28)) {
        local_27 = (r_16 < h_5.x);
    } else {
        local_27 = true;
    }
    bool _e35 = local_27;
    if (!(_e35)) {
        local_28 = ((naga_div(v_14.aux1_.x, FILL_JOIN_TOP) & 15u) != 0u);
    } else {
        local_28 = true;
    }
    bool _e48 = local_28;
    if (_e48) {
        return (0.0).xxxx;
    }
    c_6 = (v_14.rect.xy + h_5);
    e_4 = h_5;
    if (x_8 != 0u) {
        const Xform _e58 = xform(x_8);
        if (_e58.t.w == 0.0) {
            float2 _e63 = c_6;
            c_6 = (_e63 + _e58.t.xy);
        } else {
            if (_e58.t.w == 1.0) {
                const bool _e74 = level(_e58.m);
                local_29 = _e74;
            } else {
                local_29 = false;
            }
            bool _e76 = local_29;
            if (_e76) {
                float2 _e77 = c_6;
                const float2 _e78 = to_device(_e58, _e77);
                float2 _e79 = c_6;
                float2 _e80 = e_4;
                const float2 _e82 = to_device(_e58, (_e79 + _e80));
                e_4 = abs((_e82 - _e78));
                c_6 = _e78;
            } else {
                if (_e58.t.w == 1.0) {
                    const bool _e92 = even(_e58.m);
                    local_30 = _e92;
                } else {
                    local_30 = false;
                }
                bool _e94 = local_30;
                if (_e94) {
                    float2 _e95 = c_6;
                    const float2 _e96 = to_device(_e58, _e95);
                    c_6 = _e96;
                    e_4 = (h_5 * length(_e58.m.xy));
                } else {
                    return (0.0).xxxx;
                }
            }
        }
    }
    float2 _e103 = c_6;
    float2 _e104 = e_4;
    return float4(_e103, (_e104 + (1.0).xx));
}

float2 cut_point(float4 b_4, float4 e_5, uint j)
{
    bool local_31 = (bool)0;
    bool local_32 = (bool)0;
    bool local_33 = (bool)0;
    bool local_34 = (bool)0;

    uint corner_5 = (((j + 1u) >> 1u) & 3u);
    if (!((corner_5 == 1u))) {
        local_31 = (corner_5 == 2u);
    } else {
        local_31 = true;
    }
    bool right_2 = local_31;
    bool down_3 = (corner_5 >= 2u);
    float2 c_34 = float2((right_2 ? b_4.z : b_4.x), (down_3 ? b_4.w : b_4.y));
    float2 s_14 = float2((right_2 ? 1.0 : -1.0), (down_3 ? 1.0 : -1.0));
    float2 uv = ((c_34 - e_5.xy) / e_5.zw);
    if (!((j == 0u))) {
        local_32 = (j == 1u);
    } else {
        local_32 = true;
    }
    bool _e46 = local_32;
    if (!(_e46)) {
        local_33 = (j == 4u);
    } else {
        local_33 = true;
    }
    bool _e53 = local_33;
    if (!(_e53)) {
        local_34 = (j == 5u);
    } else {
        local_34 = true;
    }
    bool _e60 = local_34;
    if (_e60) {
        float u_4 = (s_14.x * (SQRT_2_ - (s_14.y * uv.y)));
        return float2(clamp((e_5.x + (e_5.z * u_4)), b_4.x, b_4.z), c_34.y);
    }
    float w_4 = (s_14.y * (SQRT_2_ - (s_14.x * uv.x)));
    return float2(c_34.x, clamp((e_5.y + (e_5.w * w_4)), b_4.y, b_4.w));
}

float cut_area(float4 b_5, float4 e_6)
{
    float out_2 = 0.0;
    uint k_5 = 0u;
    bool local_35 = (bool)0;

    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e78 = k_5;
            k_5 = (_e78 + 1u);
        }
        loop_init_2 = false;
        uint _e6 = k_5;
        if (_e6 < 4u) {
        } else {
            break;
        }
        {
            uint _e11 = k_5;
            if (!((_e11 == 1u))) {
                uint _e17 = k_5;
                local_35 = (_e17 == 2u);
            } else {
                local_35 = true;
            }
            bool _e21 = local_35;
            uint _e25 = k_5;
            float2 c_35 = float2((_e21 ? b_5.z : b_5.x), ((_e25 >= 2u) ? b_5.w : b_5.y));
            uint _e32 = k_5;
            uint _e38 = k_5;
            uint _e42 = k_5;
            const float2 _e46 = cut_point(b_5, e_6, ((_e42 < 2u) ? ((_e38 == 1u) ? 1u : 0u) : ((_e32 == 3u) ? 5u : 4u)));
            uint _e49 = k_5;
            uint _e55 = k_5;
            uint _e59 = k_5;
            const float2 _e63 = cut_point(b_5, e_6, ((_e59 < 2u) ? ((_e55 == 1u) ? 2u : 7u) : ((_e49 == 3u) ? 6u : 3u)));
            float _e64 = out_2;
            out_2 = (_e64 + ((0.5 * abs((_e46.x - c_35.x))) * abs((_e63.y - c_35.y))));
        }
    }
    float _e80 = out_2;
    return _e80;
}

uint blur_level(float sigma)
{
    bool local_36 = (bool)0;

    if (!((sigma < 4.0))) {
        local_36 = (sigma > 170.66667);
    } else {
        local_36 = true;
    }
    bool _e9 = local_36;
    if (_e9) {
        return 1u;
    }
    if (sigma >= 32.0) {
        return 8u;
    }
    if (sigma >= 14.0) {
        return 4u;
    }
    return 2u;
}

float gated_blur(uint4 tail)
{
    bool local_37 = (bool)0;
    bool local_38 = (bool)0;
    bool local_39 = (bool)0;
    bool local_40 = (bool)0;

    float sigma_5 = asfloat(tail.x);
    uint f_12 = ((tail.w >> BLUR_LEVEL_SHIFT) & 255u);
    const uint _e8 = blur_level(sigma_5);
    if (!((_e8 == f_12))) {
        if (_e8 < f_12) {
            local_38 = ((tail.w & BLUR_FLOOR) != 0u);
        } else {
            local_38 = false;
        }
        bool _e22 = local_38;
        local_37 = _e22;
    } else {
        local_37 = true;
    }
    bool _e24 = local_37;
    if (!(_e24)) {
        if (_e8 > f_12) {
            local_40 = ((tail.w & BLUR_CEIL) != 0u);
        } else {
            local_40 = false;
        }
        bool _e37 = local_40;
        local_39 = _e37;
    } else {
        local_39 = true;
    }
    bool open = local_39;
    if (!(open)) {
        return -1.0;
    }
    if (f_12 == 1u) {
        return sigma_5;
    }
    float ff_1 = float(f_12);
    if ((tail.w & 6u) != 0u) {
        return ff_1;
    }
    return sqrt(max(((((sigma_5 * sigma_5) / (ff_1 * ff_1)) - 0.33333334) - (1.0 / ((6.0 * ff_1) * ff_1))), 0.0));
}

Clip ConstructClip(float4 arg0, float4 arg1, float4 arg2, uint arg3, uint arg4, uint arg5, uint arg6) {
    Clip ret = (Clip)0;
    ret.rect = arg0;
    ret.radii = arg1;
    ret.bounds = arg2;
    ret.parent = arg3;
    ret.xform = arg4;
    ret.alpha = arg5;
    ret.flags = arg6;
    return ret;
}

float4 gradient_reach(Varyings v_15, uint kind_1, float4 b_6)
{
    bool local_41 = (bool)0;
    float4 r_10 = (float4)0;
    bool local_42 = (bool)0;
    bool local_43 = (bool)0;
    bool local_44 = (bool)0;
    bool local_45 = (bool)0;
    uint i_6 = 0u;
    bool local_46 = (bool)0;
    bool local_47 = (bool)0;
    bool local_48 = (bool)0;
    bool local_49 = (bool)0;
    bool local_50 = (bool)0;
    bool local_51 = (bool)0;

    if (!(((v_15.aux1_.x & GRADIENT_RAMP) == 0u))) {
        local_41 = ((v_15.aux1_.x & 29u) != 0u);
    } else {
        local_41 = true;
    }
    bool _e19 = local_41;
    if (_e19) {
        return b_6;
    }
    const Stop _e25 = ruin_stop((v_15.tail.y + v_15.tail.w));
    float lo_11 = _e25.offset;
    float hi_11 = asfloat(_e25.color);
    r_10 = float4(b_6.zw, b_6.xy);
    if (kind_1 == RADIAL) {
        float2 size_8 = v_15.aux0_.zw;
        if (hi_11 < REACH_FAR) {
            local_42 = (size_8.x > 0.0);
        } else {
            local_42 = false;
        }
        bool _e45 = local_42;
        if (_e45) {
            local_43 = (size_8.y > 0.0);
        } else {
            local_43 = false;
        }
        bool _e52 = local_43;
        if (!(_e52)) {
            return b_6;
        }
        float2 e_13 = (size_8 * max(hi_11, 0.0));
        r_10 = float4((v_15.aux0_.xy - e_13), (v_15.aux0_.xy + e_13));
    } else {
        float2 s_15 = v_15.aux0_.xy;
        float2 d_10 = (v_15.aux0_.zw - s_15);
        float len2_ = dot(d_10, d_10);
        if (len2_ > 0.0) {
            if (!((hi_11 < REACH_FAR))) {
                local_45 = (lo_11 > -1e30);
            } else {
                local_45 = true;
            }
            bool _e82 = local_45;
            local_44 = _e82;
        } else {
            local_44 = false;
        }
        bool _e84 = local_44;
        if (!(_e84)) {
            return b_6;
        }
        uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
        bool loop_init_3 = true;
        while(true) {
            if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
            loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
            if (!loop_init_3) {
                uint _e211 = i_6;
                i_6 = (_e211 + 1u);
            }
            loop_init_3 = false;
            uint _e88 = i_6;
            if (_e88 < 4u) {
            } else {
                break;
            }
            {
                uint _e93 = i_6;
                if (!((_e93 == 1u))) {
                    uint _e99 = i_6;
                    local_46 = (_e99 == 2u);
                } else {
                    local_46 = true;
                }
                bool _e103 = local_46;
                uint _e107 = i_6;
                float2 a_22 = float2((_e103 ? b_6.z : b_6.x), ((_e107 >= 2u) ? b_6.w : b_6.y));
                uint _e114 = i_6;
                if (!((_e114 == 0u))) {
                    uint _e120 = i_6;
                    local_47 = (_e120 == 1u);
                } else {
                    local_47 = true;
                }
                bool _e124 = local_47;
                uint _e128 = i_6;
                if (!((_e128 == 1u))) {
                    uint _e134 = i_6;
                    local_48 = (_e134 == 2u);
                } else {
                    local_48 = true;
                }
                bool _e138 = local_48;
                float2 c_36 = float2((_e124 ? b_6.z : b_6.x), (_e138 ? b_6.w : b_6.y));
                float ta_1 = (dot((a_22 - s_15), d_10) / len2_);
                float tc = (dot((c_36 - s_15), d_10) / len2_);
                if (ta_1 >= lo_11) {
                    local_49 = (ta_1 <= hi_11);
                } else {
                    local_49 = false;
                }
                bool _e152 = local_49;
                if (_e152) {
                    float4 _e153 = r_10;
                    float4 _e156 = r_10;
                    r_10 = float4(min(_e153.xy, a_22), max(_e156.zw, a_22));
                }
                if (abs(lo_11) < REACH_FAR) {
                    local_50 = (((ta_1 - lo_11) * (tc - lo_11)) < 0.0);
                } else {
                    local_50 = false;
                }
                bool _e171 = local_50;
                if (_e171) {
                    float2 q_7 = (a_22 + ((c_36 - a_22) * ((lo_11 - ta_1) / (tc - ta_1))));
                    float4 _e178 = r_10;
                    float4 _e181 = r_10;
                    r_10 = float4(min(_e178.xy, q_7), max(_e181.zw, q_7));
                }
                if (abs(hi_11) < REACH_FAR) {
                    local_51 = (((ta_1 - hi_11) * (tc - hi_11)) < 0.0);
                } else {
                    local_51 = false;
                }
                bool _e196 = local_51;
                if (_e196) {
                    float2 q_8 = (a_22 + ((c_36 - a_22) * ((hi_11 - ta_1) / (tc - ta_1))));
                    float4 _e203 = r_10;
                    float4 _e206 = r_10;
                    r_10 = float4(min(_e203.xy, q_8), max(_e206.zw, q_8));
                }
            }
        }
    }
    float4 _e213 = r_10;
    float4 _e220 = r_10;
    r_10 = float4(max((_e213.xy - (1.0).xx), b_6.xy), min((_e220.zw + (1.0).xx), b_6.zw));
    float4 _e228 = r_10;
    float4 _e230 = r_10;
    float4 _e232 = r_10;
    return float4(_e228.xy, max(_e230.zw, _e232.xy));
}

float2 stop_pair(uint i_7)
{
    const Stop _e1 = ruin_stop(i_7);
    return float2(_e1.offset, asfloat(_e1.color));
}

uint naga_f2u32(float value) {
    return uint(clamp(value, 0.0, 4294967000.0));
}

float4 polygon_box(Clip k_6)
{
    uint end_1 = naga_f2u32((k_6.radii.x + k_6.radii.z));
    const float2 _e9 = stop_pair((end_1 - 2u));
    const float2 _e12 = stop_pair((end_1 - 1u));
    return float4(_e9, _e12);
}

bool clip_holds(Clip k_7, float4 b_7)
{
    float2 lo_2 = (float2)0;
    float2 hi_2 = (float2)0;
    float4 r_11 = (float4)0;
    float4 sx = (float4)0;
    float4 sy = (float4)0;
    bool local_52 = (bool)0;
    bool local_53 = (bool)0;
    bool local_54 = (bool)0;
    bool local_55 = (bool)0;
    bool local_56 = (bool)0;
    bool local_57 = (bool)0;
    bool local_58 = (bool)0;
    bool local_59 = (bool)0;
    bool local_60 = (bool)0;
    bool local_61 = (bool)0;
    bool local_62 = (bool)0;
    bool local_63 = (bool)0;
    bool local_64 = (bool)0;
    bool local_65 = (bool)0;

    lo_2 = b_7.xy;
    hi_2 = b_7.zw;
    r_11 = float4(k_7.rect.xy, (k_7.rect.xy + k_7.rect.zw));
    const float4 _e16 = radii_x(k_7.radii);
    sx = _e16;
    const float4 _e19 = radii_y(k_7.radii);
    sy = _e19;
    if (k_7.radii.w == MASK_CLIP) {
        return false;
    }
    if (k_7.radii.w == EXACT_CLIP) {
        if ((k_7.flags & INSCRIBED) == 0u) {
            return false;
        }
        const float4 _e36 = polygon_box(k_7);
        r_11 = _e36;
        sx = (0.0).xxxx;
        sy = (0.0).xxxx;
    }
    if (k_7.xform != 0u) {
        const Xform _e45 = xform(k_7.xform);
        if (_e45.t.w == 0.0) {
            float2 _e50 = lo_2;
            lo_2 = (_e50 - _e45.t.xy);
            float2 _e54 = hi_2;
            hi_2 = (_e54 - _e45.t.xy);
        } else {
            if (_e45.t.w == 1.0) {
                local_52 = (_e45.m.y == 0.0);
            } else {
                local_52 = false;
            }
            bool _e69 = local_52;
            if (_e69) {
                local_53 = (_e45.m.z == 0.0);
            } else {
                local_53 = false;
            }
            bool _e77 = local_53;
            if (_e77) {
                float _e81 = r_11.x;
                float _e86 = r_11.y;
                float _e91 = r_11.z;
                float _e96 = r_11.w;
                float4 a_23 = (float4((_e45.m.x * _e81), (_e45.m.w * _e86), (_e45.m.x * _e91), (_e45.m.w * _e96)) + _e45.t.xyxy);
                r_11 = float4(min(a_23.xy, a_23.zw), max(a_23.xy, a_23.zw));
                float4 _e109 = sx;
                float4 _e110 = sy;
                float4 most_1 = max(_e109, _e110);
                sx = ((max(max(most_1.x, most_1.y), max(most_1.z, most_1.w)) * max(abs(_e45.m.x), abs(_e45.m.w)))).xxxx;
                float4 _e128 = sx;
                sy = _e128;
            } else {
                return false;
            }
        }
    }
    float2 _e130 = lo_2;
    float4 _e131 = r_11;
    if (!(any((_e130 < _e131.xy)))) {
        float2 _e138 = hi_2;
        float4 _e139 = r_11;
        local_54 = any((_e138 > _e139.zw));
    } else {
        local_54 = true;
    }
    bool _e144 = local_54;
    if (_e144) {
        return false;
    }
    float _e147 = sx.x;
    if (!((_e147 <= 0.0))) {
        float _e154 = lo_2.x;
        float _e156 = r_11.x;
        float _e158 = sx.x;
        local_55 = (_e154 >= (_e156 + _e158));
    } else {
        local_55 = true;
    }
    bool _e162 = local_55;
    if (!(_e162)) {
        float _e167 = lo_2.y;
        float _e169 = r_11.y;
        float _e171 = sy.x;
        local_56 = (_e167 >= (_e169 + _e171));
    } else {
        local_56 = true;
    }
    bool _e175 = local_56;
    if (_e175) {
        float _e179 = sx.y;
        if (!((_e179 <= 0.0))) {
            float _e186 = hi_2.x;
            float _e188 = r_11.z;
            float _e190 = sx.y;
            local_58 = (_e186 <= (_e188 - _e190));
        } else {
            local_58 = true;
        }
        bool _e194 = local_58;
        if (!(_e194)) {
            float _e199 = lo_2.y;
            float _e201 = r_11.y;
            float _e203 = sy.y;
            local_59 = (_e199 >= (_e201 + _e203));
        } else {
            local_59 = true;
        }
        bool _e207 = local_59;
        local_57 = _e207;
    } else {
        local_57 = false;
    }
    bool _e209 = local_57;
    if (_e209) {
        float _e213 = sx.z;
        if (!((_e213 <= 0.0))) {
            float _e220 = hi_2.x;
            float _e222 = r_11.z;
            float _e224 = sx.z;
            local_61 = (_e220 <= (_e222 - _e224));
        } else {
            local_61 = true;
        }
        bool _e228 = local_61;
        if (!(_e228)) {
            float _e233 = hi_2.y;
            float _e235 = r_11.w;
            float _e237 = sy.z;
            local_62 = (_e233 <= (_e235 - _e237));
        } else {
            local_62 = true;
        }
        bool _e241 = local_62;
        local_60 = _e241;
    } else {
        local_60 = false;
    }
    bool _e243 = local_60;
    if (_e243) {
        float _e247 = sx.w;
        if (!((_e247 <= 0.0))) {
            float _e254 = lo_2.x;
            float _e256 = r_11.x;
            float _e258 = sx.w;
            local_64 = (_e254 >= (_e256 + _e258));
        } else {
            local_64 = true;
        }
        bool _e262 = local_64;
        if (!(_e262)) {
            float _e267 = hi_2.y;
            float _e269 = r_11.w;
            float _e271 = sy.w;
            local_65 = (_e267 <= (_e269 - _e271));
        } else {
            local_65 = true;
        }
        bool _e275 = local_65;
        local_63 = _e275;
    } else {
        local_63 = false;
    }
    bool _e277 = local_63;
    return _e277;
}

bool clips_hold(uint clip_, float4 b_8)
{
    uint i_8 = (uint)0;
    bool local_66 = (bool)0;

    i_8 = clip_;
    uint2 loop_bound_5 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_5 == uint2(0u, 0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        uint _e3 = i_8;
        if (_e3 != 0u) {
        } else {
            break;
        }
        {
            uint _e6 = i_8;
            const Clip _e7 = ruin_clip(_e6);
            if ((_e7.flags & FADES) == 0u) {
                const bool _e15 = clip_holds(_e7, b_8);
                local_66 = !(_e15);
            } else {
                local_66 = false;
            }
            bool _e18 = local_66;
            if (_e18) {
                return false;
            }
            i_8 = _e7.parent;
        }
    }
    return true;
}

float4 inscribed(Xform f_5, float4 h_2)
{
    float2 best = (0.0).xx;
    bool local_67 = (bool)0;
    bool local_68 = (bool)0;
    bool local_69 = (bool)0;

    float2 half_3 = ((h_2.zw - h_2.xy) * 0.5);
    const float2 _e12 = to_device(f_5, ((h_2.xy + h_2.zw) * 0.5));
    float2 p_41 = abs(f_5.im.xy);
    float2 q_9 = abs(f_5.im.zw);
    float2 a_24 = float2((half_3.x / (2.0 * p_41.x)), (half_3.x / (2.0 * q_9.x)));
    if (((p_41.y * a_24.x) + (q_9.y * a_24.y)) <= half_3.y) {
        best = a_24;
    }
    float2 b_33 = float2((half_3.y / (2.0 * p_41.y)), (half_3.y / (2.0 * q_9.y)));
    if (((p_41.x * b_33.x) + (q_9.x * b_33.y)) <= half_3.x) {
        float _e68 = best.x;
        float _e70 = best.y;
        local_67 = ((b_33.x * b_33.y) > (_e68 * _e70));
    } else {
        local_67 = false;
    }
    bool _e74 = local_67;
    if (_e74) {
        best = b_33;
    }
    float det_3 = ((p_41.x * q_9.y) - (q_9.x * p_41.y));
    if (det_3 != 0.0) {
        float2 x_27 = (float2(((half_3.x * q_9.y) - (q_9.x * half_3.y)), ((p_41.x * half_3.y) - (half_3.x * p_41.y))) / (det_3).xx);
        if (x_27.x >= 0.0) {
            local_68 = (x_27.y >= 0.0);
        } else {
            local_68 = false;
        }
        bool _e110 = local_68;
        if (_e110) {
            float _e117 = best.x;
            float _e119 = best.y;
            local_69 = ((x_27.x * x_27.y) > (_e117 * _e119));
        } else {
            local_69 = false;
        }
        bool _e123 = local_69;
        if (_e123) {
            best = x_27;
        }
    }
    float2 _e124 = best;
    float2 _e126 = best;
    return float4((_e12 - _e124), (_e12 + _e126));
}

Mix ZeroValueMix() {
    return (Mix)0;
}

Varyings ruin_vertex(uint vi_1, Instance inst_1)
{
    uint kind_2 = (uint)0;
    Cold rest = (Cold)0;
    Varyings out_3 = (Varyings)0;
    bool local_70 = (bool)0;
    bool local_71 = (bool)0;
    bool local_72 = (bool)0;
    bool local_73 = (bool)0;
    bool local_74 = (bool)0;
    uint following = (uint)0;
    uint fade = (uint)0;
    float alpha = 1.0;
    uint turn = 0u;
    bool local_75 = (bool)0;
    bool local_76 = (bool)0;
    uint k_8 = (uint)0;
    float4 base_1 = (float4)0;
    bool local_77 = (bool)0;
    uint4 corners = (uint4)0;
    Corners radii_now = (Corners)0;
    Mix tr_5 = (Mix)0;
    uint n_1 = (uint)0;
    uint one = (uint)0;
    float4 mask = (float4)0;
    bool local_78 = (bool)0;
    bool local_79 = (bool)0;
    bool local_80 = (bool)0;
    bool local_81 = (bool)0;
    bool local_82 = (bool)0;
    bool local_83 = (bool)0;
    bool local_84 = (bool)0;
    bool local_85 = (bool)0;
    bool local_86 = (bool)0;
    bool shut = false;
    bool local_87 = (bool)0;
    float4 b_9 = (float4)0;
    bool local_88 = (bool)0;
    bool local_89 = (bool)0;
    bool local_90 = (bool)0;
    uint quad = (uint)0;
    bool local_91 = (bool)0;
    bool local_92 = (bool)0;
    bool local_93 = (bool)0;
    float2 p_2 = (float2)0;
    float4 e_7 = (0.0).xxxx;
    bool local_94 = (bool)0;
    bool local_95 = (bool)0;
    bool local_96 = (bool)0;
    bool local_97 = (bool)0;
    bool local_98 = (bool)0;
    bool local_99 = (bool)0;
    bool local_100 = (bool)0;
    bool local_101 = (bool)0;
    uint i_9 = 4u;
    float4 h_3 = (float4)0;
    bool flat = (bool)0;
    bool local_102 = (bool)0;
    bool local_103 = (bool)0;
    bool local_104 = (bool)0;
    bool local_105 = (bool)0;
    bool local_106 = (bool)0;
    bool local_107 = (bool)0;
    bool local_108 = (bool)0;
    bool local_109 = (bool)0;

    kind_2 = (inst_1.head.x & 65535u);
    uint follows = (inst_1.head.x >> 16u);
    uint more = inst_1.head.w;
    uint _e14 = kind_2;
    if (_e14 == BARE_GLYPH) {
        kind_2 = GLYPH;
        rest.aux0_ = float4(float((more & 65535u)), float((more >> 16u)), 0.0, 0.0);
    } else {
        const Cold _e28 = ruin_cold(more);
        rest = _e28;
    }
    out_3.rect = inst_1.rect;
    float4 _e34 = rest.radii;
    out_3.radii = _e34;
    float4 _e37 = rest.aux0_;
    out_3.aux0_ = _e37;
    uint4 _e40 = rest.aux1_;
    out_3.aux1_ = _e40;
    uint _e43 = kind_2;
    out_3.head = uint4(inst_1.color, _e43, inst_1.head.yz);
    uint4 _e49 = rest.tail;
    out_3.tail = _e49;
    out_3.tile_gap = (0.0).xx;
    uint _e53 = kind_2;
    if (!((_e53 == LINEAR))) {
        uint _e59 = kind_2;
        local_70 = (_e59 == RADIAL);
    } else {
        local_70 = true;
    }
    bool _e63 = local_70;
    if (!(_e63)) {
        uint _e67 = kind_2;
        local_71 = (_e67 == CONIC);
    } else {
        local_71 = true;
    }
    bool gradient = local_71;
    if (gradient) {
        uint _e76 = rest.aux1_.x;
        local_72 = ((_e76 & TILE_GAPS) != 0u);
    } else {
        local_72 = false;
    }
    bool _e82 = local_72;
    if (!(_e82)) {
        uint _e86 = kind_2;
        if (_e86 == IMAGE) {
            uint _e93 = rest.aux1_.z;
            local_74 = ((_e93 & IMAGE_GAPS) != 0u);
        } else {
            local_74 = false;
        }
        bool _e99 = local_74;
        local_73 = _e99;
    } else {
        local_73 = true;
    }
    bool _e101 = local_73;
    if (_e101) {
        const Cold _e105 = ruin_cold((more + 1u));
        out_3.tile_gap = _e105.radii.xy;
    }
    following = follows;
    const Clip _e111 = ruin_clip(inst_1.head.y);
    fade = _e111.alpha;
    uint2 loop_bound_6 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_6 == uint2(0u, 0u))) { break; }
        loop_bound_6 -= uint2(loop_bound_6.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e803 = turn;
            turn = (_e803 + 1u);
        }
        loop_init_4 = false;
        uint _e118 = turn;
        if (_e118 < 4294967295u) {
        } else {
            break;
        }
        {
            uint _e121 = following;
            bool fades = (_e121 == 0u);
            if (fades) {
                uint _e126 = fade;
                if (!((_e126 == 0u))) {
                    float _e132 = alpha;
                    local_76 = (_e132 <= 0.0);
                } else {
                    local_76 = true;
                }
                bool _e136 = local_76;
                local_75 = _e136;
            } else {
                local_75 = false;
            }
            bool _e138 = local_75;
            if (_e138) {
                break;
            }
            uint binding_index = following;
            const Track _e140 = track(binding_index);
            uint _e141 = following;
            k_8 = _e141;
            base_1 = inst_1.rect;
            following = 0u;
            if (fades) {
                uint _e146 = fade;
                const Clip _e147 = ruin_clip(_e146);
                const Clip _e149 = ruin_clip(_e147.parent);
                fade = _e149.alpha;
                k_8 = (_e147.flags >> 16u);
                uint _e154 = k_8;
                if (_e154 == 0u) {
                    float _e157 = alpha;
                    alpha = (_e157 * _e147.rect.x);
                    continue;
                }
            } else {
                if ((_e140.head.x & TRACK_BINDING) != 0u) {
                    k_8 = _e140.head.y;
                    following = _e140.head.z;
                    base_1 = asfloat(_e140.a);
                }
            }
            if (!(fades)) {
                uint _e176 = k_8;
                const Track _e177 = track(_e176);
                local_77 = ((_e177.head.x & RADIUS_TRACK) != 0u);
            } else {
                local_77 = false;
            }
            bool rounds = local_77;
            corners = (0u).xxxx;
            if (rounds) {
                const Cold _e189 = track_extra(binding_index);
                corners = _e189.aux1_;
            }
            radii_now = ConstructCorners((0.0).xxxx, (0.0).xxxx);
            tr_5 = ZeroValueMix();
            n_1 = 0u;
            uint2 loop_bound_7 = uint2(4294967295u, 4294967295u);
            bool loop_init_5 = true;
            while(true) {
                if (all(loop_bound_7 == uint2(0u, 0u))) { break; }
                loop_bound_7 -= uint2(loop_bound_7.y == 0u, 1u);
                if (!loop_init_5) {
                    uint _e286 = n_1;
                    n_1 = (_e286 + 1u);
                }
                loop_init_5 = false;
                uint _e201 = n_1;
                if (_e201 < 5u) {
                } else {
                    break;
                }
                {
                    uint _e204 = n_1;
                    uint c_37 = (_e204 - 1u);
                    uint _e207 = k_8;
                    one = _e207;
                    mask = (1.0).xxxx;
                    uint _e212 = n_1;
                    if (_e212 > 0u) {
                        uint _e216 = corners.x;
                        uint _e218 = corners.y;
                        uint _e223 = corners.z;
                        uint _e228 = corners.w;
                        one = ((c_37 == 3u) ? _e228 : ((c_37 == 2u) ? _e223 : ((c_37 == 1u) ? _e218 : _e216)));
                        mask = float4(float((c_37 == 0u)), float((c_37 == 1u)), float((c_37 == 2u)), float((c_37 == 3u)));
                    }
                    uint _e245 = n_1;
                    if (!((_e245 == 0u))) {
                        uint _e251 = one;
                        local_78 = (_e251 != 0u);
                    } else {
                        local_78 = true;
                    }
                    bool _e255 = local_78;
                    if (_e255) {
                        uint _e256 = one;
                        const Mix _e257 = track_mix(_e256);
                        tr_5 = _e257;
                        if (!(rounds)) {
                            break;
                        }
                        Mix _e259 = tr_5;
                        const Corners _e260 = mixed_radii(_e259);
                        float4 _e263 = radii_now.x;
                        float4 _e264 = mask;
                        float4 _e270 = mask;
                        radii_now.x = ((_e263 * ((1.0).xxxx - _e264)) + (_e260.x * _e270));
                        float4 _e275 = radii_now.y;
                        float4 _e276 = mask;
                        float4 _e282 = mask;
                        radii_now.y = ((_e275 * ((1.0).xxxx - _e276)) + (_e260.y * _e282));
                    }
                }
            }
            if (fades) {
                uint _e290 = tr_5.a.x;
                float start_8 = asfloat(_e290);
                float _e292 = alpha;
                uint _e295 = tr_5.b.x;
                float _e299 = tr_5.e;
                alpha = (_e292 * clamp((start_8 + ((asfloat(_e295) - start_8) * _e299)), 0.0, 1.0));
            } else {
                if (rounds) {
                    uint _e306 = kind_2;
                    if (_e306 == HOST) {
                        uint _e310 = k_8;
                        Corners _e311 = radii_now;
                        float4 _e312 = base_1;
                        const float4 _e315 = track_radii(_e310, _e311, _e312, asfloat(_e140.b));
                        const float4 _e319 = scaled_radii(_e315, asfloat(_e140.head.w));
                        out_3.radii = _e319;
                    } else {
                        uint _e320 = kind_2;
                        if (_e320 == SHADOW) {
                            uint _e327 = rest.tail.w;
                            local_79 = ((_e327 & SEAM_UNDERLAY) != 0u);
                        } else {
                            local_79 = false;
                        }
                        bool _e333 = local_79;
                        if (_e333) {
                            float4 bound = asfloat(_e140.b);
                            uint _e336 = k_8;
                            Corners _e337 = radii_now;
                            float4 _e338 = base_1;
                            const float4 _e339 = track_radii(_e336, _e337, _e338, bound);
                            float2 lo_12 = max((inst_1.rect.xy - bound.xy), (0.0).xx);
                            float2 hi_12 = max((((bound.xy + bound.zw) - inst_1.rect.xy) - inst_1.rect.zw), (0.0).xx);
                            float4 dx_1 = float4(lo_12.x, hi_12.x, hi_12.x, lo_12.x);
                            float4 dy_1 = float4(lo_12.y, lo_12.y, hi_12.y, hi_12.y);
                            const Cold _e369 = track_extra(binding_index);
                            float4 own = _e369.radii;
                            out_3.radii = max(max(own, (((_e339 - dx_1) - dy_1) - sqrt(((2.0 * dx_1) * dy_1)))), (0.0).xxxx);
                            float half_4 = (min(inst_1.rect.z, inst_1.rect.w) * 0.5);
                            const bool _e390 = elliptical(own);
                            if (!(_e390)) {
                                const bool _e394 = elliptical(_e339);
                                local_80 = _e394;
                            } else {
                                local_80 = true;
                            }
                            bool _e396 = local_80;
                            if (!(_e396)) {
                                float4 _e401 = out_3.radii;
                                local_81 = any((_e401 > (half_4).xxxx));
                            } else {
                                local_81 = true;
                            }
                            bool _e406 = local_81;
                            if (_e406) {
                                float4 _e412 = out_3.radii;
                                float4 round_3 = (step((0.0).xxxx, min(own, _e339)) * _e412);
                                float4 pair = ((1.0).xxxx - step((0.0).xxxx, min(own, _e339)));
                                const float4 _e421 = radii_x(own);
                                const float4 _e422 = radii_x(_e339);
                                float4 x_28 = (round_3 + (max(_e421, (_e422 - dx_1)) * pair));
                                const float4 _e427 = radii_y(own);
                                const float4 _e428 = radii_y(_e339);
                                float4 y_5 = (round_3 + (max(_e427, (_e428 - dy_1)) * pair));
                                const float4 _e435 = joined_corners(ConstructCorners(x_28, y_5), half_4);
                                out_3.radii = _e435;
                            }
                            uint _e437 = k_8;
                            Corners _e438 = radii_now;
                            float4 _e439 = base_1;
                            float4 _e441 = rest.aux0_;
                            const float4 _e442 = track_radii(_e437, _e438, _e439, _e441);
                            out_3.aux1_ = asuint(_e442);
                        } else {
                            uint _e444 = kind_2;
                            if (_e444 == SHADOW) {
                                uint _e447 = k_8;
                                Corners _e448 = radii_now;
                                float4 _e449 = base_1;
                                float4 _e450 = base_1;
                                const float4 _e451 = track_radii(_e447, _e448, _e449, _e450);
                                float _e455 = base_1.z;
                                float spread_1 = ((inst_1.rect.z - _e455) * 0.5);
                                const float4 _e460 = outset_radii(_e451, spread_1);
                                out_3.radii = _e460;
                                uint _e462 = k_8;
                                Corners _e463 = radii_now;
                                float4 _e464 = base_1;
                                float4 _e466 = rest.aux0_;
                                const float4 _e467 = track_radii(_e462, _e463, _e464, _e466);
                                out_3.aux1_ = asuint(_e467);
                            } else {
                                uint _e470 = k_8;
                                Corners _e471 = radii_now;
                                float4 _e472 = base_1;
                                const float4 _e474 = track_radii(_e470, _e471, _e472, inst_1.rect);
                                out_3.radii = _e474;
                                uint _e475 = kind_2;
                                if (_e475 == INSET) {
                                    float _e480 = rest.aux0_.z;
                                    float spread_2 = ((_e480 - inst_1.rect.z) * 0.5);
                                    float4 _e488 = out_3.radii;
                                    const float4 _e489 = outset_radii(_e488, spread_2);
                                    out_3.aux1_ = asuint(_e489);
                                }
                            }
                        }
                    }
                } else {
                    float e_14 = tr_5.e;
                    uint _e493 = k_8;
                    const Track _e494 = track(_e493);
                    if ((_e494.head.x & SHADOW_TRACK) != 0u) {
                        uint4 _e502 = tr_5.a;
                        float4 a_25 = asfloat(_e502);
                        uint4 _e505 = tr_5.b;
                        float4 s_16 = (a_25 + ((asfloat(_e505) - a_25) * e_14));
                        uint _e512 = tr_5.extra_a.y;
                        bool present_a = ((_e512 & 1u) != 0u);
                        uint _e519 = tr_5.extra_b.y;
                        bool present_b = ((_e519 & 1u) != 0u);
                        if (!(!(present_a))) {
                            if (present_b) {
                                local_83 = (e_14 >= 0.5);
                            } else {
                                local_83 = false;
                            }
                            bool _e533 = local_83;
                            local_82 = _e533;
                        } else {
                            local_82 = true;
                        }
                        bool use_b = local_82;
                        uint _e538 = tr_5.extra_a.y;
                        uint _e541 = tr_5.extra_b.y;
                        uint flags_9 = (use_b ? _e541 : _e538);
                        bool inset_1 = ((flags_9 & 2u) != 0u);
                        if (!(present_a)) {
                            local_84 = present_b;
                        } else {
                            local_84 = true;
                        }
                        bool _e551 = local_84;
                        if (_e551) {
                            uint _e554 = kind_2;
                            local_85 = (inset_1 == (_e554 == INSET));
                        } else {
                            local_85 = false;
                        }
                        bool visible_shadow = local_85;
                        uint _e565 = tr_5.extra_a.x;
                        uint _e568 = tr_5.extra_b.x;
                        const uint _e569 = mix_color(_e565, _e568, e_14);
                        out_3.head.x = (visible_shadow ? _e569 : 0u);
                        out_3.tail.x = asuint((max(s_16.z, 0.0) * 0.5));
                        uint _e582 = kind_2;
                        float spread_3 = ((_e582 == INSET) ? -(s_16.w) : s_16.w);
                        float4 _e587 = out_3.rect;
                        float4 _e594 = out_3.rect;
                        float4 r_17 = float4(((_e587.xy + s_16.xy) - (spread_3).xx), max((_e594.zw + ((2.0 * spread_3)).xx), (0.0).xx));
                        float4 _e605 = out_3.radii;
                        const float4 _e606 = outset_radii(_e605, spread_3);
                        uint _e607 = kind_2;
                        if (_e607 == INSET) {
                            out_3.aux0_ = r_17;
                            out_3.aux1_ = asuint(_e606);
                        } else {
                            out_3.rect = r_17;
                            out_3.radii = _e606;
                        }
                    } else {
                        uint _e615 = k_8;
                        const Track _e616 = track(_e615);
                        if ((_e616.head.x & FILTER_TRACK) != 0u) {
                            uint4 _e624 = tr_5.a;
                            float4 a_26 = asfloat(_e624);
                            uint4 _e627 = tr_5.b;
                            float4 value_1 = (a_26 + ((asfloat(_e627) - a_26) * e_14));
                            uint _e632 = kind_2;
                            if (_e632 == BLUR) {
                                out_3.tail.x = asuint(max(value_1.x, 0.0));
                            } else {
                                uint _e641 = kind_2;
                                if (_e641 == LAYER) {
                                    float4 _e646 = out_3.rect;
                                    float4 _e659 = out_3.rect;
                                    out_3.rect = float4((_e646.xy + (float2(sign(value_1.yz)) * floor((abs(value_1.yz) + (0.5).xx)))), _e659.zw);
                                    uint _e662 = k_8;
                                    const Track _e663 = track(_e662);
                                    if ((_e663.head.x & FILTER_TINT) != 0u) {
                                        uint _e674 = tr_5.extra_a.x;
                                        uint _e677 = tr_5.extra_b.x;
                                        const uint _e678 = mix_color(_e674, _e677, e_14);
                                        out_3.head.x = _e678;
                                        uint _e681 = out_3.tail.w;
                                        out_3.tail.w = (_e681 | LAYER_TINT);
                                    }
                                }
                            }
                        } else {
                            uint _e684 = kind_2;
                            if (!((_e684 == LAYER))) {
                                uint _e690 = kind_2;
                                local_86 = (_e690 == MASKED);
                            } else {
                                local_86 = true;
                            }
                            bool _e694 = local_86;
                            if (_e694) {
                                uint _e697 = tr_5.a.x;
                                float a_27 = asfloat(_e697);
                                uint _e703 = tr_5.b.x;
                                out_3.tail.x = asuint(clamp((a_27 + ((asfloat(_e703) - a_27) * e_14)), 0.0, 1.0));
                            } else {
                                uint _e712 = kind_2;
                                if (_e712 == BORDER) {
                                    uint _e715 = k_8;
                                    const Track _e716 = track(_e715);
                                    if ((_e716.head.x & BORDER_COLOR_TRACK) != 0u) {
                                        uint _e725 = out_3.tail.w;
                                        if ((_e725 & ONE_COLOR) != 0u) {
                                            uint _e733 = out_3.head.x;
                                            out_3.aux1_ = (_e733).xxxx;
                                        }
                                        uint _e735 = k_8;
                                        const Track _e736 = track(_e735);
                                        uint side_2 = ((_e736.head.x >> BORDER_SIDE_SHIFT) & 3u);
                                        uint _e745 = tr_5.a.x;
                                        uint _e748 = tr_5.b.x;
                                        const uint _e749 = mix_color(_e745, _e748, e_14);
                                        bool should_continue = false;
                                        switch(side_2) {
                                            case 0u: {
                                                out_3.aux1_.x = _e749;
                                                break;
                                            }
                                            case 1u: {
                                                out_3.aux1_.y = _e749;
                                                break;
                                            }
                                            case 2u: {
                                                out_3.aux1_.z = _e749;
                                                break;
                                            }
                                            default: {
                                                out_3.aux1_.w = _e749;
                                                break;
                                            }
                                        }
                                    } else {
                                        uint _e761 = tr_5.a.x;
                                        uint _e764 = tr_5.b.x;
                                        const uint _e765 = mix_color(_e761, _e764, e_14);
                                        uint _e768 = tr_5.a.y;
                                        uint _e771 = tr_5.b.y;
                                        const uint _e772 = mix_color(_e768, _e771, e_14);
                                        uint _e775 = tr_5.a.z;
                                        uint _e778 = tr_5.b.z;
                                        const uint _e779 = mix_color(_e775, _e778, e_14);
                                        uint _e782 = tr_5.a.w;
                                        uint _e785 = tr_5.b.w;
                                        const uint _e786 = mix_color(_e782, _e785, e_14);
                                        out_3.aux1_ = uint4(_e765, _e772, _e779, _e786);
                                    }
                                    uint _e790 = out_3.tail.w;
                                    out_3.tail.w = (_e790 & 4294967279u);
                                } else {
                                    uint _e797 = tr_5.a.x;
                                    uint _e800 = tr_5.b.x;
                                    const uint _e801 = mix_color(_e797, _e800, e_14);
                                    out_3.head.x = _e801;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    uint _e807 = kind_2;
    if (_e807 == BLUR) {
        uint _e814 = out_3.tail.w;
        local_87 = ((_e814 & BLUR_GATED) != 0u);
    } else {
        local_87 = false;
    }
    bool _e820 = local_87;
    if (_e820) {
        uint4 _e822 = out_3.tail;
        const float _e823 = gated_blur(_e822);
        shut = (_e823 < 0.0);
        out_3.tail.x = asuint(_e823);
    }
    float4 _e830 = out_3.rect;
    float4 _e833 = out_3.rect;
    float4 _e836 = out_3.rect;
    b_9 = float4(_e830.xy, (_e833.xy + _e836.zw));
    uint _e841 = kind_2;
    if (_e841 == SHADOW) {
        uint _e846 = out_3.tail.x;
        float pad = ((3.0 * asfloat(_e846)) + 1.0);
        float4 _e852 = b_9;
        b_9 = (_e852 + float4(-(pad), -(pad), pad, pad));
    }
    uint _e857 = kind_2;
    if (!((_e857 == LINEAR))) {
        uint _e863 = kind_2;
        local_88 = (_e863 == RADIAL);
    } else {
        local_88 = true;
    }
    bool _e867 = local_88;
    if (_e867) {
        Varyings _e868 = out_3;
        uint _e869 = kind_2;
        float4 _e870 = b_9;
        const float4 _e871 = gradient_reach(_e868, _e869, _e870);
        b_9 = _e871;
    }
    uint _e872 = kind_2;
    if (_e872 == GLYPH) {
        local_89 = (inst_1.head.z != 0u);
    } else {
        local_89 = false;
    }
    bool _e882 = local_89;
    if (_e882) {
        const Xform _e887 = xform(inst_1.head.z);
        local_90 = (_e887.t.w != 0.0);
    } else {
        local_90 = false;
    }
    bool _e893 = local_90;
    if (_e893) {
        float4 _e894 = b_9;
        b_9 = (_e894 + float4(-0.5, -0.5, 0.5, 0.5));
    }
    quad = vi_1;
    if (vi_1 >= 4u) {
        quad = min((vi_1 - 4u), 3u);
    }
    uint _e908 = quad;
    uint _e912 = quad;
    float2 corner_6 = float2(float((_e908 & 1u)), float((_e912 >> 1u)));
    const Globals _e917 = ruin_globals();
    float _e919 = alpha;
    out_3.alpha = _e919;
    if (inst_1.head.z != 0u) {
        const Xform _e926 = xform(inst_1.head.z);
        if (_e926.t.w == PROJECTIVE) {
            const Rows _e931 = forward(_e926);
            float4 _e932 = b_9;
            const float _e934 = corner_reach(_e926, _e931, _e932.xy);
            float4 _e935 = b_9;
            const float _e937 = corner_reach(_e926, _e931, _e935.zy);
            float4 _e939 = b_9;
            const float _e941 = corner_reach(_e926, _e931, _e939.zw);
            float4 _e942 = b_9;
            const float _e944 = corner_reach(_e926, _e931, _e942.xw);
            float reach_3 = min(max(max(_e934, _e937), max(_e941, _e944)), MAX_PROJECTIVE_REACH);
            float4 _e949 = b_9;
            float4 grown = (_e949 + float4(-(reach_3), -(reach_3), reach_3, reach_3));
            float2 lp = lerp(grown.xy, grown.zw, corner_6);
            float w_5 = (((_e931.r2_.x * lp.x) + (_e931.r2_.y * lp.y)) + _e931.r2_.z);
            float x_29 = (((_e931.r0_.x * lp.x) + (_e931.r0_.y * lp.y)) + _e931.r0_.z);
            float y_6 = (((_e931.r1_.x * lp.x) + (_e931.r1_.y * lp.y)) + _e931.r1_.z);
            out_3.position = float4(((((x_29 - (_e917.origin.x * w_5)) / _e917.size.x) * 2.0) - w_5), -(((((y_6 - (_e917.origin.y * w_5)) / _e917.size.y) * 2.0) - w_5)), 0.0, w_5);
            float _e1017 = alpha;
            if (!((_e1017 <= 0.0))) {
                local_91 = (_e926.t.z <= 0.0);
            } else {
                local_91 = true;
            }
            bool _e1028 = local_91;
            if (_e1028) {
                out_3.position = float4(0.0, 0.0, 0.0, 1.0);
            }
            Varyings _e1035 = out_3;
            const Varyings varyings = _e1035;
            return varyings;
        }
    }
    float4 _e1038 = b_9;
    const float4 _e1039 = device_bounds(inst_1.head.z, _e1038);
    b_9 = _e1039;
    const Clip _e1042 = ruin_clip(inst_1.head.y);
    float4 cb_3 = _e1042.bounds;
    float4 _e1044 = b_9;
    float4 _e1048 = b_9;
    b_9 = float4(max(_e1044.xy, cb_3.xy), min(_e1048.zw, cb_3.zw));
    float4 _e1053 = b_9;
    float4 _e1056 = b_9;
    b_9 = float4(floor(_e1053.xy), ceil(_e1056.zw));
    float4 _e1060 = b_9;
    float4 _e1062 = b_9;
    float4 _e1064 = b_9;
    b_9 = float4(_e1060.xy, max(_e1062.zw, _e1064.xy));
    uint _e1068 = kind_2;
    if (_e1068 != HOST) {
        float4 _e1075 = b_9;
        const bool _e1076 = clips_hold(inst_1.head.y, _e1075);
        local_92 = _e1076;
    } else {
        local_92 = false;
    }
    bool _e1078 = local_92;
    if (_e1078) {
        out_3.head.z = 0u;
    }
    float _e1082 = alpha;
    if (!((_e1082 <= 0.0))) {
        bool _e1088 = shut;
        local_93 = _e1088;
    } else {
        local_93 = true;
    }
    bool _e1090 = local_93;
    if (_e1090) {
        float4 _e1091 = b_9;
        float4 _e1093 = b_9;
        b_9 = float4(_e1091.xy, _e1093.xy);
    }
    float4 _e1096 = b_9;
    float4 _e1098 = b_9;
    p_2 = lerp(_e1096.xy, _e1098.zw, corner_6);
    if (vi_1 >= 4u) {
        uint _e1109 = kind_2;
        if (!((_e1109 == FILL))) {
            uint _e1115 = kind_2;
            local_95 = (_e1115 == LINEAR);
        } else {
            local_95 = true;
        }
        bool _e1119 = local_95;
        if (!(_e1119)) {
            uint _e1123 = kind_2;
            local_96 = (_e1123 == RADIAL);
        } else {
            local_96 = true;
        }
        bool _e1127 = local_96;
        if (!(_e1127)) {
            uint _e1131 = kind_2;
            local_97 = (_e1131 == CONIC);
        } else {
            local_97 = true;
        }
        bool _e1135 = local_97;
        local_94 = _e1135;
    } else {
        local_94 = false;
    }
    bool _e1137 = local_94;
    if (_e1137) {
        uint _e1138 = kind_2;
        if (_e1138 == RADIAL) {
            Varyings _e1141 = out_3;
            const float4 _e1144 = radial_box(_e1141, inst_1.head.z);
            e_7 = _e1144;
        }
        Varyings _e1145 = out_3;
        const float4 _e1148 = round_box(_e1145, inst_1.head.z);
        if (_e1148.z > 0.0) {
            float _e1155 = e_7.z;
            if (!((_e1155 <= 0.0))) {
                float _e1165 = e_7.z;
                float _e1167 = e_7.w;
                local_99 = ((_e1148.z * _e1148.w) < (_e1165 * _e1167));
            } else {
                local_99 = true;
            }
            bool _e1171 = local_99;
            local_98 = _e1171;
        } else {
            local_98 = false;
        }
        bool _e1173 = local_98;
        if (_e1173) {
            e_7 = _e1148;
        }
        float _e1175 = e_7.z;
        if (_e1175 > 0.0) {
            float4 _e1178 = b_9;
            float4 _e1180 = e_7;
            float4 _e1182 = e_7;
            float4 _e1187 = b_9;
            float4 _e1189 = e_7;
            float4 _e1191 = e_7;
            float4 t_21 = float4(max(_e1178.xy, floor((_e1180.xy - _e1182.zw))), min(_e1187.zw, ceil((_e1189.xy + _e1191.zw))));
            float4 _e1197 = b_9;
            float4 _e1199 = b_9;
            float2 size_9 = max((_e1197.zw - _e1199.xy), (0.0).xx);
            float2 kept_1 = max((t_21.zw - t_21.xy), (0.0).xx);
            if (t_21.z > t_21.x) {
                local_100 = (t_21.w > t_21.y);
            } else {
                local_100 = false;
            }
            bool _e1220 = local_100;
            if (_e1220) {
                float4 _e1230 = e_7;
                const float _e1231 = cut_area(t_21, _e1230);
                local_101 = ((((size_9.x * size_9.y) - (kept_1.x * kept_1.y)) + _e1231) >= CUT_AREA);
            } else {
                local_101 = false;
            }
            bool _e1236 = local_101;
            if (_e1236) {
                b_9 = t_21;
            } else {
                e_7 = (0.0).xxxx;
            }
        }
    }
    float _e1240 = e_7.z;
    if (_e1240 > 0.0) {
        uint j_5 = (vi_1 - 4u);
        if (j_5 == 0u) {
            i_9 = 0u;
        } else {
            if (j_5 < 8u) {
                i_9 = (((j_5 & 1u) != 0u) ? naga_div((j_5 + 1u), 2u) : (8u - naga_div(j_5, 2u)));
            }
        }
        float4 _e1265 = b_9;
        float4 _e1266 = e_7;
        uint _e1267 = i_9;
        const float2 _e1268 = cut_point(_e1265, _e1266, _e1267);
        p_2 = _e1268;
    } else {
        if (vi_1 >= 4u) {
            uint _e1271 = kind_2;
            Varyings _e1272 = out_3;
            const float4 _e1273 = hollow(_e1271, _e1272);
            h_3 = _e1273;
            flat = (inst_1.head.z == 0u);
            bool _e1280 = flat;
            if (!(_e1280)) {
                const Xform _e1284 = xform(inst_1.head.z);
                if (_e1284.t.w == 0.0) {
                    flat = true;
                    float4 _e1290 = h_3;
                    h_3 = (_e1290 + float4(_e1284.t.xy, _e1284.t.xy));
                } else {
                    if (_e1284.t.w == 1.0) {
                        const bool _e1304 = level(_e1284.m);
                        local_102 = _e1304;
                    } else {
                        local_102 = false;
                    }
                    bool _e1306 = local_102;
                    if (_e1306) {
                        flat = true;
                        float _e1309 = h_3.z;
                        float _e1311 = h_3.x;
                        if (_e1309 > _e1311) {
                            float _e1316 = h_3.w;
                            float _e1318 = h_3.y;
                            local_103 = (_e1316 > _e1318);
                        } else {
                            local_103 = false;
                        }
                        bool _e1321 = local_103;
                        if (_e1321) {
                            float4 _e1322 = h_3;
                            const float2 _e1324 = to_device(_e1284, _e1322.xy);
                            float4 _e1325 = h_3;
                            const float2 _e1327 = to_device(_e1284, _e1325.zw);
                            h_3 = float4(min(_e1324, _e1327), max(_e1324, _e1327));
                        }
                    } else {
                        if (_e1284.t.w == 1.0) {
                            float _e1338 = h_3.z;
                            float _e1340 = h_3.x;
                            local_104 = (_e1338 > _e1340);
                        } else {
                            local_104 = false;
                        }
                        bool _e1343 = local_104;
                        if (_e1343) {
                            float _e1347 = h_3.w;
                            float _e1349 = h_3.y;
                            local_105 = (_e1347 > _e1349);
                        } else {
                            local_105 = false;
                        }
                        bool _e1352 = local_105;
                        if (_e1352) {
                            float4 _e1353 = h_3;
                            const float4 _e1354 = inscribed(_e1284, _e1353);
                            h_3 = _e1354;
                            float _e1356 = h_3.z;
                            float _e1358 = h_3.x;
                            float _e1361 = h_3.w;
                            float _e1363 = h_3.y;
                            flat = (((_e1356 - _e1358) * (_e1361 - _e1363)) >= INSCRIBED_AREA);
                        }
                    }
                }
            }
            float4 _e1368 = h_3;
            float4 _e1374 = b_9;
            float4 _e1377 = h_3;
            float4 _e1383 = b_9;
            h_3 = float4(max((ceil(_e1368.xy) + (1.0).xx), _e1374.xy), min((floor(_e1377.zw) - (1.0).xx), _e1383.zw));
            float4 _e1387 = h_3;
            float4 _e1389 = h_3;
            float2 size_10 = max((_e1387.zw - _e1389.xy), (0.0).xx);
            uint _e1395 = kind_2;
            if (_e1395 == RADIAL) {
                local_106 = ((size_10.x * size_10.y) < CUT_AREA);
            } else {
                local_106 = false;
            }
            bool _e1406 = local_106;
            if (_e1406) {
                flat = false;
            }
            bool _e1408 = flat;
            if (_e1408) {
                float _e1412 = h_3.z;
                float _e1414 = h_3.x;
                local_107 = (_e1412 > _e1414);
            } else {
                local_107 = false;
            }
            bool _e1417 = local_107;
            if (_e1417) {
                float _e1421 = h_3.w;
                float _e1423 = h_3.y;
                local_108 = (_e1421 > _e1423);
            } else {
                local_108 = false;
            }
            bool _e1426 = local_108;
            if (_e1426) {
                uint j_6 = (vi_1 - 4u);
                uint c_38 = ((j_6 >> 1u) & 3u);
                if (!((c_38 == 1u))) {
                    local_109 = (c_38 == 2u);
                } else {
                    local_109 = true;
                }
                bool _e1441 = local_109;
                float2 at_8 = float2(float(_e1441), float((c_38 >= 2u)));
                if ((j_6 & 1u) != 0u) {
                    float4 _e1451 = h_3;
                    float4 _e1453 = h_3;
                    p_2 = lerp(_e1451.xy, _e1453.zw, at_8);
                } else {
                    float4 _e1456 = b_9;
                    float4 _e1458 = b_9;
                    p_2 = lerp(_e1456.xy, _e1458.zw, at_8);
                }
            }
        }
    }
    float2 _e1461 = p_2;
    float2 ndc = ((((_e1461 - _e917.origin) / _e917.size) * 2.0) - (1.0).xx);
    out_3.position = float4(ndc.x, -(ndc.y), 0.0, 1.0);
    Varyings _e1478 = out_3;
    const Varyings varyings_1 = _e1478;
    return varyings_1;
}

float channel_linear(float v_16)
{
    if (v_16 <= 0.04045) {
        return (v_16 / 12.92);
    }
    return pow(max(((v_16 + 0.055) / 1.055), 0.0), 2.4);
}

float channel_srgb(float v_17)
{
    if (v_17 <= 0.0031308) {
        return (v_17 * 12.92);
    }
    return ((1.055 * pow(max(v_17, 0.0), 0.41666666)) - 0.055);
}

float4 ink(float4 c_7)
{
    float k_9 = (float)0;
    bool local_110 = (bool)0;

    const bool _e1 = ruin_linear_blend();
    if (!(_e1)) {
        return c_7;
    }
    k_9 = max(max(c_7.w, c_7.x), max(c_7.y, c_7.z));
    if (HDR) {
        local_110 = (c_7.w > 0.0);
    } else {
        local_110 = false;
    }
    bool _e18 = local_110;
    if (_e18) {
        k_9 = c_7.w;
    }
    float _e20 = k_9;
    if (_e20 <= 0.0) {
        return c_7;
    }
    float _e24 = k_9;
    const float _e26 = channel_linear((c_7.x / _e24));
    float _e28 = k_9;
    const float _e30 = channel_linear((c_7.y / _e28));
    float _e32 = k_9;
    const float _e34 = channel_linear((c_7.z / _e32));
    float _e36 = k_9;
    return float4((float3(_e26, _e30, _e34) * _e36), c_7.w);
}

float4 encoded(float4 c_8)
{
    bool local_111 = (bool)0;

    const bool _e1 = ruin_linear_blend();
    if (!(!(_e1))) {
        local_111 = (c_8.w <= 0.0);
    } else {
        local_111 = true;
    }
    bool _e10 = local_111;
    if (_e10) {
        return c_8;
    }
    const float _e14 = channel_srgb((c_8.x / c_8.w));
    const float _e18 = channel_srgb((c_8.y / c_8.w));
    const float _e22 = channel_srgb((c_8.z / c_8.w));
    return float4((float3(_e14, _e18, _e22) * c_8.w), c_8.w);
}

float3 ellipse_edge(float2 c_9, float2 r_12, float2 p_3)
{
    float2 u_5 = ((p_3 - c_9) / r_12);
    float2 g_4 = (u_5 / r_12);
    float k1_ = sqrt(((u_5.x * u_5.x) + (u_5.y * u_5.y)));
    float k2_ = sqrt(((g_4.x * g_4.x) + (g_4.y * g_4.y)));
    if (k2_ <= 0.0) {
        return float3(-(min(r_12.x, r_12.y)), 1.0, 0.0);
    }
    return float3(((k1_ * (k1_ - 1.0)) / k2_), (g_4 / (k2_).xx));
}

float3 elliptical_edge(float4 rect_1, float4 radii, float2 p_4)
{
    float3 out_4 = (float3)0;
    uint k_10 = 0u;
    bool local_112 = (bool)0;
    bool local_113 = (bool)0;
    bool local_114 = (bool)0;

    float2 h_6 = (rect_1.zw * 0.5);
    float2 c_39 = (p_4 - (rect_1.xy + h_6));
    float2 q_10 = (abs(c_39) - h_6);
    out_4 = float3(q_10.y, 0.0, ((c_39.y < 0.0) ? -1.0 : 1.0));
    if (q_10.x > q_10.y) {
        out_4 = float3(q_10.x, ((c_39.x < 0.0) ? -1.0 : 1.0), 0.0);
    }
    const float4 _e33 = radii_x(radii);
    const float4 _e34 = radii_y(radii);
    uint2 loop_bound_8 = uint2(4294967295u, 4294967295u);
    bool loop_init_6 = true;
    while(true) {
        if (all(loop_bound_8 == uint2(0u, 0u))) { break; }
        loop_bound_8 -= uint2(loop_bound_8.y == 0u, 1u);
        if (!loop_init_6) {
            uint _e98 = k_10;
            k_10 = (_e98 + 1u);
        }
        loop_init_6 = false;
        uint _e37 = k_10;
        if (_e37 < 4u) {
        } else {
            break;
        }
        {
            uint _e40 = k_10;
            uint _e42 = k_10;
            float2 r_18 = float2(_e33[min(uint(_e40), 3u)], _e34[min(uint(_e42), 3u)]);
            uint _e45 = k_10;
            if (!((_e45 == 1u))) {
                uint _e51 = k_10;
                local_112 = (_e51 == 2u);
            } else {
                local_112 = true;
            }
            bool _e55 = local_112;
            uint _e59 = k_10;
            float2 s_17 = float2((_e55 ? 1.0 : -1.0), ((_e59 >= 2u) ? 1.0 : -1.0));
            float2 u_6 = (((s_17 * c_39) - h_6) + r_18);
            if (r_18.x > 0.0) {
                local_113 = (u_6.x > 0.0);
            } else {
                local_113 = false;
            }
            bool _e78 = local_113;
            if (_e78) {
                local_114 = (u_6.y > 0.0);
            } else {
                local_114 = false;
            }
            bool _e85 = local_114;
            if (_e85) {
                const float3 _e88 = ellipse_edge((0.0).xx, r_18, u_6);
                float _e91 = out_4.x;
                if (_e88.x > _e91) {
                    out_4 = float3(_e88.x, (s_17 * _e88.yz));
                }
            }
        }
    }
    float3 _e100 = out_4;
    return _e100;
}

float3 edge(float4 rect_2, float4 radii_1, float2 p_5)
{
    float r_13 = (float)0;
    bool local_115 = (bool)0;

    const bool _e3 = elliptical(radii_1);
    if (_e3) {
        const float3 _e4 = elliptical_edge(rect_2, radii_1, p_5);
        return _e4;
    }
    float2 h_7 = (rect_2.zw * 0.5);
    float2 q0_1 = (p_5 - (rect_2.xy + h_7));
    if (q0_1.x < 0.0) {
        r_13 = ((q0_1.y < 0.0) ? radii_1.x : radii_1.w);
    } else {
        r_13 = ((q0_1.y < 0.0) ? radii_1.y : radii_1.z);
    }
    float _e27 = r_13;
    r_13 = min(_e27, min(h_7.x, h_7.y));
    float _e34 = r_13;
    float2 q_11 = ((abs(q0_1) - h_7) + (_e34).xx);
    float2 s_18 = float2(((q0_1.x < 0.0) ? -1.0 : 1.0), ((q0_1.y < 0.0) ? -1.0 : 1.0));
    if (q_11.x > 0.0) {
        local_115 = (q_11.y > 0.0);
    } else {
        local_115 = false;
    }
    bool _e59 = local_115;
    if (_e59) {
        float l_5 = sqrt(((q_11.x * q_11.x) + (q_11.y * q_11.y)));
        float _e68 = r_13;
        return float3((l_5 - _e68), ((s_18 * q_11) / (l_5).xx));
    }
    float _e77 = r_13;
    float d_11 = (max(q_11.x, q_11.y) - _e77);
    if (q_11.x > q_11.y) {
        return float3(d_11, s_18.x, 0.0);
    }
    return float3(d_11, 0.0, s_18.y);
}

float edge_coverage(float d_1, float2 n_2)
{
    float near = 1.0;

    float2 m_11 = abs(n_2);
    float a_28 = max(m_11.x, m_11.y);
    float b_34 = min(m_11.x, m_11.y);
    float flat_1 = ((a_28 - b_34) * 0.5);
    float end_2 = ((a_28 + b_34) * 0.5);
    float t_22 = abs(d_1);
    if (t_22 <= flat_1) {
        near = (0.5 + (t_22 / a_28));
    } else {
        if (t_22 < end_2) {
            float u_7 = (end_2 - t_22);
            near = (1.0 - ((u_7 * u_7) / ((2.0 * a_28) * b_34)));
        }
    }
    float _e31 = near;
    float _e34 = near;
    return ((d_1 <= 0.0) ? _e34 : (1.0 - _e31));
}

float coverage(float4 rect_3, float4 radii_2, float2 p_6)
{
    if (all((radii_2 == (0.0).xxxx))) {
        float w_6 = clamp((min((p_6.x + 1.0), (rect_3.x + rect_3.z)) - max(p_6.x, rect_3.x)), 0.0, 1.0);
        float h_8 = clamp((min((p_6.y + 1.0), (rect_3.y + rect_3.w)) - max(p_6.y, rect_3.y)), 0.0, 1.0);
        return (w_6 * h_8);
    }
    const float3 _e39 = edge(rect_3, radii_2, (p_6 + (0.5).xx));
    const float _e42 = edge_coverage(_e39.x, _e39.yz);
    return _e42;
}

float affine_edge_coverage(float d_2, float2 g)
{
    float len2_1 = ((g.x * g.x) + (g.y * g.y));
    if (len2_1 <= 0.0) {
        return 0.0;
    }
    float k_25 = (1.0 / sqrt(len2_1));
    const float _e17 = edge_coverage((d_2 * k_25), (g * k_25));
    return _e17;
}

float coverage_x(float4 rect_4, float4 radii_3, uint x_9, float2 p_7)
{
    float2 q = (float2)0;
    float2 l = (0.0).xx;
    float4 j_1 = (float4)0;

    q = p_7;
    if (x_9 != 0u) {
        const Xform _e7 = xform(x_9);
        if (_e7.t.w != 0.0) {
            j_1 = _e7.im;
            if (_e7.t.w == PROJECTIVE) {
                const PixelFrame _e24 = frame(_e7, (p_7 + (0.5).xx));
                if (_e24.w <= 0.0) {
                    return 0.0;
                }
                l = _e24.l;
                j_1 = _e24.j;
            } else {
                const float2 _e34 = local(x_9, (p_7 + (0.5).xx));
                l = _e34;
            }
            float2 _e35 = l;
            const float3 _e36 = edge(rect_4, radii_3, _e35);
            float _e39 = j_1.x;
            float _e43 = j_1.y;
            float _e48 = j_1.z;
            float _e52 = j_1.w;
            const float _e57 = affine_edge_coverage(_e36.x, float2(((_e39 * _e36.y) + (_e43 * _e36.z)), ((_e48 * _e36.y) + (_e52 * _e36.z))));
            return _e57;
        }
        q = (p_7 - _e7.t.xy);
    }
    float2 _e61 = q;
    const float _e62 = coverage(rect_4, radii_3, _e61);
    return _e62;
}

float4 joined_sides(uint flags_1)
{
    return float4(min(((flags_1).xxxx & uint4(1u, 2u, 4u, 8u)), (1u).xxxx));
}

float joined_side(float4 rect_5, uint flags_2, float2 lc)
{
    float4 inside_1 = float4(step(rect_5.y, lc.y), (1.0 - step((rect_5.x + rect_5.z), lc.x)), (1.0 - step((rect_5.y + rect_5.w), lc.y)), step(rect_5.x, lc.x));
    const float4 _e24 = joined_sides(flags_2);
    float4 keep = lerp((1.0).xxxx, inside_1, _e24);
    return (((keep.x * keep.y) * keep.z) * keep.w);
}

float4 joined_rect(float4 rect_6, uint flags_3)
{
    const float4 _e2 = joined_sides(flags_3);
    float4 g_5 = (_e2 * JOIN_PAST);
    return float4((rect_6.x - g_5.w), (rect_6.y - g_5.x), ((rect_6.z + g_5.y) + g_5.w), ((rect_6.w + g_5.x) + g_5.z));
}

float joined_coverage(float4 rect_7, float4 radii_4, uint flags_4, uint x_10, float2 p_8, float2 lc_1)
{
    const float _e6 = joined_side(rect_7, flags_4, lc_1);
    const float4 _e7 = joined_rect(rect_7, flags_4);
    const float _e8 = coverage_x(_e7, radii_4, x_10, p_8);
    return (_e6 * _e8);
}

float fill_coverage(float4 rect_8, float4 radii_5, uint flags_5, uint x_11, float2 p_9, float2 lc_2)
{
    uint joins = (naga_div(flags_5, FILL_JOIN_TOP) & 15u);
    if (joins == 0u) {
        const float _e12 = coverage_x(rect_8, radii_5, x_11, p_9);
        return _e12;
    }
    const float _e13 = joined_coverage(rect_8, radii_5, joins, x_11, p_9, lc_2);
    return _e13;
}

bool host_masked(float4 radii_6, float alpha_1, uint clip_1)
{
    bool local_116 = (bool)0;
    uint i_10 = (uint)0;
    bool local_117 = (bool)0;
    bool local_118 = (bool)0;

    if (!((alpha_1 < 1.0))) {
        local_116 = any((radii_6 != (0.0).xxxx));
    } else {
        local_116 = true;
    }
    bool _e13 = local_116;
    if (_e13) {
        return true;
    }
    i_10 = clip_1;
    uint2 loop_bound_9 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_9 == uint2(0u, 0u))) { break; }
        loop_bound_9 -= uint2(loop_bound_9.y == 0u, 1u);
        uint _e16 = i_10;
        if (_e16 != 0u) {
        } else {
            break;
        }
        {
            uint _e19 = i_10;
            const Clip _e20 = ruin_clip(_e19);
            if ((_e20.flags & FADES) == 0u) {
                if (!(any((_e20.radii != (0.0).xxxx)))) {
                    if (_e20.xform != 0u) {
                        const Xform _e40 = xform(_e20.xform);
                        local_118 = (_e40.t.w != 0.0);
                    } else {
                        local_118 = false;
                    }
                    bool _e46 = local_118;
                    local_117 = _e46;
                } else {
                    local_117 = true;
                }
                bool _e48 = local_117;
                if (_e48) {
                    return true;
                }
            }
            i_10 = _e20.parent;
        }
    }
    return false;
}

float4 polygon_box_on_device(Clip k_11)
{
    float4 r_14 = (float4)0;
    bool local_119 = (bool)0;
    bool local_120 = (bool)0;

    const float4 _e1 = polygon_box(k_11);
    r_14 = _e1;
    if (k_11.xform != 0u) {
        const Xform _e7 = xform(k_11.xform);
        if (_e7.t.w == 0.0) {
            float4 _e12 = r_14;
            r_14 = (_e12 + _e7.t.xyxy);
        } else {
            if (_e7.t.w == 1.0) {
                local_119 = (_e7.m.y == 0.0);
            } else {
                local_119 = false;
            }
            bool _e27 = local_119;
            if (_e27) {
                local_120 = (_e7.m.z == 0.0);
            } else {
                local_120 = false;
            }
            bool _e35 = local_120;
            if (_e35) {
                float _e39 = r_14.x;
                float _e44 = r_14.y;
                float _e49 = r_14.z;
                float _e54 = r_14.w;
                float4 a_29 = (float4((_e7.m.x * _e39), (_e7.m.w * _e44), (_e7.m.x * _e49), (_e7.m.w * _e54)) + _e7.t.xyxy);
                r_14 = float4(min(a_29.xy, a_29.zw), max(a_29.xy, a_29.zw));
            } else {
                r_14 = float4(1.0, 1.0, 0.0, 0.0);
            }
        }
    }
    float4 _e72 = r_14;
    return _e72;
}

float2 jacobian_extents(float4 j_2)
{
    float p_42 = ((j_2.x * j_2.x) + (j_2.y * j_2.y));
    float q_12 = ((j_2.z * j_2.z) + (j_2.w * j_2.w));
    float r_19 = ((j_2.x * j_2.z) + (j_2.y * j_2.w));
    float mean = (0.5 * (p_42 + q_12));
    float disc = sqrt((((0.25 * (p_42 - q_12)) * (p_42 - q_12)) + (r_19 * r_19)));
    return float2(sqrt(max((mean - disc), 0.0)), sqrt((mean + disc)));
}

Nearest ConstructNearest(float arg0, float2 arg1, float arg2) {
    Nearest ret = (Nearest)0;
    ret.d = arg0;
    ret.n = arg1;
    ret.w = arg2;
    return ret;
}

Nearest no_nearest()
{
    const Nearest nearest = ConstructNearest(0.75, float2(1.0, 0.0), 1.0);
    return nearest;
}

uint path_entry(uint base_2, uint entries, uint i_11)
{
    const float2 _e7 = stop_pair(((base_2 + entries) + (i_11 >> 1u)));
    return naga_f2u32((((i_11 & 1u) == 1u) ? _e7.y : _e7.x));
}

float path_dot(float2 a_3, float2 b_10)
{
    return ((a_3.x * b_10.x) + (a_3.y * b_10.y));
}

Sd ConstructSd(float arg0, float2 arg1) {
    Sd ret = (Sd)0;
    ret.d = arg0;
    ret.n = arg1;
    return ret;
}

Sd box_distance(float qx, float qy, float2 ux, float2 uy)
{
    float2 n_3 = (float2)0;
    bool local_121 = (bool)0;

    float ox = max(qx, 0.0);
    float oy = max(qy, 0.0);
    float out_6 = sqrt(((ox * ox) + (oy * oy)));
    float d_12 = (out_6 + min(max(qx, qy), 0.0));
    n_3 = uy;
    if (qx > 0.0) {
        local_121 = (qy > 0.0);
    } else {
        local_121 = false;
    }
    bool _e24 = local_121;
    if (_e24) {
        n_3 = (((ux * ox) + (uy * oy)) / (out_6).xx);
    } else {
        if (qx > qy) {
            n_3 = ux;
        }
    }
    float2 _e31 = n_3;
    const Sd sd_1 = ConstructSd(d_12, _e31);
    return sd_1;
}

float path_cross(float2 a_4, float2 b_11)
{
    return ((a_4.x * b_11.y) - (a_4.y * b_11.x));
}

float2 path_perp(float2 u)
{
    return float2(-(u.y), u.x);
}

JoinNormals join_normals(float2 d0_, float2 d1_)
{
    JoinNormals out_5 = (JoinNormals)0;
    bool local_122 = (bool)0;

    const float _e3 = path_cross(d0_, d1_);
    if (abs(_e3) < 1e-6) {
        const float _e9 = path_dot(d0_, d1_);
        local_122 = (_e9 > 0.0);
    } else {
        local_122 = false;
    }
    bool _e13 = local_122;
    if (_e13) {
        out_5.valid = bool2(false, false);
        JoinNormals _e18 = out_5;
        const JoinNormals joinnormals = _e18;
        return joinnormals;
    }
    float s_19 = ((_e3 > 0.0) ? -1.0 : 1.0);
    const float2 _e25 = path_perp(d0_);
    out_5.n0_ = (_e25 * s_19);
    const float2 _e28 = path_perp(d1_);
    out_5.n1_ = (_e28 * s_19);
    float2 _e31 = out_5.n0_;
    float2 _e33 = out_5.n1_;
    float2 ms = (_e31 + _e33);
    const float _e35 = path_dot(ms, ms);
    float ml = sqrt(_e35);
    out_5.m = ((ml > 0.0) ? (ms / (ml).xx) : (0.0).xx);
    out_5.valid = bool2(true, (ml > 0.0));
    JoinNormals _e50 = out_5;
    const JoinNormals joinnormals_1 = _e50;
    return joinnormals_1;
}

float2 path_unit(float2 v_18, float2 fallback)
{
    const float _e2 = path_dot(v_18, v_18);
    float l_6 = sqrt(_e2);
    return ((l_6 > 0.0) ? (v_18 / (l_6).xx) : fallback);
}

float miter_reach(float2 m_3, float2 n1_, float limit)
{
    bool local_123 = (bool)0;

    const float _e3 = path_dot(m_3, n1_);
    if (_e3 > 0.0001) {
        local_123 = ((1.0 / _e3) <= limit);
    } else {
        local_123 = false;
    }
    bool _e12 = local_123;
    if (_e12) {
        return (1.0 / _e3);
    }
    return 0.0;
}

float line_closest(float2 p_10, float2 a_5, float2 b_12)
{
    float2 d_13 = (b_12 - a_5);
    const float _e4 = path_dot(d_13, d_13);
    if (_e4 > 0.0) {
        const float _e8 = path_dot((p_10 - a_5), d_13);
        return clamp((_e8 / _e4), 0.0, 1.0);
    }
    return 0.0;
}

Sd convex_distance(float2 p_11, float2 q0_, float2 q1_, float2 q2_, float2 q3_)
{
    float best_1 = F32_MAX;
    float2 near_1 = (float2)0;
    bool pos = true;
    bool neg = true;
    uint i_12 = 0u;
    float2 a_6 = (float2)0;
    float2 b_13 = (float2)0;
    bool local_124 = (bool)0;
    bool local_125 = (bool)0;
    bool local_126 = (bool)0;

    near_1 = p_11;
    uint2 loop_bound_10 = uint2(4294967295u, 4294967295u);
    bool loop_init_7 = true;
    while(true) {
        if (all(loop_bound_10 == uint2(0u, 0u))) { break; }
        loop_bound_10 -= uint2(loop_bound_10.y == 0u, 1u);
        if (!loop_init_7) {
            uint _e75 = i_12;
            i_12 = (_e75 + 1u);
        }
        loop_init_7 = false;
        uint _e14 = i_12;
        if (_e14 < 4u) {
        } else {
            break;
        }
        {
            a_6 = q0_;
            b_13 = q1_;
            uint _e19 = i_12;
            if (_e19 == 1u) {
                a_6 = q1_;
                b_13 = q2_;
            } else {
                uint _e22 = i_12;
                if (_e22 == 2u) {
                    a_6 = q2_;
                    b_13 = q3_;
                } else {
                    uint _e25 = i_12;
                    if (_e25 == 3u) {
                        a_6 = q3_;
                        b_13 = q0_;
                    }
                }
            }
            float2 _e28 = a_6;
            float2 _e29 = b_13;
            const float _e30 = line_closest(p_11, _e28, _e29);
            float _e32 = a_6.x;
            float _e34 = b_13.x;
            float _e36 = a_6.x;
            float _e41 = a_6.y;
            float _e43 = b_13.y;
            float _e45 = a_6.y;
            float2 c_40 = float2((_e32 + ((_e34 - _e36) * _e30)), (_e41 + ((_e43 - _e45) * _e30)));
            float2 v_54 = (p_11 - c_40);
            const float _e51 = path_dot(v_54, v_54);
            float _e52 = best_1;
            if (_e51 < _e52) {
                best_1 = _e51;
                near_1 = c_40;
            }
            float2 _e54 = b_13;
            float2 _e55 = a_6;
            float2 _e57 = a_6;
            const float _e59 = path_cross((_e54 - _e55), (p_11 - _e57));
            bool _e60 = pos;
            if (_e60) {
                local_124 = (_e59 >= 0.0);
            } else {
                local_124 = false;
            }
            bool _e66 = local_124;
            pos = _e66;
            bool _e67 = neg;
            if (_e67) {
                local_125 = (_e59 <= 0.0);
            } else {
                local_125 = false;
            }
            bool _e73 = local_125;
            neg = _e73;
        }
    }
    float _e77 = best_1;
    float d_14 = sqrt(_e77);
    float2 _e79 = near_1;
    float2 v_55 = (p_11 - _e79);
    float2 n_13 = ((d_14 > 0.0) ? (v_55 / (d_14).xx) : float2(1.0, 0.0));
    bool _e89 = pos;
    if (!(_e89)) {
        bool _e93 = neg;
        local_126 = _e93;
    } else {
        local_126 = true;
    }
    bool _e95 = local_126;
    if (_e95) {
        const Sd sd_2 = ConstructSd(-(d_14), -(n_13));
        return sd_2;
    }
    const Sd sd_3 = ConstructSd(d_14, n_13);
    return sd_3;
}

Hit stroke_point(uint base_3, float2 p_12, uint e_8, float hw, float limit_1, uint cap, float reach)
{
    Hit hit = (Hit)0;
    bool local_127 = (bool)0;
    bool local_128 = (bool)0;

    hit.some = false;
    uint at_9 = (base_3 + naga_div(e_8, ENTRY));
    const float2 _e13 = stop_pair(at_9);
    float2 w_7 = (p_12 - _e13);
    const float _e15 = path_dot(w_7, w_7);
    float cd = sqrt(_e15);
    float2 cn_1 = ((cd > 0.0) ? (w_7 / (cd).xx) : float2(1.0, 0.0));
    if (naga_mod(e_8, ENTRY) == ENTRY_DOT) {
        if (cd >= (reach + (hw * SQRT_2_))) {
            Hit _e33 = hit;
            const Hit hit_3 = _e33;
            return hit_3;
        }
        if (cap == PATH_CAP_ROUND) {
            hit.sd = ConstructSd((cd - hw), cn_1);
        } else {
            const Sd _e62 = box_distance((abs(w_7.x) - hw), (abs(w_7.y) - hw), float2(((w_7.x < 0.0) ? -1.0 : 1.0), 0.0), float2(0.0, ((w_7.y < 0.0) ? -1.0 : 1.0)));
            hit.sd = _e62;
        }
        hit.c = cd;
        hit.cn = cn_1;
        hit.some = true;
        Hit _e67 = hit;
        const Hit hit_4 = _e67;
        return hit_4;
    }
    const float2 _e70 = stop_pair((at_9 - 1u));
    const float2 _e73 = stop_pair((at_9 + 1u));
    float2 l0_ = (_e13 - _e70);
    float2 l1_ = (_e73 - _e13);
    const float _e76 = path_dot(l0_, l0_);
    if (!(!((_e76 > 0.0)))) {
        const float _e83 = path_dot(l1_, l1_);
        local_127 = !((_e83 > 0.0));
    } else {
        local_127 = true;
    }
    bool _e88 = local_127;
    if (_e88) {
        Hit _e89 = hit;
        const Hit hit_5 = _e89;
        return hit_5;
    }
    const float2 _e93 = path_unit(l0_, float2(1.0, 0.0));
    const float2 _e97 = path_unit(l1_, float2(1.0, 0.0));
    const JoinNormals _e98 = join_normals(_e93, _e97);
    if (!(!(_e98.valid.x))) {
        local_128 = !(_e98.valid.y);
    } else {
        local_128 = true;
    }
    bool _e109 = local_128;
    if (_e109) {
        Hit _e110 = hit;
        const Hit hit_6 = _e110;
        return hit_6;
    }
    const float _e113 = miter_reach(_e98.m, _e98.n1_, limit_1);
    if (_e113 <= 0.0) {
        Hit _e116 = hit;
        const Hit hit_7 = _e116;
        return hit_7;
    }
    const Sd _e127 = convex_distance(p_12, _e13, (_e13 + (_e98.n0_ * hw)), (_e13 + (_e98.m * (_e113 * hw))), (_e13 + (_e98.n1_ * hw)));
    if (!((_e127.d < reach))) {
        Hit _e131 = hit;
        const Hit hit_8 = _e131;
        return hit_8;
    }
    hit.sd = _e127;
    hit.c = -1.0;
    hit.cn = cn_1;
    hit.some = true;
    Hit _e138 = hit;
    const Hit hit_9 = _e138;
    return hit_9;
}

float2 quad_point(float2 a_7, float2 c_10, float2 b_14, float t_1)
{
    float u_8 = (1.0 - t_1);
    float k0_ = (u_8 * u_8);
    float k1_1 = ((2.0 * u_8) * t_1);
    float k2_1 = (t_1 * t_1);
    return float2((((a_7.x * k0_) + (c_10.x * k1_1)) + (b_14.x * k2_1)), (((a_7.y * k0_) + (c_10.y * k1_1)) + (b_14.y * k2_1)));
}

float2 quad_candidate(float2 p_13, float2 a_8, float2 c_11, float2 b_15, float t0_1, float2 best_2)
{
    float t_23 = clamp(t0_1, 0.0, 1.0);
    const float2 _e9 = quad_point(a_8, c_11, b_15, t_23);
    float2 q_13 = (_e9 - p_13);
    const float _e11 = path_dot(q_13, q_13);
    return ((_e11 < best_2.x) ? float2(_e11, t_23) : best_2);
}

float cbrt_signed(float x_12)
{
    float s_3 = 0.0;

    if (x_12 < 0.0) {
        s_3 = -1.0;
    } else {
        if (x_12 > 0.0) {
            s_3 = 1.0;
        }
    }
    float _e9 = s_3;
    return (_e9 * pow(abs(x_12), 0.33333334));
}

float2 quad_deriv(float2 a_9, float2 c_12, float2 b_16, float t_2)
{
    float u_9 = (2.0 * (1.0 - t_2));
    float v_56 = (2.0 * t_2);
    return float2((((c_12.x - a_9.x) * u_9) + ((b_16.x - c_12.x) * v_56)), (((c_12.y - a_9.y) * u_9) + ((b_16.y - c_12.y) * v_56)));
}

float quad_closest(float2 p_14, float2 a_10, float2 c_13, float2 b_17)
{
    float2 best_3 = float2(3.4028235e38, 0.0);
    float tl = 0.0;
    float v_19 = 0.0;
    int i_13 = int(0);

    float2 e_15 = (c_13 - a_10);
    float2 f_13 = float2(((a_10.x - (2.0 * c_13.x)) + b_17.x), ((a_10.y - (2.0 * c_13.y)) + b_17.y));
    float2 d_15 = (a_10 - p_14);
    const float _e21 = path_dot(e_15, e_15);
    const float _e22 = path_dot(f_13, f_13);
    float2 ch = (b_17 - a_10);
    const float _e24 = path_dot(ch, ch);
    float size2_ = max(_e21, _e24);
    float2 _e31 = best_3;
    const float2 _e32 = quad_candidate(p_14, a_10, c_13, b_17, 0.0, _e31);
    best_3 = _e32;
    float2 _e34 = best_3;
    const float2 _e35 = quad_candidate(p_14, a_10, c_13, b_17, 1.0, _e34);
    best_3 = _e35;
    if (_e22 <= (0.0001 * size2_)) {
        const float _e39 = path_dot(ch, ch);
        if (_e39 > 0.0) {
            const float _e45 = path_dot((p_14 - a_10), ch);
            tl = clamp((_e45 / _e39), 0.0, 1.0);
        }
        float _e50 = tl;
        float2 _e51 = best_3;
        const float2 _e52 = quad_candidate(p_14, a_10, c_13, b_17, _e50, _e51);
        best_3 = _e52;
    } else {
        float kk = (1.0 / _e22);
        const float _e55 = path_dot(e_15, f_13);
        float kx_1 = (kk * _e55);
        const float _e59 = path_dot(d_15, f_13);
        float ky_1 = ((kk * ((2.0 * _e21) + _e59)) / 3.0);
        const float _e64 = path_dot(d_15, e_15);
        float kz = (kk * _e64);
        float pp = (ky_1 - (kx_1 * kx_1));
        float qq = ((kx_1 * (((2.0 * kx_1) * kx_1) - (3.0 * ky_1))) + kz);
        float h_9 = ((qq * qq) + (((4.0 * pp) * pp) * pp));
        if (h_9 >= 0.0) {
            float hs = sqrt(h_9);
            float sq = ((qq >= 0.0) ? hs : -(hs));
            const float _e92 = cbrt_signed((-0.5 * (qq + sq)));
            if (_e92 != 0.0) {
                v_19 = (-(pp) / _e92);
            }
            float _e99 = v_19;
            float2 _e102 = best_3;
            const float2 _e103 = quad_candidate(p_14, a_10, c_13, b_17, ((_e92 + _e99) - kx_1), _e102);
            best_3 = _e103;
        } else {
            float z = sqrt(-(pp));
            float ang = (acos(clamp((qq / ((pp * z) * 2.0)), -1.0, 1.0)) / 3.0);
            float m_12 = cos(ang);
            float k_26 = (sin(ang) * 1.7320508);
            float2 _e123 = best_3;
            const float2 _e124 = quad_candidate(p_14, a_10, c_13, b_17, (((m_12 + m_12) * z) - kx_1), _e123);
            best_3 = _e124;
            float2 _e129 = best_3;
            const float2 _e130 = quad_candidate(p_14, a_10, c_13, b_17, (((-(k_26) - m_12) * z) - kx_1), _e129);
            best_3 = _e130;
            float2 _e134 = best_3;
            const float2 _e135 = quad_candidate(p_14, a_10, c_13, b_17, (((k_26 - m_12) * z) - kx_1), _e134);
            best_3 = _e135;
        }
    }
    uint2 loop_bound_11 = uint2(4294967295u, 4294967295u);
    bool loop_init_8 = true;
    while(true) {
        if (all(loop_bound_11 == uint2(0u, 0u))) { break; }
        loop_bound_11 -= uint2(loop_bound_11.y == 0u, 1u);
        if (!loop_init_8) {
            int _e171 = i_13;
            i_13 = asint(asuint(_e171) + asuint(int(1)));
        }
        loop_init_8 = false;
        int _e138 = i_13;
        if (_e138 < int(2)) {
        } else {
            break;
        }
        {
            float _e142 = best_3.y;
            const float2 _e143 = quad_point(a_10, c_13, b_17, _e142);
            float2 q_14 = (_e143 - p_14);
            float _e146 = best_3.y;
            const float2 _e147 = quad_deriv(a_10, c_13, b_17, _e146);
            const float _e148 = path_dot(q_14, _e147);
            const float _e149 = path_dot(_e147, _e147);
            const float _e150 = path_dot(q_14, f_13);
            float gp = (_e149 + (2.0 * _e150));
            if (gp > 0.0) {
                float _e157 = best_3.y;
                float tn = clamp((_e157 - (_e148 / gp)), 0.0, 1.0);
                const float2 _e163 = quad_point(a_10, c_13, b_17, tn);
                float2 qn = (_e163 - p_14);
                const float _e165 = path_dot(qn, qn);
                float _e167 = best_3.x;
                if (_e165 <= _e167) {
                    best_3 = float2(_e165, tn);
                }
            }
        }
    }
    float _e174 = best_3.y;
    return _e174;
}

Sd join_cut(float2 p_15, float2 v_20, float2 d0_1, float2 d1_1, float hw_1, uint join, float limit_2)
{
    bool local_129 = (bool)0;

    Sd none = ConstructSd(-1e30, float2(1.0, 0.0));
    if (join == PATH_JOIN_ROUND) {
        const Sd sd_4 = none;
        return sd_4;
    }
    const JoinNormals _e14 = join_normals(d0_1, d1_1);
    if (!(_e14.valid.x)) {
        const Sd sd_5 = none;
        return sd_5;
    }
    float2 w_8 = (p_15 - v_20);
    if (!(_e14.valid.y)) {
        const float _e22 = path_dot(w_8, d0_1);
        const Sd sd_6 = ConstructSd(_e22, d0_1);
        return sd_6;
    }
    if (join == PATH_JOIN_MITER) {
        const float _e30 = miter_reach(_e14.m, _e14.n1_, limit_2);
        local_129 = (_e30 > 0.0);
    } else {
        local_129 = false;
    }
    bool _e34 = local_129;
    if (_e34) {
        const Sd sd_7 = none;
        return sd_7;
    }
    const float _e36 = path_dot(w_8, _e14.m);
    const float _e39 = path_dot(_e14.n0_, _e14.m);
    const Sd sd_8 = ConstructSd((_e36 - (hw_1 * _e39)), _e14.m);
    return sd_8;
}

Hit stroke_segment(uint base_4, float2 p_16, uint e_9, float hw_2, float limit_3, uint cap_1, uint join_1, float reach_1)
{
    Hit hit_1 = (Hit)0;
    float2 c_14 = (float2)0;
    float2 b_18 = (float2)0;
    uint end = (uint)0;
    float2 ta = (float2)0;
    float2 tb = (float2)0;
    float t_3 = 0.0;
    float2 on = (0.0).xx;
    float2 tangent_1 = (0.0).xx;
    float2 cn = (float2)0;
    bool start_cap = (bool)0;
    bool end_cap = (bool)0;
    float4 ends = (0.0).xxxx;
    float4 next_to_ends = (0.0).xxxx;
    bool local_130 = (bool)0;
    bool local_131 = (bool)0;
    bool local_132 = (bool)0;
    bool local_133 = (bool)0;
    Sd sd = (Sd)0;
    bool local_134 = (bool)0;
    bool local_135 = (bool)0;
    bool local_136 = (bool)0;
    bool local_137 = (bool)0;
    bool local_138 = (bool)0;
    bool local_139 = (bool)0;
    bool local_140 = (bool)0;
    bool local_141 = (bool)0;
    bool local_142 = (bool)0;
    Sd k_12 = (Sd)0;
    bool local_143 = (bool)0;
    bool local_144 = (bool)0;
    bool local_145 = (bool)0;
    Sd k_13 = (Sd)0;

    hit_1.some = false;
    uint at_10 = (base_4 + naga_div(e_9, ENTRY));
    bool quad_2 = ((e_9 & ENTRY_QUAD) != 0u);
    const float2 _e18 = stop_pair(at_10);
    c_14 = _e18;
    const float2 _e22 = stop_pair((at_10 + 1u));
    b_18 = _e22;
    end = (at_10 + 1u);
    if (quad_2) {
        float2 _e27 = b_18;
        c_14 = _e27;
        const float2 _e30 = stop_pair((at_10 + 2u));
        b_18 = _e30;
        end = (at_10 + 2u);
    }
    float2 _e33 = b_18;
    float2 _e35 = c_14;
    float2 lo_13 = min(min(_e18, _e33), _e35);
    float2 _e37 = b_18;
    float2 _e39 = c_14;
    float2 hi_13 = max(max(_e18, _e37), _e39);
    float2 q_15 = max(max((lo_13 - p_16), (p_16 - hi_13)), (0.0).xx);
    float grown_1 = (reach_1 + (hw_2 * ((cap_1 == PATH_CAP_SQUARE) ? SQRT_2_ : 1.0)));
    const float _e54 = path_dot(q_15, q_15);
    if (_e54 >= (grown_1 * grown_1)) {
        Hit _e57 = hit_1;
        const Hit hit_10 = _e57;
        return hit_10;
    }
    float2 _e58 = b_18;
    const float2 _e63 = path_unit((_e58 - _e18), float2(1.0, 0.0));
    ta = _e63;
    tb = _e63;
    if (quad_2) {
        float2 _e74 = c_14;
        const float2 _e76 = path_unit((_e74 - _e18), _e63);
        ta = _e76;
        float2 _e77 = b_18;
        float2 _e78 = c_14;
        const float2 _e80 = path_unit((_e77 - _e78), _e63);
        tb = _e80;
        float2 _e81 = c_14;
        float2 _e82 = b_18;
        const float _e83 = quad_closest(p_16, _e18, _e81, _e82);
        t_3 = _e83;
        float2 _e84 = c_14;
        float2 _e85 = b_18;
        float _e86 = t_3;
        const float2 _e87 = quad_point(_e18, _e84, _e85, _e86);
        on = _e87;
        float2 _e88 = c_14;
        float2 _e89 = b_18;
        float _e90 = t_3;
        const float2 _e91 = quad_deriv(_e18, _e88, _e89, _e90);
        tangent_1 = _e91;
    } else {
        float2 _e92 = b_18;
        const float _e93 = line_closest(p_16, _e18, _e92);
        t_3 = _e93;
        float2 _e94 = b_18;
        float2 d_16 = (_e94 - _e18);
        float _e98 = t_3;
        float _e103 = t_3;
        on = float2((_e18.x + (d_16.x * _e98)), (_e18.y + (d_16.y * _e103)));
        tangent_1 = d_16;
    }
    float2 _e107 = on;
    float2 v_57 = (p_16 - _e107);
    const float _e109 = path_dot(v_57, v_57);
    float cd_1 = sqrt(_e109);
    float2 _e111 = tangent_1;
    const float2 _e112 = path_unit(_e111, _e63);
    const float2 _e113 = path_perp(_e112);
    cn = _e113;
    if (cd_1 > 0.0) {
        cn = (v_57 / (cd_1).xx);
    }
    start_cap = ((e_9 & ENTRY_START_CAP) != 0u);
    end_cap = ((e_9 & ENTRY_END_CAP) != 0u);
    bool near_end = (naga_mod(e_9, ENTRY) >= ENTRY_NEAR_END);
    if (near_end) {
        uint _e139 = end;
        const float2 _e142 = stop_pair((_e139 + 2u));
        uint _e143 = end;
        const float2 _e146 = stop_pair((_e143 + 4u));
        ends = float4(_e142, _e146);
        uint _e148 = end;
        const float2 _e151 = stop_pair((_e148 + 3u));
        uint _e152 = end;
        const float2 _e155 = stop_pair((_e152 + 5u));
        next_to_ends = float4(_e151, _e155);
        float4 _e157 = ends;
        start_cap = all((_e157.xy == _e18));
        float4 _e161 = ends;
        float2 _e163 = b_18;
        end_cap = all((_e161.zw == _e163));
    }
    bool _e166 = start_cap;
    if (_e166) {
        local_130 = (cap_1 != PATH_CAP_ROUND);
    } else {
        local_130 = false;
    }
    bool plane_a = local_130;
    bool _e173 = end_cap;
    if (_e173) {
        local_131 = (cap_1 != PATH_CAP_ROUND);
    } else {
        local_131 = false;
    }
    bool plane_b = local_131;
    bool _e180 = start_cap;
    if (_e180) {
        local_132 = (cap_1 == PATH_CAP_SQUARE);
    } else {
        local_132 = false;
    }
    bool _e186 = local_132;
    float ext_a = (_e186 ? hw_2 : 0.0);
    bool _e189 = end_cap;
    if (_e189) {
        local_133 = (cap_1 == PATH_CAP_SQUARE);
    } else {
        local_133 = false;
    }
    bool _e195 = local_133;
    float ext_b = (_e195 ? hw_2 : 0.0);
    float2 wa = (p_16 - _e18);
    float2 _e199 = b_18;
    float2 wb = (p_16 - _e199);
    float2 _e201 = ta;
    const float _e202 = path_dot(wa, _e201);
    float2 _e203 = ta;
    const float _e204 = path_cross(_e203, wa);
    float2 _e205 = tb;
    const float _e206 = path_dot(wb, _e205);
    float2 _e207 = tb;
    const float _e208 = path_cross(_e207, wb);
    float2 _e210 = cn;
    sd = ConstructSd((cd_1 - hw_2), _e210);
    float _e213 = t_3;
    if (_e213 <= 0.0) {
        local_134 = plane_a;
    } else {
        local_134 = false;
    }
    bool _e219 = local_134;
    if (_e219) {
        float2 _e224 = ta;
        float2 _e226 = ta;
        const float2 _e227 = path_perp(_e226);
        float2 _e228 = ta;
        const float2 _e229 = path_perp(_e228);
        const Sd _e234 = box_distance((-(_e202) - ext_a), (abs(_e204) - hw_2), -(_e224), ((_e204 < 0.0) ? -(_e229) : _e227));
        sd = _e234;
    } else {
        float _e235 = t_3;
        if (_e235 >= 1.0) {
            local_135 = plane_b;
        } else {
            local_135 = false;
        }
        bool _e241 = local_135;
        if (_e241) {
            float2 _e245 = tb;
            float2 _e246 = tb;
            const float2 _e247 = path_perp(_e246);
            float2 _e248 = tb;
            const float2 _e249 = path_perp(_e248);
            const Sd _e254 = box_distance((_e206 - ext_b), (abs(_e208) - hw_2), _e245, ((_e208 < 0.0) ? -(_e249) : _e247));
            sd = _e254;
        }
    }
    if (plane_a) {
        const float _e257 = path_dot(wa, wa);
        local_136 = (_e257 <= ((hw_2 + ext_a) * (hw_2 + ext_a)));
    } else {
        local_136 = false;
    }
    bool _e263 = local_136;
    if (_e263) {
        float _e269 = sd.d;
        local_137 = ((-(_e202) - ext_a) > _e269);
    } else {
        local_137 = false;
    }
    bool _e272 = local_137;
    if (_e272) {
        float2 _e275 = ta;
        sd = ConstructSd((-(_e202) - ext_a), -(_e275));
    }
    if (plane_b) {
        const float _e280 = path_dot(wb, wb);
        local_138 = (_e280 <= ((hw_2 + ext_b) * (hw_2 + ext_b)));
    } else {
        local_138 = false;
    }
    bool _e286 = local_138;
    if (_e286) {
        float _e291 = sd.d;
        local_139 = ((_e206 - ext_b) > _e291);
    } else {
        local_139 = false;
    }
    bool _e294 = local_139;
    if (_e294) {
        float2 _e296 = tb;
        sd = ConstructSd((_e206 - ext_b), _e296);
    }
    if (near_end) {
        bool _e300 = start_cap;
        local_140 = !(_e300);
    } else {
        local_140 = false;
    }
    bool _e303 = local_140;
    if (_e303) {
        float _e306 = t_3;
        if (!((_e306 <= 0.0))) {
            const float _e312 = path_dot(wa, wa);
            local_142 = (_e312 <= (hw_2 * hw_2));
        } else {
            local_142 = true;
        }
        bool _e316 = local_142;
        local_141 = _e316;
    } else {
        local_141 = false;
    }
    bool _e318 = local_141;
    if (_e318) {
        float4 _e319 = ends;
        float4 _e321 = next_to_ends;
        float2 m_13 = (_e319.xy - _e321.xy);
        const float _e324 = path_dot(m_13, m_13);
        if (_e324 > 0.0) {
            const float2 _e327 = path_unit(m_13, _e63);
            float4 _e328 = ends;
            const float _e331 = path_dot((p_16 - _e328.xy), _e327);
            k_12 = ConstructSd(_e331, _e327);
            float _e335 = k_12.d;
            if (_e335 >= -(_e202)) {
                float2 _e339 = ta;
                k_12 = ConstructSd(-(_e202), -(_e339));
            }
            float _e343 = k_12.d;
            float _e345 = sd.d;
            if (_e343 > _e345) {
                Sd _e347 = k_12;
                sd = _e347;
            }
        }
    }
    if (near_end) {
        bool _e350 = end_cap;
        local_143 = !(_e350);
    } else {
        local_143 = false;
    }
    bool _e353 = local_143;
    if (_e353) {
        float _e356 = t_3;
        if (!((_e356 >= 1.0))) {
            const float _e362 = path_dot(wb, wb);
            local_145 = (_e362 <= (hw_2 * hw_2));
        } else {
            local_145 = true;
        }
        bool _e366 = local_145;
        local_144 = _e366;
    } else {
        local_144 = false;
    }
    bool _e368 = local_144;
    if (_e368) {
        float4 _e369 = ends;
        float4 _e371 = next_to_ends;
        float2 m_14 = (_e369.zw - _e371.zw);
        const float _e374 = path_dot(m_14, m_14);
        if (_e374 > 0.0) {
            const float2 _e377 = path_unit(m_14, _e63);
            float4 _e378 = ends;
            const float _e381 = path_dot((p_16 - _e378.zw), _e377);
            k_13 = ConstructSd(_e381, _e377);
            float _e385 = k_13.d;
            if (_e385 >= _e206) {
                float2 _e387 = tb;
                k_13 = ConstructSd(_e206, _e387);
            }
            float _e390 = k_13.d;
            float _e392 = sd.d;
            if (_e390 > _e392) {
                Sd _e394 = k_13;
                sd = _e394;
            }
        }
    }
    bool _e395 = start_cap;
    if (!(_e395)) {
        const float2 _e399 = stop_pair((at_10 - 1u));
        float2 d0_2 = (_e18 - _e399);
        const float _e401 = path_dot(d0_2, d0_2);
        if (_e401 > 0.0) {
            const float2 _e404 = path_unit(d0_2, _e63);
            float2 _e405 = ta;
            const Sd _e406 = join_cut(p_16, _e18, _e404, _e405, hw_2, join_1, limit_3);
            float _e409 = sd.d;
            if (_e406.d > _e409) {
                sd = _e406;
            }
        }
    }
    bool _e411 = end_cap;
    if (!(_e411)) {
        uint _e413 = end;
        const float2 _e416 = stop_pair((_e413 + 1u));
        float2 _e417 = b_18;
        float2 d1_2 = (_e416 - _e417);
        const float _e419 = path_dot(d1_2, d1_2);
        if (_e419 > 0.0) {
            float2 _e422 = b_18;
            float2 _e423 = tb;
            const float2 _e424 = path_unit(d1_2, _e63);
            const Sd _e425 = join_cut(p_16, _e422, _e423, _e424, hw_2, join_1, limit_3);
            float _e428 = sd.d;
            if (_e425.d > _e428) {
                sd = _e425;
            }
        }
    }
    Sd _e431 = sd;
    hit_1.sd = _e431;
    hit_1.c = cd_1;
    float2 _e434 = cn;
    hit_1.cn = _e434;
    hit_1.some = true;
    Hit _e437 = hit_1;
    const Hit hit_11 = _e437;
    return hit_11;
}

Nearest device_distance(PathFrame f_6, float len, float2 n_4)
{
    float4 j_7 = f_6.j;
    float2 g_6 = float2(((j_7.x * n_4.x) + (j_7.y * n_4.y)), ((j_7.z * n_4.x) + (j_7.w * n_4.y)));
    const float _e19 = path_dot(g_6, g_6);
    float gl = sqrt(_e19);
    if (!((gl > 0.0))) {
        const Nearest _e24 = no_nearest();
        const Nearest nearest_1 = _e24;
        return nearest_1;
    }
    float w_9 = max(clamp(gl, f_6.smin, f_6.smax), 1e-20);
    const Nearest nearest_2 = ConstructNearest((len / w_9), (g_6 / (gl).xx), w_9);
    return nearest_2;
}

Hit ZeroValueHit() {
    return (Hit)0;
}

float stroke_coverage(uint base_5, uint mode, PathFrame f_7, uint start, uint count, uint entries_1)
{
    float best_4 = CULL;
    float2 best_n = float2(1.0, 0.0);
    Nearest line_ = (Nearest)0;
    float line_hw = 0.0;
    uint k_14 = 0u;
    Hit hit_2 = (Hit)0;
    bool local_146 = (bool)0;
    bool local_147 = (bool)0;
    float cov = 0.0;
    bool local_148 = (bool)0;

    const float2 _e8 = stop_pair((base_5 + H_STROKE));
    float hw_3 = _e8.x;
    float limit_4 = _e8.y;
    uint cap_2 = ((mode >> PATH_CAP_SHIFT) & 3u);
    uint join_2 = ((mode >> PATH_JOIN_SHIFT) & 3u);
    float reach_4 = (CULL * f_7.smax);
    const Nearest _e28 = no_nearest();
    line_ = _e28;
    uint2 loop_bound_12 = uint2(4294967295u, 4294967295u);
    bool loop_init_9 = true;
    while(true) {
        if (all(loop_bound_12 == uint2(0u, 0u))) { break; }
        loop_bound_12 -= uint2(loop_bound_12.y == 0u, 1u);
        if (!loop_init_9) {
            uint _e111 = k_14;
            k_14 = (_e111 + 1u);
        }
        loop_init_9 = false;
        uint _e34 = k_14;
        if (_e34 < MAX_TILE_ENTRIES) {
        } else {
            break;
        }
        {
            uint _e37 = k_14;
            if (_e37 >= count) {
                break;
            }
            uint _e39 = k_14;
            const uint _e41 = path_entry(base_5, entries_1, (start + _e39));
            hit_2 = ZeroValueHit();
            if (!((naga_mod(_e41, ENTRY) == ENTRY_MITER))) {
                local_146 = (naga_mod(_e41, ENTRY) == ENTRY_DOT);
            } else {
                local_146 = true;
            }
            bool _e56 = local_146;
            if (_e56) {
                const Hit _e58 = stroke_point(base_5, f_7.p, _e41, hw_3, limit_4, cap_2, reach_4);
                hit_2 = _e58;
            } else {
                const Hit _e60 = stroke_segment(base_5, f_7.p, _e41, hw_3, limit_4, cap_2, join_2, reach_4);
                hit_2 = _e60;
            }
            bool _e62 = hit_2.some;
            if (!(_e62)) {
                continue;
            }
            float _e66 = hit_2.sd.d;
            float2 _e70 = hit_2.sd.n;
            const Nearest _e71 = device_distance(f_7, abs(_e66), _e70);
            float _e77 = hit_2.sd.d;
            float d_17 = ((_e77 < 0.0) ? -(_e71.d) : _e71.d);
            float _e81 = best_4;
            if (d_17 < _e81) {
                best_4 = d_17;
                best_n = _e71.n;
            }
            float _e84 = best_4;
            if (_e84 <= -0.75) {
                local_147 = (hw_3 >= (0.5 * f_7.smax));
            } else {
                local_147 = false;
            }
            bool _e94 = local_147;
            if (_e94) {
                break;
            }
            float _e96 = hit_2.c;
            if (_e96 >= 0.0) {
                float _e100 = hit_2.c;
                float2 _e102 = hit_2.cn;
                const Nearest _e103 = device_distance(f_7, _e100, _e102);
                float _e106 = line_.d;
                if (_e103.d < _e106) {
                    line_ = _e103;
                    line_hw = (hw_3 / _e103.w);
                }
            }
        }
    }
    float _e115 = best_4;
    if (_e115 <= -0.75) {
        cov = 1.0;
    } else {
        float _e119 = best_4;
        if (_e119 < CULL) {
            float _e122 = best_4;
            float2 _e123 = best_n;
            const float _e124 = edge_coverage(_e122, _e123);
            cov = _e124;
        }
    }
    float _e126 = line_.d;
    float _e128 = line_hw;
    if (_e126 < (CULL + _e128)) {
        float _e133 = line_hw;
        local_148 = (_e133 < 0.5);
    } else {
        local_148 = false;
    }
    bool _e137 = local_148;
    if (_e137) {
        float _e139 = line_.d;
        float _e140 = line_hw;
        float2 _e143 = line_.n;
        const float _e144 = edge_coverage((_e139 - _e140), _e143);
        float _e146 = line_.d;
        float _e147 = line_hw;
        float2 _e150 = line_.n;
        const float _e151 = edge_coverage((_e146 + _e147), _e150);
        float band = (_e144 - _e151);
        float _e153 = cov;
        return min(_e153, max(band, 0.0));
    }
    float _e157 = cov;
    return _e157;
}

float mono_root(float a_11, float c_15, float b_19, float y_1)
{
    float t_4 = 0.0;

    float qa = ((a_11 - (2.0 * c_15)) + b_19);
    float qb = (2.0 * (c_15 - a_11));
    float qc = (a_11 - y_1);
    if (abs(qa) <= (1e-7 * (abs(qb) + abs(qc)))) {
        if (qb != 0.0) {
            t_4 = (-(qc) / qb);
        }
    } else {
        float s_20 = sqrt(max(((qb * qb) - ((4.0 * qa) * qc)), 0.0));
        float q_16 = (-0.5 * (qb + ((qb >= 0.0) ? s_20 : -(s_20))));
        if (q_16 != 0.0) {
            float t1_1 = (q_16 / qa);
            float t2_1 = (qc / q_16);
            float e1_ = max(max(-(t1_1), (t1_1 - 1.0)), 0.0);
            float e2_ = max(max(-(t2_1), (t2_1 - 1.0)), 0.0);
            t_4 = ((e2_ <= e1_) ? t2_1 : t1_1);
        }
    }
    float _e58 = t_4;
    return clamp(_e58, 0.0, 1.0);
}

int2 edge_crossing(float2 p_17, float2 a_12, float2 c_16, float2 b_20, bool quad_1)
{
    int dir = int(0);
    bool local_149 = (bool)0;
    bool local_150 = (bool)0;
    float lo_3 = (float)0;
    float hi_3 = (float)0;
    bool right = false;
    float x_13 = 0.0;

    if (a_12.y <= p_17.y) {
        local_149 = (b_20.y > p_17.y);
    } else {
        local_149 = false;
    }
    bool _e16 = local_149;
    if (_e16) {
        dir = int(1);
    } else {
        if (a_12.y > p_17.y) {
            local_150 = (b_20.y <= p_17.y);
        } else {
            local_150 = false;
        }
        bool _e27 = local_150;
        if (_e27) {
            dir = int(-1);
        } else {
            return int2(int(0), int(0));
        }
    }
    lo_3 = min(a_12.x, b_20.x);
    hi_3 = max(a_12.x, b_20.x);
    if (quad_1) {
        float _e40 = lo_3;
        lo_3 = min(_e40, c_16.x);
        float _e43 = hi_3;
        hi_3 = max(_e43, c_16.x);
    }
    float _e49 = hi_3;
    if (p_17.x >= _e49) {
        right = false;
    } else {
        float _e53 = lo_3;
        if (p_17.x < _e53) {
            right = true;
        } else {
            if (quad_1) {
                const float _e62 = mono_root(a_12.y, c_16.y, b_20.y, p_17.y);
                float u_10 = (1.0 - _e62);
                x_13 = (((a_12.x * (u_10 * u_10)) + (c_16.x * ((2.0 * u_10) * _e62))) + (b_20.x * (_e62 * _e62)));
            } else {
                x_13 = (a_12.x + (((p_17.y - a_12.y) / (b_20.y - a_12.y)) * (b_20.x - a_12.x)));
            }
            float _e91 = x_13;
            right = (_e91 > p_17.x);
        }
    }
    int _e94 = dir;
    bool _e95 = right;
    return int2(_e94, (_e95 ? int(1) : int(0)));
}

int naga_neg(int val) {
    return asint(-asuint(val));
}

int winding(int2 crossing, bool left)
{
    bool local_151 = (bool)0;
    bool local_152 = (bool)0;

    bool right_3 = (crossing.y == int(1));
    if (!(left)) {
        local_151 = right_3;
    } else {
        local_151 = false;
    }
    bool _e9 = local_151;
    if (_e9) {
        return crossing.x;
    }
    if (left) {
        local_152 = !(right_3);
    } else {
        local_152 = false;
    }
    bool _e15 = local_152;
    if (_e15) {
        return naga_neg(crossing.x);
    }
    return int(0);
}

int naga_mod(int lhs, int rhs) {
    int divisor = ((lhs == int(-2147483647 - 1) & rhs == -1) | (rhs == 0)) ? 1 : rhs;
    return lhs - (lhs / divisor) * divisor;
}

PathFrame ConstructPathFrame(float2 arg0, float4 arg1, float arg2, float arg3) {
    PathFrame ret = (PathFrame)0;
    ret.p = arg0;
    ret.j = arg1;
    ret.smin = arg2;
    ret.smax = arg3;
    return ret;
}

float path_coverage(uint base_6, float2 l_1, float4 j_3)
{
    bool local_153 = (bool)0;
    bool local_154 = (bool)0;
    bool local_155 = (bool)0;
    int w = (int)0;
    Nearest pos_1 = (Nearest)0;
    Nearest neg_1 = (Nearest)0;
    uint k_15 = 0u;
    float2 c_17 = (float2)0;
    float2 b_21 = (float2)0;
    float2 on_1 = (float2)0;
    float2 tangent_2 = (float2)0;
    float2 n_5 = (float2)0;
    bool on_left = (bool)0;
    bool inside = (bool)0;
    Nearest near_2 = (Nearest)0;
    bool local_156 = (bool)0;

    const float2 _e5 = stop_pair((base_6 + H_MATRIX));
    const float2 _e10 = stop_pair(((base_6 + H_MATRIX) + 1u));
    const float2 _e15 = stop_pair(((base_6 + H_MATRIX) + 2u));
    float2 p_43 = float2((((_e5.x * l_1.x) + (_e10.x * l_1.y)) + _e15.x), (((_e5.y * l_1.x) + (_e10.y * l_1.y)) + _e15.y));
    const float2 _e37 = stop_pair((base_6 + H_ORIGIN));
    const float2 _e40 = stop_pair((base_6 + H_INV_TILE));
    float tx = floor(((p_43.x - _e37.x) * _e40.x));
    float ty = floor(((p_43.y - _e37.y) * _e40.y));
    const float2 _e55 = stop_pair((base_6 + H_GRID));
    if (tx >= 0.0) {
        local_153 = (ty >= 0.0);
    } else {
        local_153 = false;
    }
    bool _e63 = local_153;
    if (_e63) {
        local_154 = (tx < _e55.x);
    } else {
        local_154 = false;
    }
    bool _e69 = local_154;
    if (_e69) {
        local_155 = (ty < _e55.y);
    } else {
        local_155 = false;
    }
    bool _e75 = local_155;
    if (!(_e75)) {
        return 0.0;
    }
    const float2 _e80 = stop_pair((base_6 + H_AT));
    const float2 _e89 = stop_pair(((base_6 + naga_f2u32(_e80.x)) + naga_f2u32(((ty * _e55.x) + tx))));
    uint entries_2 = naga_f2u32(_e80.y);
    uint start_9 = naga_f2u32(_e89.x);
    uint word = naga_f2u32(_e89.y);
    uint count_7 = min(naga_mod(word, TILE_LEFT), MAX_TILE_ENTRIES);
    const float2 _e102 = stop_pair((base_6 + H_MODE));
    uint mode_4 = naga_f2u32(_e102.x);
    if (count_7 == 0u) {
        if ((mode_4 & 3u) == MODE_STROKE) {
            return 0.0;
        }
        int w0_ = asint(asuint(int(naga_div(word, TILE_BACKDROP))) - asuint(BACKDROP_BIAS));
        if ((mode_4 & 3u) == MODE_EVEN_ODD) {
            return ((naga_mod(w0_, int(2)) != int(0)) ? 1.0 : 0.0);
        }
        return ((w0_ != int(0)) ? 1.0 : 0.0);
    }
    float4 jp = float4(((_e5.x * j_3.x) + (_e10.x * j_3.y)), ((_e5.y * j_3.x) + (_e10.y * j_3.y)), ((_e5.x * j_3.z) + (_e10.x * j_3.w)), ((_e5.y * j_3.z) + (_e10.y * j_3.w)));
    const float2 _e162 = jacobian_extents(jp);
    PathFrame f_14 = ConstructPathFrame(p_43, jp, _e162.x, _e162.y);
    if ((mode_4 & 3u) == MODE_STROKE) {
        const float _e170 = stroke_coverage(base_6, mode_4, f_14, start_9, count_7, entries_2);
        return _e170;
    }
    bool left_1 = (naga_mod(naga_div(word, TILE_LEFT), 2u) == 1u);
    w = asint(asuint(int(naga_div(word, TILE_BACKDROP))) - asuint(BACKDROP_BIAS));
    const Nearest _e183 = no_nearest();
    pos_1 = _e183;
    const Nearest _e185 = no_nearest();
    neg_1 = _e185;
    float reach_5 = (CULL * f_14.smax);
    uint2 loop_bound_13 = uint2(4294967295u, 4294967295u);
    bool loop_init_10 = true;
    while(true) {
        if (all(loop_bound_13 == uint2(0u, 0u))) { break; }
        loop_bound_13 -= uint2(loop_bound_13.y == 0u, 1u);
        if (!loop_init_10) {
            uint _e331 = k_15;
            k_15 = (_e331 + 1u);
        }
        loop_init_10 = false;
        uint _e192 = k_15;
        if (_e192 < MAX_TILE_ENTRIES) {
        } else {
            break;
        }
        {
            uint _e195 = k_15;
            if (_e195 >= count_7) {
                break;
            }
            uint _e197 = k_15;
            const uint _e199 = path_entry(base_6, entries_2, (start_9 + _e197));
            uint pt = (base_6 + naga_div(_e199, ENTRY));
            bool quad_3 = ((_e199 & ENTRY_QUAD) != 0u);
            const float2 _e207 = stop_pair(pt);
            c_17 = _e207;
            const float2 _e211 = stop_pair((pt + 1u));
            b_21 = _e211;
            if (quad_3) {
                float2 _e213 = b_21;
                c_17 = _e213;
                const float2 _e216 = stop_pair((pt + 2u));
                b_21 = _e216;
            }
            float2 _e217 = c_17;
            float2 _e218 = b_21;
            const int2 _e219 = edge_crossing(p_43, _e207, _e217, _e218, quad_3);
            int _e220 = w;
            const int _e221 = winding(_e219, left_1);
            w = asint(asuint(_e220) + asuint(_e221));
            if ((_e199 & ENTRY_WINDING) != 0u) {
                continue;
            }
            float2 _e227 = b_21;
            float2 _e229 = c_17;
            float2 lo_14 = min(min(_e207, _e227), _e229);
            float2 _e231 = b_21;
            float2 _e233 = c_17;
            float2 hi_14 = max(max(_e207, _e231), _e233);
            float2 q_17 = max(max((lo_14 - p_43), (p_43 - hi_14)), (0.0).xx);
            const float _e241 = path_dot(q_17, q_17);
            if (_e241 >= (reach_5 * reach_5)) {
                continue;
            }
            on_1 = (0.0).xx;
            tangent_2 = (0.0).xx;
            if (quad_3) {
                float2 _e250 = c_17;
                float2 _e251 = b_21;
                const float _e252 = quad_closest(p_43, _e207, _e250, _e251);
                float2 _e253 = c_17;
                float2 _e254 = b_21;
                const float2 _e255 = quad_point(_e207, _e253, _e254, _e252);
                on_1 = _e255;
                float2 _e256 = c_17;
                float2 _e257 = b_21;
                const float2 _e258 = quad_deriv(_e207, _e256, _e257, _e252);
                tangent_2 = _e258;
            } else {
                float2 _e259 = b_21;
                const float _e260 = line_closest(p_43, _e207, _e259);
                float2 _e261 = b_21;
                float2 d_18 = (_e261 - _e207);
                on_1 = float2((_e207.x + (d_18.x * _e260)), (_e207.y + (d_18.y * _e260)));
                tangent_2 = d_18;
            }
            float2 _e272 = on_1;
            float2 v_58 = (p_43 - _e272);
            const float _e274 = path_dot(v_58, v_58);
            float len_3 = sqrt(_e274);
            n_5 = (0.0).xx;
            if (len_3 > 0.0) {
                n_5 = (v_58 / (len_3).xx);
            } else {
                float2 _e283 = tangent_2;
                float2 _e284 = tangent_2;
                const float _e285 = path_dot(_e283, _e284);
                float tl_1 = max(sqrt(_e285), 1e-30);
                float _e290 = tangent_2.y;
                float _e294 = tangent_2.x;
                n_5 = float2((-(_e290) / tl_1), (_e294 / tl_1));
            }
            float2 _e297 = n_5;
            const Nearest _e298 = device_distance(f_14, len_3, _e297);
            float _e300 = tangent_2.x;
            float _e304 = tangent_2.y;
            on_left = (((_e300 * v_58.y) - (_e304 * v_58.x)) > 0.0);
            if (_e219.x != int(0)) {
                on_left = ((_e219.y == int(1)) == (_e219.x > int(0)));
            }
            bool _e321 = on_left;
            if (_e321) {
                float _e324 = pos_1.d;
                if (_e298.d < _e324) {
                    pos_1 = _e298;
                }
            } else {
                float _e328 = neg_1.d;
                if (_e298.d < _e328) {
                    neg_1 = _e298;
                }
            }
        }
    }
    int _e333 = w;
    inside = (_e333 != int(0));
    if ((mode_4 & 3u) == MODE_EVEN_ODD) {
        int _e341 = w;
        inside = (naga_mod(_e341, int(2)) != int(0));
    }
    const Nearest _e346 = no_nearest();
    near_2 = _e346;
    if (!(((mode_4 & 3u) == MODE_EVEN_ODD))) {
        int _e355 = w;
        local_156 = (_e355 == int(0));
    } else {
        local_156 = true;
    }
    bool _e359 = local_156;
    if (_e359) {
        float _e361 = neg_1.d;
        float _e363 = pos_1.d;
        if (_e361 < _e363) {
            Nearest _e365 = neg_1;
            near_2 = _e365;
        } else {
            Nearest _e366 = pos_1;
            near_2 = _e366;
        }
    } else {
        int _e367 = w;
        if (_e367 == int(1)) {
            Nearest _e370 = pos_1;
            near_2 = _e370;
        } else {
            int _e371 = w;
            if (_e371 == int(-1)) {
                Nearest _e374 = neg_1;
                near_2 = _e374;
            }
        }
    }
    float _e376 = near_2.d;
    if (_e376 >= CULL) {
        bool _e379 = inside;
        return (_e379 ? 1.0 : 0.0);
    }
    float _e384 = near_2.d;
    float _e386 = near_2.d;
    bool _e388 = inside;
    float2 _e391 = near_2.n;
    const float _e392 = edge_coverage((_e388 ? -(_e386) : _e384), _e391);
    return _e392;
}

float clip_path_coverage(uint base_7, uint x_14, float2 c_18)
{
    float4 j_4 = float4(1.0, 0.0, 0.0, 1.0);

    if (x_14 != 0u) {
        const Xform _e11 = xform(x_14);
        j_4 = _e11.im;
        if (_e11.t.w == PROJECTIVE) {
            const PixelFrame _e17 = frame(_e11, c_18);
            j_4 = ((_e17.w > 0.0) ? _e17.j : (0.0).xxxx);
        }
    }
    const float2 _e25 = local(x_14, c_18);
    float4 _e26 = j_4;
    const float _e27 = path_coverage(base_7, _e25, _e26);
    return _e27;
}

float cut_coverage(uint at_1, uint n_6, uint edges, uint x_15, float2 p_18)
{
    float area = 0.0;
    float2 a_13 = (float2)0;
    uint i_14 = 2u;
    float v_21 = 1.0;
    float2 prev = (float2)0;
    uint i_15 = 0u;
    float edge_1 = (float)0;
    bool local_157 = (bool)0;
    bool local_158 = (bool)0;
    bool local_159 = (bool)0;
    bool local_160 = (bool)0;

    if (n_6 < 3u) {
        return 0.0;
    }
    const Xform _e11 = tangent(x_15, (p_18 + (0.5).xx));
    const float2 _e12 = stop_pair(at_1);
    const float2 _e13 = to_device(_e11, _e12);
    const float2 _e18 = stop_pair((at_1 + 1u));
    const float2 _e19 = to_device(_e11, _e18);
    a_13 = _e19;
    uint2 loop_bound_14 = uint2(4294967295u, 4294967295u);
    bool loop_init_11 = true;
    while(true) {
        if (all(loop_bound_14 == uint2(0u, 0u))) { break; }
        loop_bound_14 -= uint2(loop_bound_14.y == 0u, 1u);
        if (!loop_init_11) {
            uint _e49 = i_14;
            i_14 = (_e49 + 1u);
        }
        loop_init_11 = false;
        uint _e23 = i_14;
        if (_e23 < n_6) {
        } else {
            break;
        }
        {
            uint _e25 = i_14;
            const float2 _e27 = stop_pair((at_1 + _e25));
            const float2 _e28 = to_device(_e11, _e27);
            float _e29 = area;
            float _e31 = a_13.x;
            float _e42 = a_13.y;
            area = (_e29 + (((_e31 - _e13.x) * (_e28.y - _e13.y)) - ((_e28.x - _e13.x) * (_e42 - _e13.y))));
            a_13 = _e28;
        }
    }
    float _e51 = area;
    if (_e51 == 0.0) {
        return 0.0;
    }
    float _e55 = area;
    float turn_2 = ((_e55 > 0.0) ? 1.0 : -1.0);
    float2 c_41 = (p_18 + (0.5).xx);
    prev = _e13;
    uint2 loop_bound_15 = uint2(4294967295u, 4294967295u);
    bool loop_init_12 = true;
    while(true) {
        if (all(loop_bound_15 == uint2(0u, 0u))) { break; }
        loop_bound_15 -= uint2(loop_bound_15.y == 0u, 1u);
        if (!loop_init_12) {
            uint _e172 = i_15;
            i_15 = (_e172 + 1u);
        }
        loop_init_12 = false;
        uint _e69 = i_15;
        if (_e69 < n_6) {
        } else {
            break;
        }
        {
            uint _e71 = i_15;
            const float2 _e76 = stop_pair((at_1 + naga_mod((_e71 + 1u), n_6)));
            const float2 _e77 = to_device(_e11, _e76);
            float2 _e78 = prev;
            float2 e_16 = (_e77 - _e78);
            float len_4 = sqrt(((e_16.x * e_16.x) + (e_16.y * e_16.y)));
            if (len_4 > 0.0) {
                float2 m_15 = float2(((-(e_16.y) * turn_2) / len_4), ((e_16.x * turn_2) / len_4));
                float _e100 = prev.x;
                float _e106 = prev.y;
                float d_19 = (((c_41.x - _e100) * m_15.x) + ((c_41.y - _e106) * m_15.y));
                uint _e112 = i_15;
                uint mode_5 = ((edges >> (2u * _e112)) & 3u);
                edge_1 = 0.0;
                if (mode_5 == 0u) {
                    if (!((d_19 > 0.0))) {
                        if (d_19 == 0.0) {
                            if (!((m_15.x > 0.0))) {
                                if (m_15.x == 0.0) {
                                    local_160 = (m_15.y > 0.0);
                                } else {
                                    local_160 = false;
                                }
                                bool _e145 = local_160;
                                local_159 = _e145;
                            } else {
                                local_159 = true;
                            }
                            bool _e147 = local_159;
                            local_158 = _e147;
                        } else {
                            local_158 = false;
                        }
                        bool _e149 = local_158;
                        local_157 = _e149;
                    } else {
                        local_157 = true;
                    }
                    bool _e151 = local_157;
                    if (_e151) {
                        edge_1 = 1.0;
                    }
                } else {
                    if (mode_5 == 1u) {
                        if ((d_19 + (0.5 * (abs(m_15.x) + abs(m_15.y)))) > 0.0) {
                            edge_1 = 1.0;
                        }
                    } else {
                        const float _e167 = edge_coverage(-(d_19), m_15);
                        edge_1 = _e167;
                    }
                }
                float _e168 = v_21;
                float _e169 = edge_1;
                v_21 = min(_e168, _e169);
            }
            prev = _e77;
        }
    }
    float _e174 = v_21;
    return _e174;
}

float mean_clamped(float u0_, float u1_)
{
    float lo_15 = min(u0_, u1_);
    float hi_15 = max(u0_, u1_);
    if (hi_15 <= 0.0) {
        return 0.0;
    }
    if (lo_15 >= 1.0) {
        return 1.0;
    }
    float span_1 = (hi_15 - lo_15);
    if (span_1 < 1e-6) {
        return clamp((0.5 * (lo_15 + hi_15)), 0.0, 1.0);
    }
    float t0_3 = clamp((-(lo_15) / span_1), 0.0, 1.0);
    float t1_2 = clamp(((1.0 - lo_15) / span_1), 0.0, 1.0);
    return ((((t1_2 - t0_3) * 0.5) * (max(lo_15, 0.0) + min(hi_15, 1.0))) + (1.0 - t1_2));
}

float edge_area(float2 p0_, float2 p1_, float2 p_19)
{
    float dir_1 = 1.0;
    float2 a_14 = (float2)0;
    float2 b_22 = (float2)0;

    if (p0_.y == p1_.y) {
        return 0.0;
    }
    a_14 = p0_;
    b_22 = p1_;
    if (p0_.y > p1_.y) {
        dir_1 = -1.0;
        a_14 = p1_;
        b_22 = p0_;
    }
    float _e16 = a_14.y;
    float y0_ = max(_e16, p_19.y);
    float _e20 = b_22.y;
    float y1_ = min(_e20, (p_19.y + 1.0));
    if (y1_ <= y0_) {
        return 0.0;
    }
    float2 _e27 = b_22;
    float2 _e28 = a_14;
    float2 d_20 = (_e27 - _e28);
    float _e31 = a_14.x;
    float _e33 = a_14.y;
    float x0_ = (_e31 + (((y0_ - _e33) / d_20.y) * d_20.x));
    float _e41 = a_14.x;
    float _e43 = a_14.y;
    float x1_ = (_e41 + (((y1_ - _e43) / d_20.y) * d_20.x));
    float _e50 = dir_1;
    const float _e61 = mean_clamped(((p_19.x + 1.0) - x0_), ((p_19.x + 1.0) - x1_));
    return ((_e50 * (y1_ - y0_)) * _e61);
}

float naga_mod(float lhs, float rhs) {
    return lhs - rhs * trunc(lhs / rhs);
}

float polygon_coverage(uint at_2, uint n_7, bool even_odd, uint x_16, float2 p_20)
{
    float2 prev_1 = (float2)0;
    float a_15 = 0.0;
    uint i_16 = 0u;

    if (n_7 == 0u) {
        return 0.0;
    }
    const Xform _e11 = tangent(x_16, (p_20 + (0.5).xx));
    const float2 _e15 = stop_pair(((at_2 + n_7) - 1u));
    const float2 _e16 = to_device(_e11, _e15);
    prev_1 = _e16;
    uint2 loop_bound_16 = uint2(4294967295u, 4294967295u);
    bool loop_init_13 = true;
    while(true) {
        if (all(loop_bound_16 == uint2(0u, 0u))) { break; }
        loop_bound_16 -= uint2(loop_bound_16.y == 0u, 1u);
        if (!loop_init_13) {
            uint _e33 = i_16;
            i_16 = (_e33 + 1u);
        }
        loop_init_13 = false;
        uint _e22 = i_16;
        if (_e22 < n_7) {
        } else {
            break;
        }
        {
            uint _e24 = i_16;
            const float2 _e26 = stop_pair((at_2 + _e24));
            const float2 _e27 = to_device(_e11, _e26);
            float _e28 = a_15;
            float2 _e29 = prev_1;
            const float _e30 = edge_area(_e29, _e27, p_20);
            a_15 = (_e28 + _e30);
            prev_1 = _e27;
        }
    }
    if (!(even_odd)) {
        float _e36 = a_15;
        return min(abs(_e36), 1.0);
    }
    float _e40 = a_15;
    float s_21 = naga_mod(abs(_e40), 2.0);
    return ((s_21 > 1.0) ? (2.0 - s_21) : s_21);
}

float shape_coverage(uint kind_3, uint at_3, bool matrix_, uint x_17, float2 p_21)
{
    float4 radii_7 = (0.0).xxxx;
    uint m_4 = (uint)0;
    float2 l_2 = (float2)0;
    float4 s_4 = float4(1.0, 0.0, 0.0, 1.0);
    float3 e_10 = (float3)0;
    bool local_161 = (bool)0;
    float2 g_1 = (float2)0;

    const float2 _e5 = stop_pair(at_3);
    const float2 _e8 = stop_pair((at_3 + 1u));
    float4 rect_23 = float4(_e5, _e8);
    m_4 = (at_3 + 2u);
    if (kind_3 == PART_ROUNDED) {
        const float2 _e20 = stop_pair((at_3 + 2u));
        const float2 _e23 = stop_pair((at_3 + 3u));
        radii_7 = float4(_e20, _e23);
        m_4 = (at_3 + 4u);
        if (!(matrix_)) {
            float4 _e28 = radii_7;
            const float _e29 = coverage_x(rect_23, _e28, x_17, p_21);
            return _e29;
        }
    }
    const Xform _e33 = tangent(x_17, (p_21 + (0.5).xx));
    bool moves = (_e33.t.w == 0.0);
    const float2 _e41 = local(x_17, (p_21 + (0.5).xx));
    l_2 = _e41;
    if (moves) {
        l_2 = ((p_21 - _e33.t.xy) + (0.5).xx);
    }
    if (matrix_) {
        uint _e55 = m_4;
        const float2 _e56 = stop_pair(_e55);
        uint _e57 = m_4;
        const float2 _e60 = stop_pair((_e57 + 1u));
        s_4 = float4(_e56, _e60);
        uint _e62 = m_4;
        const float2 _e65 = stop_pair((_e62 + 2u));
        float _e67 = s_4.x;
        float _e69 = l_2.x;
        float _e72 = s_4.z;
        float _e74 = l_2.y;
        float _e80 = s_4.y;
        float _e82 = l_2.x;
        float _e85 = s_4.w;
        float _e87 = l_2.y;
        l_2 = float2((((_e67 * _e69) + (_e72 * _e74)) + _e65.x), (((_e80 * _e82) + (_e85 * _e87)) + _e65.y));
    }
    if (kind_3 == PART_ROUNDED) {
        float4 _e96 = radii_7;
        float2 _e97 = l_2;
        const float3 _e98 = edge(rect_23, _e96, _e97);
        e_10 = _e98;
    } else {
        float2 _e99 = l_2;
        const float3 _e100 = ellipse_edge(_e5, _e8, _e99);
        e_10 = _e100;
    }
    if (!(matrix_)) {
        local_161 = moves;
    } else {
        local_161 = false;
    }
    bool _e105 = local_161;
    if (_e105) {
        float _e107 = e_10.x;
        float3 _e108 = e_10;
        const float _e110 = edge_coverage(_e107, _e108.yz);
        return _e110;
    }
    float _e112 = s_4.x;
    float _e114 = e_10.y;
    float _e117 = s_4.y;
    float _e119 = e_10.z;
    float _e123 = s_4.z;
    float _e125 = e_10.y;
    float _e128 = s_4.w;
    float _e130 = e_10.z;
    float2 n_14 = float2(((_e112 * _e114) + (_e117 * _e119)), ((_e123 * _e125) + (_e128 * _e130)));
    g_1 = n_14;
    if (!(moves)) {
        g_1 = float2(((_e33.im.x * n_14.x) + (_e33.im.y * n_14.y)), ((_e33.im.z * n_14.x) + (_e33.im.w * n_14.y)));
    }
    float _e156 = e_10.x;
    float2 _e157 = g_1;
    const float _e158 = affine_edge_coverage(_e156, _e157);
    return _e158;
}

float exact_clip(Clip k_16, float2 p_22, bool paths)
{
    uint at_4 = (uint)0;
    bool local_162 = (bool)0;
    bool local_163 = (bool)0;
    bool local_164 = (bool)0;
    float c_19 = 0.0;
    uint i_17 = 0u;
    float v_22 = (float)0;
    uint next = (uint)0;

    at_4 = naga_f2u32(k_16.radii.x);
    if ((k_16.flags & INSCRIBED) != 0u) {
        const float4 _e12 = polygon_box_on_device(k_16);
        if (all((p_22 >= _e12.xy))) {
            local_162 = all(((p_22 + (1.0).xx) <= _e12.zw));
        } else {
            local_162 = false;
        }
        bool _e25 = local_162;
        if (_e25) {
            uint _e26 = at_4;
            const Stop _e27 = ruin_stop(_e26);
            return _e27.offset;
        }
        if (k_16.xform != 0u) {
            const Xform _e33 = xform(k_16.xform);
            if (_e33.t.w == PROJECTIVE) {
                const PixelFrame _e41 = frame(_e33, (p_22 + (0.5).xx));
                float2 half_5 = (0.5 * (abs(_e41.j.xy) + abs(_e41.j.zw)));
                const float4 _e51 = polygon_box(k_16);
                if (_e41.w > 0.0) {
                    local_163 = all(((_e41.l - half_5) >= _e51.xy));
                } else {
                    local_163 = false;
                }
                bool _e63 = local_163;
                if (_e63) {
                    local_164 = all(((_e41.l + half_5) <= _e51.zw));
                } else {
                    local_164 = false;
                }
                bool _e72 = local_164;
                if (_e72) {
                    uint _e73 = at_4;
                    const Stop _e74 = ruin_stop(_e73);
                    return _e74.offset;
                }
            }
        }
    }
    uint parts = naga_f2u32(k_16.radii.y);
    uint2 loop_bound_17 = uint2(4294967295u, 4294967295u);
    bool loop_init_14 = true;
    while(true) {
        if (all(loop_bound_17 == uint2(0u, 0u))) { break; }
        loop_bound_17 -= uint2(loop_bound_17.y == 0u, 1u);
        if (!loop_init_14) {
            uint _e208 = i_17;
            i_17 = (_e208 + 1u);
        }
        loop_init_14 = false;
        uint _e83 = i_17;
        if (_e83 < parts) {
        } else {
            break;
        }
        {
            uint _e85 = at_4;
            const Stop _e86 = ruin_stop(_e85);
            uint word_1 = _e86.color;
            uint kind_8 = (word_1 & 3u);
            bool matrix_1 = ((word_1 & PART_MATRIX) != 0u);
            v_22 = 0.0;
            uint _e96 = at_4;
            next = (_e96 + 1u);
            if ((word_1 & PART_PROGRAM) != 0u) {
                if (paths) {
                    uint _e104 = at_4;
                    const float _e111 = clip_path_coverage((_e104 + 1u), k_16.xform, (p_22 + (0.5).xx));
                    v_22 = _e111;
                }
                uint _e112 = at_4;
                next = ((_e112 + 1u) + (word_1 >> 16u));
            } else {
                if (kind_8 == PART_POLYGON) {
                    uint count_8 = (word_1 >> 16u);
                    if ((word_1 & PART_WHOLE) != 0u) {
                        uint _e126 = at_4;
                        uint _e129 = at_4;
                        const Stop _e132 = ruin_stop((_e129 + 1u));
                        const float _e135 = cut_coverage((_e126 + 2u), count_8, _e132.color, k_16.xform, p_22);
                        v_22 = _e135;
                        uint _e136 = at_4;
                        next = ((_e136 + 2u) + count_8);
                    } else {
                        uint _e140 = at_4;
                        const float _e148 = polygon_coverage((_e140 + 1u), count_8, ((word_1 & PART_EVEN_ODD) != 0u), k_16.xform, p_22);
                        v_22 = _e148;
                        uint _e149 = at_4;
                        next = ((_e149 + 1u) + count_8);
                    }
                } else {
                    if (kind_8 != 0u) {
                        uint _e155 = at_4;
                        const float _e159 = shape_coverage(kind_8, (_e155 + 1u), matrix_1, k_16.xform, p_22);
                        v_22 = _e159;
                        uint _e160 = at_4;
                        next = ((_e160 + ((kind_8 == PART_ROUNDED) ? 5u : 3u)) + (matrix_1 ? 3u : 0u));
                    }
                }
            }
            if ((word_1 & PART_INVERTED) != 0u) {
                float _e175 = v_22;
                v_22 = (1.0 - _e175);
            }
            float _e178 = v_22;
            v_22 = (_e178 * _e86.offset);
            uint op = ((word_1 >> 5u) & 3u);
            if (op == 0u) {
                float _e187 = c_19;
                float _e188 = v_22;
                c_19 = max(_e187, _e188);
            } else {
                if (op == 1u) {
                    float _e192 = c_19;
                    float _e193 = v_22;
                    c_19 = (_e192 * (1.0 - _e193));
                } else {
                    if (op == 2u) {
                        float _e199 = c_19;
                        float _e200 = v_22;
                        c_19 = min(_e199, _e200);
                    } else {
                        float _e202 = c_19;
                        float _e203 = v_22;
                        c_19 = abs((_e202 - _e203));
                    }
                }
            }
            uint _e206 = next;
            at_4 = _e206;
        }
    }
    float _e210 = c_19;
    return _e210;
}

int2 naga_f2i32(float2 value) {
    return int2(clamp(value, -2147483600.0, 2147483500.0));
}

float mask_texel(float2 base_8, float2 size, float2 i_18)
{
    bool local_165 = (bool)0;

    if (!(any((i_18 < (0.0).xx)))) {
        local_165 = any((i_18 >= size));
    } else {
        local_165 = true;
    }
    bool _e13 = local_165;
    if (_e13) {
        return 0.0;
    }
    const float _e17 = ruin_atlas(naga_f2i32((base_8 + i_18)));
    return _e17;
}

float clip_mask(Clip k_17, float2 p_24)
{
    float s_22 = max(k_17.radii.z, 1.0);
    const float2 _e10 = local(k_17.xform, (p_24 + (0.5).xx));
    float2 u_11 = (((_e10 - k_17.rect.xy) / (s_22).xx) - (0.5).xx);
    float2 i_33 = floor(u_11);
    float2 f_15 = (u_11 - i_33);
    float2 base_11 = k_17.radii.xy;
    float2 size_11 = (k_17.rect.zw / (s_22).xx);
    const float _e27 = mask_texel(base_11, size_11, i_33);
    const float _e32 = mask_texel(base_11, size_11, (i_33 + float2(1.0, 0.0)));
    float top = lerp(_e27, _e32, f_15.x);
    const float _e39 = mask_texel(base_11, size_11, (i_33 + float2(0.0, 1.0)));
    const float _e43 = mask_texel(base_11, size_11, (i_33 + (1.0).xx));
    float bottom = lerp(_e39, _e43, f_15.x);
    return lerp(top, bottom, f_15.y);
}

float clip_coverage(uint clip_2, float2 p_25, bool paths_1)
{
    float c_20 = 1.0;
    uint i_19 = (uint)0;
    bool local_166 = (bool)0;

    i_19 = clip_2;
    uint2 loop_bound_18 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_18 == uint2(0u, 0u))) { break; }
        loop_bound_18 -= uint2(loop_bound_18.y == 0u, 1u);
        uint _e6 = i_19;
        if (_e6 != 0u) {
            float _e11 = c_20;
            local_166 = (_e11 > 0.0);
        } else {
            local_166 = false;
        }
        bool _e15 = local_166;
        if (_e15) {
        } else {
            break;
        }
        {
            uint _e16 = i_19;
            const Clip _e17 = ruin_clip(_e16);
            if ((_e17.flags & FADES) != 0u) {
            } else {
                if (_e17.radii.w == EXACT_CLIP) {
                    float _e27 = c_20;
                    const float _e28 = exact_clip(_e17, p_25, paths_1);
                    c_20 = (_e27 * _e28);
                } else {
                    if (_e17.radii.w == MASK_CLIP) {
                        float _e34 = c_20;
                        const float _e35 = clip_mask(_e17, p_25);
                        c_20 = (_e34 * _e35);
                    } else {
                        float _e37 = c_20;
                        const float _e41 = coverage_x(_e17.rect, _e17.radii, _e17.xform, p_25);
                        c_20 = (_e37 * _e41);
                    }
                }
            }
            i_19 = _e17.parent;
        }
    }
    float _e44 = c_20;
    return _e44;
}

float erf(float x_18)
{
    float t_5 = (float)0;

    float s_23 = float(sign(x_18));
    float a_30 = abs(x_18);
    t_5 = (1.0 + ((0.278393 + ((0.230389 + (0.078108 * (a_30 * a_30))) * a_30)) * a_30));
    float _e15 = t_5;
    float _e16 = t_5;
    t_5 = (_e15 * _e16);
    float _e18 = t_5;
    float _e19 = t_5;
    return (s_23 - (s_23 / (_e18 * _e19)));
}

float gaussian(float x_19, float sigma_1)
{
    return (exp((-((x_19 * x_19)) / ((2.0 * sigma_1) * sigma_1))) / (2.5066283 * sigma_1));
}

float rounded_box_shadow_x(float x_20, float y_2, float sigma_2, float3 corner, float2 half_1)
{
    float delta = min(((half_1.y - corner.y) - abs(y_2)), 0.0);
    float curved = ((half_1.x - corner.x) + (sqrt(max(((corner.y * corner.y) - (delta * delta)), 0.0)) * corner.z));
    float k_27 = (0.70710677 / sigma_2);
    const float _e30 = erf(((x_20 - curved) * k_27));
    float lo_16 = (0.5 + (0.5 * _e30));
    const float _e37 = erf(((x_20 + curved) * k_27));
    float hi_16 = (0.5 + (0.5 * _e37));
    return (hi_16 - lo_16);
}

float shadow_value(float4 rect_9, float4 radii_8, float sigma_3, uint x_21, float2 p_26)
{
    float2 most = (float2)0;
    float2 half_2 = (float2)0;
    float2 q_1 = (float2)0;
    float3 corner_1 = (float3)0;
    bool local_167 = (bool)0;
    float y_3 = (float)0;
    float next_1 = 0.0;
    float ratio = 0.0;
    float turn_1 = 0.0;
    float value = 0.0;
    float straight = 0.0;
    int i_20 = int(0);
    bool local_168 = (bool)0;
    float weight = (float)0;

    if (sigma_3 < 0.05) {
        const float _e7 = coverage_x(rect_9, radii_8, x_21, p_26);
        return _e7;
    }
    const float4 _e8 = radii_x(radii_8);
    const float4 _e9 = radii_y(radii_8);
    most = float2(max(max(_e8.x, _e8.y), max(_e8.z, _e8.w)), max(max(_e9.x, _e9.y), max(_e9.z, _e9.w)));
    half_2 = (rect_9.zw * 0.5);
    const bool _e30 = elliptical(radii_8);
    if (_e30) {
        float2 _e31 = most;
        float2 _e32 = half_2;
        most = min(_e31, _e32);
    } else {
        float _e35 = most.x;
        float _e37 = half_2.x;
        float _e39 = half_2.y;
        most = (min(_e35, min(_e37, _e39))).xx;
    }
    const float2 _e46 = local(x_21, (p_26 + (0.5).xx));
    float2 _e48 = half_2;
    q_1 = (_e46 - (rect_9.xy + _e48));
    float _e53 = half_2.x;
    float _e55 = half_2.y;
    if (_e53 > _e55) {
        float2 _e57 = half_2;
        half_2 = _e57.yx;
        float2 _e59 = q_1;
        q_1 = _e59.yx;
        float2 _e61 = most;
        most = _e61.yx;
    }
    float2 _e63 = most;
    corner_1 = float3(_e63, 1.0);
    float _e68 = most.x;
    float _e70 = most.y;
    if (_e68 != _e70) {
        float _e74 = most.x;
        float _e76 = most.y;
        corner_1.z = (_e74 / _e76);
    }
    float _e79 = q_1.y;
    float _e81 = half_2.y;
    float low = (_e79 - _e81);
    float _e84 = q_1.y;
    float _e86 = half_2.y;
    float high = (_e84 + _e86);
    float start_10 = clamp((-3.0 * sigma_3), low, high);
    float end_3 = clamp((3.0 * sigma_3), low, high);
    float step_1 = ((end_3 - start_10) / 4.0);
    float _e98 = half_2.y;
    float _e100 = most.y;
    float flat_2 = (_e98 - _e100);
    if (start_10 == (-3.0 * sigma_3)) {
        local_167 = (end_3 == (3.0 * sigma_3));
    } else {
        local_167 = false;
    }
    bool whole_1 = local_167;
    y_3 = (start_10 + (step_1 * 0.5));
    if (!(whole_1)) {
        float k_28 = (0.5 / (sigma_3 * sigma_3));
        float _e126 = y_3;
        const float _e127 = gaussian(_e126, sigma_3);
        next_1 = (_e127 * step_1);
        float _e129 = y_3;
        ratio = exp(((-(((2.0 * _e129) + step_1)) * step_1) * k_28));
        turn_1 = exp((((-2.0 * step_1) * step_1) * k_28));
    }
    uint2 loop_bound_19 = uint2(4294967295u, 4294967295u);
    bool loop_init_15 = true;
    while(true) {
        if (all(loop_bound_19 == uint2(0u, 0u))) { break; }
        loop_bound_19 -= uint2(loop_bound_19.y == 0u, 1u);
        if (!loop_init_15) {
            int _e199 = i_20;
            i_20 = asint(asuint(_e199) + asuint(int(1)));
        }
        loop_init_15 = false;
        int _e148 = i_20;
        if (_e148 < int(4)) {
        } else {
            break;
        }
        {
            int _e153 = i_20;
            if (!((_e153 == int(0)))) {
                int _e159 = i_20;
                local_168 = (_e159 == int(3));
            } else {
                local_168 = true;
            }
            bool _e163 = local_168;
            weight = (_e163 ? SHADOW_OUTER_WEIGHT : SHADOW_INNER_WEIGHT);
            if (!(whole_1)) {
                float _e167 = next_1;
                weight = _e167;
                float _e168 = next_1;
                float _e169 = ratio;
                next_1 = (_e168 * _e169);
                float _e171 = ratio;
                float _e172 = turn_1;
                ratio = (_e171 * _e172);
            }
            float _e175 = q_1.y;
            float _e176 = y_3;
            if (abs((_e175 - _e176)) <= flat_2) {
                float _e180 = straight;
                float _e181 = weight;
                straight = (_e180 + _e181);
            } else {
                float _e183 = value;
                float _e185 = q_1.x;
                float _e187 = q_1.y;
                float _e188 = y_3;
                float3 _e190 = corner_1;
                float2 _e191 = half_2;
                const float _e192 = rounded_box_shadow_x(_e185, (_e187 - _e188), sigma_3, _e190, _e191);
                float _e193 = weight;
                value = (_e183 + (_e192 * _e193));
            }
            float _e196 = y_3;
            y_3 = (_e196 + step_1);
        }
    }
    float _e201 = straight;
    if (_e201 > 0.0) {
        float _e204 = value;
        float _e206 = q_1.x;
        float3 _e208 = corner_1;
        float2 _e209 = half_2;
        const float _e210 = rounded_box_shadow_x(_e206, 0.0, sigma_3, _e208, _e209);
        float _e211 = straight;
        value = (_e204 + (_e210 * _e211));
    }
    float _e214 = value;
    return _e214;
}

float piece_texel(float2 base_9, float2 lo_4, float2 hi_4, float2 i_21)
{
    bool local_169 = (bool)0;

    if (!(any((i_21 < lo_4)))) {
        local_169 = any((i_21 >= hi_4));
    } else {
        local_169 = true;
    }
    bool _e12 = local_169;
    if (_e12) {
        return 0.0;
    }
    const float _e16 = ruin_atlas(naga_f2i32((base_9 + i_21)));
    return _e16;
}

float4 read_texel(float4 texel, uint flags_6)
{
    float4 c_21 = (float4)0;
    float k_18 = 1.0;

    c_21 = texel;
    if ((flags_6 & IMAGE_GRAY) != 0u) {
        float _e8 = c_21.x;
        float _e10 = c_21.x;
        float _e12 = c_21.x;
        float _e14 = c_21.w;
        c_21 = float4(_e8, _e10, _e12, _e14);
    }
    if ((flags_6 & IMAGE_OPAQUE) != 0u) {
        c_21.w = 1.0;
    }
    float _e24 = c_21.w;
    c_21.w = clamp(_e24, 0.0, 1.0);
    if ((flags_6 & IMAGE_LINEAR) != 0u) {
        if ((flags_6 & IMAGE_STRAIGHT) == 0u) {
            float _e39 = c_21.w;
            k_18 = max(_e39, 1e-6);
        }
        float4 _e42 = c_21;
        float _e44 = k_18;
        float3 l_7 = clamp((_e42.xyz / (_e44).xxx), (0.0).xxx, (1.0).xxx);
        const float _e53 = channel_srgb(l_7.x);
        const float _e55 = channel_srgb(l_7.y);
        const float _e57 = channel_srgb(l_7.z);
        float _e59 = k_18;
        float _e62 = c_21.w;
        c_21 = float4((float3(_e53, _e55, _e57) * _e59), _e62);
    }
    if ((flags_6 & IMAGE_STRAIGHT) != 0u) {
        float4 _e68 = c_21;
        float _e71 = c_21.w;
        float _e74 = c_21.w;
        c_21 = float4((_e68.xyz * _e71), _e74);
    }
    float4 _e76 = c_21;
    return _e76;
}

float4 image_texel(int2 base_10, int2 size_1, uint flags_7, int2 i_22, uint source_1)
{
    int2 at_5 = (int2)0;

    at_5 = clamp(i_22, (int(0)).xx, asint(asuint(size_1) - asuint((int(1)).xx)));
    if ((flags_7 & 6u) != 0u) {
        int2 wrapped = int2(naga_mod(asint(asuint(naga_mod(i_22.x, size_1.x)) + asuint(size_1.x)), size_1.x), naga_mod(asint(asuint(naga_mod(i_22.y, size_1.y)) + asuint(size_1.y)), size_1.y));
        int _e33 = at_5.x;
        at_5.x = (((flags_7 & IMAGE_REPEAT_X) != 0u) ? wrapped.x : _e33);
        int _e42 = at_5.y;
        at_5.y = (((flags_7 & IMAGE_REPEAT_Y) != 0u) ? wrapped.y : _e42);
    }
    int2 _e49 = at_5;
    const float4 _e51 = ruin_image(asint(asuint(base_10) + asuint(_e49)), source_1);
    if ((flags_7 & IMAGE_READ) == 0u) {
        return _e51;
    }
    const float4 _e56 = read_texel(_e51, flags_7);
    return _e56;
}

float4 layer_texel(float2 i_23, float2 size_2, float2 corner_2, uint source_3)
{
    bool local_170 = (bool)0;
    bool local_171 = (bool)0;
    bool local_172 = (bool)0;

    if (!((i_23.x < 0.0))) {
        local_170 = (i_23.y < 0.0);
    } else {
        local_170 = true;
    }
    bool _e14 = local_170;
    if (!(_e14)) {
        local_171 = (i_23.x >= size_2.x);
    } else {
        local_171 = true;
    }
    bool _e22 = local_171;
    if (!(_e22)) {
        local_172 = (i_23.y >= size_2.y);
    } else {
        local_172 = true;
    }
    bool _e30 = local_172;
    if (_e30) {
        return (0.0).xxxx;
    }
    const float4 _e35 = ruin_layer(naga_f2i32((i_23 + corner_2)), source_3);
    return _e35;
}

float4 projected_layer(float2 p_29, float2 corner_3, uint record, uint source_4)
{
    const Cold _e4 = ruin_cold(record);
    float3 r_20 = float3(_e4.aux0_.z, _e4.aux0_.w, asfloat(_e4.aux1_.x));
    float w_10 = (((r_20.x * p_29.x) + (r_20.y * p_29.y)) + r_20.z);
    const float _e22 = near_w(r_20);
    if (w_10 <= _e22) {
        return (0.0).xxxx;
    }
    float2 q_18 = float2(((((_e4.radii.x * p_29.x) + (_e4.radii.z * p_29.y)) + _e4.aux0_.x) / w_10), ((((_e4.radii.y * p_29.x) + (_e4.radii.w * p_29.y)) + _e4.aux0_.y) / w_10));
    float2 origin_3 = float2(asfloat(_e4.aux1_.y), asfloat(_e4.aux1_.z));
    float2 size_12 = float2(asfloat(_e4.aux1_.w), asfloat(_e4.tail.x));
    float2 s_24 = ((q_18 - origin_3) - (0.5).xx);
    float2 i_34 = floor(s_24);
    float2 f_16 = (s_24 - i_34);
    const float4 _e73 = layer_texel(i_34, size_12, corner_3, source_4);
    const float4 _e78 = layer_texel((i_34 + float2(1.0, 0.0)), size_12, corner_3, source_4);
    const float4 _e83 = layer_texel((i_34 + float2(0.0, 1.0)), size_12, corner_3, source_4);
    const float4 _e88 = layer_texel((i_34 + float2(1.0, 1.0)), size_12, corner_3, source_4);
    return lerp(lerp(_e73, _e78, f_16.x), lerp(_e83, _e88, f_16.x), f_16.y);
}

float brightest(float a_16, float4 c_22)
{
    bool local_173 = (bool)0;

    if (HDR) {
        local_173 = (c_22.w > 0.0);
    } else {
        local_173 = false;
    }
    bool _e9 = local_173;
    if (_e9) {
        return (a_16 * max((max(c_22.x, max(c_22.y, c_22.z)) / c_22.w), 1.0));
    }
    return a_16;
}

float4 color_matrix(Cold m_5, float4 c_23)
{
    float a_31 = clamp(dot(asfloat(m_5.tail), c_23), 0.0, 1.0);
    float3 rgb = float3(dot(m_5.radii, c_23), dot(m_5.aux0_, c_23), dot(asfloat(m_5.aux1_), c_23));
    const float _e16 = brightest(a_31, c_23);
    return float4(clamp(rgb, (0.0).xxx, (_e16).xxx), a_31);
}

float3 blend_screen(float3 b_23, float3 s_5)
{
    return ((b_23 + s_5) - (b_23 * s_5));
}

float3 blend_hard_light(float3 b_24, float3 s_6)
{
    const float3 _e7 = blend_screen(b_24, ((2.0 * s_6) - (1.0).xxx));
    return lerp(_e7, ((b_24 * 2.0) * s_6), float3((s_6 <= (0.5).xxx)));
}

float blend_dodge(float b_25, float s_7)
{
    if (b_25 <= 0.0) {
        return 0.0;
    }
    if (s_7 >= 1.0) {
        return 1.0;
    }
    return min((b_25 / (1.0 - s_7)), 1.0);
}

float blend_burn(float b_26, float s_8)
{
    if (b_26 >= 1.0) {
        return 1.0;
    }
    if (s_8 <= 0.0) {
        return 0.0;
    }
    return (1.0 - min(((1.0 - b_26) / s_8), 1.0));
}

float blend_soft(float b_27, float s_9)
{
    float d_3 = (float)0;

    if (s_9 <= 0.5) {
        return (b_27 - (((1.0 - (2.0 * s_9)) * b_27) * (1.0 - b_27)));
    }
    d_3 = sqrt(b_27);
    if (b_27 <= 0.25) {
        d_3 = (((((16.0 * b_27) - 12.0) * b_27) + 4.0) * b_27);
    }
    float _e29 = d_3;
    return (b_27 + (((2.0 * s_9) - 1.0) * (_e29 - b_27)));
}

float blend_lum(float3 c_24)
{
    return dot(c_24, float3(0.3, 0.59, 0.11));
}

float3 blend_set_lum(float3 c_25, float l_3)
{
    float3 o = (float3)0;
    bool local_174 = (bool)0;
    bool local_175 = (bool)0;

    const float _e2 = blend_lum(c_25);
    o = (c_25 + ((l_3 - _e2)).xxx);
    float3 _e7 = o;
    const float _e8 = blend_lum(_e7);
    float _e10 = o.x;
    float _e12 = o.y;
    float _e15 = o.z;
    float n_15 = min(min(_e10, _e12), _e15);
    float _e18 = o.x;
    float _e20 = o.y;
    float _e23 = o.z;
    float x_30 = max(max(_e18, _e20), _e23);
    if (n_15 < 0.0) {
        local_174 = ((_e8 - n_15) > 0.0);
    } else {
        local_174 = false;
    }
    bool _e33 = local_174;
    if (_e33) {
        float3 _e34 = o;
        o = ((_e8).xxx + (((_e34 - (_e8).xxx) * _e8) / ((_e8 - n_15)).xxx));
    }
    if (x_30 > 1.0) {
        local_175 = ((x_30 - _e8) > 0.0);
    } else {
        local_175 = false;
    }
    bool _e51 = local_175;
    if (_e51) {
        float3 _e52 = o;
        o = ((_e8).xxx + (((_e52 - (_e8).xxx) * (1.0 - _e8)) / ((x_30 - _e8)).xxx));
    }
    float3 _e63 = o;
    return _e63;
}

float3 blend_set_sat(float3 c_26, float s_10)
{
    float n_16 = min(min(c_26.x, c_26.y), c_26.z);
    float x_31 = max(max(c_26.x, c_26.y), c_26.z);
    if (x_31 <= n_16) {
        return (0.0).xxx;
    }
    return (((c_26 - (n_16).xxx) * s_10) / ((x_31 - n_16)).xxx);
}

float blend_sat(float3 c_27)
{
    return (max(max(c_27.x, c_27.y), c_27.z) - min(min(c_27.x, c_27.y), c_27.z));
}

float3 blended(uint mode_1, float3 cb, float3 cs)
{
    switch(mode_1) {
        case 1u: {
            return (cb * cs);
        }
        case 2u: {
            const float3 _e4 = blend_screen(cb, cs);
            return _e4;
        }
        case 3u: {
            const float3 _e5 = blend_hard_light(cs, cb);
            return _e5;
        }
        case 4u: {
            return min(cb, cs);
        }
        case 5u: {
            return max(cb, cs);
        }
        case 6u: {
            const float _e10 = blend_dodge(cb.x, cs.x);
            const float _e13 = blend_dodge(cb.y, cs.y);
            const float _e16 = blend_dodge(cb.z, cs.z);
            return float3(_e10, _e13, _e16);
        }
        case 7u: {
            const float _e20 = blend_burn(cb.x, cs.x);
            const float _e23 = blend_burn(cb.y, cs.y);
            const float _e26 = blend_burn(cb.z, cs.z);
            return float3(_e20, _e23, _e26);
        }
        case 8u: {
            const float3 _e28 = blend_hard_light(cb, cs);
            return _e28;
        }
        case 9u: {
            const float _e31 = blend_soft(cb.x, cs.x);
            const float _e34 = blend_soft(cb.y, cs.y);
            const float _e37 = blend_soft(cb.z, cs.z);
            return float3(_e31, _e34, _e37);
        }
        case 10u: {
            return abs((cb - cs));
        }
        case 11u: {
            return ((cb + cs) - ((2.0 * cb) * cs));
        }
        case 12u: {
            const float _e46 = blend_sat(cb);
            const float3 _e47 = blend_set_sat(cs, _e46);
            const float _e48 = blend_lum(cb);
            const float3 _e49 = blend_set_lum(_e47, _e48);
            return _e49;
        }
        case 13u: {
            const float _e50 = blend_sat(cs);
            const float3 _e51 = blend_set_sat(cb, _e50);
            const float _e52 = blend_lum(cb);
            const float3 _e53 = blend_set_lum(_e51, _e52);
            return _e53;
        }
        case 14u: {
            const float _e54 = blend_lum(cb);
            const float3 _e55 = blend_set_lum(cs, _e54);
            return _e55;
        }
        case 15u: {
            const float _e56 = blend_lum(cs);
            const float3 _e57 = blend_set_lum(cb, _e56);
            return _e57;
        }
        default: {
            return cs;
        }
    }
}

float3 blended_light(uint mode_2, float3 cb_1, float3 cs_1)
{
    bool local_176 = (bool)0;
    bool local_177 = (bool)0;
    bool local_178 = (bool)0;
    float3 l_4 = (float3)0;

    if (!((mode_2 == 1u))) {
        local_176 = (mode_2 == 4u);
    } else {
        local_176 = true;
    }
    bool _e11 = local_176;
    if (!(_e11)) {
        local_177 = (mode_2 == 5u);
    } else {
        local_177 = true;
    }
    bool _e18 = local_177;
    if (!(_e18)) {
        local_178 = (mode_2 == 10u);
    } else {
        local_178 = true;
    }
    bool _e25 = local_178;
    if (_e25) {
        const float3 _e26 = blended(mode_2, cb_1, cs_1);
        return _e26;
    }
    const float3 _e33 = blended(mode_2, min(cb_1, (1.0).xxx), min(cs_1, (1.0).xxx));
    if (mode_2 == 7u) {
        return (_e33 * max(cb_1, (1.0).xxx));
    }
    if (mode_2 >= 12u) {
        l_4 = cb_1;
        if (mode_2 == 15u) {
            l_4 = cs_1;
        }
        float _e46 = l_4.x;
        float _e48 = l_4.y;
        float _e50 = l_4.z;
        return (_e33 * max(max(_e46, max(_e48, _e50)), 1.0));
    }
    return (_e33 * max(max(cb_1, cs_1), (1.0).xxx));
}

float4 blend_mixed(uint mode_3, float4 b_28, float4 s_11)
{
    bool local_179 = (bool)0;
    float3 cb_2 = (0.0).xxx;
    float3 m_6 = (float3)0;

    if (mode_3 == 16u) {
        float4 sum_4 = min((b_28 + s_11), (1.0).xxxx);
        if (sum_4.w >= 1.0) {
            return sum_4;
        }
        float a_32 = (s_11.w / (1.0 - b_28.w));
        return float4((s_11.xyz + (b_28.xyz * a_32)), a_32);
    }
    if (!((mode_3 == 0u))) {
        local_179 = (s_11.w <= 0.0);
    } else {
        local_179 = true;
    }
    bool _e31 = local_179;
    if (_e31) {
        return s_11;
    }
    float3 most_2 = (1.0).xxx;
    float3 cs_2 = clamp((s_11.xyz / (s_11.w).xxx), (0.0).xxx, most_2);
    if (b_28.w > 0.0) {
        cb_2 = clamp((b_28.xyz / (b_28.w).xxx), (0.0).xxx, most_2);
    }
    if (HDR) {
        float3 _e56 = cb_2;
        const float3 _e57 = blended_light(mode_3, _e56, cs_2);
        m_6 = _e57;
    } else {
        float3 _e58 = cb_2;
        const float3 _e59 = blended(mode_3, _e58, cs_2);
        m_6 = _e59;
    }
    float ab = clamp(b_28.w, 0.0, 1.0);
    float3 _e67 = m_6;
    return float4(((((1.0 - ab) * cs_2) + (ab * _e67)) * s_11.w), s_11.w);
}

float4 tritone(Cold t_6, float4 c_28)
{
    float3 tone = (float3)0;

    if (c_28.w <= 0.0) {
        return (0.0).xxxx;
    }
    float l_8 = clamp((dot(c_28.xyz, float3(0.2126, 0.7152, 0.0722)) / c_28.w), 0.0, 1.0);
    tone = lerp(t_6.radii.xyz, t_6.aux0_.xyz, (2.0 * l_8));
    if (l_8 >= 0.5) {
        tone = lerp(t_6.aux0_.xyz, asfloat(t_6.aux1_).xyz, ((2.0 * l_8) - 1.0));
    }
    float3 _e38 = tone;
    float3 rgb_1 = lerp((_e38 * c_28.w), c_28.xyz, t_6.radii.w);
    const float _e46 = brightest(c_28.w, c_28);
    return float4(clamp(rgb_1, (0.0).xxx, (_e46).xxx), c_28.w);
}

float4 toned(Varyings v_23, float4 c_29)
{
    bool local_180 = (bool)0;
    float4 src = (float4)0;

    const bool _e2 = ruin_linear_blend();
    if (_e2) {
        local_180 = ((v_23.tail.w & 19u) == 0u);
    } else {
        local_180 = false;
    }
    bool _e12 = local_180;
    if (_e12) {
        return c_29;
    }
    const float4 _e13 = encoded(c_29);
    src = _e13;
    if ((v_23.tail.w & LAYER_TINT) != 0u) {
        const float4 _e23 = premul(v_23.head.x);
        float _e25 = src.w;
        src = (_e23 * _e25);
    } else {
        if ((v_23.tail.w & LAYER_MATRIX) != 0u) {
            const Cold _e35 = ruin_cold(v_23.tail.y);
            float4 _e36 = src;
            const float4 _e37 = color_matrix(_e35, _e36);
            src = _e37;
        }
    }
    if ((v_23.tail.w & LAYER_TRITONE) != 0u) {
        const Cold _e56 = ruin_cold((v_23.tail.y + (((v_23.tail.w & LAYER_MATRIX) != 0u) ? 1u : 0u)));
        float4 _e57 = src;
        const float4 _e58 = tritone(_e56, _e57);
        src = _e58;
    }
    float4 _e59 = src;
    const float4 _e60 = ink(_e59);
    return _e60;
}

float pixelated(float u_1, uint k_19)
{
    if (k_19 <= 1u) {
        return (u_1 - 0.5);
    }
    float n_17 = float(k_19);
    float q_19 = ((u_1 * n_17) - 0.5);
    float i_35 = floor(q_19);
    float t_24 = floor(((i_35 + 0.5) / n_17));
    return (((i_35 + 1.0) == (n_17 * (t_24 + 1.0))) ? (t_24 + (q_19 - i_35)) : t_24);
}

float4 image_color(Varyings v_24, float2 point_)
{
    uint flags_8 = (uint)0;
    float2 c_30 = (float2)0;
    float2 q_2 = (float2)0;
    bool local_181 = (bool)0;

    int2 base_12 = int2(uint2((v_24.aux1_.x & 65535u), (v_24.aux1_.x >> 16u)));
    int2 size_13 = int2(uint2((v_24.aux1_.y & 65535u), (v_24.aux1_.y >> 16u)));
    flags_8 = v_24.aux1_.z;
    c_30 = point_;
    float2 tile_size = (float2(size_13) / v_24.aux0_.zw);
    if (v_24.tile_gap.x > 0.0) {
        float period = (tile_size.x + v_24.tile_gap.x);
        float _e39 = c_30.x;
        float _e41 = c_30.x;
        c_30.x = (_e39 - (period * floor((((_e41 - v_24.aux0_.x) + (v_24.tile_gap.x * 0.5)) / period))));
        uint _e54 = flags_8;
        flags_8 = (_e54 & 4294967293u);
    }
    if (v_24.tile_gap.y > 0.0) {
        float period_1 = (tile_size.y + v_24.tile_gap.y);
        float _e66 = c_30.y;
        float _e68 = c_30.y;
        c_30.y = (_e66 - (period_1 * floor((((_e68 - v_24.aux0_.y) + (v_24.tile_gap.y * 0.5)) / period_1))));
        uint _e81 = flags_8;
        flags_8 = (_e81 & 4294967291u);
    }
    float2 _e84 = c_30;
    float2 u_12 = ((_e84 - v_24.aux0_.xy) * v_24.aux0_.zw);
    uint _e91 = flags_8;
    if ((_e91 & IMAGE_NEAREST) != 0u) {
        uint _e96 = flags_8;
        const float4 _e101 = image_texel(base_12, size_13, _e96, naga_f2i32(floor(u_12)), v_24.tail.z);
        return _e101;
    }
    q_2 = (u_12 - (0.5).xx);
    uint _e106 = flags_8;
    if ((_e106 & IMAGE_PIXELATED) != 0u) {
        uint _e112 = flags_8;
        const float _e117 = pixelated(u_12.x, ((_e112 >> 16u) & 255u));
        uint _e119 = flags_8;
        const float _e122 = pixelated(u_12.y, (_e119 >> 24u));
        q_2 = float2(_e117, _e122);
    }
    if (v_24.tail.z != 0u) {
        uint _e130 = flags_8;
        local_181 = ((_e130 & 30726u) == 0u);
    } else {
        local_181 = false;
    }
    bool _e136 = local_181;
    if (_e136) {
        float2 _e138 = q_2;
        const float4 _e152 = ruin_picture((float2(base_12) + clamp((_e138 + (0.5).xx), (0.5).xx, (float2(size_13) - (0.5).xx))), v_24.tail.z);
        return _e152;
    }
    float2 _e153 = q_2;
    float2 i_36 = floor(_e153);
    float2 _e155 = q_2;
    float2 f_17 = (_e155 - i_36);
    int2 k_29 = naga_f2i32(i_36);
    uint _e158 = flags_8;
    const float4 _e161 = image_texel(base_12, size_13, _e158, k_29, v_24.tail.z);
    uint _e162 = flags_8;
    const float4 _e169 = image_texel(base_12, size_13, _e162, asint(asuint(k_29) + asuint(int2(int(1), int(0)))), v_24.tail.z);
    float4 top_1 = lerp(_e161, _e169, f_17.x);
    uint _e172 = flags_8;
    const float4 _e179 = image_texel(base_12, size_13, _e172, asint(asuint(k_29) + asuint(int2(int(0), int(1)))), v_24.tail.z);
    uint _e180 = flags_8;
    const float4 _e187 = image_texel(base_12, size_13, _e180, asint(asuint(k_29) + asuint(int2(int(1), int(1)))), v_24.tail.z);
    float4 bottom_1 = lerp(_e179, _e187, f_17.x);
    return lerp(top_1, bottom_1, f_17.y);
}

float4 world_glyph_level(float2 u_2, uint2 size_3, uint k_20, uint source_6)
{
    float2 corner_4 = (0.0).xx;

    float2 small = float2((size_3 >> (k_20).xx));
    if (k_20 > 0u) {
        corner_4 = float2(float(size_3.x), float((size_3.y - (size_3.y >> (k_20 - 1u)))));
    }
    float2 _e22 = corner_4;
    const float4 _e35 = ruin_picture((_e22 + clamp((u_2 / (float((1u << k_20))).xx), (0.5).xx, (small - (0.5).xx))), source_6);
    return _e35;
}

float4 world_glyph(Varyings v_25, float2 lc_3)
{
    float2 way = (float2)0;
    float4 sum_1 = (0.0).xxxx;
    float i_24 = 0.0;
    float4 c_31 = (float4)0;

    uint2 size_14 = uint2((v_25.aux1_.y & 65535u), (v_25.aux1_.y >> 16u));
    float2 u_13 = ((lc_3 - v_25.aux0_.xy) * v_25.aux0_.zw);
    const Xform _e19 = ruin_xform(v_25.head.w);
    float2 _e21 = pixel_center;
    const PixelFrame _e22 = frame(_e19, _e21);
    float4 j_8 = _e22.j;
    float2 a_33 = (j_8.xy * v_25.aux0_.zw);
    float2 b_35 = (j_8.zw * v_25.aux0_.zw);
    float p_44 = ((a_33.x * a_33.x) + (b_35.x * b_35.x));
    float q_20 = ((a_33.y * a_33.y) + (b_35.y * b_35.y));
    float r_21 = ((a_33.x * a_33.y) + (b_35.x * b_35.y));
    float lean = (0.5 * (p_44 - q_20));
    float apart = sqrt(((lean * lean) + (r_21 * r_21)));
    float wide = sqrt(max(((0.5 * (p_44 + q_20)) + apart), 1e-8));
    float thin = sqrt(max(((0.5 * (p_44 + q_20)) - apart), 1e-8));
    way = float2((lean + apart), r_21);
    if (lean < 0.0) {
        way = float2(r_21, (apart - lean));
    }
    float2 _e81 = way;
    float reach_6 = length(_e81);
    if (reach_6 > 1e-12) {
        float2 _e85 = way;
        way = (_e85 / (reach_6).xx);
    } else {
        way = float2(1.0, 0.0);
    }
    float points = clamp(ceil(((wide / max(thin, 1.0)) - 0.05)), 1.0, 8.0);
    float level_1 = clamp((log2(max(max(thin, (wide / points)), 1.0)) - 0.75), 0.0, 6.0);
    uint k_30 = naga_f2u32(level_1);
    float f_18 = (level_1 - float(k_30));
    uint2 loop_bound_20 = uint2(4294967295u, 4294967295u);
    bool loop_init_16 = true;
    while(true) {
        if (all(loop_bound_20 == uint2(0u, 0u))) { break; }
        loop_bound_20 -= uint2(loop_bound_20.y == 0u, 1u);
        if (!loop_init_16) {
            float _e148 = i_24;
            i_24 = (_e148 + 1.0);
        }
        loop_init_16 = false;
        float _e118 = i_24;
        if (_e118 < points) {
        } else {
            break;
        }
        {
            float2 _e120 = way;
            float _e121 = i_24;
            float2 at_11 = (u_13 + (_e120 * (wide * (((_e121 + 0.5) / points) - 0.5))));
            const float4 _e132 = world_glyph_level(at_11, size_14, k_30, v_25.tail.z);
            c_31 = _e132;
            if (f_18 > 0.0) {
                float4 _e136 = c_31;
                const float4 _e143 = world_glyph_level(at_11, size_14, min((k_30 + 1u), WORLD_GLYPH_LAST), v_25.tail.z);
                c_31 = lerp(_e136, _e143, f_18);
            }
            float4 _e145 = sum_1;
            float4 _e146 = c_31;
            sum_1 = (_e145 + _e146);
        }
    }
    float4 _e151 = sum_1;
    return (_e151 / (points).xxxx);
}

float4 sample_(uint start_1, uint count_1, float t_7)
{
    uint i_25 = 1u;

    if (count_1 == 0u) {
        return (0.0).xxxx;
    }
    const Stop _e7 = ruin_stop(start_1);
    if (t_7 <= _e7.offset) {
        const float4 _e11 = premul(_e7.color);
        return _e11;
    }
    uint2 loop_bound_21 = uint2(4294967295u, 4294967295u);
    bool loop_init_17 = true;
    while(true) {
        if (all(loop_bound_21 == uint2(0u, 0u))) { break; }
        loop_bound_21 -= uint2(loop_bound_21.y == 0u, 1u);
        if (!loop_init_17) {
            uint _e42 = i_25;
            i_25 = (_e42 + 1u);
        }
        loop_init_17 = false;
        uint _e14 = i_25;
        if (_e14 < count_1) {
        } else {
            break;
        }
        {
            uint _e16 = i_25;
            const Stop _e20 = ruin_stop(((start_1 + _e16) - 1u));
            uint _e21 = i_25;
            const Stop _e23 = ruin_stop((start_1 + _e21));
            if (t_7 <= _e23.offset) {
                float span_2 = (_e23.offset - _e20.offset);
                float f_19 = ((span_2 > 0.0) ? ((t_7 - _e20.offset) / span_2) : 1.0);
                const float4 _e37 = premul(_e20.color);
                const float4 _e39 = premul(_e23.color);
                return lerp(_e37, _e39, f_19);
            }
        }
    }
    const Stop _e47 = ruin_stop(((start_1 + count_1) - 1u));
    const float4 _e49 = premul(_e47.color);
    return _e49;
}

float4 path_paint(Varyings v_26, float2 c_32)
{
    float t_8 = (float)0;
    bool local_182 = (bool)0;

    float4 m_16 = v_26.radii;
    float2 q_21 = float2((((m_16.x * c_32.x) + (m_16.z * c_32.y)) + v_26.aux0_.z), (((m_16.y * c_32.x) + (m_16.w * c_32.y)) + v_26.aux0_.w));
    t_8 = q_21.x;
    if (v_26.aux1_.z != 0u) {
        float2 f_20 = asfloat(v_26.aux1_.xy);
        float2 d_21 = (q_21 - f_20);
        float a_34 = dot(d_21, d_21);
        float b_36 = dot(f_20, d_21);
        float cc = (dot(f_20, f_20) - 1.0);
        float s_25 = ((-(b_36) + sqrt(max(((b_36 * b_36) - (a_34 * cc)), 0.0))) / a_34);
        if (a_34 > 0.0) {
            local_182 = (s_25 > 0.0);
        } else {
            local_182 = false;
        }
        bool _e57 = local_182;
        t_8 = (_e57 ? (1.0 / s_25) : 0.0);
    }
    switch(v_26.aux1_.w) {
        case 1u: {
            float _e62 = t_8;
            float _e63 = t_8;
            float r_22 = (_e62 - (2.0 * floor((_e63 / 2.0))));
            t_8 = ((r_22 > 1.0) ? (2.0 - r_22) : r_22);
            break;
        }
        case 2u: {
            float _e75 = t_8;
            float _e76 = t_8;
            t_8 = (_e75 - floor(_e76));
            break;
        }
        default: {
            break;
        }
    }
    float _e83 = t_8;
    const float4 _e84 = sample_(v_26.tail.y, v_26.tail.w, _e83);
    return _e84;
}

float2 tiled(uint4 aux1_, float param, float2 gap, float2 lc_4)
{
    if ((aux1_.x & TILED) == 0u) {
        return lc_4;
    }
    float2 o_2 = asfloat(aux1_.yz);
    float2 s_26 = float2(asfloat(aux1_.w), param);
    float2 d_22 = (lc_4 - o_2);
    float2 period_2 = (s_26 + gap);
    float2 w_11 = ((o_2 + d_22) - (period_2 * floor(((d_22 + (gap * 0.5)) / period_2))));
    return float2((((aux1_.x & TILE_X) != 0u) ? w_11.x : lc_4.x), (((aux1_.x & TILE_Y) != 0u) ? w_11.y : lc_4.y));
}

float tile_cut(uint4 aux1_1, float param_1, float4 rect_10, uint x_22, float2 p_31)
{
    bool local_183 = (bool)0;
    bool local_184 = (bool)0;
    bool local_185 = (bool)0;
    bool local_186 = (bool)0;
    bool local_187 = (bool)0;
    bool local_188 = (bool)0;
    bool local_189 = (bool)0;

    if ((aux1_1.x & TILED) == 0u) {
        return 1.0;
    }
    float2 o_3 = asfloat(aux1_1.yz);
    float2 e_17 = (o_3 + float2(asfloat(aux1_1.w), param_1));
    float2 lo_17 = rect_10.xy;
    float2 hi_17 = (rect_10.xy + rect_10.zw);
    bool free_x = ((aux1_1.x & TILE_X) == 0u);
    bool free_y = ((aux1_1.x & TILE_Y) == 0u);
    if (free_x) {
        local_183 = (o_3.x > (lo_17.x + 0.001));
    } else {
        local_183 = false;
    }
    bool cut_x0_ = local_183;
    if (free_y) {
        local_184 = (o_3.y > (lo_17.y + 0.001));
    } else {
        local_184 = false;
    }
    bool cut_y0_ = local_184;
    if (free_x) {
        local_185 = (e_17.x < (hi_17.x - 0.001));
    } else {
        local_185 = false;
    }
    bool cut_x1_ = local_185;
    if (free_y) {
        local_186 = (e_17.y < (hi_17.y - 0.001));
    } else {
        local_186 = false;
    }
    bool cut_y1_ = local_186;
    if (!(cut_x0_)) {
        local_187 = cut_y0_;
    } else {
        local_187 = true;
    }
    bool _e71 = local_187;
    if (!(_e71)) {
        local_188 = cut_x1_;
    } else {
        local_188 = true;
    }
    bool _e76 = local_188;
    if (!(_e76)) {
        local_189 = cut_y1_;
    } else {
        local_189 = true;
    }
    bool _e81 = local_189;
    if (!(_e81)) {
        return 1.0;
    }
    float2 a_35 = float2((cut_x0_ ? o_3.x : (lo_17.x - 2.0)), (cut_y0_ ? o_3.y : (lo_17.y - 2.0)));
    float2 b_37 = float2((cut_x1_ ? e_17.x : (hi_17.x + 2.0)), (cut_y1_ ? e_17.y : (hi_17.y + 2.0)));
    const float _e113 = coverage_x(float4(a_35, max((b_37 - a_35), (0.0).xx)), (0.0).xxxx, x_22, p_31);
    return _e113;
}

float gap_integral(float at_6, float size_4, float gap_1)
{
    float period_3 = (size_4 + gap_1);
    float n_18 = floor((at_6 / period_3));
    return ((n_18 * gap_1) + clamp(((at_6 - (n_18 * period_3)) - size_4), 0.0, gap_1));
}

float gap_axis(float origin, float size_5, float gap_2, float lo_5, float hi_5, float p_32, float footprint)
{
    if (gap_2 <= 0.0) {
        return 1.0;
    }
    float a_36 = max((p_32 - (footprint * 0.5)), lo_5);
    float b_38 = min((p_32 + (footprint * 0.5)), hi_5);
    float len_5 = (b_38 - a_36);
    if (len_5 <= 0.0) {
        return 1.0;
    }
    float period_4 = (size_5 + gap_2);
    float d_23 = (a_36 - origin);
    float start_11 = (d_23 - (period_4 * floor((d_23 / period_4))));
    float full = floor((len_5 / period_4));
    float tail_12 = (len_5 - (full * period_4));
    const float _e34 = gap_integral((start_11 + tail_12), size_5, gap_2);
    const float _e36 = gap_integral(start_11, size_5, gap_2);
    float empty = (((full * gap_2) + _e34) - _e36);
    return clamp((1.0 - (empty / len_5)), 0.0, 1.0);
}

float tile_gaps(float2 origin_1, float2 size_6, float2 gap_3, float4 rect_11, uint x_23, float2 lc_5)
{
    bool local_190 = (bool)0;

    if (gap_3.x <= 0.0) {
        local_190 = (gap_3.y <= 0.0);
    } else {
        local_190 = false;
    }
    bool _e15 = local_190;
    if (_e15) {
        return 1.0;
    }
    const float4 _e17 = pixel_axes(x_23);
    float2 footprint_2 = (abs(_e17.xy) + abs(_e17.zw));
    const float _e32 = gap_axis(origin_1.x, size_6.x, gap_3.x, rect_11.x, (rect_11.x + rect_11.z), lc_5.x, footprint_2.x);
    const float _e42 = gap_axis(origin_1.y, size_6.y, gap_3.y, rect_11.y, (rect_11.y + rect_11.w), lc_5.y, footprint_2.y);
    return (_e32 * _e42);
}

TileSamples ConstructTileSamples(float3 arg0, float3 arg1) {
    TileSamples ret = (TileSamples)0;
    ret.points = arg0;
    ret.weights = arg1;
    return ret;
}

TileSamples tile_samples(float origin_2, float size_7, float gap_4, float lo_6, float hi_6, float p_33, float footprint_1, float placed)
{
    if (gap_4 <= 0.0) {
        const TileSamples tilesamples = ConstructTileSamples(float3(placed, 0.0, 0.0), float3(1.0, 0.0, 0.0));
        return tilesamples;
    }
    float a_37 = max((p_33 - (footprint_1 * 0.5)), lo_6);
    float b_39 = min((p_33 + (footprint_1 * 0.5)), hi_6);
    float len_6 = max((b_39 - a_37), 0.0);
    float period_5 = (size_7 + gap_4);
    float d_24 = (a_37 - origin_2);
    float start_12 = (d_24 - (period_5 * floor((d_24 / period_5))));
    float full_1 = floor((len_6 / period_5));
    float end_4 = ((start_12 + len_6) - (full_1 * period_5));
    float first_3 = max((min(end_4, size_7) - start_12), 0.0);
    float second = clamp((end_4 - period_5), 0.0, size_7);
    float3 weights = float3((full_1 * size_7), first_3, second);
    float sum_5 = ((weights.x + weights.y) + weights.z);
    float3 points_1 = ((origin_2).xxx + float3((size_7 * 0.5), (start_12 + (first_3 * 0.5)), (second * 0.5)));
    if (sum_5 <= 0.0) {
        const TileSamples tilesamples_1 = ConstructTileSamples(points_1, (0.0).xxx);
        return tilesamples_1;
    }
    const TileSamples tilesamples_2 = ConstructTileSamples(points_1, (weights / (sum_5).xxx));
    return tilesamples_2;
}

float gradient_t(Varyings v_27, uint kind_4, float2 q_3)
{
    float t_9 = 0.0;

    if (kind_4 == LINEAR) {
        float2 d_25 = (v_27.aux0_.zw - v_27.aux0_.xy);
        float len2_2 = dot(d_25, d_25);
        t_9 = ((len2_2 > 0.0) ? (dot((q_3 - v_27.aux0_.xy), d_25) / len2_2) : 0.0);
    } else {
        if (kind_4 == RADIAL) {
            t_9 = length(((q_3 - v_27.aux0_.xy) / v_27.aux0_.zw));
        } else {
            float a_38 = atan2(((q_3.x - v_27.aux0_.x) / v_27.aux0_.w), (v_27.aux0_.y - q_3.y));
            t_9 = ((a_38 - v_27.aux0_.z) / TAU);
            float _e48 = t_9;
            float _e49 = t_9;
            t_9 = (_e48 - floor(_e49));
        }
    }
    float _e52 = t_9;
    return _e52;
}

float wrap(uint start_2, uint count_2, float t_10)
{
    if (count_2 == 0u) {
        return t_10;
    }
    const Stop _e5 = ruin_stop(start_2);
    float first_4 = _e5.offset;
    const Stop _e10 = ruin_stop(((start_2 + count_2) - 1u));
    float span_3 = (_e10.offset - first_4);
    if (span_3 <= 0.0) {
        return t_10;
    }
    float d_26 = (t_10 - first_4);
    return ((first_4 + d_26) - (span_3 * floor((d_26 / span_3))));
}

float wrapped_t(Varyings v_28, uint kind_5, float2 q_4)
{
    const float _e3 = gradient_t(v_28, kind_5, q_4);
    if ((v_28.aux1_.x & REPEATING) != 0u) {
        const float _e14 = wrap(v_28.tail.y, v_28.tail.w, _e3);
        return _e14;
    }
    return _e3;
}

float4 gradient_segment(Stop a_17, Stop b_29, float lo_7, float hi_7)
{
    bool local_191 = (bool)0;

    float left_2 = max(lo_7, a_17.offset);
    float right_4 = min(hi_7, b_29.offset);
    if (!((right_4 <= left_2))) {
        local_191 = (b_29.offset <= a_17.offset);
    } else {
        local_191 = true;
    }
    bool _e16 = local_191;
    if (_e16) {
        return (0.0).xxxx;
    }
    float mid_2 = ((((left_2 - a_17.offset) + (right_4 - a_17.offset)) * 0.5) / (b_29.offset - a_17.offset));
    const float4 _e31 = premul(a_17.color);
    const float4 _e33 = premul(b_29.color);
    return (lerp(_e31, _e33, mid_2) * (right_4 - left_2));
}

float4 repeated_filtered(uint start_3, uint count_3, float t_11, float width)
{
    bool local_192 = (bool)0;
    float4 color = (0.0).xxxx;
    uint i_26 = 1u;
    bool local_193 = (bool)0;
    bool local_194 = (bool)0;
    bool local_195 = (bool)0;
    bool local_196 = (bool)0;
    bool local_197 = (bool)0;

    if (count_3 == 0u) {
        return (0.0).xxxx;
    }
    const Stop _e8 = ruin_stop(start_3);
    float first_5 = _e8.offset;
    const Stop _e13 = ruin_stop(((start_3 + count_3) - 1u));
    float last_1 = _e13.offset;
    float span_4 = (last_1 - first_5);
    if (!((span_4 <= 0.0))) {
        local_192 = (width <= 0.0);
    } else {
        local_192 = true;
    }
    bool _e24 = local_192;
    if (_e24) {
        const float4 _e25 = sample_(start_3, count_3, t_11);
        return _e25;
    }
    float full_2 = floor((width / span_4));
    float rest_1 = max((width - (full_2 * span_4)), 0.0);
    float phase = (((t_11 - (width * 0.5)) - first_5) / span_4);
    float lo_18 = (first_5 + ((phase - floor(phase)) * span_4));
    float hi_18 = (lo_18 + rest_1);
    float end_5 = (first_5 + max((hi_18 - last_1), 0.0));
    uint2 loop_bound_22 = uint2(4294967295u, 4294967295u);
    bool loop_init_18 = true;
    while(true) {
        if (all(loop_bound_22 == uint2(0u, 0u))) { break; }
        loop_bound_22 -= uint2(loop_bound_22.y == 0u, 1u);
        if (!loop_init_18) {
            uint _e122 = i_26;
            i_26 = (_e122 + 1u);
        }
        loop_init_18 = false;
        uint _e51 = i_26;
        if (_e51 < count_3) {
        } else {
            break;
        }
        {
            uint _e53 = i_26;
            const Stop _e57 = ruin_stop(((start_3 + _e53) - 1u));
            uint _e58 = i_26;
            const Stop _e60 = ruin_stop((start_3 + _e58));
            if (full_2 == 0.0) {
                local_193 = (lo_18 >= _e57.offset);
            } else {
                local_193 = false;
            }
            bool _e68 = local_193;
            if (_e68) {
                local_194 = (hi_18 <= _e60.offset);
            } else {
                local_194 = false;
            }
            bool _e74 = local_194;
            if (_e74) {
                local_195 = (_e60.offset > _e57.offset);
            } else {
                local_195 = false;
            }
            bool _e81 = local_195;
            if (_e81) {
                float mid_3 = (((lo_18 - _e57.offset) + (rest_1 * 0.5)) / (_e60.offset - _e57.offset));
                const float4 _e92 = premul(_e57.color);
                const float4 _e94 = premul(_e60.color);
                return lerp(_e92, _e94, mid_3);
            }
            float4 _e96 = color;
            const float4 _e98 = gradient_segment(_e57, _e60, lo_18, min(hi_18, last_1));
            const float4 _e99 = gradient_segment(_e57, _e60, first_5, end_5);
            color = (_e96 + (_e98 + _e99));
            if (full_2 > 0.0) {
                float4 _e104 = color;
                const float4 _e105 = gradient_segment(_e57, _e60, first_5, last_1);
                color = (_e104 + (full_2 * _e105));
            }
            if (full_2 == 0.0) {
                local_196 = (end_5 == first_5);
            } else {
                local_196 = false;
            }
            bool _e114 = local_196;
            if (_e114) {
                local_197 = (_e60.offset >= hi_18);
            } else {
                local_197 = false;
            }
            bool _e120 = local_197;
            if (_e120) {
                break;
            }
        }
    }
    float4 _e124 = color;
    return clamp((_e124 / (width).xxxx), (0.0).xxxx, (1.0).xxxx);
}

float4 strip_color(uint start_4, uint count_4, float t_12)
{
    float k_21 = (float)0;
    float f_8 = 0.0;

    uint h_10 = (start_4 + count_4);
    const Stop _e6 = ruin_stop((h_10 + 1u));
    float scale_2 = asfloat(_e6.color);
    if (scale_2 == 0.0) {
        const float4 _e11 = sample_(start_4, count_4, t_12);
        return _e11;
    }
    const Stop _e14 = ruin_stop((h_10 + 2u));
    float n_19 = _e14.offset;
    float u_14 = ((t_12 - _e6.offset) * scale_2);
    k_21 = (n_19 + 1.0);
    if (u_14 < n_19) {
        float i_37 = max(floor(u_14), -1.0);
        k_21 = (i_37 + 1.0);
        f_8 = ((i_37 >= 0.0) ? (u_14 - i_37) : 0.0);
    }
    float _e38 = k_21;
    uint at_12 = ((h_10 + 3u) + (2u * naga_f2u32(_e38)));
    const Stop _e42 = ruin_stop(at_12);
    const Stop _e45 = ruin_stop((at_12 + 1u));
    const Stop _e48 = ruin_stop((at_12 + 2u));
    const Stop _e51 = ruin_stop((at_12 + 3u));
    if (_e42.offset != 0.0) {
        const float4 _e55 = sample_(start_4, count_4, t_12);
        return _e55;
    }
    uint _e56 = _e42.color;
    uint _e58 = _e45.color;
    float4 ca = float4((float2(_e56 & 0xFFFF, _e56 >> 16) / 65535.0), (float2(_e58 & 0xFFFF, _e58 >> 16) / 65535.0));
    uint _e61 = _e48.color;
    uint _e63 = _e51.color;
    float4 cb_4 = float4((float2(_e61 & 0xFFFF, _e61 >> 16) / 65535.0), (float2(_e63 & 0xFFFF, _e63 >> 16) / 65535.0));
    float _e66 = f_8;
    return lerp(ca, cb_4, _e66);
}

float4 ramp(uint start_5, uint count_5, bool has, float t_13)
{
    bool local_198 = (bool)0;

    if (!(has)) {
        const float4 _e5 = sample_(start_5, count_5, t_13);
        return _e5;
    }
    const Stop _e7 = ruin_stop((start_5 + count_5));
    if (!((t_13 < _e7.offset))) {
        local_198 = (t_13 > asfloat(_e7.color));
    } else {
        local_198 = true;
    }
    bool _e17 = local_198;
    if (_e17) {
        return (0.0).xxxx;
    }
    const float4 _e20 = strip_color(start_5, count_5, t_13);
    return _e20;
}

float4 gradient_color(Varyings v_29, uint kind_6, float2 q_5, float width_1)
{
    bool local_199 = (bool)0;

    if (kind_6 == LINEAR) {
        local_199 = (width_1 > 0.0);
    } else {
        local_199 = false;
    }
    bool _e11 = local_199;
    if (_e11) {
        const float _e16 = gradient_t(v_29, kind_6, q_5);
        const float4 _e17 = repeated_filtered(v_29.tail.y, v_29.tail.w, _e16, width_1);
        return _e17;
    }
    const float _e28 = wrapped_t(v_29, kind_6, q_5);
    const float4 _e29 = ramp(v_29.tail.y, v_29.tail.w, ((v_29.aux1_.x & GRADIENT_RAMP) != 0u), _e28);
    return _e29;
}

float pick3_(float3 v_30, uint i_27)
{
    return ((i_27 == 2u) ? v_30.z : ((i_27 == 1u) ? v_30.y : v_30.x));
}

float3 put3_(float3 v_31, uint i_28, float x_24)
{
    return float3(((i_28 == 0u) ? x_24 : v_31.x), ((i_28 == 1u) ? x_24 : v_31.y), ((i_28 == 2u) ? x_24 : v_31.z));
}

float4 sample_at(uint start_6, uint count_6, float t_14, uint at_7)
{
    const Stop _e4 = ruin_stop(start_6);
    if (t_14 <= _e4.offset) {
        const float4 _e8 = premul(_e4.color);
        return _e8;
    }
    if (at_7 >= count_6) {
        const Stop _e13 = ruin_stop(((start_6 + count_6) - 1u));
        const float4 _e15 = premul(_e13.color);
        return _e15;
    }
    const Stop _e19 = ruin_stop(((start_6 + at_7) - 1u));
    const Stop _e21 = ruin_stop((start_6 + at_7));
    float span_5 = (_e21.offset - _e19.offset);
    float f_21 = ((span_5 > 0.0) ? ((t_14 - _e19.offset) / span_5) : 1.0);
    const float4 _e33 = premul(_e19.color);
    const float4 _e35 = premul(_e21.color);
    return lerp(_e33, _e35, f_21);
}

float4 gradient_filtered(Varyings v_32, uint kind_7, float param_2, uint x_25, float2 lc_6)
{
    bool local_200 = (bool)0;
    float width_2 = 0.0;
    bool local_201 = (bool)0;
    float3 t0_2 = (0.0).xxx;
    float3 t1_ = (0.0).xxx;
    float3 t2_ = (0.0).xxx;
    uint n_8 = 0u;
    float3 at0_ = (1.0).xxx;
    float3 at1_ = (1.0).xxx;
    float3 at2_ = (1.0).xxx;
    uint k_22 = 1u;
    float4 color_1 = (0.0).xxxx;
    uint n_9 = 0u;

    const float2 _e7 = tiled(v_32.aux1_, param_2, v_32.tile_gap, lc_6);
    if (v_32.tile_gap.x <= 0.0) {
        local_200 = (v_32.tile_gap.y <= 0.0);
    } else {
        local_200 = false;
    }
    bool _e19 = local_200;
    if (_e19) {
        if (kind_7 == LINEAR) {
            local_201 = ((v_32.aux1_.x & REPEATING) != 0u);
        } else {
            local_201 = false;
        }
        bool _e33 = local_201;
        if (_e33) {
            float2 d_27 = (v_32.aux0_.zw - v_32.aux0_.xy);
            float len2_3 = dot(d_27, d_27);
            const float4 _e40 = pixel_axes(x_25);
            if (len2_3 > 0.0) {
                width_2 = ((abs(dot(d_27, _e40.xy)) + abs(dot(d_27, _e40.zw))) / len2_3);
            }
        }
        float _e51 = width_2;
        const float4 _e52 = gradient_color(v_32, kind_7, _e7, _e51);
        return _e52;
    }
    const float4 _e53 = pixel_axes(x_25);
    float2 footprint_3 = (abs(_e53.xy) + abs(_e53.zw));
    float2 origin_4 = asfloat(v_32.aux1_.yz);
    float2 size_15 = float2(asfloat(v_32.aux1_.w), param_2);
    const TileSamples _e80 = tile_samples(origin_4.x, size_15.x, v_32.tile_gap.x, v_32.rect.x, (v_32.rect.x + v_32.rect.z), lc_6.x, footprint_3.x, _e7.x);
    const TileSamples _e95 = tile_samples(origin_4.y, size_15.y, v_32.tile_gap.y, v_32.rect.y, (v_32.rect.y + v_32.rect.w), lc_6.y, footprint_3.y, _e7.y);
    if (v_32.tail.w == 0u) {
        return (0.0).xxxx;
    }
    uint2 loop_bound_23 = uint2(4294967295u, 4294967295u);
    bool loop_init_19 = true;
    while(true) {
        if (all(loop_bound_23 == uint2(0u, 0u))) { break; }
        loop_bound_23 -= uint2(loop_bound_23.y == 0u, 1u);
        if (!loop_init_19) {
            uint _e140 = n_8;
            n_8 = (_e140 + 1u);
        }
        loop_init_19 = false;
        uint _e113 = n_8;
        if (_e113 < 9u) {
        } else {
            break;
        }
        {
            uint _e116 = n_8;
            uint i_38 = naga_div(_e116, 3u);
            uint _e119 = n_8;
            uint j_9 = (_e119 - (i_38 * 3u));
            const float _e124 = pick3_(_e80.points, i_38);
            const float _e126 = pick3_(_e95.points, j_9);
            const float _e128 = wrapped_t(v_32, kind_7, float2(_e124, _e126));
            if (i_38 == 0u) {
                float3 _e131 = t0_2;
                const float3 _e132 = put3_(_e131, j_9, _e128);
                t0_2 = _e132;
            } else {
                if (i_38 == 1u) {
                    float3 _e135 = t1_;
                    const float3 _e136 = put3_(_e135, j_9, _e128);
                    t1_ = _e136;
                } else {
                    float3 _e137 = t2_;
                    const float3 _e138 = put3_(_e137, j_9, _e128);
                    t2_ = _e138;
                }
            }
        }
    }
    uint2 loop_bound_24 = uint2(4294967295u, 4294967295u);
    bool loop_init_20 = true;
    while(true) {
        if (all(loop_bound_24 == uint2(0u, 0u))) { break; }
        loop_bound_24 -= uint2(loop_bound_24.y == 0u, 1u);
        if (!loop_init_20) {
            uint _e189 = k_22;
            k_22 = (_e189 + 1u);
        }
        loop_init_20 = false;
        uint _e153 = k_22;
        if (_e153 < v_32.tail.w) {
        } else {
            break;
        }
        {
            uint _e159 = k_22;
            const Stop _e161 = ruin_stop((v_32.tail.y + _e159));
            float3 o_4 = (_e161.offset).xxx;
            float3 _e164 = at0_;
            float3 _e165 = t0_2;
            at0_ = (_e164 + ((1.0).xxx - float3((_e165 <= o_4))));
            float3 _e172 = at1_;
            float3 _e173 = t1_;
            at1_ = (_e172 + ((1.0).xxx - float3((_e173 <= o_4))));
            float3 _e180 = at2_;
            float3 _e181 = t2_;
            at2_ = (_e180 + ((1.0).xxx - float3((_e181 <= o_4))));
        }
    }
    uint2 loop_bound_25 = uint2(4294967295u, 4294967295u);
    bool loop_init_21 = true;
    while(true) {
        if (all(loop_bound_25 == uint2(0u, 0u))) { break; }
        loop_bound_25 -= uint2(loop_bound_25.y == 0u, 1u);
        if (!loop_init_21) {
            uint _e243 = n_9;
            n_9 = (_e243 + 1u);
        }
        loop_init_21 = false;
        uint _e196 = n_9;
        if (_e196 < 9u) {
        } else {
            break;
        }
        {
            uint _e199 = n_9;
            uint i_39 = naga_div(_e199, 3u);
            uint _e202 = n_9;
            uint j_10 = (_e202 - (i_39 * 3u));
            const float _e207 = pick3_(_e80.weights, i_39);
            const float _e209 = pick3_(_e95.weights, j_10);
            float weight_1 = (_e207 * _e209);
            if (weight_1 > 0.0) {
                float3 _e213 = t0_2;
                float3 _e214 = t1_;
                float3 _e218 = t2_;
                const float _e222 = pick3_(((i_39 == 2u) ? _e218 : ((i_39 == 1u) ? _e214 : _e213)), j_10);
                float3 _e223 = at0_;
                float3 _e224 = at1_;
                float3 _e228 = at2_;
                const float _e232 = pick3_(((i_39 == 2u) ? _e228 : ((i_39 == 1u) ? _e224 : _e223)), j_10);
                float4 _e233 = color_1;
                const float4 _e239 = sample_at(v_32.tail.y, v_32.tail.w, _e222, naga_f2u32(_e232));
                color_1 = (_e233 + (_e239 * weight_1));
            }
        }
    }
    float4 _e245 = color_1;
    return _e245;
}

float dot_coverage(float along, float across, float w_1, float len_1, float scale)
{
    float center_ = (float)0;

    float r_23 = (0.5 * w_1);
    float steps = max(floor((((len_1 - w_1) / (2.0 * w_1)) + 0.5)), 0.0);
    center_ = (0.5 * len_1);
    if (steps > 0.0) {
        float step_2 = ((len_1 - w_1) / steps);
        center_ = (r_23 + (clamp(floor((((along - r_23) / step_2) + 0.5)), 0.0, steps) * step_2));
    }
    float _e32 = center_;
    float dx_2 = (along - _e32);
    float dy_2 = (across - r_23);
    return clamp((((r_23 - sqrt(((dx_2 * dx_2) + (dy_2 * dy_2)))) * scale) + 0.5), 0.0, 1.0);
}

float4 blur_texel(Varyings v_33, float2 q_6)
{
    bool local_202 = (bool)0;
    bool local_203 = (bool)0;
    bool local_204 = (bool)0;

    if (q_6.x >= 0.0) {
        local_202 = (q_6.y >= 0.0);
    } else {
        local_202 = false;
    }
    bool _e11 = local_202;
    if (_e11) {
        local_203 = (q_6.x < v_33.aux0_.z);
    } else {
        local_203 = false;
    }
    bool _e19 = local_203;
    if (_e19) {
        local_204 = (q_6.y < v_33.aux0_.w);
    } else {
        local_204 = false;
    }
    bool _e27 = local_204;
    if (_e27) {
        const float4 _e34 = ruin_layer(naga_f2i32((q_6 + v_33.radii.xy)), v_33.tail.z);
        return _e34;
    }
    return (0.0).xxxx;
}

float4 grown_texel(Varyings v_34, float2 p_34, float f_9)
{
    float2 u_15 = (((p_34 + (0.5).xx) / (f_9).xx) - (0.5).xx);
    float2 k_31 = floor(u_15);
    float2 t_25 = (u_15 - k_31);
    float2 q_22 = (k_31 - v_34.aux0_.xy);
    const float4 _e16 = blur_texel(v_34, q_22);
    const float4 _e21 = blur_texel(v_34, (q_22 + float2(1.0, 0.0)));
    float4 top_2 = lerp(_e16, _e21, t_25.x);
    const float4 _e28 = blur_texel(v_34, (q_22 + float2(0.0, 1.0)));
    const float4 _e33 = blur_texel(v_34, (q_22 + float2(1.0, 1.0)));
    float4 bottom_2 = lerp(_e28, _e33, t_25.x);
    return lerp(top_2, bottom_2, t_25.y);
}

int naga_f2i32(float value) {
    return int(clamp(value, -2147483600.0, 2147483500.0));
}

float4 blur_resample(Varyings v_35, float2 p_35, float f_10)
{
    float4 sum_2 = (0.0).xxxx;
    int i_29 = int(0);

    if ((v_35.tail.w & BLUR_SHRINK) != 0u) {
        int n_20 = asint(asuint(int(2)) * asuint(naga_f2i32(f_10)));
        float2 step_3 = (((v_35.tail.w & BLUR_DOWN) != 0u) ? float2(0.0, 1.0) : float2(1.0, 0.0));
        float2 first_6 = (lerp(p_35, (((p_35 + (0.5).xx) * f_10) - (f_10).xx), step_3) - v_35.aux0_.xy);
        uint2 loop_bound_26 = uint2(4294967295u, 4294967295u);
        bool loop_init_22 = true;
        while(true) {
            if (all(loop_bound_26 == uint2(0u, 0u))) { break; }
            loop_bound_26 -= uint2(loop_bound_26.y == 0u, 1u);
            if (!loop_init_22) {
                int _e58 = i_29;
                i_29 = asint(asuint(_e58) + asuint(int(1)));
            }
            loop_init_22 = false;
            int _e40 = i_29;
            if (_e40 < n_20) {
            } else {
                break;
            }
            {
                float4 _e42 = sum_2;
                int _e43 = i_29;
                int _e50 = i_29;
                const float4 _e54 = blur_texel(v_35, (first_6 + (step_3 * float(_e50))));
                sum_2 = (_e42 + ((f_10 - abs(((float(_e43) + 0.5) - f_10))) * _e54));
            }
        }
        float4 _e60 = sum_2;
        return (_e60 / ((f_10 * f_10)).xxxx);
    }
    const float4 _e64 = grown_texel(v_35, p_35, f_10);
    return _e64;
}

float4 grown_layer(Varyings v_36, float2 p_36)
{
    const float4 _e12 = grown_texel(v_36, ((p_36 - v_36.rect.xy) + asfloat(v_36.aux1_.yz)), float(v_36.aux1_.x));
    return _e12;
}

bool ruin_filtered(Varyings v_37)
{
    bool local_205 = (bool)0;
    bool local_206 = (bool)0;

    if (!((v_37.head.y == BLUR))) {
        if (v_37.head.y == LAYER) {
            local_206 = ((v_37.tail.w & LAYER_GROW) != 0u);
        } else {
            local_206 = false;
        }
        bool _e21 = local_206;
        local_205 = _e21;
    } else {
        local_205 = true;
    }
    bool _e23 = local_205;
    return _e23;
}

float4 gaussian_pass(Varyings v_38, float2 p_37, float sigma_4)
{
    float4 sum_3 = (0.0).xxxx;
    float total = 0.0;
    int i_30 = (int)0;

    int reach_7 = min(naga_f2i32(ceil((3.0 * sigma_4))), MAX_BLUR_REACH);
    float2 step_4 = (((v_38.tail.w & BLUR_DOWN) != 0u) ? float2(0.0, 1.0) : float2(1.0, 0.0));
    i_30 = naga_neg(reach_7);
    uint2 loop_bound_27 = uint2(4294967295u, 4294967295u);
    bool loop_init_23 = true;
    while(true) {
        if (all(loop_bound_27 == uint2(0u, 0u))) { break; }
        loop_bound_27 -= uint2(loop_bound_27.y == 0u, 1u);
        if (!loop_init_23) {
            int _e54 = i_30;
            i_30 = asint(asuint(_e54) + asuint(int(1)));
        }
        loop_init_23 = false;
        int _e29 = i_30;
        if (_e29 <= reach_7) {
        } else {
            break;
        }
        {
            int _e31 = i_30;
            float x_32 = float(_e31);
            float w_12 = exp((-((x_32 * x_32)) / max(((2.0 * sigma_4) * sigma_4), 1e-12)));
            float _e42 = total;
            total = (_e42 + w_12);
            float4 _e44 = sum_3;
            const float4 _e50 = blur_texel(v_38, ((p_37 + (step_4 * x_32)) - v_38.aux0_.xy));
            sum_3 = (_e44 + (w_12 * _e50));
        }
    }
    float4 _e56 = sum_3;
    float _e57 = total;
    return (_e56 / (_e57).xxxx);
}

float4 filter_shade(Varyings v_39, bool paths_2)
{
    float4 src_1 = (0.0).xxxx;
    float cov_1 = 1.0;

    const Globals _e5 = ruin_globals();
    float2 p_45 = (floor(v_39.position.xy) + _e5.origin);
    pixel_center = (p_45 + (0.5).xx);
    float param_3 = asfloat(v_39.tail.x);
    if (v_39.head.y == BLUR) {
        if ((v_39.tail.w & 6u) != 0u) {
            const float4 _e30 = blur_resample(v_39, p_45, param_3);
            src_1 = _e30;
        } else {
            const float4 _e31 = gaussian_pass(v_39, p_45, param_3);
            src_1 = _e31;
        }
    } else {
        cov_1 = param_3;
        const float4 _e32 = grown_layer(v_39, p_45);
        const float4 _e33 = toned(v_39, _e32);
        src_1 = _e33;
    }
    float4 _e34 = src_1;
    float _e35 = cov_1;
    const float _e40 = clip_coverage(v_39.head.z, p_45, paths_2);
    return (_e34 * ((max(_e35, 0.0) * _e40) * v_39.alpha));
}

float4 ruin_filter_fragment(Varyings v_40)
{
    const float4 _e2 = filter_shade(v_40, false);
    return _e2;
}

float4 ruin_clipped_filter_fragment(Varyings v_41)
{
    const float4 _e2 = filter_shade(v_41, true);
    return _e2;
}

float4 path_shade(Varyings v_42, uint clips)
{
    bool local_207 = (bool)0;
    bool local_208 = (bool)0;
    bool local_209 = (bool)0;
    bool local_210 = (bool)0;
    float cov_2 = (float)0;
    float4 src_2 = (float4)0;

    const Globals _e5 = ruin_globals();
    float2 p_46 = (floor(v_42.position.xy) + _e5.origin);
    float2 center_2 = (p_46 + (0.5).xx);
    pixel_center = center_2;
    uint x_33 = v_42.head.w;
    if (x_33 != 0u) {
        const Xform _e16 = xform(x_33);
        if (_e16.t.z <= 0.0) {
            return (0.0).xxxx;
        }
        if (_e16.t.w == PROJECTIVE) {
            if (clips != NO_CLIPS) {
                const Clip _e31 = ruin_clip(v_42.head.z);
                float4 cb_5 = _e31.bounds;
                if (!(any(((p_46 + (1.0).xx) <= cb_5.xy)))) {
                    local_207 = any((p_46 >= cb_5.zw));
                } else {
                    local_207 = true;
                }
                bool _e46 = local_207;
                if (_e46) {
                    return (0.0).xxxx;
                }
            }
            if ((((_e16.im.x * center_2.x) + (_e16.im.y * center_2.y)) + _e16.im.z) <= 0.0) {
                return (0.0).xxxx;
            }
        }
    }
    const float2 _e65 = local(x_33, center_2);
    if (!((_e65.x < v_42.rect.x))) {
        local_208 = (_e65.y < v_42.rect.y);
    } else {
        local_208 = true;
    }
    bool _e78 = local_208;
    if (!(_e78)) {
        local_209 = (_e65.x >= (v_42.rect.x + v_42.rect.z));
    } else {
        local_209 = true;
    }
    bool _e90 = local_209;
    if (!(_e90)) {
        local_210 = (_e65.y >= (v_42.rect.y + v_42.rect.w));
    } else {
        local_210 = true;
    }
    bool _e102 = local_210;
    if (_e102) {
        return (0.0).xxxx;
    }
    const float4 _e108 = pixel_axes(x_33);
    const float _e109 = path_coverage(naga_f2u32(v_42.aux0_.x), _e65, _e108);
    cov_2 = max(_e109, 0.0);
    if (clips != NO_CLIPS) {
        float _e115 = cov_2;
        const float _e120 = clip_coverage(v_42.head.z, p_46, (clips == PATH_CLIPS));
        cov_2 = (_e115 * _e120);
    }
    const float4 _e124 = premul(v_42.head.x);
    src_2 = _e124;
    if (v_42.tail.w != 0u) {
        const float4 _e130 = path_paint(v_42, _e65);
        src_2 = _e130;
    }
    float4 _e131 = src_2;
    const float4 _e132 = ink(_e131);
    float _e133 = cov_2;
    return ((_e132 * _e133) * v_42.alpha);
}

float4 ruin_path_fragment(Varyings v_43)
{
    const float4 _e2 = path_shade(v_43, PATH_CLIPS);
    return _e2;
}

float field_coverage(Varyings v_44, float2 lc_7, float scale_1)
{
    int2 base_13 = int2(uint2((v_44.aux1_.x & 65535u), (v_44.aux1_.x >> 16u)));
    int2 size_16 = int2(uint2((v_44.aux1_.y & 65535u), (v_44.aux1_.y >> 16u)));
    float2 q_23 = (((lc_7 - v_44.rect.xy) * v_44.aux0_.z) - (0.5).xx);
    float2 i_40 = floor(q_23);
    float2 f_22 = (q_23 - i_40);
    int2 k_32 = naga_f2i32(i_40);
    const float4 _e38 = image_texel(base_13, size_16, 0u, k_32, v_44.tail.z);
    const float4 _e46 = image_texel(base_13, size_16, 0u, asint(asuint(k_32) + asuint(int2(int(1), int(0)))), v_44.tail.z);
    float4 top_3 = lerp(_e38, _e46, f_22.x);
    const float4 _e56 = image_texel(base_13, size_16, 0u, asint(asuint(k_32) + asuint(int2(int(0), int(1)))), v_44.tail.z);
    const float4 _e64 = image_texel(base_13, size_16, 0u, asint(asuint(k_32) + asuint(int2(int(1), int(1)))), v_44.tail.z);
    float4 bottom_3 = lerp(_e56, _e64, f_22.x);
    float4 s_27 = lerp(top_3, bottom_3, f_22.y);
    float d_28 = (max(min(s_27.x, s_27.y), min(max(s_27.x, s_27.y), s_27.z)) - 0.5);
    float steep = max(((FIELD_RANGE * scale_1) / v_44.aux0_.z), 1.0);
    float band_1 = v_44.aux0_.x;
    if (band_1 > 0.0) {
        float3 within = clamp(((float3((d_28 + band_1), (d_28 - band_1), (band_1 - 0.5)) * steep) + (0.5).xxx), (0.0).xxx, (1.0).xxx);
        return max(((within.x - within.y) - within.z), 0.0);
    }
    return clamp(((d_28 * steep) + 0.5), 0.0, 1.0);
}

float4 shade(Varyings v_45, uint clips_1, uint part)
{
    bool local_211 = (bool)0;
    float4 src_3 = (0.0).xxxx;
    float cov_3 = 0.0;
    bool local_212 = (bool)0;
    bool local_213 = (bool)0;
    bool local_214 = (bool)0;
    bool local_215 = (bool)0;
    bool local_216 = (bool)0;
    bool local_217 = (bool)0;
    float t_15 = 0.0;
    bool local_218 = (bool)0;
    bool local_219 = (bool)0;
    uint side_1 = 0u;
    uint i_31 = 1u;
    bool local_220 = (bool)0;
    bool local_221 = (bool)0;
    bool local_222 = (bool)0;
    float along_1 = (float)0;
    float across_1 = (float)0;
    float len_2 = (float)0;
    bool local_223 = (bool)0;
    bool local_224 = (bool)0;
    bool local_225 = (bool)0;
    float2 lo_8 = (0.0).xx;
    float2 hi_8 = (float2)0;
    bool mine = true;
    bool local_226 = (bool)0;
    bool local_227 = (bool)0;
    bool local_228 = (bool)0;
    bool local_229 = (bool)0;
    bool local_230 = (bool)0;
    bool local_231 = (bool)0;
    bool local_232 = (bool)0;
    bool local_233 = (bool)0;
    bool local_234 = (bool)0;
    bool local_235 = (bool)0;
    float4 s_12 = (float4)0;
    float m_7 = 0.0;
    bool local_236 = (bool)0;
    bool local_237 = (bool)0;
    bool local_238 = (bool)0;
    bool local_239 = (bool)0;
    float4 t_16 = (float4)0;
    bool local_240 = (bool)0;
    bool local_241 = (bool)0;
    bool local_242 = (bool)0;
    bool local_243 = (bool)0;
    bool local_244 = (bool)0;
    bool local_245 = (bool)0;

    const Globals _e6 = ruin_globals();
    float2 p_47 = (floor(v_45.position.xy) + _e6.origin);
    float2 center_3 = (p_47 + (0.5).xx);
    pixel_center = center_3;
    uint color_2 = v_45.head.x;
    uint kind_9 = v_45.head.y;
    float param_4 = asfloat(v_45.tail.x);
    uint x_34 = v_45.head.w;
    if (x_34 != 0u) {
        const Xform _e24 = xform(x_34);
        if (_e24.t.z <= 0.0) {
            return (0.0).xxxx;
        }
        if (_e24.t.w == PROJECTIVE) {
            if (clips_1 != NO_CLIPS) {
                const Clip _e39 = ruin_clip(v_45.head.z);
                float4 cb_6 = _e39.bounds;
                if (!(any(((p_47 + (1.0).xx) <= cb_6.xy)))) {
                    local_211 = any((p_47 >= cb_6.zw));
                } else {
                    local_211 = true;
                }
                bool _e54 = local_211;
                if (_e54) {
                    return (0.0).xxxx;
                }
            }
            if ((((_e24.im.x * center_3.x) + (_e24.im.y * center_3.y)) + _e24.im.z) <= 0.0) {
                return (0.0).xxxx;
            }
        }
    }
    const float2 _e73 = local(x_34, center_3);
    switch(kind_9) {
        case 0u: {
            if (part != WHOLE) {
                local_212 = (part != BOXES);
            } else {
                local_212 = false;
            }
            bool _e86 = local_212;
            if (_e86) {
                break;
            }
            const float _e91 = fill_coverage(v_45.rect, v_45.radii, v_45.aux1_.x, x_34, p_47, _e73);
            cov_3 = _e91;
            const float4 _e92 = premul(color_2);
            src_3 = _e92;
            break;
        }
        case 1u:
        case 2u:
        case 10u: {
            if (part != WHOLE) {
                local_213 = (part != GRADIENTS);
            } else {
                local_213 = false;
            }
            bool _e100 = local_213;
            if (_e100) {
                break;
            }
            if ((v_45.aux1_.x & GRADIENT_RAMP) != 0u) {
                local_214 = (v_45.tile_gap.x <= 0.0);
            } else {
                local_214 = false;
            }
            bool _e114 = local_214;
            if (_e114) {
                local_215 = (v_45.tile_gap.y <= 0.0);
            } else {
                local_215 = false;
            }
            bool _e122 = local_215;
            if (_e122) {
                if (kind_9 == LINEAR) {
                    local_217 = ((v_45.aux1_.x & REPEATING) != 0u);
                } else {
                    local_217 = false;
                }
                bool _e136 = local_217;
                local_216 = !(_e136);
            } else {
                local_216 = false;
            }
            bool once = local_216;
            if (once) {
                const float2 _e144 = tiled(v_45.aux1_, param_4, v_45.tile_gap, _e73);
                const float _e145 = wrapped_t(v_45, kind_9, _e144);
                t_15 = _e145;
                const Stop _e151 = ruin_stop((v_45.tail.y + v_45.tail.w));
                float _e152 = t_15;
                if (!((_e152 < _e151.offset))) {
                    float _e158 = t_15;
                    local_218 = (_e158 > asfloat(_e151.color));
                } else {
                    local_218 = true;
                }
                bool _e163 = local_218;
                if (_e163) {
                    return (0.0).xxxx;
                }
            }
            const float _e170 = fill_coverage(v_45.rect, v_45.radii, v_45.aux1_.x, x_34, p_47, _e73);
            cov_3 = _e170;
            const float _e173 = tile_cut(v_45.aux1_, param_4, v_45.rect, x_34, p_47);
            const float _e183 = tile_gaps(asfloat(v_45.aux1_.yz), float2(asfloat(v_45.aux1_.w), param_4), v_45.tile_gap, v_45.rect, x_34, _e73);
            float cut = (_e173 * _e183);
            if (once) {
                float _e189 = t_15;
                const float4 _e190 = strip_color(v_45.tail.y, v_45.tail.w, _e189);
                src_3 = (_e190 * cut);
            } else {
                const float4 _e192 = gradient_filtered(v_45, kind_9, param_4, x_34, _e73);
                src_3 = (_e192 * cut);
            }
            break;
        }
        case 3u: {
            if (part != WHOLE) {
                local_219 = (part != BOXES);
            } else {
                local_219 = false;
            }
            bool _e201 = local_219;
            if (_e201) {
                break;
            }
            float4 ws = v_45.aux0_;
            float4 inner_2 = float4((v_45.rect.xy + ws.wx), max(((v_45.rect.zw - ws.yz) - ws.wx), (0.0).xx));
            const float _e219 = coverage_x(v_45.rect, v_45.radii, x_34, p_47);
            const float4 _e221 = inset_radii(v_45.radii, ws);
            const float _e222 = coverage_x(inner_2, _e221, x_34, p_47);
            cov_3 = (_e219 - _e222);
            float4 r_24 = v_45.rect;
            float4 d_29 = float4(((_e73.y - r_24.y) / ws.x), (((r_24.x + r_24.z) - _e73.x) / ws.y), (((r_24.y + r_24.w) - _e73.y) / ws.z), ((_e73.x - r_24.x) / ws.w));
            uint2 loop_bound_28 = uint2(4294967295u, 4294967295u);
            bool loop_init_24 = true;
            while(true) {
                if (all(loop_bound_28 == uint2(0u, 0u))) { break; }
                loop_bound_28 -= uint2(loop_bound_28.y == 0u, 1u);
                if (!loop_init_24) {
                    uint _e281 = i_31;
                    i_31 = (_e281 + 1u);
                }
                loop_init_24 = false;
                uint _e254 = i_31;
                if (_e254 < 4u) {
                } else {
                    break;
                }
                {
                    uint _e257 = i_31;
                    if (ws[min(uint(_e257), 3u)] > 0.0) {
                        uint _e263 = side_1;
                        if (!((ws[min(uint(_e263), 3u)] <= 0.0))) {
                            uint _e270 = i_31;
                            uint _e272 = side_1;
                            local_221 = (d_29[min(uint(_e270), 3u)] < d_29[min(uint(_e272), 3u)]);
                        } else {
                            local_221 = true;
                        }
                        bool _e276 = local_221;
                        local_220 = _e276;
                    } else {
                        local_220 = false;
                    }
                    bool _e278 = local_220;
                    if (_e278) {
                        uint _e279 = i_31;
                        side_1 = _e279;
                    }
                }
            }
            uint _e285 = side_1;
            if (((v_45.tail.w >> _e285) & 1u) != 0u) {
                uint _e291 = side_1;
                float dw = max(ws[min(uint(_e291), 3u)], 1.0);
                float dash = (3.0 * dw);
                uint _e303 = side_1;
                float t_26 = ((naga_mod(_e303, 2u) == 0u) ? (_e73.x - r_24.x) : (_e73.y - r_24.y));
                uint _e311 = side_1;
                float corner_7 = ((naga_mod(_e311, 2u) == 0u) ? ws.w : ws.x);
                float m_17 = ((t_26 - corner_7) - (floor(((t_26 - corner_7) / (2.0 * dash))) * (2.0 * dash)));
                if (t_26 > corner_7) {
                    local_222 = (m_17 >= dash);
                } else {
                    local_222 = false;
                }
                bool _e332 = local_222;
                if (_e332) {
                    cov_3 = 0.0;
                }
            }
            uint _e337 = side_1;
            if (((v_45.tail.w >> (5u + _e337)) & 1u) != 0u) {
                along_1 = (_e73.x - r_24.x);
                across_1 = (_e73.y - r_24.y);
                len_2 = r_24.z;
                uint _e354 = side_1;
                if (_e354 == 1u) {
                    along_1 = (_e73.y - r_24.y);
                    across_1 = ((r_24.x + r_24.z) - _e73.x);
                    len_2 = r_24.w;
                } else {
                    uint _e366 = side_1;
                    if (_e366 == 2u) {
                        across_1 = ((r_24.y + r_24.w) - _e73.y);
                    } else {
                        uint _e374 = side_1;
                        if (_e374 == 3u) {
                            along_1 = (_e73.y - r_24.y);
                            across_1 = (_e73.x - r_24.x);
                            len_2 = r_24.w;
                        }
                    }
                }
                float _e384 = cov_3;
                float _e385 = along_1;
                float _e386 = across_1;
                uint _e387 = side_1;
                float _e389 = len_2;
                const float _e390 = pixel_scale(x_34);
                const float _e391 = dot_coverage(_e385, _e386, ws[min(uint(_e387), 3u)], _e389, _e390);
                cov_3 = min(_e384, _e391);
            }
            uint _e394 = side_1;
            const float4 _e405 = premul((((v_45.tail.w & ONE_COLOR) != 0u) ? v_45.head.x : v_45.aux1_[min(uint(_e394), 3u)]));
            src_3 = _e405;
            break;
        }
        case 4u: {
            if (part != WHOLE) {
                local_223 = (part != BOXES);
            } else {
                local_223 = false;
            }
            bool _e413 = local_223;
            if (_e413) {
                break;
            }
            const float _e417 = coverage_x(v_45.aux0_, asfloat(v_45.aux1_), x_34, p_47);
            float outside = (1.0 - _e417);
            if (outside > 0.0) {
                const float _e424 = shadow_value(v_45.rect, v_45.radii, param_4, x_34, p_47);
                cov_3 = (_e424 * outside);
            }
            const float4 _e426 = premul(color_2);
            src_3 = _e426;
            break;
        }
        case 5u: {
            if (part != WHOLE) {
                local_224 = (part != BOXES);
            } else {
                local_224 = false;
            }
            bool _e434 = local_224;
            if (_e434) {
                break;
            }
            const float _e437 = coverage_x(v_45.rect, v_45.radii, x_34, p_47);
            if (_e437 > 0.0) {
                const float _e443 = shadow_value(v_45.aux0_, asfloat(v_45.aux1_), param_4, x_34, p_47);
                float open_1 = (1.0 - _e443);
                cov_3 = (((open_1 >= INSET_CLEAR) ? open_1 : 0.0) * _e437);
            }
            const float4 _e451 = premul(color_2);
            src_3 = _e451;
            break;
        }
        case 6u: {
            if (part != WHOLE) {
                local_225 = (part != BOXES);
            } else {
                local_225 = false;
            }
            bool _e459 = local_225;
            if (_e459) {
                break;
            }
            if (x_34 == 0u) {
                int2 texel_1 = naga_f2i32((v_45.aux0_.xy + (p_47 - v_45.rect.xy)));
                const float _e469 = ruin_atlas(texel_1);
                cov_3 = _e469;
            } else {
                float2 u_16 = ((_e73 - v_45.rect.xy) - (0.5).xx);
                float2 i_41 = floor(u_16);
                float2 f_23 = (u_16 - i_41);
                float2 base_14 = v_45.aux0_.xy;
                hi_8 = v_45.rect.zw;
                uint open_2 = naga_f2u32(param_4);
                if (open_2 != 0u) {
                    float2 near_3 = float2(float((open_2 & 1u)), float(((open_2 >> 2u) & 1u)));
                    float2 far = float2(float(((open_2 >> 1u) & 1u)), float(((open_2 >> 3u) & 1u)));
                    float2 end_6 = (v_45.rect.xy + v_45.rect.zw);
                    if (near_3.x > 0.0) {
                        local_226 = (_e73.x < v_45.rect.x);
                    } else {
                        local_226 = false;
                    }
                    bool _e526 = local_226;
                    if (!(_e526)) {
                        if (near_3.y > 0.0) {
                            local_228 = (_e73.y < v_45.rect.y);
                        } else {
                            local_228 = false;
                        }
                        bool _e540 = local_228;
                        local_227 = _e540;
                    } else {
                        local_227 = true;
                    }
                    bool _e542 = local_227;
                    if (!(_e542)) {
                        if (far.x > 0.0) {
                            local_230 = (_e73.x >= end_6.x);
                        } else {
                            local_230 = false;
                        }
                        bool _e555 = local_230;
                        local_229 = _e555;
                    } else {
                        local_229 = true;
                    }
                    bool _e557 = local_229;
                    if (!(_e557)) {
                        if (far.y > 0.0) {
                            local_232 = (_e73.y >= end_6.y);
                        } else {
                            local_232 = false;
                        }
                        bool _e570 = local_232;
                        local_231 = _e570;
                    } else {
                        local_231 = true;
                    }
                    bool _e572 = local_231;
                    mine = !(_e572);
                    lo_8 = -(near_3);
                    float2 _e575 = hi_8;
                    hi_8 = (_e575 + far);
                }
                float2 _e577 = lo_8;
                float2 _e578 = hi_8;
                const float _e579 = piece_texel(base_14, _e577, _e578, i_41);
                float2 _e580 = lo_8;
                float2 _e581 = hi_8;
                const float _e586 = piece_texel(base_14, _e580, _e581, (i_41 + float2(1.0, 0.0)));
                float top_4 = lerp(_e579, _e586, f_23.x);
                float2 _e589 = lo_8;
                float2 _e590 = hi_8;
                const float _e595 = piece_texel(base_14, _e589, _e590, (i_41 + float2(0.0, 1.0)));
                float2 _e596 = lo_8;
                float2 _e597 = hi_8;
                const float _e601 = piece_texel(base_14, _e596, _e597, (i_41 + (1.0).xx));
                float bottom_4 = lerp(_e595, _e601, f_23.x);
                bool _e606 = mine;
                cov_3 = (_e606 ? lerp(top_4, bottom_4, f_23.y) : 0.0);
            }
            if (v_45.tail.w != 0u) {
                const float4 _e613 = path_paint(v_45, _e73);
                src_3 = _e613;
            } else {
                const float4 _e614 = premul(color_2);
                src_3 = _e614;
            }
            break;
        }
        case 13u: {
            if (part != WHOLE) {
                local_233 = (part != BOXES);
            } else {
                local_233 = false;
            }
            bool _e622 = local_233;
            if (_e622) {
                break;
            }
            const float _e623 = pixel_scale(x_34);
            const float _e624 = field_coverage(v_45, _e73, _e623);
            cov_3 = _e624;
            const float4 _e625 = premul(color_2);
            src_3 = _e625;
            break;
        }
        case 7u: {
            if (part != WHOLE) {
                local_234 = (part != PICTURES);
            } else {
                local_234 = false;
            }
            bool _e633 = local_234;
            if (_e633) {
                break;
            }
            int2 texel_2 = naga_f2i32(((p_47 - v_45.rect.xy) + v_45.radii.xy));
            cov_3 = param_4;
            if ((v_45.tail.w & LAYER_PROJECT) != 0u) {
                const float4 _e653 = projected_layer(center_3, v_45.radii.xy, v_45.tail.y, v_45.tail.z);
                src_3 = _e653;
            } else {
                const float4 _e656 = ruin_layer(texel_2, v_45.tail.z);
                src_3 = _e656;
            }
            float4 _e657 = src_3;
            const float4 _e658 = toned(v_45, _e657);
            src_3 = _e658;
            break;
        }
        case 12u: {
            if (part != WHOLE) {
                break;
            }
            cov_3 = 1.0;
            if ((v_45.tail.w & 6u) != 0u) {
                const float4 _e668 = blur_resample(v_45, p_47, param_4);
                src_3 = _e668;
            } else {
                const float4 _e669 = gaussian_pass(v_45, p_47, param_4);
                src_3 = _e669;
            }
            break;
        }
        case 9u: {
            if (part != WHOLE) {
                local_235 = (part != PICTURES);
            } else {
                local_235 = false;
            }
            bool _e677 = local_235;
            if (_e677) {
                break;
            }
            if ((v_45.tail.w & MASKED_BLEND) != 0u) {
                float2 k_33 = (p_47 - v_45.rect.xy);
                const float4 _e691 = ruin_mask_layer(naga_f2i32((k_33 + v_45.radii.zw)));
                const float4 _e692 = encoded(_e691);
                cov_3 = param_4;
                const float4 _e699 = ruin_layer(naga_f2i32((k_33 + v_45.radii.xy)), v_45.tail.z);
                const float4 _e700 = encoded(_e699);
                s_12 = _e700;
                uint mode_6 = (v_45.tail.w >> MASKED_BLEND_SHIFT);
                if (mode_6 == 16u) {
                    float4 _e708 = s_12;
                    s_12 = (_e708 * param_4);
                    cov_3 = 1.0;
                }
                float4 _e711 = s_12;
                const float4 _e712 = blend_mixed(mode_6, _e692, _e711);
                const float4 _e713 = ink(_e712);
                src_3 = _e713;
            } else {
                float2 mp = (p_47 - v_45.aux0_.xy);
                if (mp.x >= 0.0) {
                    local_236 = (mp.y >= 0.0);
                } else {
                    local_236 = false;
                }
                bool _e728 = local_236;
                if (_e728) {
                    local_237 = (mp.x < v_45.aux0_.z);
                } else {
                    local_237 = false;
                }
                bool _e736 = local_237;
                if (_e736) {
                    local_238 = (mp.y < v_45.aux0_.w);
                } else {
                    local_238 = false;
                }
                bool _e744 = local_238;
                if (_e744) {
                    const float4 _e749 = ruin_mask_layer(naga_f2i32((mp + v_45.radii.zw)));
                    const float4 _e750 = encoded(_e749);
                    if ((v_45.tail.w & 1u) != 0u) {
                        m_7 = (((0.2125 * _e750.x) + (0.7154 * _e750.y)) + (0.0721 * _e750.z));
                    } else {
                        m_7 = _e750.w;
                    }
                    float _e769 = m_7;
                    m_7 = clamp(_e769, 0.0, 1.0);
                }
                if ((v_45.tail.w & 2u) != 0u) {
                    float _e779 = m_7;
                    m_7 = (1.0 - _e779);
                }
                float _e782 = m_7;
                cov_3 = (param_4 * _e782);
                const float4 _e793 = ruin_layer(naga_f2i32(((p_47 - v_45.rect.xy) + v_45.radii.xy)), v_45.tail.z);
                src_3 = _e793;
            }
            break;
        }
        case 11u: {
            if (part != WHOLE) {
                local_239 = (part != PICTURES);
            } else {
                local_239 = false;
            }
            bool _e801 = local_239;
            if (_e801) {
                break;
            }
            const float _e810 = joined_coverage(v_45.rect, v_45.radii, (naga_div(v_45.aux1_.z, IMAGE_JOIN_TOP) & 15u), x_34, p_47, _e73);
            cov_3 = _e810;
            if ((v_45.aux1_.z & IMAGE_CUT) != 0u) {
                float2 size_17 = (float2(float((v_45.aux1_.y & 65535u)), float((v_45.aux1_.y >> 16u))) / v_45.aux0_.zw);
                uint flags_10 = ((TILED | (((v_45.aux1_.z & IMAGE_REPEAT_X) != 0u) ? TILE_X : 0u)) | (((v_45.aux1_.z & IMAGE_REPEAT_Y) != 0u) ? TILE_Y : 0u));
                float _e852 = cov_3;
                const float _e864 = tile_cut(uint4(flags_10, asuint(v_45.aux0_.x), asuint(v_45.aux0_.y), asuint(size_17.x)), size_17.y, v_45.rect, x_34, p_47);
                cov_3 = (_e852 * _e864);
            }
            float2 tile_size_1 = (float2(float((v_45.aux1_.y & 65535u)), float((v_45.aux1_.y >> 16u))) / v_45.aux0_.zw);
            float _e880 = cov_3;
            const float _e885 = tile_gaps(v_45.aux0_.xy, tile_size_1, v_45.tile_gap, v_45.rect, x_34, _e73);
            cov_3 = (_e880 * _e885);
            t_16 = (float4(uint4((v_45.aux1_.w & 255u), ((v_45.aux1_.w >> 8u) & 255u), ((v_45.aux1_.w >> 16u) & 255u), (v_45.aux1_.w >> 24u))) / (255.0).xxxx);
            if ((v_45.aux1_.z & IMAGE_GLYPH) != 0u) {
                t_16.w = (float((v_45.head.x >> 24u)) / 255.0);
            }
            if ((v_45.aux1_.z & IMAGE_LEVELS) != 0u) {
                const float4 _e933 = world_glyph(v_45, _e73);
                float _e935 = t_16.w;
                src_3 = (_e933 * _e935);
            } else {
                const float4 _e937 = image_color(v_45, _e73);
                float4 _e938 = t_16;
                float _e941 = t_16.w;
                float _e944 = t_16.w;
                src_3 = (_e937 * float4((_e938.xyz * _e941), _e944));
            }
            break;
        }
        case 8u: {
            if (part != WHOLE) {
                local_240 = (part != BOXES);
            } else {
                local_240 = false;
            }
            bool _e954 = local_240;
            if (_e954) {
                break;
            }
            int2 texel_3 = naga_f2i32((p_47 - v_45.aux0_.xy));
            const float _e961 = coverage(v_45.rect, v_45.radii, p_47);
            cov_3 = _e961;
            const float4 _e964 = ruin_layer(texel_3, v_45.tail.z);
            src_3 = _e964;
            if (clips_1 != NO_CLIPS) {
                const bool _e973 = host_masked(v_45.radii, v_45.alpha, v_45.head.z);
                local_241 = !(_e973);
            } else {
                local_241 = false;
            }
            bool _e976 = local_241;
            if (_e976) {
                float4 _e977 = src_3;
                return _e977;
            }
            break;
        }
        default: {
            break;
        }
    }
    const bool _e978 = ruin_linear_blend();
    if (_e978) {
        local_242 = (kind_9 != LAYER);
    } else {
        local_242 = false;
    }
    bool _e984 = local_242;
    if (_e984) {
        local_243 = (kind_9 != BLUR);
    } else {
        local_243 = false;
    }
    bool _e990 = local_243;
    if (_e990) {
        local_244 = (kind_9 != MASKED);
    } else {
        local_244 = false;
    }
    bool _e996 = local_244;
    if (_e996) {
        local_245 = (kind_9 != HOST);
    } else {
        local_245 = false;
    }
    bool _e1002 = local_245;
    if (_e1002) {
        float4 _e1003 = src_3;
        const float4 _e1004 = ink(_e1003);
        src_3 = _e1004;
    }
    float _e1005 = cov_3;
    cov_3 = max(_e1005, 0.0);
    if (clips_1 != NO_CLIPS) {
        float _e1010 = cov_3;
        const float _e1015 = clip_coverage(v_45.head.z, p_47, (clips_1 == PATH_CLIPS));
        cov_3 = (_e1010 * _e1015);
    }
    float4 _e1017 = src_3;
    float _e1018 = cov_3;
    return (_e1017 * _e1018);
}

float4 ruin_clipped_fragment(Varyings v_46)
{
    const float4 _e3 = shade(v_46, PATH_CLIPS, WHOLE);
    return (_e3 * v_46.alpha);
}

float4 ruin_fragment(Varyings v_47)
{
    const bool _e1 = ruin_filtered(v_47);
    if (_e1) {
        const float4 _e2 = ruin_clipped_filter_fragment(v_47);
        return _e2;
    }
    if (v_47.head.y == PATH) {
        const float4 _e7 = ruin_path_fragment(v_47);
        return _e7;
    }
    const float4 _e8 = ruin_clipped_fragment(v_47);
    return _e8;
}

float4 ruin_page_fragment(Varyings v_48)
{
    const float4 _e3 = shade(v_48, CLIPS, WHOLE);
    return (_e3 * v_48.alpha);
}

float4 ruin_boxes_fragment(Varyings v_49)
{
    const float4 _e3 = shade(v_49, CLIPS, BOXES);
    return (_e3 * v_49.alpha);
}

float4 ruin_gradients_fragment(Varyings v_50)
{
    const float4 _e3 = shade(v_50, CLIPS, GRADIENTS);
    return (_e3 * v_50.alpha);
}

float4 ruin_pictures_fragment(Varyings v_51)
{
    const float4 _e3 = shade(v_51, CLIPS, PICTURES);
    return (_e3 * v_51.alpha);
}

float4 ruin_plain_fragment(Varyings v_52)
{
    float2 p_39 = (float2)0;
    float2 center_1 = (float2)0;
    bool local_246 = (bool)0;
    bool local_247 = (bool)0;
    float4 src_4 = (0.0).xxxx;
    bool local_248 = (bool)0;
    float cov_4 = 0.0;

    const Globals _e4 = ruin_globals();
    float2 page = (floor(v_52.position.xy) + _e4.origin);
    pixel_center = (page + (0.5).xx);
    p_39 = page;
    float2 _e13 = pixel_center;
    center_1 = _e13;
    if (v_52.head.w != 0u) {
        const Xform _e21 = xform(v_52.head.w);
        float2 d_30 = _e21.t.xy;
        p_39 = (page - d_30);
        float2 _e26 = pixel_center;
        center_1 = (_e26 - d_30);
    }
    uint kind_10 = v_52.head.y;
    if (!((kind_10 == LINEAR))) {
        local_246 = (kind_10 == RADIAL);
    } else {
        local_246 = true;
    }
    bool _e38 = local_246;
    if (!(_e38)) {
        local_247 = (kind_10 == CONIC);
    } else {
        local_247 = true;
    }
    bool _e45 = local_247;
    if (_e45) {
        float param_5 = asfloat(v_52.tail.x);
        float2 _e52 = center_1;
        const float2 _e53 = tiled(v_52.aux1_, param_5, (0.0).xx, _e52);
        const float _e54 = wrapped_t(v_52, kind_10, _e53);
        if ((v_52.aux1_.x & GRADIENT_RAMP) != 0u) {
            const Stop _e69 = ruin_stop((v_52.tail.y + v_52.tail.w));
            if (!((_e54 < _e69.offset))) {
                local_248 = (_e54 > asfloat(_e69.color));
            } else {
                local_248 = true;
            }
            bool _e79 = local_248;
            if (_e79) {
                return (0.0).xxxx;
            }
            const float4 _e86 = strip_color(v_52.tail.y, v_52.tail.w, _e54);
            src_4 = _e86;
        } else {
            const float4 _e91 = sample_(v_52.tail.y, v_52.tail.w, _e54);
            src_4 = _e91;
        }
        float2 _e97 = p_39;
        float2 _e98 = center_1;
        const float _e99 = fill_coverage(v_52.rect, v_52.radii, v_52.aux1_.x, 0u, _e97, _e98);
        float4 _e100 = src_4;
        const float4 _e101 = ink(_e100);
        float2 _e105 = p_39;
        const float _e106 = tile_cut(v_52.aux1_, param_5, v_52.rect, 0u, _e105);
        return ((_e101 * _e106) * (max(_e99, 0.0) * v_52.alpha));
    }
    if (kind_10 == GLYPH) {
        float2 _e119 = p_39;
        const float _e125 = ruin_atlas(naga_f2i32((v_52.aux0_.xy + (_e119 - v_52.rect.xy))));
        cov_4 = _e125;
    } else {
        float2 _e131 = p_39;
        float2 _e132 = center_1;
        const float _e133 = fill_coverage(v_52.rect, v_52.radii, v_52.aux1_.x, 0u, _e131, _e132);
        cov_4 = _e133;
    }
    const float4 _e136 = premul(v_52.head.x);
    const float4 _e137 = ink(_e136);
    float _e138 = cov_4;
    return (_e137 * (max(_e138, 0.0) * v_52.alpha));
}

// The picture that source names at p, in texels, blended between the four around: made of ruin_image, unless the bindings
// define RUIN_PICTURE and a ruin_picture of their own that samples the texture linearly, once.
#ifndef RUIN_PICTURE
float4 ruin_picture(float2 p, uint source)
{
    const float2 at = floor(p - 0.5);
    const float2 f = p - 0.5 - at;
    const int2 i = int2(at);
    const float4 top = lerp(ruin_image(i, source), ruin_image(i + int2(1, 0), source), f.x);
    const float4 bottom = lerp(ruin_image(i + int2(0, 1), source), ruin_image(i + int2(1, 1), source), f.x);
    return lerp(top, bottom, f.y);
}
#endif

#endif // RUIN_PAINT_HLSL
