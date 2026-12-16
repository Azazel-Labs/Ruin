// Sprig's paint shader, its math: written by sprig-capi-gen from crates/sprig-render/src/paint.wgsl
// with naga. Don't edit it: change the WGSL and run `cargo run -p sprig-capi-gen`.
//
// It's the math the wgpu renderer runs, so the two can't drift. It compiles as HLSL 2018 and 2021 (dxc) and as
// Slang. It reads records only through the sprig_* functions it declares, which the bindings define:
// sprig_paint_bindings.hlsl binds them as the wgpu renderer does, and an engine that binds its own way writes its
// own. Enter it through sprig_vertex and sprig_fragment. sprig.h's "The paint pipeline" says what the records hold.

#ifndef SPRIG_PAINT_HLSL
#define SPRIG_PAINT_HLSL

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

struct TileSamples {
    float3 points;
    int _pad1_0;
    float3 weights;
    int _end_pad_0;
};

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
static const float FIELD_RANGE = 8.0;
static const float INSET_CLEAR = 0.001953125;
static const uint LAYER_MATRIX = 1u;
static const uint LAYER_TINT = 2u;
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
static const float JOIN_PAST = 1024.0;
static const float TAU = 6.2831855;
static const float REACH_FAR = 1e30;
static const uint FADES = 1u;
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
static const uint PART_MATRIX = 256u;
static const uint PART_POLYGON = 1u;
static const uint PART_WHOLE = 8u;
static const uint PART_EVEN_ODD = 4u;
static const uint PART_ROUNDED = 3u;
static const uint PART_INVERTED = 128u;

static float2 pixel_center = (float2)0;

// What the bindings define: each record or texel the math reads, by its index or position.
Globals sprig_globals();
Clip sprig_clip(uint i);
Stop sprig_stop(uint i);
Xform sprig_xform(uint i);
Cold sprig_cold(uint i);
float sprig_atlas(int2 p);
float4 sprig_image(int2 p, uint source);
float4 sprig_layer(int2 p, uint source);
float4 sprig_mask_layer(int2 p);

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
    const Xform _e1 = sprig_xform(x);
    if (_e1.it.w == 0.0) {
        const Xform xform_2 = _e1;
        return xform_2;
    }
    const Xform _e9 = sprig_xform(asuint(_e1.it.z));
    float2 d_3 = _e1.t.xy;
    float2 t_11 = float2((((_e9.m.x * d_3.x) + (_e9.m.z * d_3.y)) + _e9.t.x), (((_e9.m.y * d_3.x) + (_e9.m.w * d_3.y)) + _e9.t.y));
    const Xform xform_3 = ConstructXform(_e9.m, float4(t_11, _e9.t.zw), _e9.im, float4((_e9.it.xy - d_3), 0.0, 0.0));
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
    float2 lo_5 = min(min(_e16, _e18), min(_e20, _e22));
    float2 hi_5 = max(max(_e16, _e18), max(_e20, _e22));
    return float4((lo_5 - (1.0).xx), (hi_5 + (1.0).xx));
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

Rows forward(Xform f_2)
{
    Rows out_1 = (Rows)0;

    float a_7 = f_2.m.x;
    float b_7 = f_2.m.y;
    float c_10 = f_2.m.z;
    float d_4 = f_2.m.w;
    float e_3 = f_2.t.x;
    float ff = f_2.t.y;
    float g_3 = f_2.im.x;
    float h_3 = f_2.im.y;
    float i_25 = f_2.im.z;
    float3 r0_ = float3(((d_4 * i_25) - (ff * h_3)), ((e_3 * h_3) - (c_10 * i_25)), ((c_10 * ff) - (e_3 * d_4)));
    float3 r1_ = float3(((ff * g_3) - (b_7 * i_25)), ((a_7 * i_25) - (e_3 * g_3)), ((e_3 * b_7) - (a_7 * ff)));
    float3 r2_ = float3(((b_7 * h_3) - (d_4 * g_3)), ((c_10 * g_3) - (a_7 * h_3)), ((a_7 * d_4) - (c_10 * b_7)));
    float det = (((a_7 * r0_.x) + (c_10 * r1_.x)) + (e_3 * r2_.x));
    float3 m_4 = max(max(abs(r0_), abs(r1_)), abs(r2_));
    float big = max(max(m_4.x, m_4.y), m_4.z);
    float k_13 = (big * sign(det));
    out_1.r0_ = (r0_ / (k_13).xxx);
    out_1.r1_ = (r1_ / (k_13).xxx);
    out_1.r2_ = (r2_ / (k_13).xxx);
    Rows _e79 = out_1;
    const Rows rows = _e79;
    return rows;
}

float corner_reach(Xform f_3, Rows m, float2 p_1)
{
    float w_1 = (((m.r2_.x * p_1.x) + (m.r2_.y * p_1.y)) + m.r2_.z);
    if (w_1 > NEAR_W) {
        float2 d_5 = float2(((((m.r0_.x * p_1.x) + (m.r0_.y * p_1.y)) + m.r0_.z) / w_1), ((((m.r1_.x * p_1.x) + (m.r1_.y * p_1.y)) + m.r1_.z) / w_1));
        const PixelFrame _e44 = frame(f_3, d_5);
        if (_e44.w > 0.0) {
            return sqrt(((((_e44.j.x * _e44.j.x) + (_e44.j.y * _e44.j.y)) + (_e44.j.z * _e44.j.z)) + (_e44.j.w * _e44.j.w)));
        }
    }
    return 0.0;
}

float4 pixel_axes(uint x_2)
{
    if (x_2 == 0u) {
        return float4(1.0, 0.0, 0.0, 1.0);
    }
    const Xform _e8 = xform(x_2);
    if (_e8.t.w == PROJECTIVE) {
        float2 _e14 = pixel_center;
        const PixelFrame _e15 = frame(_e8, _e14);
        return ((_e15.w > 0.0) ? _e15.j : (0.0).xxxx);
    }
    return _e8.im;
}

float pixel_scale(uint x_3)
{
    if (x_3 == 0u) {
        return 1.0;
    }
    const Xform _e4 = xform(x_3);
    if (_e4.t.w != PROJECTIVE) {
        return _e4.t.z;
    }
    const float4 _e11 = pixel_axes(x_3);
    float det_1 = abs(((_e11.x * _e11.w) - (_e11.y * _e11.z)));
    return ((det_1 > 0.0) ? (1.0 / sqrt(det_1)) : 0.0);
}

float2 local(uint x_4, float2 c_1)
{
    if (x_4 == 0u) {
        return c_1;
    }
    const Xform _e4 = xform(x_4);
    if (_e4.t.w == 0.0) {
        return (c_1 - _e4.t.xy);
    }
    if (_e4.t.w == PROJECTIVE) {
        const PixelFrame _e16 = frame(_e4, c_1);
        return ((_e16.w > 0.0) ? _e16.l : BEHIND);
    }
    return float2((((_e4.im.x * c_1.x) + (_e4.im.z * c_1.y)) + _e4.it.x), (((_e4.im.y * c_1.x) + (_e4.im.w * c_1.y)) + _e4.it.y));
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
    const Globals _e1 = sprig_globals();
    const Cold _e6 = sprig_cold((_e1.tracks + (2u * k)));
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

    const Globals _e2 = sprig_globals();
    const Cold _e10 = sprig_cold(((_e2.tracks + (2u * first)) + naga_div(i_2, 8u)));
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
    uint n_7 = tr.head.y;
    const float2 _e9 = linear_point(first_1, 0u);
    if (!((n_7 == 1u))) {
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
    hi = n_7;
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
    uint right = clamp(_e52, 1u, (n_7 - 1u));
    const float2 _e59 = linear_point(first_1, (right - 1u));
    const float2 _e60 = linear_point(first_1, right);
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
    float r_9 = (1.0 - s);
    return ((((((3.0 * r_9) * r_9) * s) * a) + ((((3.0 * r_9) * s) * s) * b_1)) + ((s * s) * s));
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

    float t_12 = clamp(t0_, 0.0, 1.0);
    if ((tr_1.head.x & 255u) == 2u) {
        const float _e12 = linear_ease(tr_1, t_12, before_1);
        return _e12;
    }
    if ((tr_1.head.x & 255u) == 1u) {
        float n_8 = float(max(tr_1.head.y, 1u));
        uint position_4 = ((tr_1.head.x >> 8u) & 3u);
        step_ = floor((t_12 * n_8));
        if (!((position_4 == 0u))) {
            local_3 = (position_4 == 3u);
        } else {
            local_3 = true;
        }
        bool _e41 = local_3;
        if (_e41) {
            float _e42 = step_;
            step_ = (_e42 + 1.0);
        }
        jumps = n_8;
        if (position_4 == 2u) {
            jumps = max((n_8 - 1.0), 1.0);
        } else {
            if (position_4 == 3u) {
                jumps = (n_8 + 1.0);
            }
        }
        if (before_1) {
            local_4 = (frac((t_12 * n_8)) == 0.0);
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
    float4 p_29 = tr_1.ease;
    if (p_29.x == p_29.y) {
        local_5 = (p_29.z == p_29.w);
    } else {
        local_5 = false;
    }
    bool _e83 = local_5;
    if (!(_e83)) {
        local_6 = (t_12 == 0.0);
    } else {
        local_6 = true;
    }
    bool _e90 = local_6;
    if (!(_e90)) {
        local_7 = (t_12 == 1.0);
    } else {
        local_7 = true;
    }
    bool _e97 = local_7;
    if (_e97) {
        return t_12;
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
            const float _e114 = bezier(p_29.x, p_29.z, mid_1);
            if (_e114 < t_12) {
                lo_1 = mid_1;
            } else {
                hi_1 = mid_1;
            }
        }
    }
    float _e121 = lo_1;
    float _e122 = hi_1;
    const float _e126 = bezier(p_29.y, p_29.w, (0.5 * (_e121 + _e122)));
    return _e126;
}

float progress(Track tr_2)
{
    bool local_8 = (bool)0;

    const Track _e2 = track(0u);
    float time = asfloat(_e2.head.z);
    float start_6 = asfloat(tr_2.head.z);
    float duration = asfloat(tr_2.head.w);
    if (time < start_6) {
        return 0.0;
    }
    if (!((duration <= 0.0))) {
        local_8 = (time >= (start_6 + duration));
    } else {
        local_8 = true;
    }
    bool _e22 = local_8;
    if (_e22) {
        return 1.0;
    }
    float t_13 = ((time - start_6) / duration);
    const float _e27 = ease(tr_2, t_13, false);
    return _e27;
}

Cold track_extra(uint k_2)
{
    const Globals _e1 = sprig_globals();
    const Cold _e8 = sprig_cold(((_e1.tracks + (2u * k_2)) + 1u));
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

float animation_progress(Track tr_3)
{
    float elapsed = (float)0;
    bool local_9 = (bool)0;
    bool local_10 = (bool)0;
    bool local_11 = (bool)0;
    bool local_12 = (bool)0;
    bool local_13 = (bool)0;

    const Track _e2 = track(0u);
    float time_1 = asfloat(_e2.head.z);
    uint d_6 = ((tr_3.head.y >> 8u) & 3u);
    uint fill = ((tr_3.head.y >> 10u) & 3u);
    elapsed = (time_1 - asfloat(tr_3.head.z));
    if ((tr_3.head.y & 4096u) != 0u) {
        elapsed = tr_3.ease.y;
    }
    float _e31 = elapsed;
    if (_e31 < 0.0) {
        const float _e36 = directed(d_6, 0.0, 0.0);
        return (((fill & 2u) != 0u) ? _e36 : -1.0);
    }
    float duration_1 = asfloat(tr_3.head.w);
    float iterations = tr_3.ease.x;
    if (!((duration_1 <= 0.0))) {
        if (iterations >= 0.0) {
            float _e57 = elapsed;
            local_10 = (_e57 >= (duration_1 * iterations));
        } else {
            local_10 = false;
        }
        bool _e61 = local_10;
        local_9 = _e61;
    } else {
        local_9 = true;
    }
    bool _e63 = local_9;
    if (_e63) {
        if (!(((fill & 1u) == 0u))) {
            local_11 = (iterations < 0.0);
        } else {
            local_11 = true;
        }
        bool _e74 = local_11;
        if (_e74) {
            const float _e77 = directed(d_6, 0.0, 1.0);
            if (iterations < 0.0) {
                local_12 = ((fill & 1u) != 0u);
            } else {
                local_12 = false;
            }
            bool _e87 = local_12;
            return (_e87 ? _e77 : -1.0);
        }
        if (iterations > 0.0) {
            local_13 = (frac(iterations) == 0.0);
        } else {
            local_13 = false;
        }
        bool whole = local_13;
        const float _e106 = directed(d_6, (whole ? (iterations - 1.0) : floor(iterations)), (whole ? 1.0 : frac(iterations)));
        return _e106;
    }
    float _e107 = elapsed;
    float it = (_e107 / duration_1);
    const float _e111 = directed(d_6, floor(it), frac(it));
    return _e111;
}

bool animation_before(Track tr_4)
{
    float elapsed_1 = (float)0;
    bool local_14 = (bool)0;
    bool local_15 = (bool)0;
    float last = 0.0;

    uint d_7 = ((tr_4.head.y >> 8u) & 3u);
    const Track _e8 = track(0u);
    elapsed_1 = (asfloat(_e8.head.z) - asfloat(tr_4.head.z));
    if ((tr_4.head.y & 4096u) != 0u) {
        elapsed_1 = tr_4.ease.y;
    }
    float _e25 = elapsed_1;
    if (_e25 < 0.0) {
        const float _e30 = directed(d_7, 0.0, 0.0);
        return (_e30 == 0.0);
    }
    float duration_2 = asfloat(tr_4.head.w);
    float iterations_1 = tr_4.ease.x;
    if (!((duration_2 <= 0.0))) {
        if (iterations_1 >= 0.0) {
            float _e47 = elapsed_1;
            local_15 = (_e47 >= (duration_2 * iterations_1));
        } else {
            local_15 = false;
        }
        bool _e51 = local_15;
        local_14 = _e51;
    } else {
        local_14 = true;
    }
    bool _e53 = local_14;
    if (_e53) {
        if (iterations_1 >= 0.0) {
            last = max((ceil(iterations_1) - 1.0), 0.0);
        }
        float _e63 = last;
        const float _e65 = directed(d_7, _e63, 0.0);
        return (_e65 == 1.0);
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
    uint at = 0u;
    uint i_3 = 1u;
    float t = 1.0;
    bool before_2 = false;

    const Track _e1 = track(k_3);
    bool shadow = ((_e1.head.x & 4718592u) != 0u);
    if ((_e1.head.x & ANIMATION) == 0u) {
        if (shadow) {
            const Cold _e20 = track_extra(k_3);
            xa = asuint(_e20.radii);
            xb = asuint(_e20.aux0_);
        }
        const float _e29 = progress(_e1);
        const float _e30 = segment_ease(_e1.head.x, _e29);
        uint4 _e31 = xa;
        uint4 _e32 = xb;
        const Mix mix = ConstructMix(_e1.a, _e1.b, _e30, _e31, _e32);
        return mix;
    }
    const float _e34 = animation_progress(_e1);
    if (_e34 < 0.0) {
        if (shadow) {
            const Cold _e37 = track_extra(k_3);
            xb = asuint(_e37.aux0_);
        }
        uint4 _e42 = xb;
        uint4 _e43 = xb;
        const Mix mix_1 = ConstructMix(_e1.b, _e1.b, 0.0, _e42, _e43);
        return mix_1;
    }
    uint first_2 = asuint(_e1.ease.z);
    uint n_9 = (_e1.head.y & 255u);
    uint2 loop_bound_2 = uint2(4294967295u, 4294967295u);
    bool loop_init_1 = true;
    while(true) {
        if (all(loop_bound_2 == uint2(0u, 0u))) { break; }
        loop_bound_2 -= uint2(loop_bound_2.y == 0u, 1u);
        if (!loop_init_1) {
            uint _e70 = i_3;
            i_3 = (_e70 + 1u);
        }
        loop_init_1 = false;
        uint _e57 = i_3;
        if ((_e57 + 1u) < n_9) {
        } else {
            break;
        }
        {
            uint _e61 = i_3;
            const Track _e63 = track((first_2 + _e61));
            if (asfloat(_e63.head.z) <= _e34) {
                uint _e68 = i_3;
                at = _e68;
            }
        }
    }
    uint _e72 = at;
    const Track _e74 = track((first_2 + _e72));
    uint _e75 = at;
    const Track _e82 = track((first_2 + min((_e75 + 1u), (n_9 - 1u))));
    float span = (asfloat(_e82.head.z) - asfloat(_e74.head.z));
    if (span > 0.0) {
        t = ((_e34 - asfloat(_e74.head.z)) / span);
    }
    if (shadow) {
        uint _e99 = at;
        const Cold _e101 = track_extra((first_2 + _e99));
        xa = asuint(_e101.radii);
        uint _e104 = at;
        const Cold _e111 = track_extra((first_2 + min((_e104 + 1u), (n_9 - 1u))));
        xb = asuint(_e111.radii);
    }
    if ((_e74.head.x & 255u) != 0u) {
        const bool _e122 = animation_before(_e1);
        before_2 = _e122;
    }
    float _e127 = t;
    bool _e128 = before_2;
    const float _e129 = ease(_e74, _e127, _e128);
    const float _e130 = segment_ease(_e74.head.x, _e129);
    uint4 _e131 = xa;
    uint4 _e132 = xb;
    const Mix mix_2 = ConstructMix(_e74.a, _e82.a, _e130, _e131, _e132);
    return mix_2;
}

float4 premul(uint c_2)
{
    float4 v_26 = (float4(c_2 & 0xFF, c_2 >> 8 & 0xFF, c_2 >> 16 & 0xFF, c_2 >> 24) / 255.0);
    return float4((v_26.xyz * v_26.w), v_26.w);
}

uint mix_color(uint a_1, uint b_2, float e_1)
{
    const float4 _e3 = premul(a_1);
    const float4 _e4 = premul(b_2);
    float4 m_5 = clamp((_e3 + ((_e4 - _e3) * e_1)), (0.0).xxxx, (1.0).xxxx);
    if (m_5.w <= 0.0) {
        return 0u;
    }
    float4 _e25 = float4(min((m_5.xyz / (m_5.w).xxx), (1.0).xxx), m_5.w);
    return (uint(round(clamp(_e25[0], 0.0, 1.0) * 255.0)) | uint(round(clamp(_e25[1], 0.0, 1.0) * 255.0)) << 8 | uint(round(clamp(_e25[2], 0.0, 1.0) * 255.0)) << 16 | uint(round(clamp(_e25[3], 0.0, 1.0) * 255.0)) << 24);
}

float radius_ratio(float sum, float side)
{
    bool local_16 = (bool)0;

    if (sum > side) {
        local_16 = (sum > 0.0);
    } else {
        local_16 = false;
    }
    bool _e8 = local_16;
    if (_e8) {
        return (side / sum);
    }
    return 1.0;
}

float4 outset_radii(float4 r, float spread)
{
    return (max((r + (spread).xxxx), (0.0).xxxx) * sign(max(r, (0.0).xxxx)));
}

float4 sampled_radii(uint k_4)
{
    const Mix _e1 = track_mix(k_4);
    float4 a_8 = asfloat(_e1.a);
    return max((a_8 + ((asfloat(_e1.b) - a_8) * _e1.e)), (0.0).xxxx);
}

float4 bound_radii(uint binding_index)
{
    float4 r_1 = (0.0).xxxx;
    uint n_1 = 0u;
    uint k_5 = (uint)0;
    float4 mask = (float4)0;
    bool local_17 = (bool)0;

    const Cold _e1 = track_extra(binding_index);
    uint4 corners = _e1.aux1_;
    uint2 loop_bound_3 = uint2(4294967295u, 4294967295u);
    bool loop_init_2 = true;
    while(true) {
        if (all(loop_bound_3 == uint2(0u, 0u))) { break; }
        loop_bound_3 -= uint2(loop_bound_3.y == 0u, 1u);
        if (!loop_init_2) {
            uint _e73 = n_1;
            n_1 = (_e73 + 1u);
        }
        loop_init_2 = false;
        uint _e8 = n_1;
        if (_e8 < 5u) {
        } else {
            break;
        }
        {
            uint _e11 = n_1;
            uint c_11 = (_e11 - 1u);
            const Track _e14 = track(binding_index);
            k_5 = _e14.head.y;
            mask = (1.0).xxxx;
            uint _e21 = n_1;
            if (_e21 > 0u) {
                k_5 = ((c_11 == 3u) ? corners.w : ((c_11 == 2u) ? corners.z : ((c_11 == 1u) ? corners.y : corners.x)));
                mask = float4(float((c_11 == 0u)), float((c_11 == 1u)), float((c_11 == 2u)), float((c_11 == 3u)));
            }
            uint _e50 = n_1;
            if (!((_e50 == 0u))) {
                uint _e56 = k_5;
                local_17 = (_e56 != 0u);
            } else {
                local_17 = true;
            }
            bool _e60 = local_17;
            if (_e60) {
                float4 _e61 = r_1;
                float4 _e62 = mask;
                uint _e67 = k_5;
                const float4 _e68 = sampled_radii(_e67);
                float4 _e69 = mask;
                r_1 = ((_e61 * ((1.0).xxxx - _e62)) + (_e68 * _e69));
            }
        }
    }
    float4 _e75 = r_1;
    return _e75;
}

float4 track_radii(uint k_6, float4 r_2, float4 base, float4 rect)
{
    float4 sums = float4((r_2.x + r_2.y), (r_2.y + r_2.z), (r_2.z + r_2.w), (r_2.w + r_2.x));
    float4 sides = base.zwzw;
    const float _e20 = radius_ratio(sums.x, sides.x);
    const float _e23 = radius_ratio(sums.y, sides.y);
    const float _e26 = radius_ratio(sums.z, sides.z);
    const float _e29 = radius_ratio(sums.w, sides.w);
    float4 ratios = float4(_e20, _e23, _e26, _e29);
    float f_8 = min(min(ratios.x, ratios.y), min(ratios.z, ratios.w));
    float4 inset = float4((rect.y - base.y), (((base.x + base.z) - rect.x) - rect.z), (((base.y + base.w) - rect.y) - rect.w), (rect.x - base.x));
    float4 reduced = max(((r_2 * f_8) - float4(max(inset.w, inset.x), max(inset.y, inset.x), max(inset.y, inset.z), max(inset.w, inset.z))), (0.0).xxxx);
    const Cold _e77 = track_extra(k_6);
    uint mask_1 = asuint(_e77.radii).x;
    float4 kept = float4((((mask_1).xxxx >> uint4(0u, 1u, 2u, 3u)) & (1u).xxxx));
    return ((reduced * sign(r_2)) * kept);
}

float4 inset_radii(float4 r_3, float4 s_1)
{
    return max(float4((r_3.x - max(s_1.w, s_1.x)), (r_3.y - max(s_1.y, s_1.x)), (r_3.z - max(s_1.y, s_1.z)), (r_3.w - max(s_1.w, s_1.z))), (0.0).xxxx);
}

float4 hollow_round(float4 inner, float4 r_4, float4 h)
{
    float4 k_14 = (r_4 * 0.29289323);
    float4 round_ = float4((inner.x + max(k_14.x, k_14.w)), (inner.y + max(k_14.x, k_14.y)), ((inner.x + inner.z) - max(k_14.y, k_14.z)), ((inner.y + inner.w) - max(k_14.z, k_14.w)));
    float2 o_1 = max((round_.zw - round_.xy), (0.0).xx);
    float2 e_4 = max((h.zw - h.xy), (0.0).xx);
    if ((o_1.x * o_1.y) > (e_4.x * e_4.y)) {
        return round_;
    }
    return h;
}

float4 hollow(uint kind, Varyings v_3)
{
    float4 inner_1 = (0.0).xxxx;
    float4 r_5 = (0.0).xxxx;
    float4 h_1 = (float4)0;

    if (kind == BORDER) {
        float4 w_2 = v_3.aux0_;
        inner_1 = float4((v_3.rect.xy + w_2.wx), max(((v_3.rect.zw - w_2.yz) - w_2.wx), (0.0).xx));
        const float4 _e26 = inset_radii(v_3.radii, w_2);
        r_5 = _e26;
    } else {
        if (kind == SHADOW) {
            inner_1 = v_3.aux0_;
            r_5 = asfloat(v_3.aux1_);
        } else {
            if (kind == INSET) {
                float reach = (5.0 * asfloat(v_3.tail.x));
                float4 hole = v_3.aux0_;
                float4 hr = asfloat(v_3.aux1_);
                inner_1 = float4((hole.xy + (reach).xx), max((hole.zw - ((2.0 * reach)).xx), (0.0).xx));
                r_5 = (max(max(hr.x, hr.y), max(hr.z, hr.w))).xxxx;
            } else {
                return (0.0).xxxx;
            }
        }
    }
    float _e65 = inner_1.x;
    float _e67 = r_5.x;
    float _e69 = r_5.w;
    float _e73 = inner_1.y;
    float _e75 = inner_1.x;
    float _e77 = inner_1.z;
    float _e80 = r_5.y;
    float _e82 = r_5.z;
    float _e86 = inner_1.y;
    float _e88 = inner_1.w;
    float4 across_2 = float4((_e65 + max(_e67, _e69)), _e73, ((_e75 + _e77) - max(_e80, _e82)), (_e86 + _e88));
    float _e92 = inner_1.x;
    float _e94 = inner_1.y;
    float _e96 = r_5.x;
    float _e98 = r_5.y;
    float _e102 = inner_1.x;
    float _e104 = inner_1.z;
    float _e107 = inner_1.y;
    float _e109 = inner_1.w;
    float _e112 = r_5.z;
    float _e114 = r_5.w;
    float4 down = float4(_e92, (_e94 + max(_e96, _e98)), (_e102 + _e104), ((_e107 + _e109) - max(_e112, _e114)));
    float2 a_9 = max((across_2.zw - across_2.xy), (0.0).xx);
    float2 d_8 = max((down.zw - down.xy), (0.0).xx);
    h_1 = down;
    if ((a_9.x * a_9.y) >= (d_8.x * d_8.y)) {
        h_1 = across_2;
    }
    float4 _e138 = inner_1;
    float4 _e139 = r_5;
    float4 _e140 = h_1;
    const float4 _e141 = hollow_round(_e138, _e139, _e140);
    return _e141;
}

uint blur_level(float sigma)
{
    bool local_18 = (bool)0;

    if (!((sigma < 4.0))) {
        local_18 = (sigma > 170.66667);
    } else {
        local_18 = true;
    }
    bool _e9 = local_18;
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
    bool local_19 = (bool)0;
    bool local_20 = (bool)0;
    bool local_21 = (bool)0;
    bool local_22 = (bool)0;

    float sigma_5 = asfloat(tail.x);
    uint f_9 = ((tail.w >> BLUR_LEVEL_SHIFT) & 255u);
    const uint _e8 = blur_level(sigma_5);
    if (!((_e8 == f_9))) {
        if (_e8 < f_9) {
            local_20 = ((tail.w & BLUR_FLOOR) != 0u);
        } else {
            local_20 = false;
        }
        bool _e22 = local_20;
        local_19 = _e22;
    } else {
        local_19 = true;
    }
    bool _e24 = local_19;
    if (!(_e24)) {
        if (_e8 > f_9) {
            local_22 = ((tail.w & BLUR_CEIL) != 0u);
        } else {
            local_22 = false;
        }
        bool _e37 = local_22;
        local_21 = _e37;
    } else {
        local_21 = true;
    }
    bool open = local_21;
    if (!(open)) {
        return -1.0;
    }
    if (f_9 == 1u) {
        return sigma_5;
    }
    float ff_1 = float(f_9);
    if ((tail.w & 6u) != 0u) {
        return ff_1;
    }
    return sqrt(max(((((sigma_5 * sigma_5) / (ff_1 * ff_1)) - 0.33333334) - (1.0 / ((6.0 * ff_1) * ff_1))), 0.0));
}

Stop ConstructStop(float arg0, uint arg1) {
    Stop ret = (Stop)0;
    ret.offset = arg0;
    ret.color = arg1;
    return ret;
}

float4 gradient_reach(Varyings v_4, uint kind_1, float4 b_3)
{
    bool local_23 = (bool)0;
    float4 r_6 = (float4)0;
    bool local_24 = (bool)0;
    bool local_25 = (bool)0;
    bool local_26 = (bool)0;
    bool local_27 = (bool)0;
    uint i_5 = 0u;
    bool local_28 = (bool)0;
    bool local_29 = (bool)0;
    bool local_30 = (bool)0;
    bool local_31 = (bool)0;
    bool local_32 = (bool)0;
    bool local_33 = (bool)0;

    if (!(((v_4.aux1_.x & GRADIENT_RAMP) == 0u))) {
        local_23 = ((v_4.aux1_.x & 29u) != 0u);
    } else {
        local_23 = true;
    }
    bool _e19 = local_23;
    if (_e19) {
        return b_3;
    }
    const Stop _e25 = sprig_stop((v_4.tail.y + v_4.tail.w));
    float lo_6 = _e25.offset;
    float hi_6 = asfloat(_e25.color);
    r_6 = float4(b_3.zw, b_3.xy);
    if (kind_1 == RADIAL) {
        float2 size_7 = v_4.aux0_.zw;
        if (hi_6 < REACH_FAR) {
            local_24 = (size_7.x > 0.0);
        } else {
            local_24 = false;
        }
        bool _e45 = local_24;
        if (_e45) {
            local_25 = (size_7.y > 0.0);
        } else {
            local_25 = false;
        }
        bool _e52 = local_25;
        if (!(_e52)) {
            return b_3;
        }
        float2 e_5 = (size_7 * max(hi_6, 0.0));
        r_6 = float4((v_4.aux0_.xy - e_5), (v_4.aux0_.xy + e_5));
    } else {
        float2 s_3 = v_4.aux0_.xy;
        float2 d_9 = (v_4.aux0_.zw - s_3);
        float len2_ = dot(d_9, d_9);
        if (len2_ > 0.0) {
            if (!((hi_6 < REACH_FAR))) {
                local_27 = (lo_6 > -1e30);
            } else {
                local_27 = true;
            }
            bool _e82 = local_27;
            local_26 = _e82;
        } else {
            local_26 = false;
        }
        bool _e84 = local_26;
        if (!(_e84)) {
            return b_3;
        }
        uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
        bool loop_init_3 = true;
        while(true) {
            if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
            loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
            if (!loop_init_3) {
                uint _e211 = i_5;
                i_5 = (_e211 + 1u);
            }
            loop_init_3 = false;
            uint _e88 = i_5;
            if (_e88 < 4u) {
            } else {
                break;
            }
            {
                uint _e93 = i_5;
                if (!((_e93 == 1u))) {
                    uint _e99 = i_5;
                    local_28 = (_e99 == 2u);
                } else {
                    local_28 = true;
                }
                bool _e103 = local_28;
                uint _e107 = i_5;
                float2 a_10 = float2((_e103 ? b_3.z : b_3.x), ((_e107 >= 2u) ? b_3.w : b_3.y));
                uint _e114 = i_5;
                if (!((_e114 == 0u))) {
                    uint _e120 = i_5;
                    local_29 = (_e120 == 1u);
                } else {
                    local_29 = true;
                }
                bool _e124 = local_29;
                uint _e128 = i_5;
                if (!((_e128 == 1u))) {
                    uint _e134 = i_5;
                    local_30 = (_e134 == 2u);
                } else {
                    local_30 = true;
                }
                bool _e138 = local_30;
                float2 c_12 = float2((_e124 ? b_3.z : b_3.x), (_e138 ? b_3.w : b_3.y));
                float ta = (dot((a_10 - s_3), d_9) / len2_);
                float tc = (dot((c_12 - s_3), d_9) / len2_);
                if (ta >= lo_6) {
                    local_31 = (ta <= hi_6);
                } else {
                    local_31 = false;
                }
                bool _e152 = local_31;
                if (_e152) {
                    float4 _e153 = r_6;
                    float4 _e156 = r_6;
                    r_6 = float4(min(_e153.xy, a_10), max(_e156.zw, a_10));
                }
                if (abs(lo_6) < REACH_FAR) {
                    local_32 = (((ta - lo_6) * (tc - lo_6)) < 0.0);
                } else {
                    local_32 = false;
                }
                bool _e171 = local_32;
                if (_e171) {
                    float2 q_4 = (a_10 + ((c_12 - a_10) * ((lo_6 - ta) / (tc - ta))));
                    float4 _e178 = r_6;
                    float4 _e181 = r_6;
                    r_6 = float4(min(_e178.xy, q_4), max(_e181.zw, q_4));
                }
                if (abs(hi_6) < REACH_FAR) {
                    local_33 = (((ta - hi_6) * (tc - hi_6)) < 0.0);
                } else {
                    local_33 = false;
                }
                bool _e196 = local_33;
                if (_e196) {
                    float2 q_5 = (a_10 + ((c_12 - a_10) * ((hi_6 - ta) / (tc - ta))));
                    float4 _e203 = r_6;
                    float4 _e206 = r_6;
                    r_6 = float4(min(_e203.xy, q_5), max(_e206.zw, q_5));
                }
            }
        }
    }
    float4 _e213 = r_6;
    float4 _e220 = r_6;
    r_6 = float4(max((_e213.xy - (1.0).xx), b_3.xy), min((_e220.zw + (1.0).xx), b_3.zw));
    float4 _e228 = r_6;
    float4 _e230 = r_6;
    float4 _e232 = r_6;
    return float4(_e228.xy, max(_e230.zw, _e232.xy));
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

float fade_of(uint c_3)
{
    float a_2 = 1.0;
    uint k_7 = (uint)0;
    bool local_34 = (bool)0;
    float o = (float)0;

    const Clip _e3 = sprig_clip(c_3);
    k_7 = _e3.alpha;
    uint2 loop_bound_5 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_5 == uint2(0u, 0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
        uint _e6 = k_7;
        if (_e6 != 0u) {
            float _e11 = a_2;
            local_34 = (_e11 > 0.0);
        } else {
            local_34 = false;
        }
        bool _e15 = local_34;
        if (_e15) {
        } else {
            break;
        }
        {
            uint _e16 = k_7;
            const Clip _e17 = sprig_clip(_e16);
            o = _e17.rect.x;
            uint t_14 = (_e17.flags >> 16u);
            if (t_14 != 0u) {
                const Mix _e26 = track_mix(t_14);
                float start_7 = asfloat(_e26.a.x);
                o = clamp((start_7 + ((asfloat(_e26.b.x) - start_7) * _e26.e)), 0.0, 1.0);
            }
            float _e40 = a_2;
            float _e41 = o;
            a_2 = (_e40 * _e41);
            const Clip _e44 = sprig_clip(_e17.parent);
            k_7 = _e44.alpha;
        }
    }
    float _e46 = a_2;
    return _e46;
}

Varyings sprig_vertex(uint vi_1, Instance inst_1)
{
    uint kind_2 = (uint)0;
    Cold rest = (Cold)0;
    Varyings out_2 = (Varyings)0;
    bool local_35 = (bool)0;
    bool local_36 = (bool)0;
    bool local_37 = (bool)0;
    bool local_38 = (bool)0;
    bool local_39 = (bool)0;
    uint following = (uint)0;
    uint k_8 = (uint)0;
    float4 base_1 = (float4)0;
    bool local_40 = (bool)0;
    bool local_41 = (bool)0;
    bool local_42 = (bool)0;
    bool local_43 = (bool)0;
    bool local_44 = (bool)0;
    bool shut = false;
    bool local_45 = (bool)0;
    float4 b_4 = (float4)0;
    bool local_46 = (bool)0;
    uint quad = (uint)0;
    bool local_47 = (bool)0;
    bool local_48 = (bool)0;
    float2 p_2 = (float2)0;
    float4 h_2 = (float4)0;
    bool flat = (bool)0;
    bool local_49 = (bool)0;
    bool local_50 = (bool)0;
    bool local_51 = (bool)0;

    kind_2 = (inst_1.head.x & 65535u);
    uint follows = (inst_1.head.x >> 16u);
    uint more = inst_1.head.w;
    uint _e14 = kind_2;
    if (_e14 == BARE_GLYPH) {
        kind_2 = GLYPH;
        rest.aux0_ = float4(float((more & 65535u)), float((more >> 16u)), 0.0, 0.0);
    } else {
        const Cold _e28 = sprig_cold(more);
        rest = _e28;
    }
    out_2.rect = inst_1.rect;
    float4 _e34 = rest.radii;
    out_2.radii = _e34;
    float4 _e37 = rest.aux0_;
    out_2.aux0_ = _e37;
    uint4 _e40 = rest.aux1_;
    out_2.aux1_ = _e40;
    uint _e43 = kind_2;
    out_2.head = uint4(inst_1.color, _e43, inst_1.head.yz);
    uint4 _e49 = rest.tail;
    out_2.tail = _e49;
    out_2.tile_gap = (0.0).xx;
    uint _e53 = kind_2;
    if (!((_e53 == LINEAR))) {
        uint _e59 = kind_2;
        local_35 = (_e59 == RADIAL);
    } else {
        local_35 = true;
    }
    bool _e63 = local_35;
    if (!(_e63)) {
        uint _e67 = kind_2;
        local_36 = (_e67 == CONIC);
    } else {
        local_36 = true;
    }
    bool gradient = local_36;
    if (gradient) {
        uint _e76 = rest.aux1_.x;
        local_37 = ((_e76 & TILE_GAPS) != 0u);
    } else {
        local_37 = false;
    }
    bool _e82 = local_37;
    if (!(_e82)) {
        uint _e86 = kind_2;
        if (_e86 == IMAGE) {
            uint _e93 = rest.aux1_.z;
            local_39 = ((_e93 & IMAGE_GAPS) != 0u);
        } else {
            local_39 = false;
        }
        bool _e99 = local_39;
        local_38 = _e99;
    } else {
        local_38 = true;
    }
    bool _e101 = local_38;
    if (_e101) {
        const Cold _e105 = sprig_cold((more + 1u));
        out_2.tile_gap = _e105.radii.xy;
    }
    following = follows;
    uint2 loop_bound_6 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_6 == uint2(0u, 0u))) { break; }
        loop_bound_6 -= uint2(loop_bound_6.y == 0u, 1u);
        uint _e109 = following;
        if (_e109 == 0u) {
            break;
        }
        uint binding_index_1 = following;
        const Track _e113 = track(binding_index_1);
        uint _e114 = following;
        k_8 = _e114;
        base_1 = inst_1.rect;
        following = 0u;
        if ((_e113.head.x & TRACK_BINDING) != 0u) {
            k_8 = _e113.head.y;
            following = _e113.head.z;
            base_1 = asfloat(_e113.a);
        }
        uint _e131 = k_8;
        const Track _e132 = track(_e131);
        if ((_e132.head.x & RADIUS_TRACK) != 0u) {
            const float4 _e139 = bound_radii(binding_index_1);
            uint _e140 = kind_2;
            if (_e140 == HOST) {
                uint _e144 = k_8;
                float4 _e145 = base_1;
                const float4 _e148 = track_radii(_e144, _e139, _e145, asfloat(_e113.b));
                out_2.radii = (_e148 * asfloat(_e113.head.w));
            } else {
                uint _e153 = kind_2;
                if (_e153 == SHADOW) {
                    uint _e160 = rest.tail.w;
                    local_40 = ((_e160 & SEAM_UNDERLAY) != 0u);
                } else {
                    local_40 = false;
                }
                bool _e166 = local_40;
                if (_e166) {
                    float4 bound = asfloat(_e113.b);
                    uint _e169 = k_8;
                    float4 _e170 = base_1;
                    const float4 _e171 = track_radii(_e169, _e139, _e170, bound);
                    float2 lo_7 = max((inst_1.rect.xy - bound.xy), (0.0).xx);
                    float2 hi_7 = max((((bound.xy + bound.zw) - inst_1.rect.xy) - inst_1.rect.zw), (0.0).xx);
                    float4 dx = float4(lo_7.x, hi_7.x, hi_7.x, lo_7.x);
                    float4 dy = float4(lo_7.y, lo_7.y, hi_7.y, hi_7.y);
                    const Cold _e201 = track_extra(binding_index_1);
                    float4 own = _e201.radii;
                    out_2.radii = max(max(own, (((_e171 - dx) - dy) - sqrt(((2.0 * dx) * dy)))), (0.0).xxxx);
                    uint _e216 = k_8;
                    float4 _e217 = base_1;
                    float4 _e219 = rest.aux0_;
                    const float4 _e220 = track_radii(_e216, _e139, _e217, _e219);
                    out_2.aux1_ = asuint(_e220);
                } else {
                    uint _e222 = kind_2;
                    if (_e222 == SHADOW) {
                        uint _e225 = k_8;
                        float4 _e226 = base_1;
                        float4 _e227 = base_1;
                        const float4 _e228 = track_radii(_e225, _e139, _e226, _e227);
                        float _e232 = base_1.z;
                        float spread_1 = ((inst_1.rect.z - _e232) * 0.5);
                        const float4 _e237 = outset_radii(_e228, spread_1);
                        out_2.radii = _e237;
                        uint _e239 = k_8;
                        float4 _e240 = base_1;
                        float4 _e242 = rest.aux0_;
                        const float4 _e243 = track_radii(_e239, _e139, _e240, _e242);
                        out_2.aux1_ = asuint(_e243);
                    } else {
                        uint _e246 = k_8;
                        float4 _e247 = base_1;
                        const float4 _e249 = track_radii(_e246, _e139, _e247, inst_1.rect);
                        out_2.radii = _e249;
                        uint _e250 = kind_2;
                        if (_e250 == INSET) {
                            float _e255 = rest.aux0_.z;
                            float spread_2 = ((_e255 - inst_1.rect.z) * 0.5);
                            float4 _e263 = out_2.radii;
                            const float4 _e264 = outset_radii(_e263, spread_2);
                            out_2.aux1_ = asuint(_e264);
                        }
                    }
                }
            }
        } else {
            uint _e266 = k_8;
            const Mix _e267 = track_mix(_e266);
            float e_6 = _e267.e;
            uint _e269 = k_8;
            const Track _e270 = track(_e269);
            if ((_e270.head.x & SHADOW_TRACK) != 0u) {
                float4 a_11 = asfloat(_e267.a);
                float4 s_4 = (a_11 + ((asfloat(_e267.b) - a_11) * e_6));
                bool present_a = ((_e267.extra_a.y & 1u) != 0u);
                bool present_b = ((_e267.extra_b.y & 1u) != 0u);
                if (!(!(present_a))) {
                    if (present_b) {
                        local_42 = (e_6 >= 0.5);
                    } else {
                        local_42 = false;
                    }
                    bool _e305 = local_42;
                    local_41 = _e305;
                } else {
                    local_41 = true;
                }
                bool use_b = local_41;
                uint flags_5 = (use_b ? _e267.extra_b.y : _e267.extra_a.y);
                bool inset_1 = ((flags_5 & 2u) != 0u);
                if (!(present_a)) {
                    local_43 = present_b;
                } else {
                    local_43 = true;
                }
                bool _e321 = local_43;
                if (_e321) {
                    uint _e324 = kind_2;
                    local_44 = (inset_1 == (_e324 == INSET));
                } else {
                    local_44 = false;
                }
                bool visible_shadow = local_44;
                const uint _e337 = mix_color(_e267.extra_a.x, _e267.extra_b.x, e_6);
                out_2.head.x = (visible_shadow ? _e337 : 0u);
                out_2.tail.x = asuint((max(s_4.z, 0.0) * 0.5));
                uint _e350 = kind_2;
                float spread_3 = ((_e350 == INSET) ? -(s_4.w) : s_4.w);
                float4 _e355 = out_2.rect;
                float4 _e362 = out_2.rect;
                float4 r_10 = float4(((_e355.xy + s_4.xy) - (spread_3).xx), max((_e362.zw + ((2.0 * spread_3)).xx), (0.0).xx));
                float4 _e373 = out_2.radii;
                const float4 _e374 = outset_radii(_e373, spread_3);
                uint _e375 = kind_2;
                if (_e375 == INSET) {
                    out_2.aux0_ = r_10;
                    out_2.aux1_ = asuint(_e374);
                } else {
                    out_2.rect = r_10;
                    out_2.radii = _e374;
                }
            } else {
                uint _e383 = k_8;
                const Track _e384 = track(_e383);
                if ((_e384.head.x & FILTER_TRACK) != 0u) {
                    float4 a_12 = asfloat(_e267.a);
                    float4 value_1 = (a_12 + ((asfloat(_e267.b) - a_12) * e_6));
                    uint _e398 = kind_2;
                    if (_e398 == BLUR) {
                        out_2.tail.x = asuint(max(value_1.x, 0.0));
                    } else {
                        uint _e407 = kind_2;
                        if (_e407 == LAYER) {
                            float4 _e412 = out_2.rect;
                            float4 _e425 = out_2.rect;
                            out_2.rect = float4((_e412.xy + (sign(value_1.yz) * floor((abs(value_1.yz) + (0.5).xx)))), _e425.zw);
                            uint _e428 = k_8;
                            const Track _e429 = track(_e428);
                            if ((_e429.head.x & FILTER_TINT) != 0u) {
                                const uint _e442 = mix_color(_e267.extra_a.x, _e267.extra_b.x, e_6);
                                out_2.head.x = _e442;
                                uint _e445 = out_2.tail.w;
                                out_2.tail.w = (_e445 | LAYER_TINT);
                            }
                        }
                    }
                } else {
                    uint _e448 = kind_2;
                    if (_e448 == LAYER) {
                        float a_13 = asfloat(_e267.a.x);
                        out_2.tail.x = asuint(clamp((a_13 + ((asfloat(_e267.b.x) - a_13) * e_6)), 0.0, 1.0));
                    } else {
                        uint _e466 = kind_2;
                        if (_e466 == BORDER) {
                            uint _e469 = k_8;
                            const Track _e470 = track(_e469);
                            if ((_e470.head.x & BORDER_COLOR_TRACK) != 0u) {
                                uint _e479 = out_2.tail.w;
                                if ((_e479 & ONE_COLOR) != 0u) {
                                    uint _e487 = out_2.head.x;
                                    out_2.aux1_ = (_e487).xxxx;
                                }
                                uint _e489 = k_8;
                                const Track _e490 = track(_e489);
                                uint side_2 = ((_e490.head.x >> BORDER_SIDE_SHIFT) & 3u);
                                const uint _e501 = mix_color(_e267.a.x, _e267.b.x, e_6);
                                bool should_continue = false;
                                switch(side_2) {
                                    case 0u: {
                                        out_2.aux1_.x = _e501;
                                        break;
                                    }
                                    case 1u: {
                                        out_2.aux1_.y = _e501;
                                        break;
                                    }
                                    case 2u: {
                                        out_2.aux1_.z = _e501;
                                        break;
                                    }
                                    default: {
                                        out_2.aux1_.w = _e501;
                                        break;
                                    }
                                }
                            } else {
                                const uint _e515 = mix_color(_e267.a.x, _e267.b.x, e_6);
                                const uint _e520 = mix_color(_e267.a.y, _e267.b.y, e_6);
                                const uint _e525 = mix_color(_e267.a.z, _e267.b.z, e_6);
                                const uint _e530 = mix_color(_e267.a.w, _e267.b.w, e_6);
                                out_2.aux1_ = uint4(_e515, _e520, _e525, _e530);
                            }
                            uint _e534 = out_2.tail.w;
                            out_2.tail.w = (_e534 & 4294967279u);
                        } else {
                            const uint _e543 = mix_color(_e267.a.x, _e267.b.x, e_6);
                            out_2.head.x = _e543;
                        }
                    }
                }
            }
        }
    }
    uint _e546 = kind_2;
    if (_e546 == BLUR) {
        uint _e553 = out_2.tail.w;
        local_45 = ((_e553 & BLUR_GATED) != 0u);
    } else {
        local_45 = false;
    }
    bool _e559 = local_45;
    if (_e559) {
        uint4 _e561 = out_2.tail;
        const float _e562 = gated_blur(_e561);
        shut = (_e562 < 0.0);
        out_2.tail.x = asuint(_e562);
    }
    float4 _e569 = out_2.rect;
    float4 _e572 = out_2.rect;
    float4 _e575 = out_2.rect;
    b_4 = float4(_e569.xy, (_e572.xy + _e575.zw));
    uint _e580 = kind_2;
    if (_e580 == SHADOW) {
        uint _e585 = out_2.tail.x;
        float pad = ((3.0 * asfloat(_e585)) + 1.0);
        float4 _e591 = b_4;
        b_4 = (_e591 + float4(-(pad), -(pad), pad, pad));
    }
    uint _e596 = kind_2;
    if (!((_e596 == LINEAR))) {
        uint _e602 = kind_2;
        local_46 = (_e602 == RADIAL);
    } else {
        local_46 = true;
    }
    bool _e606 = local_46;
    if (_e606) {
        Varyings _e607 = out_2;
        uint _e608 = kind_2;
        float4 _e609 = b_4;
        const float4 _e610 = gradient_reach(_e607, _e608, _e609);
        b_4 = _e610;
    }
    const float _e613 = fade_of(inst_1.head.y);
    quad = vi_1;
    if (vi_1 >= 4u) {
        quad = min((vi_1 - 4u), 3u);
    }
    uint _e621 = quad;
    uint _e625 = quad;
    float2 corner_3 = float2(float((_e621 & 1u)), float((_e625 >> 1u)));
    const Globals _e630 = sprig_globals();
    out_2.alpha = _e613;
    if (inst_1.head.z != 0u) {
        const Xform _e638 = xform(inst_1.head.z);
        if (_e638.t.w == PROJECTIVE) {
            const Rows _e643 = forward(_e638);
            float4 _e644 = b_4;
            const float _e646 = corner_reach(_e638, _e643, _e644.xy);
            float4 _e647 = b_4;
            const float _e649 = corner_reach(_e638, _e643, _e647.zy);
            float4 _e651 = b_4;
            const float _e653 = corner_reach(_e638, _e643, _e651.zw);
            float4 _e654 = b_4;
            const float _e656 = corner_reach(_e638, _e643, _e654.xw);
            float reach_1 = min(max(max(_e646, _e649), max(_e653, _e656)), MAX_PROJECTIVE_REACH);
            float4 _e661 = b_4;
            float4 grown = (_e661 + float4(-(reach_1), -(reach_1), reach_1, reach_1));
            float2 lp = lerp(grown.xy, grown.zw, corner_3);
            float w_3 = (((_e643.r2_.x * lp.x) + (_e643.r2_.y * lp.y)) + _e643.r2_.z);
            float x_19 = (((_e643.r0_.x * lp.x) + (_e643.r0_.y * lp.y)) + _e643.r0_.z);
            float y_2 = (((_e643.r1_.x * lp.x) + (_e643.r1_.y * lp.y)) + _e643.r1_.z);
            out_2.position = float4(((((x_19 - (_e630.origin.x * w_3)) / _e630.size.x) * 2.0) - w_3), -(((((y_2 - (_e630.origin.y * w_3)) / _e630.size.y) * 2.0) - w_3)), 0.0, w_3);
            if (!((_e613 <= 0.0))) {
                local_47 = (_e638.t.z <= 0.0);
            } else {
                local_47 = true;
            }
            bool _e739 = local_47;
            if (_e739) {
                out_2.position = float4(0.0, 0.0, 0.0, 1.0);
            }
            Varyings _e746 = out_2;
            const Varyings varyings = _e746;
            return varyings;
        }
    }
    float4 _e749 = b_4;
    const float4 _e750 = device_bounds(inst_1.head.z, _e749);
    b_4 = _e750;
    const Clip _e753 = sprig_clip(inst_1.head.y);
    float4 cb = _e753.bounds;
    float4 _e755 = b_4;
    float4 _e759 = b_4;
    b_4 = float4(max(_e755.xy, cb.xy), min(_e759.zw, cb.zw));
    float4 _e764 = b_4;
    float4 _e767 = b_4;
    b_4 = float4(floor(_e764.xy), ceil(_e767.zw));
    float4 _e771 = b_4;
    float4 _e773 = b_4;
    float4 _e775 = b_4;
    b_4 = float4(_e771.xy, max(_e773.zw, _e775.xy));
    if (!((_e613 <= 0.0))) {
        bool _e784 = shut;
        local_48 = _e784;
    } else {
        local_48 = true;
    }
    bool _e786 = local_48;
    if (_e786) {
        float4 _e787 = b_4;
        float4 _e789 = b_4;
        b_4 = float4(_e787.xy, _e789.xy);
    }
    float4 _e792 = b_4;
    float4 _e794 = b_4;
    p_2 = lerp(_e792.xy, _e794.zw, corner_3);
    if (vi_1 >= 4u) {
        uint _e800 = kind_2;
        Varyings _e801 = out_2;
        const float4 _e802 = hollow(_e800, _e801);
        h_2 = _e802;
        flat = (inst_1.head.z == 0u);
        bool _e809 = flat;
        if (!(_e809)) {
            const Xform _e813 = xform(inst_1.head.z);
            flat = (_e813.t.w == 0.0);
            float4 _e818 = h_2;
            h_2 = (_e818 + float4(_e813.t.xy, _e813.t.xy));
        }
        float4 _e825 = h_2;
        float4 _e831 = b_4;
        float4 _e834 = h_2;
        float4 _e840 = b_4;
        h_2 = float4(max((ceil(_e825.xy) + (1.0).xx), _e831.xy), min((floor(_e834.zw) - (1.0).xx), _e840.zw));
        bool _e844 = flat;
        if (_e844) {
            float _e848 = h_2.z;
            float _e850 = h_2.x;
            local_49 = (_e848 > _e850);
        } else {
            local_49 = false;
        }
        bool _e853 = local_49;
        if (_e853) {
            float _e857 = h_2.w;
            float _e859 = h_2.y;
            local_50 = (_e857 > _e859);
        } else {
            local_50 = false;
        }
        bool _e862 = local_50;
        if (_e862) {
            uint j = (vi_1 - 4u);
            uint c_13 = ((j >> 1u) & 3u);
            if (!((c_13 == 1u))) {
                local_51 = (c_13 == 2u);
            } else {
                local_51 = true;
            }
            bool _e877 = local_51;
            float2 at_7 = float2(float(_e877), float((c_13 >= 2u)));
            if ((j & 1u) != 0u) {
                float4 _e887 = h_2;
                float4 _e889 = h_2;
                p_2 = lerp(_e887.xy, _e889.zw, at_7);
            } else {
                float4 _e892 = b_4;
                float4 _e894 = b_4;
                p_2 = lerp(_e892.xy, _e894.zw, at_7);
            }
        }
    }
    float2 _e897 = p_2;
    float2 ndc = ((((_e897 - _e630.origin) / _e630.size) * 2.0) - (1.0).xx);
    out_2.position = float4(ndc.x, -(ndc.y), 0.0, 1.0);
    Varyings _e914 = out_2;
    const Varyings varyings_1 = _e914;
    return varyings_1;
}

float3 edge(float4 rect_1, float4 radii, float2 p_3)
{
    float r_7 = (float)0;
    bool local_52 = (bool)0;

    float2 h_4 = (rect_1.zw * 0.5);
    float2 q0_ = (p_3 - (rect_1.xy + h_4));
    if (q0_.x < 0.0) {
        r_7 = ((q0_.y < 0.0) ? radii.x : radii.w);
    } else {
        r_7 = ((q0_.y < 0.0) ? radii.y : radii.z);
    }
    float _e25 = r_7;
    r_7 = min(_e25, min(h_4.x, h_4.y));
    float _e32 = r_7;
    float2 q_6 = ((abs(q0_) - h_4) + (_e32).xx);
    float2 s_5 = float2(((q0_.x < 0.0) ? -1.0 : 1.0), ((q0_.y < 0.0) ? -1.0 : 1.0));
    if (q_6.x > 0.0) {
        local_52 = (q_6.y > 0.0);
    } else {
        local_52 = false;
    }
    bool _e57 = local_52;
    if (_e57) {
        float l_1 = sqrt(((q_6.x * q_6.x) + (q_6.y * q_6.y)));
        float _e66 = r_7;
        return float3((l_1 - _e66), ((s_5 * q_6) / (l_1).xx));
    }
    float _e75 = r_7;
    float d_10 = (max(q_6.x, q_6.y) - _e75);
    if (q_6.x > q_6.y) {
        return float3(d_10, s_5.x, 0.0);
    }
    return float3(d_10, 0.0, s_5.y);
}

float edge_coverage(float d_1, float2 n_2)
{
    float near = 1.0;

    float2 m_6 = abs(n_2);
    float a_14 = max(m_6.x, m_6.y);
    float b_8 = min(m_6.x, m_6.y);
    float flat_1 = ((a_14 - b_8) * 0.5);
    float end = ((a_14 + b_8) * 0.5);
    float t_15 = abs(d_1);
    if (t_15 <= flat_1) {
        near = (0.5 + (t_15 / a_14));
    } else {
        if (t_15 < end) {
            float u = (end - t_15);
            near = (1.0 - ((u * u) / ((2.0 * a_14) * b_8)));
        }
    }
    float _e31 = near;
    float _e34 = near;
    return ((d_1 <= 0.0) ? _e34 : (1.0 - _e31));
}

float coverage(float4 rect_2, float4 radii_1, float2 p_4)
{
    if (all((radii_1 <= (0.0).xxxx))) {
        float w_4 = clamp((min((p_4.x + 1.0), (rect_2.x + rect_2.z)) - max(p_4.x, rect_2.x)), 0.0, 1.0);
        float h_5 = clamp((min((p_4.y + 1.0), (rect_2.y + rect_2.w)) - max(p_4.y, rect_2.y)), 0.0, 1.0);
        return (w_4 * h_5);
    }
    const float3 _e39 = edge(rect_2, radii_1, (p_4 + (0.5).xx));
    const float _e42 = edge_coverage(_e39.x, _e39.yz);
    return _e42;
}

float affine_edge_coverage(float d_2, float2 g)
{
    float len2_1 = ((g.x * g.x) + (g.y * g.y));
    if (len2_1 <= 0.0) {
        return 0.0;
    }
    float k_15 = (1.0 / sqrt(len2_1));
    const float _e17 = edge_coverage((d_2 * k_15), (g * k_15));
    return _e17;
}

float coverage_x(float4 rect_3, float4 radii_2, uint x_5, float2 p_5)
{
    if (x_5 == 0u) {
        const float _e6 = coverage(rect_3, radii_2, p_5);
        return _e6;
    }
    const Xform _e7 = xform(x_5);
    if (_e7.t.w == 0.0) {
        const float _e15 = coverage(rect_3, radii_2, (p_5 - _e7.t.xy));
        return _e15;
    }
    if (_e7.t.w == PROJECTIVE) {
        const PixelFrame _e23 = frame(_e7, (p_5 + (0.5).xx));
        if (_e23.w <= 0.0) {
            return 0.0;
        }
        const float3 _e29 = edge(rect_3, radii_2, _e23.l);
        float2 pg = float2(((_e23.j.x * _e29.y) + (_e23.j.y * _e29.z)), ((_e23.j.z * _e29.y) + (_e23.j.w * _e29.z)));
        float plen = sqrt(((pg.x * pg.x) + (pg.y * pg.y)));
        if (!((plen > 0.0))) {
            return 0.0;
        }
        const float _e65 = edge_coverage((_e29.x / plen), (pg / (plen).xx));
        return _e65;
    }
    const float2 _e69 = local(x_5, (p_5 + (0.5).xx));
    const float3 _e70 = edge(rect_3, radii_2, _e69);
    const float _e91 = affine_edge_coverage(_e70.x, float2(((_e7.im.x * _e70.y) + (_e7.im.y * _e70.z)), ((_e7.im.z * _e70.y) + (_e7.im.w * _e70.z))));
    return _e91;
}

float joined_coverage(float4 rect_4, float4 radii_3, uint flags_1, uint x_6, float2 p_6, float2 lc)
{
    float4 j_1 = float4(min(((flags_1).xxxx & uint4(1u, 2u, 4u, 8u)), (1u).xxxx));
    float4 inside = float4(step(rect_4.y, lc.y), (1.0 - step((rect_4.x + rect_4.z), lc.x)), (1.0 - step((rect_4.y + rect_4.w), lc.y)), step(rect_4.x, lc.x));
    float4 keep = lerp((1.0).xxxx, inside, j_1);
    float4 g_4 = (j_1 * JOIN_PAST);
    float4 grown_1 = float4((rect_4.x - g_4.w), (rect_4.y - g_4.x), ((rect_4.z + g_4.y) + g_4.w), ((rect_4.w + g_4.x) + g_4.z));
    const float _e67 = coverage_x(grown_1, radii_3, x_6, p_6);
    return ((((keep.x * keep.y) * keep.z) * keep.w) * _e67);
}

float fill_coverage(float4 rect_5, float4 radii_4, uint flags_2, uint x_7, float2 p_7, float2 lc_1)
{
    uint joins = (naga_div(flags_2, FILL_JOIN_TOP) & 15u);
    if (joins == 0u) {
        const float _e12 = coverage_x(rect_5, radii_4, x_7, p_7);
        return _e12;
    }
    const float _e13 = joined_coverage(rect_5, radii_4, joins, x_7, p_7, lc_1);
    return _e13;
}

bool host_masked(float4 radii_5, float alpha, uint clip_)
{
    bool local_53 = (bool)0;
    uint i_7 = (uint)0;
    bool local_54 = (bool)0;
    bool local_55 = (bool)0;

    if (!((alpha < 1.0))) {
        local_53 = (max(max(radii_5.x, radii_5.y), max(radii_5.z, radii_5.w)) > 0.0);
    } else {
        local_53 = true;
    }
    bool _e18 = local_53;
    if (_e18) {
        return true;
    }
    i_7 = clip_;
    uint2 loop_bound_7 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_7 == uint2(0u, 0u))) { break; }
        loop_bound_7 -= uint2(loop_bound_7.y == 0u, 1u);
        uint _e21 = i_7;
        if (_e21 != 0u) {
        } else {
            break;
        }
        {
            uint _e24 = i_7;
            const Clip _e25 = sprig_clip(_e24);
            if ((_e25.flags & FADES) == 0u) {
                if (!((_e25.radii.w < 0.0))) {
                    if (_e25.xform != 0u) {
                        const Xform _e44 = xform(_e25.xform);
                        local_55 = (_e44.t.w != 0.0);
                    } else {
                        local_55 = false;
                    }
                    bool _e50 = local_55;
                    local_54 = _e50;
                } else {
                    local_54 = true;
                }
                bool _e52 = local_54;
                if (_e52) {
                    return true;
                }
                float4 r_11 = _e25.radii;
                if (max(max(r_11.x, r_11.y), max(r_11.z, r_11.w)) > 0.0) {
                    return true;
                }
            }
            i_7 = _e25.parent;
        }
    }
    return false;
}

float2 stop_pair(uint i_8)
{
    const Stop _e1 = sprig_stop(i_8);
    return float2(_e1.offset, asfloat(_e1.color));
}

float cut_coverage(uint at_1, uint n_3, uint edges, uint x_8, float2 p_8)
{
    float area = 0.0;
    float2 a_3 = (float2)0;
    uint i_9 = 2u;
    float v_5 = 1.0;
    float2 prev = (float2)0;
    uint i_10 = 0u;
    float edge_1 = (float)0;
    bool local_56 = (bool)0;
    bool local_57 = (bool)0;
    bool local_58 = (bool)0;
    bool local_59 = (bool)0;

    if (n_3 < 3u) {
        return 0.0;
    }
    const Xform _e8 = xform(x_8);
    const float2 _e9 = stop_pair(at_1);
    const float2 _e10 = to_device(_e8, _e9);
    const float2 _e15 = stop_pair((at_1 + 1u));
    const float2 _e16 = to_device(_e8, _e15);
    a_3 = _e16;
    uint2 loop_bound_8 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_8 == uint2(0u, 0u))) { break; }
        loop_bound_8 -= uint2(loop_bound_8.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e46 = i_9;
            i_9 = (_e46 + 1u);
        }
        loop_init_4 = false;
        uint _e20 = i_9;
        if (_e20 < n_3) {
        } else {
            break;
        }
        {
            uint _e22 = i_9;
            const float2 _e24 = stop_pair((at_1 + _e22));
            const float2 _e25 = to_device(_e8, _e24);
            float _e26 = area;
            float _e28 = a_3.x;
            float _e39 = a_3.y;
            area = (_e26 + (((_e28 - _e10.x) * (_e25.y - _e10.y)) - ((_e25.x - _e10.x) * (_e39 - _e10.y))));
            a_3 = _e25;
        }
    }
    float _e48 = area;
    if (_e48 == 0.0) {
        return 0.0;
    }
    float _e52 = area;
    float turn = ((_e52 > 0.0) ? 1.0 : -1.0);
    float2 c_14 = (p_8 + (0.5).xx);
    prev = _e10;
    uint2 loop_bound_9 = uint2(4294967295u, 4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (all(loop_bound_9 == uint2(0u, 0u))) { break; }
        loop_bound_9 -= uint2(loop_bound_9.y == 0u, 1u);
        if (!loop_init_5) {
            uint _e169 = i_10;
            i_10 = (_e169 + 1u);
        }
        loop_init_5 = false;
        uint _e66 = i_10;
        if (_e66 < n_3) {
        } else {
            break;
        }
        {
            uint _e68 = i_10;
            const float2 _e73 = stop_pair((at_1 + naga_mod((_e68 + 1u), n_3)));
            const float2 _e74 = to_device(_e8, _e73);
            float2 _e75 = prev;
            float2 e_7 = (_e74 - _e75);
            float len_2 = sqrt(((e_7.x * e_7.x) + (e_7.y * e_7.y)));
            if (len_2 > 0.0) {
                float2 m_7 = float2(((-(e_7.y) * turn) / len_2), ((e_7.x * turn) / len_2));
                float _e97 = prev.x;
                float _e103 = prev.y;
                float d_11 = (((c_14.x - _e97) * m_7.x) + ((c_14.y - _e103) * m_7.y));
                uint _e109 = i_10;
                uint mode = ((edges >> (2u * _e109)) & 3u);
                edge_1 = 0.0;
                if (mode == 0u) {
                    if (!((d_11 > 0.0))) {
                        if (d_11 == 0.0) {
                            if (!((m_7.x > 0.0))) {
                                if (m_7.x == 0.0) {
                                    local_59 = (m_7.y > 0.0);
                                } else {
                                    local_59 = false;
                                }
                                bool _e142 = local_59;
                                local_58 = _e142;
                            } else {
                                local_58 = true;
                            }
                            bool _e144 = local_58;
                            local_57 = _e144;
                        } else {
                            local_57 = false;
                        }
                        bool _e146 = local_57;
                        local_56 = _e146;
                    } else {
                        local_56 = true;
                    }
                    bool _e148 = local_56;
                    if (_e148) {
                        edge_1 = 1.0;
                    }
                } else {
                    if (mode == 1u) {
                        if ((d_11 + (0.5 * (abs(m_7.x) + abs(m_7.y)))) > 0.0) {
                            edge_1 = 1.0;
                        }
                    } else {
                        const float _e164 = edge_coverage(-(d_11), m_7);
                        edge_1 = _e164;
                    }
                }
                float _e165 = v_5;
                float _e166 = edge_1;
                v_5 = min(_e165, _e166);
            }
            prev = _e74;
        }
    }
    float _e171 = v_5;
    return _e171;
}

float mean_clamped(float u0_, float u1_)
{
    float lo_8 = min(u0_, u1_);
    float hi_8 = max(u0_, u1_);
    if (hi_8 <= 0.0) {
        return 0.0;
    }
    if (lo_8 >= 1.0) {
        return 1.0;
    }
    float span_1 = (hi_8 - lo_8);
    if (span_1 < 1e-6) {
        return clamp((0.5 * (lo_8 + hi_8)), 0.0, 1.0);
    }
    float t0_2 = clamp((-(lo_8) / span_1), 0.0, 1.0);
    float t1_1 = clamp(((1.0 - lo_8) / span_1), 0.0, 1.0);
    return ((((t1_1 - t0_2) * 0.5) * (max(lo_8, 0.0) + min(hi_8, 1.0))) + (1.0 - t1_1));
}

float edge_area(float2 p0_, float2 p1_, float2 p_9)
{
    float dir = 1.0;
    float2 a_4 = (float2)0;
    float2 b_5 = (float2)0;

    if (p0_.y == p1_.y) {
        return 0.0;
    }
    a_4 = p0_;
    b_5 = p1_;
    if (p0_.y > p1_.y) {
        dir = -1.0;
        a_4 = p1_;
        b_5 = p0_;
    }
    float _e16 = a_4.y;
    float y0_ = max(_e16, p_9.y);
    float _e20 = b_5.y;
    float y1_ = min(_e20, (p_9.y + 1.0));
    if (y1_ <= y0_) {
        return 0.0;
    }
    float2 _e27 = b_5;
    float2 _e28 = a_4;
    float2 d_12 = (_e27 - _e28);
    float _e31 = a_4.x;
    float _e33 = a_4.y;
    float x0_ = (_e31 + (((y0_ - _e33) / d_12.y) * d_12.x));
    float _e41 = a_4.x;
    float _e43 = a_4.y;
    float x1_ = (_e41 + (((y1_ - _e43) / d_12.y) * d_12.x));
    float _e50 = dir;
    const float _e61 = mean_clamped(((p_9.x + 1.0) - x0_), ((p_9.x + 1.0) - x1_));
    return ((_e50 * (y1_ - y0_)) * _e61);
}

float naga_mod(float lhs, float rhs) {
    return lhs - rhs * trunc(lhs / rhs);
}

float polygon_coverage(uint at_2, uint n_4, bool even_odd, uint x_9, float2 p_10)
{
    float2 prev_1 = (float2)0;
    float a_5 = 0.0;
    uint i_11 = 0u;

    if (n_4 == 0u) {
        return 0.0;
    }
    const Xform _e8 = xform(x_9);
    const float2 _e12 = stop_pair(((at_2 + n_4) - 1u));
    const float2 _e13 = to_device(_e8, _e12);
    prev_1 = _e13;
    uint2 loop_bound_10 = uint2(4294967295u, 4294967295u);
    bool loop_init_6 = true;
    while(true) {
        if (all(loop_bound_10 == uint2(0u, 0u))) { break; }
        loop_bound_10 -= uint2(loop_bound_10.y == 0u, 1u);
        if (!loop_init_6) {
            uint _e30 = i_11;
            i_11 = (_e30 + 1u);
        }
        loop_init_6 = false;
        uint _e19 = i_11;
        if (_e19 < n_4) {
        } else {
            break;
        }
        {
            uint _e21 = i_11;
            const float2 _e23 = stop_pair((at_2 + _e21));
            const float2 _e24 = to_device(_e8, _e23);
            float _e25 = a_5;
            float2 _e26 = prev_1;
            const float _e27 = edge_area(_e26, _e24, p_10);
            a_5 = (_e25 + _e27);
            prev_1 = _e24;
        }
    }
    if (!(even_odd)) {
        float _e33 = a_5;
        return min(abs(_e33), 1.0);
    }
    float _e37 = a_5;
    float s_6 = naga_mod(abs(_e37), 2.0);
    return ((s_6 > 1.0) ? (2.0 - s_6) : s_6);
}

float3 ellipse_edge(float2 c_4, float2 r_8, float2 p_11)
{
    float2 u_1 = ((p_11 - c_4) / r_8);
    float2 g_5 = (u_1 / r_8);
    float k1_ = sqrt(((u_1.x * u_1.x) + (u_1.y * u_1.y)));
    float k2_ = sqrt(((g_5.x * g_5.x) + (g_5.y * g_5.y)));
    if (k2_ <= 0.0) {
        return float3(-(min(r_8.x, r_8.y)), 1.0, 0.0);
    }
    return float3(((k1_ * (k1_ - 1.0)) / k2_), (g_5 / (k2_).xx));
}

float shape_coverage(uint kind_3, uint at_3, bool matrix_, uint x_10, float2 p_12)
{
    float4 radii_6 = (0.0).xxxx;
    uint m_1 = (uint)0;
    float2 l = (float2)0;
    float4 s_2 = float4(1.0, 0.0, 0.0, 1.0);
    float3 e_2 = (float3)0;
    bool local_60 = (bool)0;
    float2 g_1 = (float2)0;

    const float2 _e5 = stop_pair(at_3);
    const float2 _e8 = stop_pair((at_3 + 1u));
    float4 rect_13 = float4(_e5, _e8);
    m_1 = (at_3 + 2u);
    if (kind_3 == PART_ROUNDED) {
        const float2 _e20 = stop_pair((at_3 + 2u));
        const float2 _e23 = stop_pair((at_3 + 3u));
        radii_6 = float4(_e20, _e23);
        m_1 = (at_3 + 4u);
        if (!(matrix_)) {
            float4 _e28 = radii_6;
            const float _e29 = coverage_x(rect_13, _e28, x_10, p_12);
            return _e29;
        }
    }
    const Xform _e30 = xform(x_10);
    bool moves = (_e30.t.w == 0.0);
    const float2 _e38 = local(x_10, (p_12 + (0.5).xx));
    l = _e38;
    if (moves) {
        l = ((p_12 - _e30.t.xy) + (0.5).xx);
    }
    if (matrix_) {
        uint _e52 = m_1;
        const float2 _e53 = stop_pair(_e52);
        uint _e54 = m_1;
        const float2 _e57 = stop_pair((_e54 + 1u));
        s_2 = float4(_e53, _e57);
        uint _e59 = m_1;
        const float2 _e62 = stop_pair((_e59 + 2u));
        float _e64 = s_2.x;
        float _e66 = l.x;
        float _e69 = s_2.z;
        float _e71 = l.y;
        float _e77 = s_2.y;
        float _e79 = l.x;
        float _e82 = s_2.w;
        float _e84 = l.y;
        l = float2((((_e64 * _e66) + (_e69 * _e71)) + _e62.x), (((_e77 * _e79) + (_e82 * _e84)) + _e62.y));
    }
    if (kind_3 == PART_ROUNDED) {
        float4 _e93 = radii_6;
        float2 _e94 = l;
        const float3 _e95 = edge(rect_13, _e93, _e94);
        e_2 = _e95;
    } else {
        float2 _e96 = l;
        const float3 _e97 = ellipse_edge(_e5, _e8, _e96);
        e_2 = _e97;
    }
    if (!(matrix_)) {
        local_60 = moves;
    } else {
        local_60 = false;
    }
    bool _e102 = local_60;
    if (_e102) {
        float _e104 = e_2.x;
        float3 _e105 = e_2;
        const float _e107 = edge_coverage(_e104, _e105.yz);
        return _e107;
    }
    float _e109 = s_2.x;
    float _e111 = e_2.y;
    float _e114 = s_2.y;
    float _e116 = e_2.z;
    float _e120 = s_2.z;
    float _e122 = e_2.y;
    float _e125 = s_2.w;
    float _e127 = e_2.z;
    float2 n_10 = float2(((_e109 * _e111) + (_e114 * _e116)), ((_e120 * _e122) + (_e125 * _e127)));
    g_1 = n_10;
    if (!(moves)) {
        g_1 = float2(((_e30.im.x * n_10.x) + (_e30.im.y * n_10.y)), ((_e30.im.z * n_10.x) + (_e30.im.w * n_10.y)));
    }
    float _e153 = e_2.x;
    float2 _e154 = g_1;
    const float _e155 = affine_edge_coverage(_e153, _e154);
    return _e155;
}

uint naga_f2u32(float value) {
    return uint(clamp(value, 0.0, 4294967000.0));
}

float exact_clip(Clip k_9, float2 p_13)
{
    uint at_4 = (uint)0;
    float c_5 = 0.0;
    uint i_12 = 0u;
    float v_6 = (float)0;
    uint next = (uint)0;

    at_4 = naga_f2u32(k_9.radii.x);
    uint parts = naga_f2u32(k_9.radii.y);
    uint2 loop_bound_11 = uint2(4294967295u, 4294967295u);
    bool loop_init_7 = true;
    while(true) {
        if (all(loop_bound_11 == uint2(0u, 0u))) { break; }
        loop_bound_11 -= uint2(loop_bound_11.y == 0u, 1u);
        if (!loop_init_7) {
            uint _e120 = i_12;
            i_12 = (_e120 + 1u);
        }
        loop_init_7 = false;
        uint _e13 = i_12;
        if (_e13 < parts) {
        } else {
            break;
        }
        {
            uint _e15 = at_4;
            const Stop _e16 = sprig_stop(_e15);
            uint word = _e16.color;
            uint kind_8 = (word & 3u);
            bool matrix_1 = ((word & PART_MATRIX) != 0u);
            v_6 = 0.0;
            uint _e26 = at_4;
            next = (_e26 + 1u);
            if (kind_8 == PART_POLYGON) {
                uint count_6 = (word >> 16u);
                if ((word & PART_WHOLE) != 0u) {
                    uint _e38 = at_4;
                    uint _e41 = at_4;
                    const Stop _e44 = sprig_stop((_e41 + 1u));
                    const float _e47 = cut_coverage((_e38 + 2u), count_6, _e44.color, k_9.xform, p_13);
                    v_6 = _e47;
                    uint _e48 = at_4;
                    next = ((_e48 + 2u) + count_6);
                } else {
                    uint _e52 = at_4;
                    const float _e60 = polygon_coverage((_e52 + 1u), count_6, ((word & PART_EVEN_ODD) != 0u), k_9.xform, p_13);
                    v_6 = _e60;
                    uint _e61 = at_4;
                    next = ((_e61 + 1u) + count_6);
                }
            } else {
                if (kind_8 != 0u) {
                    uint _e67 = at_4;
                    const float _e71 = shape_coverage(kind_8, (_e67 + 1u), matrix_1, k_9.xform, p_13);
                    v_6 = _e71;
                    uint _e72 = at_4;
                    next = ((_e72 + ((kind_8 == PART_ROUNDED) ? 5u : 3u)) + (matrix_1 ? 3u : 0u));
                }
            }
            if ((word & PART_INVERTED) != 0u) {
                float _e87 = v_6;
                v_6 = (1.0 - _e87);
            }
            float _e90 = v_6;
            v_6 = (_e90 * _e16.offset);
            uint op = ((word >> 5u) & 3u);
            if (op == 0u) {
                float _e99 = c_5;
                float _e100 = v_6;
                c_5 = max(_e99, _e100);
            } else {
                if (op == 1u) {
                    float _e104 = c_5;
                    float _e105 = v_6;
                    c_5 = (_e104 * (1.0 - _e105));
                } else {
                    if (op == 2u) {
                        float _e111 = c_5;
                        float _e112 = v_6;
                        c_5 = min(_e111, _e112);
                    } else {
                        float _e114 = c_5;
                        float _e115 = v_6;
                        c_5 = abs((_e114 - _e115));
                    }
                }
            }
            uint _e118 = next;
            at_4 = _e118;
        }
    }
    float _e122 = c_5;
    return _e122;
}

int2 naga_f2i32(float2 value) {
    return int2(clamp(value, -2147483600.0, 2147483500.0));
}

float mask_texel(float2 base_2, float2 size, float2 i_13)
{
    bool local_61 = (bool)0;

    if (!(any((i_13 < (0.0).xx)))) {
        local_61 = any((i_13 >= size));
    } else {
        local_61 = true;
    }
    bool _e13 = local_61;
    if (_e13) {
        return 0.0;
    }
    const float _e17 = sprig_atlas(naga_f2i32((base_2 + i_13)));
    return _e17;
}

float clip_mask(Clip k_10, float2 p_15)
{
    float s_7 = max(k_10.radii.z, 1.0);
    const float2 _e10 = local(k_10.xform, (p_15 + (0.5).xx));
    float2 u_2 = (((_e10 - k_10.rect.xy) / (s_7).xx) - (0.5).xx);
    float2 i_26 = floor(u_2);
    float2 f_10 = (u_2 - i_26);
    float2 base_4 = k_10.radii.xy;
    float2 size_8 = (k_10.rect.zw / (s_7).xx);
    const float _e27 = mask_texel(base_4, size_8, i_26);
    const float _e32 = mask_texel(base_4, size_8, (i_26 + float2(1.0, 0.0)));
    float top = lerp(_e27, _e32, f_10.x);
    const float _e39 = mask_texel(base_4, size_8, (i_26 + float2(0.0, 1.0)));
    const float _e43 = mask_texel(base_4, size_8, (i_26 + (1.0).xx));
    float bottom = lerp(_e39, _e43, f_10.x);
    return lerp(top, bottom, f_10.y);
}

float clip_coverage(uint clip_1, float2 p_16)
{
    float c_6 = 1.0;
    uint i_14 = (uint)0;
    bool local_62 = (bool)0;

    i_14 = clip_1;
    uint2 loop_bound_12 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_12 == uint2(0u, 0u))) { break; }
        loop_bound_12 -= uint2(loop_bound_12.y == 0u, 1u);
        uint _e5 = i_14;
        if (_e5 != 0u) {
            float _e10 = c_6;
            local_62 = (_e10 > 0.0);
        } else {
            local_62 = false;
        }
        bool _e14 = local_62;
        if (_e14) {
        } else {
            break;
        }
        {
            uint _e15 = i_14;
            const Clip _e16 = sprig_clip(_e15);
            if ((_e16.flags & FADES) != 0u) {
            } else {
                if (_e16.radii.w < -1.5) {
                    float _e26 = c_6;
                    const float _e27 = exact_clip(_e16, p_16);
                    c_6 = (_e26 * _e27);
                } else {
                    if (_e16.radii.w < 0.0) {
                        float _e33 = c_6;
                        const float _e34 = clip_mask(_e16, p_16);
                        c_6 = (_e33 * _e34);
                    } else {
                        float _e36 = c_6;
                        const float _e40 = coverage_x(_e16.rect, _e16.radii, _e16.xform, p_16);
                        c_6 = (_e36 * _e40);
                    }
                }
            }
            i_14 = _e16.parent;
        }
    }
    float _e43 = c_6;
    return _e43;
}

float erf(float x_11)
{
    float t_1 = (float)0;

    float s_8 = sign(x_11);
    float a_15 = abs(x_11);
    t_1 = (1.0 + ((0.278393 + ((0.230389 + (0.078108 * (a_15 * a_15))) * a_15)) * a_15));
    float _e15 = t_1;
    float _e16 = t_1;
    t_1 = (_e15 * _e16);
    float _e18 = t_1;
    float _e19 = t_1;
    return (s_8 - (s_8 / (_e18 * _e19)));
}

float gaussian(float x_12, float sigma_1)
{
    return (exp((-((x_12 * x_12)) / ((2.0 * sigma_1) * sigma_1))) / (2.5066283 * sigma_1));
}

float rounded_box_shadow_x(float x_13, float y, float sigma_2, float corner, float2 half_)
{
    float delta = min(((half_.y - corner) - abs(y)), 0.0);
    float curved = ((half_.x - corner) + sqrt(max(((corner * corner) - (delta * delta)), 0.0)));
    float k_16 = (0.70710677 / sigma_2);
    const float _e24 = erf(((x_13 - curved) * k_16));
    float lo_9 = (0.5 + (0.5 * _e24));
    const float _e31 = erf(((x_13 + curved) * k_16));
    float hi_9 = (0.5 + (0.5 * _e31));
    return (hi_9 - lo_9);
}

float shadow_value(float4 rect_6, float4 radii_7, float sigma_3, uint x_14, float2 p_17)
{
    float y_1 = (float)0;
    float value = 0.0;
    int i_15 = int(0);

    if (sigma_3 < 0.05) {
        const float _e7 = coverage_x(rect_6, radii_7, x_14, p_17);
        return _e7;
    }
    float corner_4 = min(max(max(radii_7.x, radii_7.y), max(radii_7.z, radii_7.w)), (min(rect_6.z, rect_6.w) * 0.5));
    float2 half_1 = (rect_6.zw * 0.5);
    const float2 _e27 = local(x_14, (p_17 + (0.5).xx));
    float2 q_7 = (_e27 - (rect_6.xy + half_1));
    float low = (q_7.y - half_1.y);
    float high = (q_7.y + half_1.y);
    float start_8 = clamp((-3.0 * sigma_3), low, high);
    float end_1 = clamp((3.0 * sigma_3), low, high);
    float step_1 = ((end_1 - start_8) / 4.0);
    y_1 = (start_8 + (step_1 * 0.5));
    uint2 loop_bound_13 = uint2(4294967295u, 4294967295u);
    bool loop_init_8 = true;
    while(true) {
        if (all(loop_bound_13 == uint2(0u, 0u))) { break; }
        loop_bound_13 -= uint2(loop_bound_13.y == 0u, 1u);
        if (!loop_init_8) {
            int _e71 = i_15;
            i_15 = asint(asuint(_e71) + asuint(int(1)));
        }
        loop_init_8 = false;
        int _e54 = i_15;
        if (_e54 < int(4)) {
        } else {
            break;
        }
        {
            float _e57 = value;
            float _e60 = y_1;
            const float _e62 = rounded_box_shadow_x(q_7.x, (q_7.y - _e60), sigma_3, corner_4, half_1);
            float _e63 = y_1;
            const float _e64 = gaussian(_e63, sigma_3);
            value = (_e57 + ((_e62 * _e64) * step_1));
            float _e68 = y_1;
            y_1 = (_e68 + step_1);
        }
    }
    float _e73 = value;
    return _e73;
}

int naga_mod(int lhs, int rhs) {
    int divisor = ((lhs == int(-2147483647 - 1) & rhs == -1) | (rhs == 0)) ? 1 : rhs;
    return lhs - (lhs / divisor) * divisor;
}

float4 image_texel(int2 base_3, int2 size_1, uint flags_3, int2 i_16, uint source_1)
{
    int2 wrapped = int2(naga_mod(asint(asuint(naga_mod(i_16.x, size_1.x)) + asuint(size_1.x)), size_1.x), naga_mod(asint(asuint(naga_mod(i_16.y, size_1.y)) + asuint(size_1.y)), size_1.y));
    int2 clamped = clamp(i_16, (int(0)).xx, asint(asuint(size_1) - asuint((int(1)).xx)));
    int x_20 = (((flags_3 & IMAGE_REPEAT_X) != 0u) ? wrapped.x : clamped.x);
    int y_3 = (((flags_3 & IMAGE_REPEAT_Y) != 0u) ? wrapped.y : clamped.y);
    const float4 _e42 = sprig_image(asint(asuint(base_3) + asuint(int2(x_20, y_3))), source_1);
    return _e42;
}

float4 layer_texel(float2 i_17, float2 size_2, float2 corner_1, uint source_3)
{
    bool local_63 = (bool)0;
    bool local_64 = (bool)0;
    bool local_65 = (bool)0;

    if (!((i_17.x < 0.0))) {
        local_63 = (i_17.y < 0.0);
    } else {
        local_63 = true;
    }
    bool _e14 = local_63;
    if (!(_e14)) {
        local_64 = (i_17.x >= size_2.x);
    } else {
        local_64 = true;
    }
    bool _e22 = local_64;
    if (!(_e22)) {
        local_65 = (i_17.y >= size_2.y);
    } else {
        local_65 = true;
    }
    bool _e30 = local_65;
    if (_e30) {
        return (0.0).xxxx;
    }
    const float4 _e35 = sprig_layer(naga_f2i32((i_17 + corner_1)), source_3);
    return _e35;
}

float4 projected_layer(float2 p_20, float2 corner_2, uint record, uint source_4)
{
    const Cold _e4 = sprig_cold(record);
    float w_5 = (((_e4.aux0_.z * p_20.x) + (_e4.aux0_.w * p_20.y)) + asfloat(_e4.aux1_.x));
    if (w_5 <= NEAR_W) {
        return (0.0).xxxx;
    }
    float2 q_8 = float2(((((_e4.radii.x * p_20.x) + (_e4.radii.z * p_20.y)) + _e4.aux0_.x) / w_5), ((((_e4.radii.y * p_20.x) + (_e4.radii.w * p_20.y)) + _e4.aux0_.y) / w_5));
    float2 origin_3 = float2(asfloat(_e4.aux1_.y), asfloat(_e4.aux1_.z));
    float2 size_9 = float2(asfloat(_e4.aux1_.w), asfloat(_e4.tail.x));
    float2 s_9 = ((q_8 - origin_3) - (0.5).xx);
    float2 i_27 = floor(s_9);
    float2 f_11 = (s_9 - i_27);
    const float4 _e69 = layer_texel(i_27, size_9, corner_2, source_4);
    const float4 _e74 = layer_texel((i_27 + float2(1.0, 0.0)), size_9, corner_2, source_4);
    const float4 _e79 = layer_texel((i_27 + float2(0.0, 1.0)), size_9, corner_2, source_4);
    const float4 _e84 = layer_texel((i_27 + float2(1.0, 1.0)), size_9, corner_2, source_4);
    return lerp(lerp(_e69, _e74, f_11.x), lerp(_e79, _e84, f_11.x), f_11.y);
}

float4 color_matrix(Cold m_2, float4 c_7)
{
    float a_16 = clamp(dot(asfloat(m_2.tail), c_7), 0.0, 1.0);
    float3 rgb = float3(dot(m_2.radii, c_7), dot(m_2.aux0_, c_7), dot(asfloat(m_2.aux1_), c_7));
    return float4(clamp(rgb, (0.0).xxx, (a_16).xxx), a_16);
}

float4 image_color(Varyings v_7, float2 point_)
{
    uint flags_4 = (uint)0;
    float2 c_8 = (float2)0;

    int2 base_5 = int2(uint2((v_7.aux1_.x & 65535u), (v_7.aux1_.x >> 16u)));
    int2 size_10 = int2(uint2((v_7.aux1_.y & 65535u), (v_7.aux1_.y >> 16u)));
    flags_4 = v_7.aux1_.z;
    c_8 = point_;
    float2 tile_size = (float2(size_10) / v_7.aux0_.zw);
    if (v_7.tile_gap.x > 0.0) {
        float period = (tile_size.x + v_7.tile_gap.x);
        float _e39 = c_8.x;
        float _e41 = c_8.x;
        c_8.x = (_e39 - (period * floor((((_e41 - v_7.aux0_.x) + (v_7.tile_gap.x * 0.5)) / period))));
        uint _e54 = flags_4;
        flags_4 = (_e54 & 4294967293u);
    }
    if (v_7.tile_gap.y > 0.0) {
        float period_1 = (tile_size.y + v_7.tile_gap.y);
        float _e66 = c_8.y;
        float _e68 = c_8.y;
        c_8.y = (_e66 - (period_1 * floor((((_e68 - v_7.aux0_.y) + (v_7.tile_gap.y * 0.5)) / period_1))));
        uint _e81 = flags_4;
        flags_4 = (_e81 & 4294967291u);
    }
    float2 _e84 = c_8;
    float2 u_3 = ((_e84 - v_7.aux0_.xy) * v_7.aux0_.zw);
    uint _e91 = flags_4;
    if ((_e91 & IMAGE_NEAREST) != 0u) {
        uint _e96 = flags_4;
        const float4 _e101 = image_texel(base_5, size_10, _e96, naga_f2i32(floor(u_3)), v_7.tail.z);
        return _e101;
    }
    float2 q_9 = (u_3 - (0.5).xx);
    float2 i_28 = floor(q_9);
    float2 f_12 = (q_9 - i_28);
    int2 k_17 = naga_f2i32(i_28);
    uint _e108 = flags_4;
    const float4 _e111 = image_texel(base_5, size_10, _e108, k_17, v_7.tail.z);
    uint _e112 = flags_4;
    const float4 _e119 = image_texel(base_5, size_10, _e112, asint(asuint(k_17) + asuint(int2(int(1), int(0)))), v_7.tail.z);
    float4 top_1 = lerp(_e111, _e119, f_12.x);
    uint _e122 = flags_4;
    const float4 _e129 = image_texel(base_5, size_10, _e122, asint(asuint(k_17) + asuint(int2(int(0), int(1)))), v_7.tail.z);
    uint _e130 = flags_4;
    const float4 _e137 = image_texel(base_5, size_10, _e130, asint(asuint(k_17) + asuint(int2(int(1), int(1)))), v_7.tail.z);
    float4 bottom_1 = lerp(_e129, _e137, f_12.x);
    return lerp(top_1, bottom_1, f_12.y);
}

float4 sample_(uint start, uint count, float t_2)
{
    uint i_18 = 1u;

    if (count == 0u) {
        return (0.0).xxxx;
    }
    const Stop _e7 = sprig_stop(start);
    if (t_2 <= _e7.offset) {
        const float4 _e11 = premul(_e7.color);
        return _e11;
    }
    uint2 loop_bound_14 = uint2(4294967295u, 4294967295u);
    bool loop_init_9 = true;
    while(true) {
        if (all(loop_bound_14 == uint2(0u, 0u))) { break; }
        loop_bound_14 -= uint2(loop_bound_14.y == 0u, 1u);
        if (!loop_init_9) {
            uint _e42 = i_18;
            i_18 = (_e42 + 1u);
        }
        loop_init_9 = false;
        uint _e14 = i_18;
        if (_e14 < count) {
        } else {
            break;
        }
        {
            uint _e16 = i_18;
            const Stop _e20 = sprig_stop(((start + _e16) - 1u));
            uint _e21 = i_18;
            const Stop _e23 = sprig_stop((start + _e21));
            if (t_2 <= _e23.offset) {
                float span_2 = (_e23.offset - _e20.offset);
                float f_13 = ((span_2 > 0.0) ? ((t_2 - _e20.offset) / span_2) : 1.0);
                const float4 _e37 = premul(_e20.color);
                const float4 _e39 = premul(_e23.color);
                return lerp(_e37, _e39, f_13);
            }
        }
    }
    const Stop _e47 = sprig_stop(((start + count) - 1u));
    const float4 _e49 = premul(_e47.color);
    return _e49;
}

float4 path_paint(Varyings v_8, float2 c_9)
{
    float t_3 = (float)0;
    bool local_66 = (bool)0;

    float4 m_8 = v_8.radii;
    float2 q_10 = float2((((m_8.x * c_9.x) + (m_8.z * c_9.y)) + v_8.aux0_.z), (((m_8.y * c_9.x) + (m_8.w * c_9.y)) + v_8.aux0_.w));
    t_3 = q_10.x;
    if (v_8.aux1_.z != 0u) {
        float2 f_14 = asfloat(v_8.aux1_.xy);
        float2 d_13 = (q_10 - f_14);
        float a_17 = dot(d_13, d_13);
        float b_9 = dot(f_14, d_13);
        float cc = (dot(f_14, f_14) - 1.0);
        float s_10 = ((-(b_9) + sqrt(max(((b_9 * b_9) - (a_17 * cc)), 0.0))) / a_17);
        if (a_17 > 0.0) {
            local_66 = (s_10 > 0.0);
        } else {
            local_66 = false;
        }
        bool _e57 = local_66;
        t_3 = (_e57 ? (1.0 / s_10) : 0.0);
    }
    switch(v_8.aux1_.w) {
        case 1u: {
            float _e62 = t_3;
            float _e63 = t_3;
            float r_12 = (_e62 - (2.0 * floor((_e63 / 2.0))));
            t_3 = ((r_12 > 1.0) ? (2.0 - r_12) : r_12);
            break;
        }
        case 2u: {
            float _e75 = t_3;
            float _e76 = t_3;
            t_3 = (_e75 - floor(_e76));
            break;
        }
        default: {
            break;
        }
    }
    float _e83 = t_3;
    const float4 _e84 = sample_(v_8.tail.y, v_8.tail.w, _e83);
    return _e84;
}

float2 tiled(uint4 aux1_, float param, float2 gap, float2 lc_2)
{
    if ((aux1_.x & TILED) == 0u) {
        return lc_2;
    }
    float2 o_2 = asfloat(aux1_.yz);
    float2 s_11 = float2(asfloat(aux1_.w), param);
    float2 d_14 = (lc_2 - o_2);
    float2 period_2 = (s_11 + gap);
    float2 w_6 = ((o_2 + d_14) - (period_2 * floor(((d_14 + (gap * 0.5)) / period_2))));
    return float2((((aux1_.x & TILE_X) != 0u) ? w_6.x : lc_2.x), (((aux1_.x & TILE_Y) != 0u) ? w_6.y : lc_2.y));
}

float tile_cut(uint4 aux1_1, float param_1, float4 rect_7, uint x_15, float2 p_21)
{
    bool local_67 = (bool)0;
    bool local_68 = (bool)0;
    bool local_69 = (bool)0;
    bool local_70 = (bool)0;
    bool local_71 = (bool)0;
    bool local_72 = (bool)0;
    bool local_73 = (bool)0;

    if ((aux1_1.x & TILED) == 0u) {
        return 1.0;
    }
    float2 o_3 = asfloat(aux1_1.yz);
    float2 e_8 = (o_3 + float2(asfloat(aux1_1.w), param_1));
    float2 lo_10 = rect_7.xy;
    float2 hi_10 = (rect_7.xy + rect_7.zw);
    bool free_x = ((aux1_1.x & TILE_X) == 0u);
    bool free_y = ((aux1_1.x & TILE_Y) == 0u);
    if (free_x) {
        local_67 = (o_3.x > (lo_10.x + 0.001));
    } else {
        local_67 = false;
    }
    bool cut_x0_ = local_67;
    if (free_y) {
        local_68 = (o_3.y > (lo_10.y + 0.001));
    } else {
        local_68 = false;
    }
    bool cut_y0_ = local_68;
    if (free_x) {
        local_69 = (e_8.x < (hi_10.x - 0.001));
    } else {
        local_69 = false;
    }
    bool cut_x1_ = local_69;
    if (free_y) {
        local_70 = (e_8.y < (hi_10.y - 0.001));
    } else {
        local_70 = false;
    }
    bool cut_y1_ = local_70;
    if (!(cut_x0_)) {
        local_71 = cut_y0_;
    } else {
        local_71 = true;
    }
    bool _e71 = local_71;
    if (!(_e71)) {
        local_72 = cut_x1_;
    } else {
        local_72 = true;
    }
    bool _e76 = local_72;
    if (!(_e76)) {
        local_73 = cut_y1_;
    } else {
        local_73 = true;
    }
    bool _e81 = local_73;
    if (!(_e81)) {
        return 1.0;
    }
    float2 a_18 = float2((cut_x0_ ? o_3.x : (lo_10.x - 2.0)), (cut_y0_ ? o_3.y : (lo_10.y - 2.0)));
    float2 b_10 = float2((cut_x1_ ? e_8.x : (hi_10.x + 2.0)), (cut_y1_ ? e_8.y : (hi_10.y + 2.0)));
    const float _e113 = coverage_x(float4(a_18, max((b_10 - a_18), (0.0).xx)), (0.0).xxxx, x_15, p_21);
    return _e113;
}

float gap_integral(float at_5, float size_3, float gap_1)
{
    float period_3 = (size_3 + gap_1);
    float n_11 = floor((at_5 / period_3));
    return ((n_11 * gap_1) + clamp(((at_5 - (n_11 * period_3)) - size_3), 0.0, gap_1));
}

float gap_axis(float origin, float size_4, float gap_2, float lo_2, float hi_2, float p_22, float footprint)
{
    if (gap_2 <= 0.0) {
        return 1.0;
    }
    float a_19 = max((p_22 - (footprint * 0.5)), lo_2);
    float b_11 = min((p_22 + (footprint * 0.5)), hi_2);
    float len_3 = (b_11 - a_19);
    if (len_3 <= 0.0) {
        return 1.0;
    }
    float period_4 = (size_4 + gap_2);
    float d_15 = (a_19 - origin);
    float start_9 = (d_15 - (period_4 * floor((d_15 / period_4))));
    float full = floor((len_3 / period_4));
    float tail_5 = (len_3 - (full * period_4));
    const float _e34 = gap_integral((start_9 + tail_5), size_4, gap_2);
    const float _e36 = gap_integral(start_9, size_4, gap_2);
    float empty = (((full * gap_2) + _e34) - _e36);
    return clamp((1.0 - (empty / len_3)), 0.0, 1.0);
}

float tile_gaps(float2 origin_1, float2 size_5, float2 gap_3, float4 rect_8, uint x_16, float2 lc_3)
{
    bool local_74 = (bool)0;

    if (gap_3.x <= 0.0) {
        local_74 = (gap_3.y <= 0.0);
    } else {
        local_74 = false;
    }
    bool _e15 = local_74;
    if (_e15) {
        return 1.0;
    }
    const float4 _e17 = pixel_axes(x_16);
    float2 footprint_2 = (abs(_e17.xy) + abs(_e17.zw));
    const float _e32 = gap_axis(origin_1.x, size_5.x, gap_3.x, rect_8.x, (rect_8.x + rect_8.z), lc_3.x, footprint_2.x);
    const float _e42 = gap_axis(origin_1.y, size_5.y, gap_3.y, rect_8.y, (rect_8.y + rect_8.w), lc_3.y, footprint_2.y);
    return (_e32 * _e42);
}

TileSamples ConstructTileSamples(float3 arg0, float3 arg1) {
    TileSamples ret = (TileSamples)0;
    ret.points = arg0;
    ret.weights = arg1;
    return ret;
}

TileSamples tile_samples(float origin_2, float size_6, float gap_4, float lo_3, float hi_3, float p_23, float footprint_1, float placed)
{
    if (gap_4 <= 0.0) {
        const TileSamples tilesamples = ConstructTileSamples(float3(placed, 0.0, 0.0), float3(1.0, 0.0, 0.0));
        return tilesamples;
    }
    float a_20 = max((p_23 - (footprint_1 * 0.5)), lo_3);
    float b_12 = min((p_23 + (footprint_1 * 0.5)), hi_3);
    float len_4 = max((b_12 - a_20), 0.0);
    float period_5 = (size_6 + gap_4);
    float d_16 = (a_20 - origin_2);
    float start_10 = (d_16 - (period_5 * floor((d_16 / period_5))));
    float full_1 = floor((len_4 / period_5));
    float end_2 = ((start_10 + len_4) - (full_1 * period_5));
    float first_3 = max((min(end_2, size_6) - start_10), 0.0);
    float second = clamp((end_2 - period_5), 0.0, size_6);
    float3 weights = float3((full_1 * size_6), first_3, second);
    float sum_3 = ((weights.x + weights.y) + weights.z);
    float3 points = ((origin_2).xxx + float3((size_6 * 0.5), (start_10 + (first_3 * 0.5)), (second * 0.5)));
    if (sum_3 <= 0.0) {
        const TileSamples tilesamples_1 = ConstructTileSamples(points, (0.0).xxx);
        return tilesamples_1;
    }
    const TileSamples tilesamples_2 = ConstructTileSamples(points, (weights / (sum_3).xxx));
    return tilesamples_2;
}

float gradient_t(Varyings v_9, uint kind_4, float2 q)
{
    float t_4 = 0.0;

    if (kind_4 == LINEAR) {
        float2 d_17 = (v_9.aux0_.zw - v_9.aux0_.xy);
        float len2_2 = dot(d_17, d_17);
        t_4 = ((len2_2 > 0.0) ? (dot((q - v_9.aux0_.xy), d_17) / len2_2) : 0.0);
    } else {
        if (kind_4 == RADIAL) {
            t_4 = length(((q - v_9.aux0_.xy) / v_9.aux0_.zw));
        } else {
            float a_21 = atan2(((q.x - v_9.aux0_.x) / v_9.aux0_.w), (v_9.aux0_.y - q.y));
            t_4 = ((a_21 - v_9.aux0_.z) / TAU);
            float _e48 = t_4;
            float _e49 = t_4;
            t_4 = (_e48 - floor(_e49));
        }
    }
    float _e52 = t_4;
    return _e52;
}

float wrap(uint start_1, uint count_1, float t_5)
{
    if (count_1 == 0u) {
        return t_5;
    }
    const Stop _e5 = sprig_stop(start_1);
    float first_4 = _e5.offset;
    const Stop _e10 = sprig_stop(((start_1 + count_1) - 1u));
    float span_3 = (_e10.offset - first_4);
    if (span_3 <= 0.0) {
        return t_5;
    }
    float d_18 = (t_5 - first_4);
    return ((first_4 + d_18) - (span_3 * floor((d_18 / span_3))));
}

float wrapped_t(Varyings v_10, uint kind_5, float2 q_1)
{
    const float _e3 = gradient_t(v_10, kind_5, q_1);
    if ((v_10.aux1_.x & REPEATING) != 0u) {
        const float _e14 = wrap(v_10.tail.y, v_10.tail.w, _e3);
        return _e14;
    }
    return _e3;
}

float4 gradient_segment(Stop a_6, Stop b_6, float lo_4, float hi_4)
{
    bool local_75 = (bool)0;

    float left = max(lo_4, a_6.offset);
    float right_1 = min(hi_4, b_6.offset);
    if (!((right_1 <= left))) {
        local_75 = (b_6.offset <= a_6.offset);
    } else {
        local_75 = true;
    }
    bool _e16 = local_75;
    if (_e16) {
        return (0.0).xxxx;
    }
    float mid_2 = ((((left - a_6.offset) + (right_1 - a_6.offset)) * 0.5) / (b_6.offset - a_6.offset));
    const float4 _e31 = premul(a_6.color);
    const float4 _e33 = premul(b_6.color);
    return (lerp(_e31, _e33, mid_2) * (right_1 - left));
}

float4 repeated_filtered(uint start_2, uint count_2, float t_6, float width)
{
    bool local_76 = (bool)0;
    float4 color = (0.0).xxxx;
    uint i_19 = 1u;
    bool local_77 = (bool)0;
    bool local_78 = (bool)0;
    bool local_79 = (bool)0;
    bool local_80 = (bool)0;
    bool local_81 = (bool)0;

    if (count_2 == 0u) {
        return (0.0).xxxx;
    }
    const Stop _e8 = sprig_stop(start_2);
    float first_5 = _e8.offset;
    const Stop _e13 = sprig_stop(((start_2 + count_2) - 1u));
    float last_1 = _e13.offset;
    float span_4 = (last_1 - first_5);
    if (!((span_4 <= 0.0))) {
        local_76 = (width <= 0.0);
    } else {
        local_76 = true;
    }
    bool _e24 = local_76;
    if (_e24) {
        const float4 _e25 = sample_(start_2, count_2, t_6);
        return _e25;
    }
    float full_2 = floor((width / span_4));
    float rest_1 = max((width - (full_2 * span_4)), 0.0);
    float phase = (((t_6 - (width * 0.5)) - first_5) / span_4);
    float lo_11 = (first_5 + ((phase - floor(phase)) * span_4));
    float hi_11 = (lo_11 + rest_1);
    float end_3 = (first_5 + max((hi_11 - last_1), 0.0));
    uint2 loop_bound_15 = uint2(4294967295u, 4294967295u);
    bool loop_init_10 = true;
    while(true) {
        if (all(loop_bound_15 == uint2(0u, 0u))) { break; }
        loop_bound_15 -= uint2(loop_bound_15.y == 0u, 1u);
        if (!loop_init_10) {
            uint _e122 = i_19;
            i_19 = (_e122 + 1u);
        }
        loop_init_10 = false;
        uint _e51 = i_19;
        if (_e51 < count_2) {
        } else {
            break;
        }
        {
            uint _e53 = i_19;
            const Stop _e57 = sprig_stop(((start_2 + _e53) - 1u));
            uint _e58 = i_19;
            const Stop _e60 = sprig_stop((start_2 + _e58));
            if (full_2 == 0.0) {
                local_77 = (lo_11 >= _e57.offset);
            } else {
                local_77 = false;
            }
            bool _e68 = local_77;
            if (_e68) {
                local_78 = (hi_11 <= _e60.offset);
            } else {
                local_78 = false;
            }
            bool _e74 = local_78;
            if (_e74) {
                local_79 = (_e60.offset > _e57.offset);
            } else {
                local_79 = false;
            }
            bool _e81 = local_79;
            if (_e81) {
                float mid_3 = (((lo_11 - _e57.offset) + (rest_1 * 0.5)) / (_e60.offset - _e57.offset));
                const float4 _e92 = premul(_e57.color);
                const float4 _e94 = premul(_e60.color);
                return lerp(_e92, _e94, mid_3);
            }
            float4 _e96 = color;
            const float4 _e98 = gradient_segment(_e57, _e60, lo_11, min(hi_11, last_1));
            const float4 _e99 = gradient_segment(_e57, _e60, first_5, end_3);
            color = (_e96 + (_e98 + _e99));
            if (full_2 > 0.0) {
                float4 _e104 = color;
                const float4 _e105 = gradient_segment(_e57, _e60, first_5, last_1);
                color = (_e104 + (full_2 * _e105));
            }
            if (full_2 == 0.0) {
                local_80 = (end_3 == first_5);
            } else {
                local_80 = false;
            }
            bool _e114 = local_80;
            if (_e114) {
                local_81 = (_e60.offset >= hi_11);
            } else {
                local_81 = false;
            }
            bool _e120 = local_81;
            if (_e120) {
                break;
            }
        }
    }
    float4 _e124 = color;
    return clamp((_e124 / (width).xxxx), (0.0).xxxx, (1.0).xxxx);
}

float4 strip_color(uint start_3, uint count_3, float t_7)
{
    float k_11 = (float)0;
    float f_5 = 0.0;

    uint h_6 = (start_3 + count_3);
    const Stop _e6 = sprig_stop((h_6 + 1u));
    float scale_1 = asfloat(_e6.color);
    if (scale_1 == 0.0) {
        const float4 _e11 = sample_(start_3, count_3, t_7);
        return _e11;
    }
    const Stop _e14 = sprig_stop((h_6 + 2u));
    float n_12 = _e14.offset;
    float u_4 = ((t_7 - _e6.offset) * scale_1);
    k_11 = (n_12 + 1.0);
    if (u_4 < n_12) {
        float i_29 = max(floor(u_4), -1.0);
        k_11 = (i_29 + 1.0);
        f_5 = ((i_29 >= 0.0) ? (u_4 - i_29) : 0.0);
    }
    float _e38 = k_11;
    uint at_8 = ((h_6 + 3u) + (2u * naga_f2u32(_e38)));
    const Stop _e42 = sprig_stop(at_8);
    const Stop _e45 = sprig_stop((at_8 + 1u));
    const Stop _e48 = sprig_stop((at_8 + 2u));
    const Stop _e51 = sprig_stop((at_8 + 3u));
    if (_e42.offset != 0.0) {
        const float4 _e55 = sample_(start_3, count_3, t_7);
        return _e55;
    }
    uint _e56 = _e42.color;
    uint _e58 = _e45.color;
    float4 ca = float4((float2(_e56 & 0xFFFF, _e56 >> 16) / 65535.0), (float2(_e58 & 0xFFFF, _e58 >> 16) / 65535.0));
    uint _e61 = _e48.color;
    uint _e63 = _e51.color;
    float4 cb_1 = float4((float2(_e61 & 0xFFFF, _e61 >> 16) / 65535.0), (float2(_e63 & 0xFFFF, _e63 >> 16) / 65535.0));
    float _e66 = f_5;
    return lerp(ca, cb_1, _e66);
}

float4 ramp(uint start_4, uint count_4, bool has, float t_8)
{
    bool local_82 = (bool)0;

    if (!(has)) {
        const float4 _e5 = sample_(start_4, count_4, t_8);
        return _e5;
    }
    const Stop _e7 = sprig_stop((start_4 + count_4));
    if (!((t_8 < _e7.offset))) {
        local_82 = (t_8 > asfloat(_e7.color));
    } else {
        local_82 = true;
    }
    bool _e17 = local_82;
    if (_e17) {
        return (0.0).xxxx;
    }
    const float4 _e20 = strip_color(start_4, count_4, t_8);
    return _e20;
}

float4 gradient_color(Varyings v_11, uint kind_6, float2 q_2, float width_1)
{
    bool local_83 = (bool)0;

    if (kind_6 == LINEAR) {
        local_83 = (width_1 > 0.0);
    } else {
        local_83 = false;
    }
    bool _e11 = local_83;
    if (_e11) {
        const float _e16 = gradient_t(v_11, kind_6, q_2);
        const float4 _e17 = repeated_filtered(v_11.tail.y, v_11.tail.w, _e16, width_1);
        return _e17;
    }
    const float _e28 = wrapped_t(v_11, kind_6, q_2);
    const float4 _e29 = ramp(v_11.tail.y, v_11.tail.w, ((v_11.aux1_.x & GRADIENT_RAMP) != 0u), _e28);
    return _e29;
}

float pick3_(float3 v_12, uint i_20)
{
    return ((i_20 == 2u) ? v_12.z : ((i_20 == 1u) ? v_12.y : v_12.x));
}

float3 put3_(float3 v_13, uint i_21, float x_17)
{
    return float3(((i_21 == 0u) ? x_17 : v_13.x), ((i_21 == 1u) ? x_17 : v_13.y), ((i_21 == 2u) ? x_17 : v_13.z));
}

float4 sample_at(uint start_5, uint count_5, float t_9, uint at_6)
{
    const Stop _e4 = sprig_stop(start_5);
    if (t_9 <= _e4.offset) {
        const float4 _e8 = premul(_e4.color);
        return _e8;
    }
    if (at_6 >= count_5) {
        const Stop _e13 = sprig_stop(((start_5 + count_5) - 1u));
        const float4 _e15 = premul(_e13.color);
        return _e15;
    }
    const Stop _e19 = sprig_stop(((start_5 + at_6) - 1u));
    const Stop _e21 = sprig_stop((start_5 + at_6));
    float span_5 = (_e21.offset - _e19.offset);
    float f_15 = ((span_5 > 0.0) ? ((t_9 - _e19.offset) / span_5) : 1.0);
    const float4 _e33 = premul(_e19.color);
    const float4 _e35 = premul(_e21.color);
    return lerp(_e33, _e35, f_15);
}

float4 gradient_filtered(Varyings v_14, uint kind_7, float param_2, uint x_18, float2 lc_4)
{
    bool local_84 = (bool)0;
    float width_2 = 0.0;
    bool local_85 = (bool)0;
    float3 t0_1 = (0.0).xxx;
    float3 t1_ = (0.0).xxx;
    float3 t2_ = (0.0).xxx;
    uint n_5 = 0u;
    float3 at0_ = (1.0).xxx;
    float3 at1_ = (1.0).xxx;
    float3 at2_ = (1.0).xxx;
    uint k_12 = 1u;
    float4 color_1 = (0.0).xxxx;
    uint n_6 = 0u;

    const float2 _e7 = tiled(v_14.aux1_, param_2, v_14.tile_gap, lc_4);
    if (v_14.tile_gap.x <= 0.0) {
        local_84 = (v_14.tile_gap.y <= 0.0);
    } else {
        local_84 = false;
    }
    bool _e19 = local_84;
    if (_e19) {
        if (kind_7 == LINEAR) {
            local_85 = ((v_14.aux1_.x & REPEATING) != 0u);
        } else {
            local_85 = false;
        }
        bool _e33 = local_85;
        if (_e33) {
            float2 d_19 = (v_14.aux0_.zw - v_14.aux0_.xy);
            float len2_3 = dot(d_19, d_19);
            const float4 _e40 = pixel_axes(x_18);
            if (len2_3 > 0.0) {
                width_2 = ((abs(dot(d_19, _e40.xy)) + abs(dot(d_19, _e40.zw))) / len2_3);
            }
        }
        float _e51 = width_2;
        const float4 _e52 = gradient_color(v_14, kind_7, _e7, _e51);
        return _e52;
    }
    const float4 _e53 = pixel_axes(x_18);
    float2 footprint_3 = (abs(_e53.xy) + abs(_e53.zw));
    float2 origin_4 = asfloat(v_14.aux1_.yz);
    float2 size_11 = float2(asfloat(v_14.aux1_.w), param_2);
    const TileSamples _e80 = tile_samples(origin_4.x, size_11.x, v_14.tile_gap.x, v_14.rect.x, (v_14.rect.x + v_14.rect.z), lc_4.x, footprint_3.x, _e7.x);
    const TileSamples _e95 = tile_samples(origin_4.y, size_11.y, v_14.tile_gap.y, v_14.rect.y, (v_14.rect.y + v_14.rect.w), lc_4.y, footprint_3.y, _e7.y);
    if (v_14.tail.w == 0u) {
        return (0.0).xxxx;
    }
    uint2 loop_bound_16 = uint2(4294967295u, 4294967295u);
    bool loop_init_11 = true;
    while(true) {
        if (all(loop_bound_16 == uint2(0u, 0u))) { break; }
        loop_bound_16 -= uint2(loop_bound_16.y == 0u, 1u);
        if (!loop_init_11) {
            uint _e140 = n_5;
            n_5 = (_e140 + 1u);
        }
        loop_init_11 = false;
        uint _e113 = n_5;
        if (_e113 < 9u) {
        } else {
            break;
        }
        {
            uint _e116 = n_5;
            uint i_30 = naga_div(_e116, 3u);
            uint _e119 = n_5;
            uint j_2 = (_e119 - (i_30 * 3u));
            const float _e124 = pick3_(_e80.points, i_30);
            const float _e126 = pick3_(_e95.points, j_2);
            const float _e128 = wrapped_t(v_14, kind_7, float2(_e124, _e126));
            if (i_30 == 0u) {
                float3 _e131 = t0_1;
                const float3 _e132 = put3_(_e131, j_2, _e128);
                t0_1 = _e132;
            } else {
                if (i_30 == 1u) {
                    float3 _e135 = t1_;
                    const float3 _e136 = put3_(_e135, j_2, _e128);
                    t1_ = _e136;
                } else {
                    float3 _e137 = t2_;
                    const float3 _e138 = put3_(_e137, j_2, _e128);
                    t2_ = _e138;
                }
            }
        }
    }
    uint2 loop_bound_17 = uint2(4294967295u, 4294967295u);
    bool loop_init_12 = true;
    while(true) {
        if (all(loop_bound_17 == uint2(0u, 0u))) { break; }
        loop_bound_17 -= uint2(loop_bound_17.y == 0u, 1u);
        if (!loop_init_12) {
            uint _e189 = k_12;
            k_12 = (_e189 + 1u);
        }
        loop_init_12 = false;
        uint _e153 = k_12;
        if (_e153 < v_14.tail.w) {
        } else {
            break;
        }
        {
            uint _e159 = k_12;
            const Stop _e161 = sprig_stop((v_14.tail.y + _e159));
            float3 o_4 = (_e161.offset).xxx;
            float3 _e164 = at0_;
            float3 _e165 = t0_1;
            at0_ = (_e164 + ((1.0).xxx - float3((_e165 <= o_4))));
            float3 _e172 = at1_;
            float3 _e173 = t1_;
            at1_ = (_e172 + ((1.0).xxx - float3((_e173 <= o_4))));
            float3 _e180 = at2_;
            float3 _e181 = t2_;
            at2_ = (_e180 + ((1.0).xxx - float3((_e181 <= o_4))));
        }
    }
    uint2 loop_bound_18 = uint2(4294967295u, 4294967295u);
    bool loop_init_13 = true;
    while(true) {
        if (all(loop_bound_18 == uint2(0u, 0u))) { break; }
        loop_bound_18 -= uint2(loop_bound_18.y == 0u, 1u);
        if (!loop_init_13) {
            uint _e243 = n_6;
            n_6 = (_e243 + 1u);
        }
        loop_init_13 = false;
        uint _e196 = n_6;
        if (_e196 < 9u) {
        } else {
            break;
        }
        {
            uint _e199 = n_6;
            uint i_31 = naga_div(_e199, 3u);
            uint _e202 = n_6;
            uint j_3 = (_e202 - (i_31 * 3u));
            const float _e207 = pick3_(_e80.weights, i_31);
            const float _e209 = pick3_(_e95.weights, j_3);
            float weight = (_e207 * _e209);
            if (weight > 0.0) {
                float3 _e213 = t0_1;
                float3 _e214 = t1_;
                float3 _e218 = t2_;
                const float _e222 = pick3_(((i_31 == 2u) ? _e218 : ((i_31 == 1u) ? _e214 : _e213)), j_3);
                float3 _e223 = at0_;
                float3 _e224 = at1_;
                float3 _e228 = at2_;
                const float _e232 = pick3_(((i_31 == 2u) ? _e228 : ((i_31 == 1u) ? _e224 : _e223)), j_3);
                float4 _e233 = color_1;
                const float4 _e239 = sample_at(v_14.tail.y, v_14.tail.w, _e222, naga_f2u32(_e232));
                color_1 = (_e233 + (_e239 * weight));
            }
        }
    }
    float4 _e245 = color_1;
    return _e245;
}

float dot_coverage(float along, float across, float w, float len, float scale)
{
    float center_ = (float)0;

    float r_13 = (0.5 * w);
    float steps = max(floor((((len - w) / (2.0 * w)) + 0.5)), 0.0);
    center_ = (0.5 * len);
    if (steps > 0.0) {
        float step_2 = ((len - w) / steps);
        center_ = (r_13 + (clamp(floor((((along - r_13) / step_2) + 0.5)), 0.0, steps) * step_2));
    }
    float _e32 = center_;
    float dx_1 = (along - _e32);
    float dy_1 = (across - r_13);
    return clamp((((r_13 - sqrt(((dx_1 * dx_1) + (dy_1 * dy_1)))) * scale) + 0.5), 0.0, 1.0);
}

float4 blur_texel(Varyings v_15, float2 q_3)
{
    bool local_86 = (bool)0;
    bool local_87 = (bool)0;
    bool local_88 = (bool)0;

    if (q_3.x >= 0.0) {
        local_86 = (q_3.y >= 0.0);
    } else {
        local_86 = false;
    }
    bool _e11 = local_86;
    if (_e11) {
        local_87 = (q_3.x < v_15.aux0_.z);
    } else {
        local_87 = false;
    }
    bool _e19 = local_87;
    if (_e19) {
        local_88 = (q_3.y < v_15.aux0_.w);
    } else {
        local_88 = false;
    }
    bool _e27 = local_88;
    if (_e27) {
        const float4 _e34 = sprig_layer(naga_f2i32((q_3 + v_15.radii.xy)), v_15.tail.z);
        return _e34;
    }
    return (0.0).xxxx;
}

float4 grown_texel(Varyings v_16, float2 p_24, float f_6)
{
    float2 u_5 = (((p_24 + (0.5).xx) / (f_6).xx) - (0.5).xx);
    float2 k_18 = floor(u_5);
    float2 t_16 = (u_5 - k_18);
    float2 q_11 = (k_18 - v_16.aux0_.xy);
    const float4 _e16 = blur_texel(v_16, q_11);
    const float4 _e21 = blur_texel(v_16, (q_11 + float2(1.0, 0.0)));
    float4 top_2 = lerp(_e16, _e21, t_16.x);
    const float4 _e28 = blur_texel(v_16, (q_11 + float2(0.0, 1.0)));
    const float4 _e33 = blur_texel(v_16, (q_11 + float2(1.0, 1.0)));
    float4 bottom_2 = lerp(_e28, _e33, t_16.x);
    return lerp(top_2, bottom_2, t_16.y);
}

int naga_f2i32(float value) {
    return int(clamp(value, -2147483600.0, 2147483500.0));
}

float4 blur_resample(Varyings v_17, float2 p_25, float f_7)
{
    float4 sum_1 = (0.0).xxxx;
    int i_22 = int(0);

    if ((v_17.tail.w & BLUR_SHRINK) != 0u) {
        int n_13 = asint(asuint(int(2)) * asuint(naga_f2i32(f_7)));
        float2 step_3 = (((v_17.tail.w & BLUR_DOWN) != 0u) ? float2(0.0, 1.0) : float2(1.0, 0.0));
        float2 first_6 = (lerp(p_25, (((p_25 + (0.5).xx) * f_7) - (f_7).xx), step_3) - v_17.aux0_.xy);
        uint2 loop_bound_19 = uint2(4294967295u, 4294967295u);
        bool loop_init_14 = true;
        while(true) {
            if (all(loop_bound_19 == uint2(0u, 0u))) { break; }
            loop_bound_19 -= uint2(loop_bound_19.y == 0u, 1u);
            if (!loop_init_14) {
                int _e58 = i_22;
                i_22 = asint(asuint(_e58) + asuint(int(1)));
            }
            loop_init_14 = false;
            int _e40 = i_22;
            if (_e40 < n_13) {
            } else {
                break;
            }
            {
                float4 _e42 = sum_1;
                int _e43 = i_22;
                int _e50 = i_22;
                const float4 _e54 = blur_texel(v_17, (first_6 + (step_3 * float(_e50))));
                sum_1 = (_e42 + ((f_7 - abs(((float(_e43) + 0.5) - f_7))) * _e54));
            }
        }
        float4 _e60 = sum_1;
        return (_e60 / ((f_7 * f_7)).xxxx);
    }
    const float4 _e64 = grown_texel(v_17, p_25, f_7);
    return _e64;
}

float4 grown_layer(Varyings v_18, float2 p_26)
{
    const float4 _e12 = grown_texel(v_18, ((p_26 - v_18.rect.xy) + asfloat(v_18.aux1_.yz)), float(v_18.aux1_.x));
    return _e12;
}

bool sprig_filtered(Varyings v_19)
{
    bool local_89 = (bool)0;
    bool local_90 = (bool)0;

    if (!((v_19.head.y == BLUR))) {
        if (v_19.head.y == LAYER) {
            local_90 = ((v_19.tail.w & LAYER_GROW) != 0u);
        } else {
            local_90 = false;
        }
        bool _e21 = local_90;
        local_89 = _e21;
    } else {
        local_89 = true;
    }
    bool _e23 = local_89;
    return _e23;
}

int naga_neg(int val) {
    return asint(-asuint(val));
}

float4 gaussian_pass(Varyings v_20, float2 p_27, float sigma_4)
{
    float4 sum_2 = (0.0).xxxx;
    float total = 0.0;
    int i_23 = (int)0;

    int reach_2 = min(naga_f2i32(ceil((3.0 * sigma_4))), MAX_BLUR_REACH);
    float2 step_4 = (((v_20.tail.w & BLUR_DOWN) != 0u) ? float2(0.0, 1.0) : float2(1.0, 0.0));
    i_23 = naga_neg(reach_2);
    uint2 loop_bound_20 = uint2(4294967295u, 4294967295u);
    bool loop_init_15 = true;
    while(true) {
        if (all(loop_bound_20 == uint2(0u, 0u))) { break; }
        loop_bound_20 -= uint2(loop_bound_20.y == 0u, 1u);
        if (!loop_init_15) {
            int _e54 = i_23;
            i_23 = asint(asuint(_e54) + asuint(int(1)));
        }
        loop_init_15 = false;
        int _e29 = i_23;
        if (_e29 <= reach_2) {
        } else {
            break;
        }
        {
            int _e31 = i_23;
            float x_21 = float(_e31);
            float w_7 = exp((-((x_21 * x_21)) / max(((2.0 * sigma_4) * sigma_4), 1e-12)));
            float _e42 = total;
            total = (_e42 + w_7);
            float4 _e44 = sum_2;
            const float4 _e50 = blur_texel(v_20, ((p_27 + (step_4 * x_21)) - v_20.aux0_.xy));
            sum_2 = (_e44 + (w_7 * _e50));
        }
    }
    float4 _e56 = sum_2;
    float _e57 = total;
    return (_e56 / (_e57).xxxx);
}

float4 sprig_filter_fragment(Varyings v_21)
{
    float4 src = (0.0).xxxx;
    float cov = 1.0;

    const Globals _e4 = sprig_globals();
    float2 p_30 = (floor(v_21.position.xy) + _e4.origin);
    pixel_center = (p_30 + (0.5).xx);
    float param_3 = asfloat(v_21.tail.x);
    if (v_21.head.y == BLUR) {
        if ((v_21.tail.w & 6u) != 0u) {
            const float4 _e29 = blur_resample(v_21, p_30, param_3);
            src = _e29;
        } else {
            const float4 _e30 = gaussian_pass(v_21, p_30, param_3);
            src = _e30;
        }
    } else {
        cov = param_3;
        const float4 _e31 = grown_layer(v_21, p_30);
        src = _e31;
        if ((v_21.tail.w & LAYER_TINT) != 0u) {
            const float4 _e40 = premul(v_21.head.x);
            float _e42 = src.w;
            src = (_e40 * _e42);
        } else {
            if ((v_21.tail.w & LAYER_MATRIX) != 0u) {
                const Cold _e52 = sprig_cold(v_21.tail.y);
                float4 _e53 = src;
                const float4 _e54 = color_matrix(_e52, _e53);
                src = _e54;
            }
        }
    }
    float4 _e55 = src;
    float _e56 = cov;
    const float _e61 = clip_coverage(v_21.head.z, p_30);
    return (_e55 * ((max(_e56, 0.0) * _e61) * v_21.alpha));
}

float4 shade(Varyings v_22)
{
    bool local_91 = (bool)0;
    float4 src_1 = (0.0).xxxx;
    float cov_1 = 0.0;
    bool local_92 = (bool)0;
    bool local_93 = (bool)0;
    bool local_94 = (bool)0;
    bool local_95 = (bool)0;
    float t_10 = 0.0;
    bool local_96 = (bool)0;
    uint side_1 = 0u;
    uint i_24 = 1u;
    bool local_97 = (bool)0;
    bool local_98 = (bool)0;
    bool local_99 = (bool)0;
    float along_1 = (float)0;
    float across_1 = (float)0;
    float len_1 = (float)0;
    float m_3 = 0.0;
    bool local_100 = (bool)0;
    bool local_101 = (bool)0;
    bool local_102 = (bool)0;

    const Globals _e4 = sprig_globals();
    float2 p_31 = (floor(v_22.position.xy) + _e4.origin);
    float2 center_1 = (p_31 + (0.5).xx);
    pixel_center = center_1;
    uint color_2 = v_22.head.x;
    uint kind_9 = v_22.head.y;
    float param_4 = asfloat(v_22.tail.x);
    uint x_22 = v_22.head.w;
    if (x_22 != 0u) {
        const Xform _e22 = xform(x_22);
        if (_e22.t.z <= 0.0) {
            return (0.0).xxxx;
        }
        if (_e22.t.w == PROJECTIVE) {
            const Clip _e35 = sprig_clip(v_22.head.z);
            float4 cb_2 = _e35.bounds;
            if (!(any(((p_31 + (1.0).xx) <= cb_2.xy)))) {
                local_91 = any((p_31 >= cb_2.zw));
            } else {
                local_91 = true;
            }
            bool _e50 = local_91;
            if (_e50) {
                return (0.0).xxxx;
            }
            if ((((_e22.im.x * center_1.x) + (_e22.im.y * center_1.y)) + _e22.im.z) <= 0.0) {
                return (0.0).xxxx;
            }
        }
    }
    const float2 _e69 = local(x_22, center_1);
    switch(kind_9) {
        case 0u: {
            const float _e79 = fill_coverage(v_22.rect, v_22.radii, v_22.aux1_.x, x_22, p_31, _e69);
            cov_1 = _e79;
            const float4 _e80 = premul(color_2);
            src_1 = _e80;
            break;
        }
        case 1u:
        case 2u:
        case 10u: {
            if ((v_22.aux1_.x & GRADIENT_RAMP) != 0u) {
                local_92 = (v_22.tile_gap.x <= 0.0);
            } else {
                local_92 = false;
            }
            bool _e94 = local_92;
            if (_e94) {
                local_93 = (v_22.tile_gap.y <= 0.0);
            } else {
                local_93 = false;
            }
            bool _e102 = local_93;
            if (_e102) {
                if (kind_9 == LINEAR) {
                    local_95 = ((v_22.aux1_.x & REPEATING) != 0u);
                } else {
                    local_95 = false;
                }
                bool _e116 = local_95;
                local_94 = !(_e116);
            } else {
                local_94 = false;
            }
            bool once = local_94;
            if (once) {
                const float2 _e124 = tiled(v_22.aux1_, param_4, v_22.tile_gap, _e69);
                const float _e125 = wrapped_t(v_22, kind_9, _e124);
                t_10 = _e125;
                const Stop _e131 = sprig_stop((v_22.tail.y + v_22.tail.w));
                float _e132 = t_10;
                if (!((_e132 < _e131.offset))) {
                    float _e138 = t_10;
                    local_96 = (_e138 > asfloat(_e131.color));
                } else {
                    local_96 = true;
                }
                bool _e143 = local_96;
                if (_e143) {
                    return (0.0).xxxx;
                }
            }
            const float _e150 = fill_coverage(v_22.rect, v_22.radii, v_22.aux1_.x, x_22, p_31, _e69);
            cov_1 = _e150;
            const float _e153 = tile_cut(v_22.aux1_, param_4, v_22.rect, x_22, p_31);
            const float _e163 = tile_gaps(asfloat(v_22.aux1_.yz), float2(asfloat(v_22.aux1_.w), param_4), v_22.tile_gap, v_22.rect, x_22, _e69);
            float cut = (_e153 * _e163);
            if (once) {
                float _e169 = t_10;
                const float4 _e170 = strip_color(v_22.tail.y, v_22.tail.w, _e169);
                src_1 = (_e170 * cut);
            } else {
                const float4 _e172 = gradient_filtered(v_22, kind_9, param_4, x_22, _e69);
                src_1 = (_e172 * cut);
            }
            break;
        }
        case 3u: {
            float4 ws = v_22.aux0_;
            float4 inner_2 = float4((v_22.rect.xy + ws.wx), max(((v_22.rect.zw - ws.yz) - ws.wx), (0.0).xx));
            const float _e191 = coverage_x(v_22.rect, v_22.radii, x_22, p_31);
            const float4 _e193 = inset_radii(v_22.radii, ws);
            const float _e194 = coverage_x(inner_2, _e193, x_22, p_31);
            cov_1 = (_e191 - _e194);
            float4 r_14 = v_22.rect;
            float4 d_20 = float4(((_e69.y - r_14.y) / ws.x), (((r_14.x + r_14.z) - _e69.x) / ws.y), (((r_14.y + r_14.w) - _e69.y) / ws.z), ((_e69.x - r_14.x) / ws.w));
            uint2 loop_bound_21 = uint2(4294967295u, 4294967295u);
            bool loop_init_16 = true;
            while(true) {
                if (all(loop_bound_21 == uint2(0u, 0u))) { break; }
                loop_bound_21 -= uint2(loop_bound_21.y == 0u, 1u);
                if (!loop_init_16) {
                    uint _e253 = i_24;
                    i_24 = (_e253 + 1u);
                }
                loop_init_16 = false;
                uint _e226 = i_24;
                if (_e226 < 4u) {
                } else {
                    break;
                }
                {
                    uint _e229 = i_24;
                    if (ws[min(uint(_e229), 3u)] > 0.0) {
                        uint _e235 = side_1;
                        if (!((ws[min(uint(_e235), 3u)] <= 0.0))) {
                            uint _e242 = i_24;
                            uint _e244 = side_1;
                            local_98 = (d_20[min(uint(_e242), 3u)] < d_20[min(uint(_e244), 3u)]);
                        } else {
                            local_98 = true;
                        }
                        bool _e248 = local_98;
                        local_97 = _e248;
                    } else {
                        local_97 = false;
                    }
                    bool _e250 = local_97;
                    if (_e250) {
                        uint _e251 = i_24;
                        side_1 = _e251;
                    }
                }
            }
            uint _e257 = side_1;
            if (((v_22.tail.w >> _e257) & 1u) != 0u) {
                uint _e263 = side_1;
                float dw = max(ws[min(uint(_e263), 3u)], 1.0);
                float dash = (3.0 * dw);
                uint _e275 = side_1;
                float t_17 = ((naga_mod(_e275, 2u) == 0u) ? (_e69.x - r_14.x) : (_e69.y - r_14.y));
                uint _e283 = side_1;
                float corner_5 = ((naga_mod(_e283, 2u) == 0u) ? ws.w : ws.x);
                float m_9 = ((t_17 - corner_5) - (floor(((t_17 - corner_5) / (2.0 * dash))) * (2.0 * dash)));
                if (t_17 > corner_5) {
                    local_99 = (m_9 >= dash);
                } else {
                    local_99 = false;
                }
                bool _e304 = local_99;
                if (_e304) {
                    cov_1 = 0.0;
                }
            }
            uint _e309 = side_1;
            if (((v_22.tail.w >> (5u + _e309)) & 1u) != 0u) {
                along_1 = (_e69.x - r_14.x);
                across_1 = (_e69.y - r_14.y);
                len_1 = r_14.z;
                uint _e326 = side_1;
                if (_e326 == 1u) {
                    along_1 = (_e69.y - r_14.y);
                    across_1 = ((r_14.x + r_14.z) - _e69.x);
                    len_1 = r_14.w;
                } else {
                    uint _e338 = side_1;
                    if (_e338 == 2u) {
                        across_1 = ((r_14.y + r_14.w) - _e69.y);
                    } else {
                        uint _e346 = side_1;
                        if (_e346 == 3u) {
                            along_1 = (_e69.y - r_14.y);
                            across_1 = (_e69.x - r_14.x);
                            len_1 = r_14.w;
                        }
                    }
                }
                float _e356 = cov_1;
                float _e357 = along_1;
                float _e358 = across_1;
                uint _e359 = side_1;
                float _e361 = len_1;
                const float _e362 = pixel_scale(x_22);
                const float _e363 = dot_coverage(_e357, _e358, ws[min(uint(_e359), 3u)], _e361, _e362);
                cov_1 = min(_e356, _e363);
            }
            uint _e366 = side_1;
            const float4 _e377 = premul((((v_22.tail.w & ONE_COLOR) != 0u) ? v_22.head.x : v_22.aux1_[min(uint(_e366), 3u)]));
            src_1 = _e377;
            break;
        }
        case 4u: {
            const float _e381 = coverage_x(v_22.aux0_, asfloat(v_22.aux1_), x_22, p_31);
            float outside = (1.0 - _e381);
            if (outside > 0.0) {
                const float _e388 = shadow_value(v_22.rect, v_22.radii, param_4, x_22, p_31);
                cov_1 = (_e388 * outside);
            }
            const float4 _e390 = premul(color_2);
            src_1 = _e390;
            break;
        }
        case 5u: {
            const float _e393 = coverage_x(v_22.rect, v_22.radii, x_22, p_31);
            if (_e393 > 0.0) {
                const float _e399 = shadow_value(v_22.aux0_, asfloat(v_22.aux1_), param_4, x_22, p_31);
                float open_1 = (1.0 - _e399);
                cov_1 = (((open_1 >= INSET_CLEAR) ? open_1 : 0.0) * _e393);
            }
            const float4 _e407 = premul(color_2);
            src_1 = _e407;
            break;
        }
        case 6u: {
            if (x_22 == 0u) {
                int2 texel = naga_f2i32((v_22.aux0_.xy + (p_31 - v_22.rect.xy)));
                const float _e417 = sprig_atlas(texel);
                cov_1 = _e417;
            } else {
                float2 u_6 = ((_e69 - v_22.rect.xy) - (0.5).xx);
                float2 i_32 = floor(u_6);
                float2 f_16 = (u_6 - i_32);
                float2 base_6 = v_22.aux0_.xy;
                float2 size_12 = v_22.rect.zw;
                const float _e430 = mask_texel(base_6, size_12, i_32);
                const float _e435 = mask_texel(base_6, size_12, (i_32 + float2(1.0, 0.0)));
                float top_3 = lerp(_e430, _e435, f_16.x);
                const float _e442 = mask_texel(base_6, size_12, (i_32 + float2(0.0, 1.0)));
                const float _e446 = mask_texel(base_6, size_12, (i_32 + (1.0).xx));
                float bottom_3 = lerp(_e442, _e446, f_16.x);
                cov_1 = lerp(top_3, bottom_3, f_16.y);
            }
            if (v_22.tail.w != 0u) {
                const float4 _e455 = path_paint(v_22, _e69);
                src_1 = _e455;
            } else {
                const float4 _e456 = premul(color_2);
                src_1 = _e456;
            }
            break;
        }
        case 13u: {
            int2 base_7 = int2(uint2((v_22.aux1_.x & 65535u), (v_22.aux1_.x >> 16u)));
            int2 size_13 = int2(uint2((v_22.aux1_.y & 65535u), (v_22.aux1_.y >> 16u)));
            float2 q_12 = (((_e69 - v_22.rect.xy) * v_22.aux0_.z) - (0.5).xx);
            float2 i_33 = floor(q_12);
            float2 f_17 = (q_12 - i_33);
            int2 k_19 = naga_f2i32(i_33);
            const float4 _e492 = image_texel(base_7, size_13, 0u, k_19, v_22.tail.z);
            const float4 _e500 = image_texel(base_7, size_13, 0u, asint(asuint(k_19) + asuint(int2(int(1), int(0)))), v_22.tail.z);
            float4 top_4 = lerp(_e492, _e500, f_17.x);
            const float4 _e510 = image_texel(base_7, size_13, 0u, asint(asuint(k_19) + asuint(int2(int(0), int(1)))), v_22.tail.z);
            const float4 _e518 = image_texel(base_7, size_13, 0u, asint(asuint(k_19) + asuint(int2(int(1), int(1)))), v_22.tail.z);
            float4 bottom_4 = lerp(_e510, _e518, f_17.x);
            float4 s_12 = lerp(top_4, bottom_4, f_17.y);
            float d_21 = (max(min(s_12.x, s_12.y), min(max(s_12.x, s_12.y), s_12.z)) - 0.5);
            const float _e534 = pixel_scale(x_22);
            cov_1 = clamp(((d_21 * max(((FIELD_RANGE * _e534) / v_22.aux0_.z), 1.0)) + 0.5), 0.0, 1.0);
            const float4 _e548 = premul(color_2);
            src_1 = _e548;
            break;
        }
        case 7u: {
            int2 texel_1 = naga_f2i32(((p_31 - v_22.rect.xy) + v_22.radii.xy));
            cov_1 = param_4;
            if ((v_22.tail.w & LAYER_PROJECT) != 0u) {
                const float4 _e568 = projected_layer(center_1, v_22.radii.xy, v_22.tail.y, v_22.tail.z);
                src_1 = _e568;
            } else {
                const float4 _e571 = sprig_layer(texel_1, v_22.tail.z);
                src_1 = _e571;
            }
            if ((v_22.tail.w & LAYER_TINT) != 0u) {
                const float4 _e578 = premul(color_2);
                float _e580 = src_1.w;
                src_1 = (_e578 * _e580);
            } else {
                if ((v_22.tail.w & LAYER_MATRIX) != 0u) {
                    const Cold _e590 = sprig_cold(v_22.tail.y);
                    float4 _e591 = src_1;
                    const float4 _e592 = color_matrix(_e590, _e591);
                    src_1 = _e592;
                }
            }
            break;
        }
        case 12u: {
            cov_1 = 1.0;
            if ((v_22.tail.w & 6u) != 0u) {
                const float4 _e600 = blur_resample(v_22, p_31, param_4);
                src_1 = _e600;
            } else {
                const float4 _e601 = gaussian_pass(v_22, p_31, param_4);
                src_1 = _e601;
            }
            break;
        }
        case 9u: {
            float2 mp = (p_31 - v_22.aux0_.xy);
            if (mp.x >= 0.0) {
                local_100 = (mp.y >= 0.0);
            } else {
                local_100 = false;
            }
            bool _e616 = local_100;
            if (_e616) {
                local_101 = (mp.x < v_22.aux0_.z);
            } else {
                local_101 = false;
            }
            bool _e624 = local_101;
            if (_e624) {
                local_102 = (mp.y < v_22.aux0_.w);
            } else {
                local_102 = false;
            }
            bool _e632 = local_102;
            if (_e632) {
                const float4 _e637 = sprig_mask_layer(naga_f2i32((mp + v_22.radii.zw)));
                if ((v_22.tail.w & 1u) != 0u) {
                    m_3 = (((0.2125 * _e637.x) + (0.7154 * _e637.y)) + (0.0721 * _e637.z));
                } else {
                    m_3 = _e637.w;
                }
                float _e656 = m_3;
                m_3 = clamp(_e656, 0.0, 1.0);
            }
            if ((v_22.tail.w & 2u) != 0u) {
                float _e666 = m_3;
                m_3 = (1.0 - _e666);
            }
            float _e669 = m_3;
            cov_1 = (param_4 * _e669);
            const float4 _e680 = sprig_layer(naga_f2i32(((p_31 - v_22.rect.xy) + v_22.radii.xy)), v_22.tail.z);
            src_1 = _e680;
            break;
        }
        case 11u: {
            const float _e689 = joined_coverage(v_22.rect, v_22.radii, (naga_div(v_22.aux1_.z, IMAGE_JOIN_TOP) & 15u), x_22, p_31, _e69);
            cov_1 = _e689;
            if ((v_22.aux1_.z & IMAGE_CUT) != 0u) {
                float2 size_14 = (float2(float((v_22.aux1_.y & 65535u)), float((v_22.aux1_.y >> 16u))) / v_22.aux0_.zw);
                uint flags_6 = ((TILED | (((v_22.aux1_.z & IMAGE_REPEAT_X) != 0u) ? TILE_X : 0u)) | (((v_22.aux1_.z & IMAGE_REPEAT_Y) != 0u) ? TILE_Y : 0u));
                float _e731 = cov_1;
                const float _e743 = tile_cut(uint4(flags_6, asuint(v_22.aux0_.x), asuint(v_22.aux0_.y), asuint(size_14.x)), size_14.y, v_22.rect, x_22, p_31);
                cov_1 = (_e731 * _e743);
            }
            float2 tile_size_1 = (float2(float((v_22.aux1_.y & 65535u)), float((v_22.aux1_.y >> 16u))) / v_22.aux0_.zw);
            float _e759 = cov_1;
            const float _e764 = tile_gaps(v_22.aux0_.xy, tile_size_1, v_22.tile_gap, v_22.rect, x_22, _e69);
            cov_1 = (_e759 * _e764);
            float4 t_18 = (float4(uint4((v_22.aux1_.w & 255u), ((v_22.aux1_.w >> 8u) & 255u), ((v_22.aux1_.w >> 16u) & 255u), (v_22.aux1_.w >> 24u))) / (255.0).xxxx);
            const float4 _e791 = image_color(v_22, _e69);
            src_1 = (_e791 * float4((t_18.xyz * t_18.w), t_18.w));
            break;
        }
        case 8u: {
            int2 texel_2 = naga_f2i32((p_31 - v_22.aux0_.xy));
            const float _e804 = coverage(v_22.rect, v_22.radii, p_31);
            cov_1 = _e804;
            const float4 _e807 = sprig_layer(texel_2, v_22.tail.z);
            src_1 = _e807;
            const bool _e812 = host_masked(v_22.radii, v_22.alpha, v_22.head.z);
            if (!(_e812)) {
                float4 _e814 = src_1;
                return _e814;
            }
            break;
        }
        default: {
            break;
        }
    }
    float _e815 = cov_1;
    const float _e820 = clip_coverage(v_22.head.z, p_31);
    cov_1 = (max(_e815, 0.0) * _e820);
    float4 _e822 = src_1;
    float _e823 = cov_1;
    return (_e822 * _e823);
}

float4 sprig_page_fragment(Varyings v_23)
{
    const float4 _e1 = shade(v_23);
    return (_e1 * v_23.alpha);
}

float4 sprig_fragment(Varyings v_24)
{
    const bool _e1 = sprig_filtered(v_24);
    if (_e1) {
        const float4 _e2 = sprig_filter_fragment(v_24);
        return _e2;
    }
    const float4 _e3 = sprig_page_fragment(v_24);
    return _e3;
}

float4 sprig_plain_fragment(Varyings v_25)
{
    bool local_103 = (bool)0;
    bool local_104 = (bool)0;
    float4 src_2 = (0.0).xxxx;
    bool local_105 = (bool)0;
    float cov_2 = 0.0;

    const Globals _e4 = sprig_globals();
    float2 p_32 = (floor(v_25.position.xy) + _e4.origin);
    float2 center_2 = (p_32 + (0.5).xx);
    pixel_center = center_2;
    uint kind_10 = v_25.head.y;
    if (!((kind_10 == LINEAR))) {
        local_103 = (kind_10 == RADIAL);
    } else {
        local_103 = true;
    }
    bool _e21 = local_103;
    if (!(_e21)) {
        local_104 = (kind_10 == CONIC);
    } else {
        local_104 = true;
    }
    bool _e28 = local_104;
    if (_e28) {
        float param_5 = asfloat(v_25.tail.x);
        const float2 _e35 = tiled(v_25.aux1_, param_5, (0.0).xx, center_2);
        const float _e36 = wrapped_t(v_25, kind_10, _e35);
        if ((v_25.aux1_.x & GRADIENT_RAMP) != 0u) {
            const Stop _e51 = sprig_stop((v_25.tail.y + v_25.tail.w));
            if (!((_e36 < _e51.offset))) {
                local_105 = (_e36 > asfloat(_e51.color));
            } else {
                local_105 = true;
            }
            bool _e61 = local_105;
            if (_e61) {
                return (0.0).xxxx;
            }
            const float4 _e68 = strip_color(v_25.tail.y, v_25.tail.w, _e36);
            src_2 = _e68;
        } else {
            const float4 _e73 = sample_(v_25.tail.y, v_25.tail.w, _e36);
            src_2 = _e73;
        }
        const float _e79 = fill_coverage(v_25.rect, v_25.radii, v_25.aux1_.x, 0u, p_32, center_2);
        float4 _e80 = src_2;
        const float _e84 = tile_cut(v_25.aux1_, param_5, v_25.rect, 0u, p_32);
        return ((_e80 * _e84) * (max(_e79, 0.0) * v_25.alpha));
    }
    if (kind_10 == GLYPH) {
        const float _e102 = sprig_atlas(naga_f2i32((v_25.aux0_.xy + (p_32 - v_25.rect.xy))));
        cov_2 = _e102;
    } else {
        const float _e108 = fill_coverage(v_25.rect, v_25.radii, v_25.aux1_.x, 0u, p_32, center_2);
        cov_2 = _e108;
    }
    const float4 _e111 = premul(v_25.head.x);
    float _e112 = cov_2;
    return (_e111 * (max(_e112, 0.0) * v_25.alpha));
}

#endif // SPRIG_PAINT_HLSL
