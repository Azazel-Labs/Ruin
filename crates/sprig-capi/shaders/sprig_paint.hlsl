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
static const int MAX_BLUR_REACH = int(512);
static const uint FIELD = 13u;
static const float FIELD_RANGE = 8.0;
static const uint LAYER_MATRIX = 1u;
static const uint LAYER_TINT = 2u;
static const uint LAYER_PROJECT = 4u;
static const float NEAR_W = 0.0001;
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
static const uint PART_EVEN_ODD = 4u;
static const uint PART_ROUNDED = 3u;
static const uint PART_INVERTED = 128u;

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
    float2 d_2 = _e1.t.xy;
    float2 t_8 = float2((((_e9.m.x * d_2.x) + (_e9.m.z * d_2.y)) + _e9.t.x), (((_e9.m.y * d_2.x) + (_e9.m.w * d_2.y)) + _e9.t.y));
    const Xform xform_3 = ConstructXform(_e9.m, float4(t_8, _e9.t.zw), _e9.im, float4((_e9.it.xy - d_2), 0.0, 0.0));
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

float2 local(uint x_2, float2 c)
{
    if (x_2 == 0u) {
        return c;
    }
    const Xform _e4 = xform(x_2);
    if (_e4.t.w == 0.0) {
        return (c - _e4.t.xy);
    }
    return float2((((_e4.im.x * c.x) + (_e4.im.z * c.y)) + _e4.it.x), (((_e4.im.y * c.x) + (_e4.im.w * c.y)) + _e4.it.y));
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
    uint n_6 = tr.head.y;
    const float2 _e9 = linear_point(first_1, 0u);
    if (!((n_6 == 1u))) {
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
    hi = n_6;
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
    uint right = clamp(_e52, 1u, (n_6 - 1u));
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
    float r_6 = (1.0 - s);
    return ((((((3.0 * r_6) * r_6) * s) * a) + ((((3.0 * r_6) * s) * s) * b_1)) + ((s * s) * s));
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

    float t_9 = clamp(t0_, 0.0, 1.0);
    if ((tr_1.head.x & 255u) == 2u) {
        const float _e12 = linear_ease(tr_1, t_9, before_1);
        return _e12;
    }
    if ((tr_1.head.x & 255u) == 1u) {
        float n_7 = float(max(tr_1.head.y, 1u));
        uint position_2 = ((tr_1.head.x >> 8u) & 3u);
        step_ = floor((t_9 * n_7));
        if (!((position_2 == 0u))) {
            local_3 = (position_2 == 3u);
        } else {
            local_3 = true;
        }
        bool _e41 = local_3;
        if (_e41) {
            float _e42 = step_;
            step_ = (_e42 + 1.0);
        }
        jumps = n_7;
        if (position_2 == 2u) {
            jumps = max((n_7 - 1.0), 1.0);
        } else {
            if (position_2 == 3u) {
                jumps = (n_7 + 1.0);
            }
        }
        if (before_1) {
            local_4 = (frac((t_9 * n_7)) == 0.0);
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
    float4 p_22 = tr_1.ease;
    if (p_22.x == p_22.y) {
        local_5 = (p_22.z == p_22.w);
    } else {
        local_5 = false;
    }
    bool _e83 = local_5;
    if (!(_e83)) {
        local_6 = (t_9 == 0.0);
    } else {
        local_6 = true;
    }
    bool _e90 = local_6;
    if (!(_e90)) {
        local_7 = (t_9 == 1.0);
    } else {
        local_7 = true;
    }
    bool _e97 = local_7;
    if (_e97) {
        return t_9;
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
            const float _e114 = bezier(p_22.x, p_22.z, mid_1);
            if (_e114 < t_9) {
                lo_1 = mid_1;
            } else {
                hi_1 = mid_1;
            }
        }
    }
    float _e121 = lo_1;
    float _e122 = hi_1;
    const float _e126 = bezier(p_22.y, p_22.w, (0.5 * (_e121 + _e122)));
    return _e126;
}

float progress(Track tr_2)
{
    bool local_8 = (bool)0;

    const Track _e2 = track(0u);
    float time = asfloat(_e2.head.z);
    float start_4 = asfloat(tr_2.head.z);
    float duration = asfloat(tr_2.head.w);
    if (time < start_4) {
        return 0.0;
    }
    if (!((duration <= 0.0))) {
        local_8 = (time >= (start_4 + duration));
    } else {
        local_8 = true;
    }
    bool _e22 = local_8;
    if (_e22) {
        return 1.0;
    }
    float t_10 = ((time - start_4) / duration);
    const float _e27 = ease(tr_2, t_10, false);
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

float directed(uint d, float n, float f_1)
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
    return (_e21 ? (1.0 - f_1) : f_1);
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
    uint d_3 = ((tr_3.head.y >> 8u) & 3u);
    uint fill = ((tr_3.head.y >> 10u) & 3u);
    elapsed = (time_1 - asfloat(tr_3.head.z));
    if ((tr_3.head.y & 4096u) != 0u) {
        elapsed = tr_3.ease.y;
    }
    float _e31 = elapsed;
    if (_e31 < 0.0) {
        const float _e36 = directed(d_3, 0.0, 0.0);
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
            const float _e77 = directed(d_3, 0.0, 1.0);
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
        const float _e106 = directed(d_3, (whole ? (iterations - 1.0) : floor(iterations)), (whole ? 1.0 : frac(iterations)));
        return _e106;
    }
    float _e107 = elapsed;
    float it = (_e107 / duration_1);
    const float _e111 = directed(d_3, floor(it), frac(it));
    return _e111;
}

bool animation_before(Track tr_4)
{
    float elapsed_1 = (float)0;
    bool local_14 = (bool)0;
    bool local_15 = (bool)0;
    float last = 0.0;

    uint d_4 = ((tr_4.head.y >> 8u) & 3u);
    const Track _e8 = track(0u);
    elapsed_1 = (asfloat(_e8.head.z) - asfloat(tr_4.head.z));
    if ((tr_4.head.y & 4096u) != 0u) {
        elapsed_1 = tr_4.ease.y;
    }
    float _e25 = elapsed_1;
    if (_e25 < 0.0) {
        const float _e30 = directed(d_4, 0.0, 0.0);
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
        const float _e65 = directed(d_4, _e63, 0.0);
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
    uint n_8 = (_e1.head.y & 255u);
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
        if ((_e57 + 1u) < n_8) {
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
    const Track _e82 = track((first_2 + min((_e75 + 1u), (n_8 - 1u))));
    float span = (asfloat(_e82.head.z) - asfloat(_e74.head.z));
    if (span > 0.0) {
        t = ((_e34 - asfloat(_e74.head.z)) / span);
    }
    if (shadow) {
        uint _e99 = at;
        const Cold _e101 = track_extra((first_2 + _e99));
        xa = asuint(_e101.radii);
        uint _e104 = at;
        const Cold _e111 = track_extra((first_2 + min((_e104 + 1u), (n_8 - 1u))));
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

float4 premul(uint c_1)
{
    float4 v_12 = (float4(c_1 & 0xFF, c_1 >> 8 & 0xFF, c_1 >> 16 & 0xFF, c_1 >> 24) / 255.0);
    return float4((v_12.xyz * v_12.w), v_12.w);
}

uint mix_color(uint a_1, uint b_2, float e_1)
{
    const float4 _e3 = premul(a_1);
    const float4 _e4 = premul(b_2);
    float4 m_3 = clamp((_e3 + ((_e4 - _e3) * e_1)), (0.0).xxxx, (1.0).xxxx);
    if (m_3.w <= 0.0) {
        return 0u;
    }
    float4 _e25 = float4(min((m_3.xyz / (m_3.w).xxx), (1.0).xxx), m_3.w);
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
    float4 a_6 = asfloat(_e1.a);
    return max((a_6 + ((asfloat(_e1.b) - a_6) * _e1.e)), (0.0).xxxx);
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
            uint c_9 = (_e11 - 1u);
            const Track _e14 = track(binding_index);
            k_5 = _e14.head.y;
            mask = (1.0).xxxx;
            uint _e21 = n_1;
            if (_e21 > 0u) {
                k_5 = ((c_9 == 3u) ? corners.w : ((c_9 == 2u) ? corners.z : ((c_9 == 1u) ? corners.y : corners.x)));
                mask = float4(float((c_9 == 0u)), float((c_9 == 1u)), float((c_9 == 2u)), float((c_9 == 3u)));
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
    float f_2 = min(min(ratios.x, ratios.y), min(ratios.z, ratios.w));
    float4 inset = float4((rect.y - base.y), (((base.x + base.z) - rect.x) - rect.z), (((base.y + base.w) - rect.y) - rect.w), (rect.x - base.x));
    float4 reduced = max(((r_2 * f_2) - float4(max(inset.w, inset.x), max(inset.y, inset.x), max(inset.y, inset.z), max(inset.w, inset.z))), (0.0).xxxx);
    const Cold _e77 = track_extra(k_6);
    uint mask_1 = asuint(_e77.radii).x;
    float4 kept = float4((((mask_1).xxxx >> uint4(0u, 1u, 2u, 3u)) & (1u).xxxx));
    return ((reduced * sign(r_2)) * kept);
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

float fade_of(uint c_2)
{
    float a_2 = 1.0;
    uint k_7 = (uint)0;
    bool local_18 = (bool)0;
    float o = (float)0;

    const Clip _e3 = sprig_clip(c_2);
    k_7 = _e3.alpha;
    uint2 loop_bound_4 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_4 == uint2(0u, 0u))) { break; }
        loop_bound_4 -= uint2(loop_bound_4.y == 0u, 1u);
        uint _e6 = k_7;
        if (_e6 != 0u) {
            float _e11 = a_2;
            local_18 = (_e11 > 0.0);
        } else {
            local_18 = false;
        }
        bool _e15 = local_18;
        if (_e15) {
        } else {
            break;
        }
        {
            uint _e16 = k_7;
            const Clip _e17 = sprig_clip(_e16);
            o = _e17.rect.x;
            uint t_11 = (_e17.flags >> 16u);
            if (t_11 != 0u) {
                const Mix _e26 = track_mix(t_11);
                float start_5 = asfloat(_e26.a.x);
                o = clamp((start_5 + ((asfloat(_e26.b.x) - start_5) * _e26.e)), 0.0, 1.0);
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
    uint kind = (uint)0;
    Cold rest = (Cold)0;
    Varyings out_ = (Varyings)0;
    bool local_19 = (bool)0;
    bool local_20 = (bool)0;
    bool local_21 = (bool)0;
    bool local_22 = (bool)0;
    bool local_23 = (bool)0;
    uint following = (uint)0;
    uint k_8 = (uint)0;
    float4 base_1 = (float4)0;
    bool local_24 = (bool)0;
    bool local_25 = (bool)0;
    bool local_26 = (bool)0;
    bool local_27 = (bool)0;
    bool local_28 = (bool)0;
    float4 b_3 = (float4)0;

    kind = (inst_1.head.x & 65535u);
    uint follows = (inst_1.head.x >> 16u);
    uint more = inst_1.head.w;
    uint _e14 = kind;
    if (_e14 == BARE_GLYPH) {
        kind = GLYPH;
        rest.aux0_ = float4(float((more & 65535u)), float((more >> 16u)), 0.0, 0.0);
    } else {
        const Cold _e28 = sprig_cold(more);
        rest = _e28;
    }
    out_.rect = inst_1.rect;
    float4 _e34 = rest.radii;
    out_.radii = _e34;
    float4 _e37 = rest.aux0_;
    out_.aux0_ = _e37;
    uint4 _e40 = rest.aux1_;
    out_.aux1_ = _e40;
    uint _e43 = kind;
    out_.head = uint4(inst_1.color, _e43, inst_1.head.yz);
    uint4 _e49 = rest.tail;
    out_.tail = _e49;
    out_.tile_gap = (0.0).xx;
    uint _e53 = kind;
    if (!((_e53 == LINEAR))) {
        uint _e59 = kind;
        local_19 = (_e59 == RADIAL);
    } else {
        local_19 = true;
    }
    bool _e63 = local_19;
    if (!(_e63)) {
        uint _e67 = kind;
        local_20 = (_e67 == CONIC);
    } else {
        local_20 = true;
    }
    bool gradient = local_20;
    if (gradient) {
        uint _e76 = rest.aux1_.x;
        local_21 = ((_e76 & TILE_GAPS) != 0u);
    } else {
        local_21 = false;
    }
    bool _e82 = local_21;
    if (!(_e82)) {
        uint _e86 = kind;
        if (_e86 == IMAGE) {
            uint _e93 = rest.aux1_.z;
            local_23 = ((_e93 & IMAGE_GAPS) != 0u);
        } else {
            local_23 = false;
        }
        bool _e99 = local_23;
        local_22 = _e99;
    } else {
        local_22 = true;
    }
    bool _e101 = local_22;
    if (_e101) {
        const Cold _e105 = sprig_cold((more + 1u));
        out_.tile_gap = _e105.radii.xy;
    }
    following = follows;
    uint2 loop_bound_5 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_5 == uint2(0u, 0u))) { break; }
        loop_bound_5 -= uint2(loop_bound_5.y == 0u, 1u);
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
            uint _e140 = kind;
            if (_e140 == HOST) {
                uint _e144 = k_8;
                float4 _e145 = base_1;
                const float4 _e148 = track_radii(_e144, _e139, _e145, asfloat(_e113.b));
                out_.radii = (_e148 * asfloat(_e113.head.w));
            } else {
                uint _e153 = kind;
                if (_e153 == SHADOW) {
                    uint _e160 = rest.tail.w;
                    local_24 = ((_e160 & SEAM_UNDERLAY) != 0u);
                } else {
                    local_24 = false;
                }
                bool _e166 = local_24;
                if (_e166) {
                    float4 bound = asfloat(_e113.b);
                    uint _e169 = k_8;
                    float4 _e170 = base_1;
                    const float4 _e171 = track_radii(_e169, _e139, _e170, bound);
                    float2 lo_6 = max((inst_1.rect.xy - bound.xy), (0.0).xx);
                    float2 hi_6 = max((((bound.xy + bound.zw) - inst_1.rect.xy) - inst_1.rect.zw), (0.0).xx);
                    float4 dx = float4(lo_6.x, hi_6.x, hi_6.x, lo_6.x);
                    float4 dy = float4(lo_6.y, lo_6.y, hi_6.y, hi_6.y);
                    const Cold _e201 = track_extra(binding_index_1);
                    float4 own = _e201.radii;
                    out_.radii = max(max(own, (((_e171 - dx) - dy) - sqrt(((2.0 * dx) * dy)))), (0.0).xxxx);
                    uint _e216 = k_8;
                    float4 _e217 = base_1;
                    float4 _e219 = rest.aux0_;
                    const float4 _e220 = track_radii(_e216, _e139, _e217, _e219);
                    out_.aux1_ = asuint(_e220);
                } else {
                    uint _e222 = kind;
                    if (_e222 == SHADOW) {
                        uint _e225 = k_8;
                        float4 _e226 = base_1;
                        float4 _e227 = base_1;
                        const float4 _e228 = track_radii(_e225, _e139, _e226, _e227);
                        float _e232 = base_1.z;
                        float spread_1 = ((inst_1.rect.z - _e232) * 0.5);
                        const float4 _e237 = outset_radii(_e228, spread_1);
                        out_.radii = _e237;
                        uint _e239 = k_8;
                        float4 _e240 = base_1;
                        float4 _e242 = rest.aux0_;
                        const float4 _e243 = track_radii(_e239, _e139, _e240, _e242);
                        out_.aux1_ = asuint(_e243);
                    } else {
                        uint _e246 = k_8;
                        float4 _e247 = base_1;
                        const float4 _e249 = track_radii(_e246, _e139, _e247, inst_1.rect);
                        out_.radii = _e249;
                        uint _e250 = kind;
                        if (_e250 == INSET) {
                            float _e255 = rest.aux0_.z;
                            float spread_2 = ((_e255 - inst_1.rect.z) * 0.5);
                            float4 _e263 = out_.radii;
                            const float4 _e264 = outset_radii(_e263, spread_2);
                            out_.aux1_ = asuint(_e264);
                        }
                    }
                }
            }
        } else {
            uint _e266 = k_8;
            const Mix _e267 = track_mix(_e266);
            float e_3 = _e267.e;
            uint _e269 = k_8;
            const Track _e270 = track(_e269);
            if ((_e270.head.x & SHADOW_TRACK) != 0u) {
                float4 a_7 = asfloat(_e267.a);
                float4 s_3 = (a_7 + ((asfloat(_e267.b) - a_7) * e_3));
                bool present_a = ((_e267.extra_a.y & 1u) != 0u);
                bool present_b = ((_e267.extra_b.y & 1u) != 0u);
                if (!(!(present_a))) {
                    if (present_b) {
                        local_26 = (e_3 >= 0.5);
                    } else {
                        local_26 = false;
                    }
                    bool _e305 = local_26;
                    local_25 = _e305;
                } else {
                    local_25 = true;
                }
                bool use_b = local_25;
                uint flags_5 = (use_b ? _e267.extra_b.y : _e267.extra_a.y);
                bool inset_1 = ((flags_5 & 2u) != 0u);
                if (!(present_a)) {
                    local_27 = present_b;
                } else {
                    local_27 = true;
                }
                bool _e321 = local_27;
                if (_e321) {
                    uint _e324 = kind;
                    local_28 = (inset_1 == (_e324 == INSET));
                } else {
                    local_28 = false;
                }
                bool visible_shadow = local_28;
                const uint _e337 = mix_color(_e267.extra_a.x, _e267.extra_b.x, e_3);
                out_.head.x = (visible_shadow ? _e337 : 0u);
                out_.tail.x = asuint((max(s_3.z, 0.0) * 0.5));
                uint _e350 = kind;
                float spread_3 = ((_e350 == INSET) ? -(s_3.w) : s_3.w);
                float4 _e355 = out_.rect;
                float4 _e362 = out_.rect;
                float4 r_7 = float4(((_e355.xy + s_3.xy) - (spread_3).xx), max((_e362.zw + ((2.0 * spread_3)).xx), (0.0).xx));
                float4 _e373 = out_.radii;
                const float4 _e374 = outset_radii(_e373, spread_3);
                uint _e375 = kind;
                if (_e375 == INSET) {
                    out_.aux0_ = r_7;
                    out_.aux1_ = asuint(_e374);
                } else {
                    out_.rect = r_7;
                    out_.radii = _e374;
                }
            } else {
                uint _e383 = k_8;
                const Track _e384 = track(_e383);
                if ((_e384.head.x & FILTER_TRACK) != 0u) {
                    float4 a_8 = asfloat(_e267.a);
                    float4 value_1 = (a_8 + ((asfloat(_e267.b) - a_8) * e_3));
                    uint _e398 = kind;
                    if (_e398 == BLUR) {
                        out_.tail.x = asuint(max(value_1.x, 0.0));
                    } else {
                        uint _e407 = kind;
                        if (_e407 == LAYER) {
                            float4 _e412 = out_.rect;
                            float4 _e425 = out_.rect;
                            out_.rect = float4((_e412.xy + (sign(value_1.yz) * floor((abs(value_1.yz) + (0.5).xx)))), _e425.zw);
                            uint _e428 = k_8;
                            const Track _e429 = track(_e428);
                            if ((_e429.head.x & FILTER_TINT) != 0u) {
                                const uint _e442 = mix_color(_e267.extra_a.x, _e267.extra_b.x, e_3);
                                out_.head.x = _e442;
                                uint _e445 = out_.tail.w;
                                out_.tail.w = (_e445 | LAYER_TINT);
                            }
                        }
                    }
                } else {
                    uint _e448 = kind;
                    if (_e448 == LAYER) {
                        float a_9 = asfloat(_e267.a.x);
                        out_.tail.x = asuint(clamp((a_9 + ((asfloat(_e267.b.x) - a_9) * e_3)), 0.0, 1.0));
                    } else {
                        uint _e466 = kind;
                        if (_e466 == BORDER) {
                            uint _e469 = k_8;
                            const Track _e470 = track(_e469);
                            if ((_e470.head.x & BORDER_COLOR_TRACK) != 0u) {
                                uint _e479 = out_.tail.w;
                                if ((_e479 & ONE_COLOR) != 0u) {
                                    uint _e487 = out_.head.x;
                                    out_.aux1_ = (_e487).xxxx;
                                }
                                uint _e489 = k_8;
                                const Track _e490 = track(_e489);
                                uint side_2 = ((_e490.head.x >> BORDER_SIDE_SHIFT) & 3u);
                                const uint _e501 = mix_color(_e267.a.x, _e267.b.x, e_3);
                                bool should_continue = false;
                                switch(side_2) {
                                    case 0u: {
                                        out_.aux1_.x = _e501;
                                        break;
                                    }
                                    case 1u: {
                                        out_.aux1_.y = _e501;
                                        break;
                                    }
                                    case 2u: {
                                        out_.aux1_.z = _e501;
                                        break;
                                    }
                                    default: {
                                        out_.aux1_.w = _e501;
                                        break;
                                    }
                                }
                            } else {
                                const uint _e515 = mix_color(_e267.a.x, _e267.b.x, e_3);
                                const uint _e520 = mix_color(_e267.a.y, _e267.b.y, e_3);
                                const uint _e525 = mix_color(_e267.a.z, _e267.b.z, e_3);
                                const uint _e530 = mix_color(_e267.a.w, _e267.b.w, e_3);
                                out_.aux1_ = uint4(_e515, _e520, _e525, _e530);
                            }
                            uint _e534 = out_.tail.w;
                            out_.tail.w = (_e534 & 4294967279u);
                        } else {
                            const uint _e543 = mix_color(_e267.a.x, _e267.b.x, e_3);
                            out_.head.x = _e543;
                        }
                    }
                }
            }
        }
    }
    float4 _e545 = out_.rect;
    float4 _e548 = out_.rect;
    float4 _e551 = out_.rect;
    b_3 = float4(_e545.xy, (_e548.xy + _e551.zw));
    uint _e556 = kind;
    if (_e556 == SHADOW) {
        uint _e561 = out_.tail.x;
        float pad = ((3.0 * asfloat(_e561)) + 1.0);
        float4 _e567 = b_3;
        b_3 = (_e567 + float4(-(pad), -(pad), pad, pad));
    }
    float4 _e574 = b_3;
    const float4 _e575 = device_bounds(inst_1.head.z, _e574);
    b_3 = _e575;
    const Clip _e578 = sprig_clip(inst_1.head.y);
    float4 cb = _e578.bounds;
    float4 _e580 = b_3;
    float4 _e584 = b_3;
    b_3 = float4(max(_e580.xy, cb.xy), min(_e584.zw, cb.zw));
    float4 _e589 = b_3;
    float4 _e592 = b_3;
    b_3 = float4(floor(_e589.xy), ceil(_e592.zw));
    float4 _e596 = b_3;
    float4 _e598 = b_3;
    float4 _e600 = b_3;
    b_3 = float4(_e596.xy, max(_e598.zw, _e600.xy));
    const float _e606 = fade_of(inst_1.head.y);
    if (_e606 <= 0.0) {
        float4 _e609 = b_3;
        float4 _e611 = b_3;
        b_3 = float4(_e609.xy, _e611.xy);
    }
    float2 corner_3 = float2(float((vi_1 & 1u)), float((vi_1 >> 1u)));
    float4 _e621 = b_3;
    float4 _e623 = b_3;
    float2 p_23 = lerp(_e621.xy, _e623.zw, corner_3);
    const Globals _e626 = sprig_globals();
    float2 ndc = ((((p_23 - _e626.origin) / _e626.size) * 2.0) - (1.0).xx);
    out_.position = float4(ndc.x, -(ndc.y), 0.0, 1.0);
    out_.alpha = _e606;
    Varyings _e644 = out_;
    const Varyings varyings = _e644;
    return varyings;
}

float3 edge(float4 rect_1, float4 radii, float2 p_1)
{
    float r_3 = (float)0;
    bool local_29 = (bool)0;

    float2 h = (rect_1.zw * 0.5);
    float2 q0_ = (p_1 - (rect_1.xy + h));
    if (q0_.x < 0.0) {
        r_3 = ((q0_.y < 0.0) ? radii.x : radii.w);
    } else {
        r_3 = ((q0_.y < 0.0) ? radii.y : radii.z);
    }
    float _e25 = r_3;
    r_3 = min(_e25, min(h.x, h.y));
    float _e32 = r_3;
    float2 q_3 = ((abs(q0_) - h) + (_e32).xx);
    float2 s_4 = float2(((q0_.x < 0.0) ? -1.0 : 1.0), ((q0_.y < 0.0) ? -1.0 : 1.0));
    if (q_3.x > 0.0) {
        local_29 = (q_3.y > 0.0);
    } else {
        local_29 = false;
    }
    bool _e57 = local_29;
    if (_e57) {
        float l_1 = sqrt(((q_3.x * q_3.x) + (q_3.y * q_3.y)));
        float _e66 = r_3;
        return float3((l_1 - _e66), ((s_4 * q_3) / (l_1).xx));
    }
    float _e75 = r_3;
    float d_5 = (max(q_3.x, q_3.y) - _e75);
    if (q_3.x > q_3.y) {
        return float3(d_5, s_4.x, 0.0);
    }
    return float3(d_5, 0.0, s_4.y);
}

float edge_coverage(float d_1, float2 n_2)
{
    float near = 1.0;

    float2 m_4 = abs(n_2);
    float a_10 = max(m_4.x, m_4.y);
    float b_6 = min(m_4.x, m_4.y);
    float flat = ((a_10 - b_6) * 0.5);
    float end = ((a_10 + b_6) * 0.5);
    float t_12 = abs(d_1);
    if (t_12 <= flat) {
        near = (0.5 + (t_12 / a_10));
    } else {
        if (t_12 < end) {
            float u = (end - t_12);
            near = (1.0 - ((u * u) / ((2.0 * a_10) * b_6)));
        }
    }
    float _e31 = near;
    float _e34 = near;
    return ((d_1 <= 0.0) ? _e34 : (1.0 - _e31));
}

float coverage(float4 rect_2, float4 radii_1, float2 p_2)
{
    if (all((radii_1 <= (0.0).xxxx))) {
        float w_1 = clamp((min((p_2.x + 1.0), (rect_2.x + rect_2.z)) - max(p_2.x, rect_2.x)), 0.0, 1.0);
        float h_1 = clamp((min((p_2.y + 1.0), (rect_2.y + rect_2.w)) - max(p_2.y, rect_2.y)), 0.0, 1.0);
        return (w_1 * h_1);
    }
    const float3 _e39 = edge(rect_2, radii_1, (p_2 + (0.5).xx));
    const float _e42 = edge_coverage(_e39.x, _e39.yz);
    return _e42;
}

float coverage_x(float4 rect_3, float4 radii_2, uint x_3, float2 p_3)
{
    if (x_3 == 0u) {
        const float _e6 = coverage(rect_3, radii_2, p_3);
        return _e6;
    }
    const Xform _e7 = xform(x_3);
    if (_e7.t.w == 0.0) {
        const float _e15 = coverage(rect_3, radii_2, (p_3 - _e7.t.xy));
        return _e15;
    }
    const float2 _e19 = local(x_3, (p_3 + (0.5).xx));
    const float3 _e20 = edge(rect_3, radii_2, _e19);
    float2 g_2 = float2(((_e7.im.x * _e20.y) + (_e7.im.y * _e20.z)), ((_e7.im.z * _e20.y) + (_e7.im.w * _e20.z)));
    float len_2 = sqrt(((g_2.x * g_2.x) + (g_2.y * g_2.y)));
    if (len_2 <= 0.0) {
        return 0.0;
    }
    const float _e55 = edge_coverage((_e20.x * len_2), (g_2 / (len_2).xx));
    return _e55;
}

float joined_coverage(float4 rect_4, float4 radii_3, uint flags_1, uint x_4, float2 p_4, float2 lc)
{
    float4 j = float4(min(((flags_1).xxxx & uint4(1u, 2u, 4u, 8u)), (1u).xxxx));
    float4 inside = float4(step(rect_4.y, lc.y), (1.0 - step((rect_4.x + rect_4.z), lc.x)), (1.0 - step((rect_4.y + rect_4.w), lc.y)), step(rect_4.x, lc.x));
    float4 keep = lerp((1.0).xxxx, inside, j);
    float4 g_3 = (j * JOIN_PAST);
    float4 grown = float4((rect_4.x - g_3.w), (rect_4.y - g_3.x), ((rect_4.z + g_3.y) + g_3.w), ((rect_4.w + g_3.x) + g_3.z));
    const float _e67 = coverage_x(grown, radii_3, x_4, p_4);
    return ((((keep.x * keep.y) * keep.z) * keep.w) * _e67);
}

float fill_coverage(float4 rect_5, float4 radii_4, uint flags_2, uint x_5, float2 p_5, float2 lc_1)
{
    uint joins = (naga_div(flags_2, FILL_JOIN_TOP) & 15u);
    if (joins == 0u) {
        const float _e12 = coverage_x(rect_5, radii_4, x_5, p_5);
        return _e12;
    }
    const float _e13 = joined_coverage(rect_5, radii_4, joins, x_5, p_5, lc_1);
    return _e13;
}

bool host_masked(float4 radii_5, float alpha, uint clip_)
{
    bool local_30 = (bool)0;
    uint i_5 = (uint)0;
    bool local_31 = (bool)0;
    bool local_32 = (bool)0;

    if (!((alpha < 1.0))) {
        local_30 = (max(max(radii_5.x, radii_5.y), max(radii_5.z, radii_5.w)) > 0.0);
    } else {
        local_30 = true;
    }
    bool _e18 = local_30;
    if (_e18) {
        return true;
    }
    i_5 = clip_;
    uint2 loop_bound_6 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_6 == uint2(0u, 0u))) { break; }
        loop_bound_6 -= uint2(loop_bound_6.y == 0u, 1u);
        uint _e21 = i_5;
        if (_e21 != 0u) {
        } else {
            break;
        }
        {
            uint _e24 = i_5;
            const Clip _e25 = sprig_clip(_e24);
            if ((_e25.flags & FADES) == 0u) {
                if (!((_e25.radii.w < 0.0))) {
                    if (_e25.xform != 0u) {
                        const Xform _e44 = xform(_e25.xform);
                        local_32 = (_e44.t.w != 0.0);
                    } else {
                        local_32 = false;
                    }
                    bool _e50 = local_32;
                    local_31 = _e50;
                } else {
                    local_31 = true;
                }
                bool _e52 = local_31;
                if (_e52) {
                    return true;
                }
                float4 r_8 = _e25.radii;
                if (max(max(r_8.x, r_8.y), max(r_8.z, r_8.w)) > 0.0) {
                    return true;
                }
            }
            i_5 = _e25.parent;
        }
    }
    return false;
}

Stop ConstructStop(float arg0, uint arg1) {
    Stop ret = (Stop)0;
    ret.offset = arg0;
    ret.color = arg1;
    return ret;
}

float2 stop_pair(uint i_7)
{
    const Stop _e1 = sprig_stop(i_7);
    return float2(_e1.offset, asfloat(_e1.color));
}

float mean_clamped(float u0_, float u1_)
{
    float lo_7 = min(u0_, u1_);
    float hi_7 = max(u0_, u1_);
    if (hi_7 <= 0.0) {
        return 0.0;
    }
    if (lo_7 >= 1.0) {
        return 1.0;
    }
    float span_1 = (hi_7 - lo_7);
    if (span_1 < 1e-6) {
        return clamp((0.5 * (lo_7 + hi_7)), 0.0, 1.0);
    }
    float t0_2 = clamp((-(lo_7) / span_1), 0.0, 1.0);
    float t1_1 = clamp(((1.0 - lo_7) / span_1), 0.0, 1.0);
    return ((((t1_1 - t0_2) * 0.5) * (max(lo_7, 0.0) + min(hi_7, 1.0))) + (1.0 - t1_1));
}

float edge_area(float2 p0_, float2 p1_, float2 p_6)
{
    float dir = 1.0;
    float2 a_3 = (float2)0;
    float2 b_4 = (float2)0;

    if (p0_.y == p1_.y) {
        return 0.0;
    }
    a_3 = p0_;
    b_4 = p1_;
    if (p0_.y > p1_.y) {
        dir = -1.0;
        a_3 = p1_;
        b_4 = p0_;
    }
    float _e16 = a_3.y;
    float y0_ = max(_e16, p_6.y);
    float _e20 = b_4.y;
    float y1_ = min(_e20, (p_6.y + 1.0));
    if (y1_ <= y0_) {
        return 0.0;
    }
    float2 _e27 = b_4;
    float2 _e28 = a_3;
    float2 d_6 = (_e27 - _e28);
    float _e31 = a_3.x;
    float _e33 = a_3.y;
    float x0_ = (_e31 + (((y0_ - _e33) / d_6.y) * d_6.x));
    float _e41 = a_3.x;
    float _e43 = a_3.y;
    float x1_ = (_e41 + (((y1_ - _e43) / d_6.y) * d_6.x));
    float _e50 = dir;
    const float _e61 = mean_clamped(((p_6.x + 1.0) - x0_), ((p_6.x + 1.0) - x1_));
    return ((_e50 * (y1_ - y0_)) * _e61);
}

float naga_mod(float lhs, float rhs) {
    return lhs - rhs * trunc(lhs / rhs);
}

float polygon_coverage(uint at_1, uint n_3, bool even_odd, uint x_6, float2 p_7)
{
    float2 prev = (float2)0;
    float a_4 = 0.0;
    uint i_8 = 0u;

    if (n_3 == 0u) {
        return 0.0;
    }
    const Xform _e8 = xform(x_6);
    const float2 _e12 = stop_pair(((at_1 + n_3) - 1u));
    const float2 _e13 = to_device(_e8, _e12);
    prev = _e13;
    uint2 loop_bound_7 = uint2(4294967295u, 4294967295u);
    bool loop_init_3 = true;
    while(true) {
        if (all(loop_bound_7 == uint2(0u, 0u))) { break; }
        loop_bound_7 -= uint2(loop_bound_7.y == 0u, 1u);
        if (!loop_init_3) {
            uint _e30 = i_8;
            i_8 = (_e30 + 1u);
        }
        loop_init_3 = false;
        uint _e19 = i_8;
        if (_e19 < n_3) {
        } else {
            break;
        }
        {
            uint _e21 = i_8;
            const float2 _e23 = stop_pair((at_1 + _e21));
            const float2 _e24 = to_device(_e8, _e23);
            float _e25 = a_4;
            float2 _e26 = prev;
            const float _e27 = edge_area(_e26, _e24, p_7);
            a_4 = (_e25 + _e27);
            prev = _e24;
        }
    }
    if (!(even_odd)) {
        float _e33 = a_4;
        return min(abs(_e33), 1.0);
    }
    float _e37 = a_4;
    float s_5 = naga_mod(abs(_e37), 2.0);
    return ((s_5 > 1.0) ? (2.0 - s_5) : s_5);
}

float3 ellipse_edge(float2 c_3, float2 r_4, float2 p_8)
{
    float2 u_1 = ((p_8 - c_3) / r_4);
    float2 g_4 = (u_1 / r_4);
    float k1_ = sqrt(((u_1.x * u_1.x) + (u_1.y * u_1.y)));
    float k2_ = sqrt(((g_4.x * g_4.x) + (g_4.y * g_4.y)));
    if (k2_ <= 0.0) {
        return float3(-(min(r_4.x, r_4.y)), 1.0, 0.0);
    }
    return float3(((k1_ * (k1_ - 1.0)) / k2_), (g_4 / (k2_).xx));
}

float shape_coverage(uint kind_1, uint at_2, bool matrix_, uint x_7, float2 p_9)
{
    float4 radii_6 = (0.0).xxxx;
    uint m = (uint)0;
    float2 l = (float2)0;
    float4 s_1 = float4(1.0, 0.0, 0.0, 1.0);
    float3 e_2 = (float3)0;
    bool local_33 = (bool)0;
    float2 g = (float2)0;

    const float2 _e5 = stop_pair(at_2);
    const float2 _e8 = stop_pair((at_2 + 1u));
    float4 rect_11 = float4(_e5, _e8);
    m = (at_2 + 2u);
    if (kind_1 == PART_ROUNDED) {
        const float2 _e20 = stop_pair((at_2 + 2u));
        const float2 _e23 = stop_pair((at_2 + 3u));
        radii_6 = float4(_e20, _e23);
        m = (at_2 + 4u);
        if (!(matrix_)) {
            float4 _e28 = radii_6;
            const float _e29 = coverage_x(rect_11, _e28, x_7, p_9);
            return _e29;
        }
    }
    const Xform _e30 = xform(x_7);
    bool moves = (_e30.t.w == 0.0);
    const float2 _e38 = local(x_7, (p_9 + (0.5).xx));
    l = _e38;
    if (moves) {
        l = ((p_9 - _e30.t.xy) + (0.5).xx);
    }
    if (matrix_) {
        uint _e52 = m;
        const float2 _e53 = stop_pair(_e52);
        uint _e54 = m;
        const float2 _e57 = stop_pair((_e54 + 1u));
        s_1 = float4(_e53, _e57);
        uint _e59 = m;
        const float2 _e62 = stop_pair((_e59 + 2u));
        float _e64 = s_1.x;
        float _e66 = l.x;
        float _e69 = s_1.z;
        float _e71 = l.y;
        float _e77 = s_1.y;
        float _e79 = l.x;
        float _e82 = s_1.w;
        float _e84 = l.y;
        l = float2((((_e64 * _e66) + (_e69 * _e71)) + _e62.x), (((_e77 * _e79) + (_e82 * _e84)) + _e62.y));
    }
    if (kind_1 == PART_ROUNDED) {
        float4 _e93 = radii_6;
        float2 _e94 = l;
        const float3 _e95 = edge(rect_11, _e93, _e94);
        e_2 = _e95;
    } else {
        float2 _e96 = l;
        const float3 _e97 = ellipse_edge(_e5, _e8, _e96);
        e_2 = _e97;
    }
    if (!(matrix_)) {
        local_33 = moves;
    } else {
        local_33 = false;
    }
    bool _e102 = local_33;
    if (_e102) {
        float _e104 = e_2.x;
        float3 _e105 = e_2;
        const float _e107 = edge_coverage(_e104, _e105.yz);
        return _e107;
    }
    float _e109 = s_1.x;
    float _e111 = e_2.y;
    float _e114 = s_1.y;
    float _e116 = e_2.z;
    float _e120 = s_1.z;
    float _e122 = e_2.y;
    float _e125 = s_1.w;
    float _e127 = e_2.z;
    float2 n_9 = float2(((_e109 * _e111) + (_e114 * _e116)), ((_e120 * _e122) + (_e125 * _e127)));
    g = n_9;
    if (!(moves)) {
        g = float2(((_e30.im.x * n_9.x) + (_e30.im.y * n_9.y)), ((_e30.im.z * n_9.x) + (_e30.im.w * n_9.y)));
    }
    float _e153 = g.x;
    float _e155 = g.x;
    float _e158 = g.y;
    float _e160 = g.y;
    float len_3 = sqrt(((_e153 * _e155) + (_e158 * _e160)));
    if (len_3 <= 0.0) {
        return 0.0;
    }
    float _e168 = e_2.x;
    float2 _e170 = g;
    const float _e173 = edge_coverage((_e168 * len_3), (_e170 / (len_3).xx));
    return _e173;
}

uint naga_f2u32(float value) {
    return uint(clamp(value, 0.0, 4294967000.0));
}

float exact_clip(Clip k_9, float2 p_10)
{
    uint at_3 = (uint)0;
    float c_4 = 0.0;
    uint i_9 = 0u;
    float v_1 = (float)0;
    uint next = (uint)0;

    at_3 = naga_f2u32(k_9.radii.x);
    uint parts = naga_f2u32(k_9.radii.y);
    uint2 loop_bound_8 = uint2(4294967295u, 4294967295u);
    bool loop_init_4 = true;
    while(true) {
        if (all(loop_bound_8 == uint2(0u, 0u))) { break; }
        loop_bound_8 -= uint2(loop_bound_8.y == 0u, 1u);
        if (!loop_init_4) {
            uint _e102 = i_9;
            i_9 = (_e102 + 1u);
        }
        loop_init_4 = false;
        uint _e13 = i_9;
        if (_e13 < parts) {
        } else {
            break;
        }
        {
            uint _e15 = at_3;
            const Stop _e16 = sprig_stop(_e15);
            uint word = _e16.color;
            uint kind_6 = (word & 3u);
            bool matrix_1 = ((word & PART_MATRIX) != 0u);
            v_1 = 0.0;
            uint _e26 = at_3;
            next = (_e26 + 1u);
            if (kind_6 == PART_POLYGON) {
                uint count_4 = (word >> 16u);
                uint _e34 = at_3;
                const float _e42 = polygon_coverage((_e34 + 1u), count_4, ((word & PART_EVEN_ODD) != 0u), k_9.xform, p_10);
                v_1 = _e42;
                uint _e43 = at_3;
                next = ((_e43 + 1u) + count_4);
            } else {
                if (kind_6 != 0u) {
                    uint _e49 = at_3;
                    const float _e53 = shape_coverage(kind_6, (_e49 + 1u), matrix_1, k_9.xform, p_10);
                    v_1 = _e53;
                    uint _e54 = at_3;
                    next = ((_e54 + ((kind_6 == PART_ROUNDED) ? 5u : 3u)) + (matrix_1 ? 3u : 0u));
                }
            }
            if ((word & PART_INVERTED) != 0u) {
                float _e69 = v_1;
                v_1 = (1.0 - _e69);
            }
            float _e72 = v_1;
            v_1 = (_e72 * _e16.offset);
            uint op = ((word >> 5u) & 3u);
            if (op == 0u) {
                float _e81 = c_4;
                float _e82 = v_1;
                c_4 = max(_e81, _e82);
            } else {
                if (op == 1u) {
                    float _e86 = c_4;
                    float _e87 = v_1;
                    c_4 = (_e86 * (1.0 - _e87));
                } else {
                    if (op == 2u) {
                        float _e93 = c_4;
                        float _e94 = v_1;
                        c_4 = min(_e93, _e94);
                    } else {
                        float _e96 = c_4;
                        float _e97 = v_1;
                        c_4 = abs((_e96 - _e97));
                    }
                }
            }
            uint _e100 = next;
            at_3 = _e100;
        }
    }
    float _e104 = c_4;
    return _e104;
}

int2 naga_f2i32(float2 value) {
    return int2(clamp(value, -2147483600.0, 2147483500.0));
}

float mask_texel(float2 base_2, float2 size, float2 i_10)
{
    bool local_34 = (bool)0;

    if (!(any((i_10 < (0.0).xx)))) {
        local_34 = any((i_10 >= size));
    } else {
        local_34 = true;
    }
    bool _e13 = local_34;
    if (_e13) {
        return 0.0;
    }
    const float _e17 = sprig_atlas(naga_f2i32((base_2 + i_10)));
    return _e17;
}

float clip_mask(Clip k_10, float2 p_12)
{
    float s_6 = max(k_10.radii.z, 1.0);
    const float2 _e10 = local(k_10.xform, (p_12 + (0.5).xx));
    float2 u_2 = (((_e10 - k_10.rect.xy) / (s_6).xx) - (0.5).xx);
    float2 i_21 = floor(u_2);
    float2 f_3 = (u_2 - i_21);
    float2 base_4 = k_10.radii.xy;
    float2 size_7 = (k_10.rect.zw / (s_6).xx);
    const float _e27 = mask_texel(base_4, size_7, i_21);
    const float _e32 = mask_texel(base_4, size_7, (i_21 + float2(1.0, 0.0)));
    float top = lerp(_e27, _e32, f_3.x);
    const float _e39 = mask_texel(base_4, size_7, (i_21 + float2(0.0, 1.0)));
    const float _e43 = mask_texel(base_4, size_7, (i_21 + (1.0).xx));
    float bottom = lerp(_e39, _e43, f_3.x);
    return lerp(top, bottom, f_3.y);
}

float clip_coverage(uint clip_1, float2 p_13)
{
    float c_5 = 1.0;
    uint i_11 = (uint)0;
    bool local_35 = (bool)0;

    i_11 = clip_1;
    uint2 loop_bound_9 = uint2(4294967295u, 4294967295u);
    while(true) {
        if (all(loop_bound_9 == uint2(0u, 0u))) { break; }
        loop_bound_9 -= uint2(loop_bound_9.y == 0u, 1u);
        uint _e5 = i_11;
        if (_e5 != 0u) {
            float _e10 = c_5;
            local_35 = (_e10 > 0.0);
        } else {
            local_35 = false;
        }
        bool _e14 = local_35;
        if (_e14) {
        } else {
            break;
        }
        {
            uint _e15 = i_11;
            const Clip _e16 = sprig_clip(_e15);
            if ((_e16.flags & FADES) != 0u) {
            } else {
                if (_e16.radii.w < -1.5) {
                    float _e26 = c_5;
                    const float _e27 = exact_clip(_e16, p_13);
                    c_5 = (_e26 * _e27);
                } else {
                    if (_e16.radii.w < 0.0) {
                        float _e33 = c_5;
                        const float _e34 = clip_mask(_e16, p_13);
                        c_5 = (_e33 * _e34);
                    } else {
                        float _e36 = c_5;
                        const float _e40 = coverage_x(_e16.rect, _e16.radii, _e16.xform, p_13);
                        c_5 = (_e36 * _e40);
                    }
                }
            }
            i_11 = _e16.parent;
        }
    }
    float _e43 = c_5;
    return _e43;
}

float4 inset_radii(float4 r_5, float4 s_2)
{
    return max(float4((r_5.x - max(s_2.w, s_2.x)), (r_5.y - max(s_2.y, s_2.x)), (r_5.z - max(s_2.y, s_2.z)), (r_5.w - max(s_2.w, s_2.z))), (0.0).xxxx);
}

float erf(float x_8)
{
    float t_1 = (float)0;

    float s_7 = sign(x_8);
    float a_11 = abs(x_8);
    t_1 = (1.0 + ((0.278393 + ((0.230389 + (0.078108 * (a_11 * a_11))) * a_11)) * a_11));
    float _e15 = t_1;
    float _e16 = t_1;
    t_1 = (_e15 * _e16);
    float _e18 = t_1;
    float _e19 = t_1;
    return (s_7 - (s_7 / (_e18 * _e19)));
}

float gaussian(float x_9, float sigma)
{
    return (exp((-((x_9 * x_9)) / ((2.0 * sigma) * sigma))) / (2.5066283 * sigma));
}

float rounded_box_shadow_x(float x_10, float y, float sigma_1, float corner, float2 half_)
{
    float delta = min(((half_.y - corner) - abs(y)), 0.0);
    float curved = ((half_.x - corner) + sqrt(max(((corner * corner) - (delta * delta)), 0.0)));
    float k_12 = (0.70710677 / sigma_1);
    const float _e24 = erf(((x_10 - curved) * k_12));
    float lo_8 = (0.5 + (0.5 * _e24));
    const float _e31 = erf(((x_10 + curved) * k_12));
    float hi_8 = (0.5 + (0.5 * _e31));
    return (hi_8 - lo_8);
}

float shadow_value(float4 rect_6, float4 radii_7, float sigma_2, uint x_11, float2 p_14)
{
    float y_1 = (float)0;
    float value = 0.0;
    int i_12 = int(0);

    if (sigma_2 < 0.05) {
        const float _e7 = coverage_x(rect_6, radii_7, x_11, p_14);
        return _e7;
    }
    float corner_4 = min(max(max(radii_7.x, radii_7.y), max(radii_7.z, radii_7.w)), (min(rect_6.z, rect_6.w) * 0.5));
    float2 half_1 = (rect_6.zw * 0.5);
    const float2 _e27 = local(x_11, (p_14 + (0.5).xx));
    float2 q_4 = (_e27 - (rect_6.xy + half_1));
    float low = (q_4.y - half_1.y);
    float high = (q_4.y + half_1.y);
    float start_6 = clamp((-3.0 * sigma_2), low, high);
    float end_1 = clamp((3.0 * sigma_2), low, high);
    float step_1 = ((end_1 - start_6) / 4.0);
    y_1 = (start_6 + (step_1 * 0.5));
    uint2 loop_bound_10 = uint2(4294967295u, 4294967295u);
    bool loop_init_5 = true;
    while(true) {
        if (all(loop_bound_10 == uint2(0u, 0u))) { break; }
        loop_bound_10 -= uint2(loop_bound_10.y == 0u, 1u);
        if (!loop_init_5) {
            int _e71 = i_12;
            i_12 = asint(asuint(_e71) + asuint(int(1)));
        }
        loop_init_5 = false;
        int _e54 = i_12;
        if (_e54 < int(4)) {
        } else {
            break;
        }
        {
            float _e57 = value;
            float _e60 = y_1;
            const float _e62 = rounded_box_shadow_x(q_4.x, (q_4.y - _e60), sigma_2, corner_4, half_1);
            float _e63 = y_1;
            const float _e64 = gaussian(_e63, sigma_2);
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

float4 image_texel(int2 base_3, int2 size_1, uint flags_3, int2 i_13, uint source_1)
{
    int2 wrapped = int2(naga_mod(asint(asuint(naga_mod(i_13.x, size_1.x)) + asuint(size_1.x)), size_1.x), naga_mod(asint(asuint(naga_mod(i_13.y, size_1.y)) + asuint(size_1.y)), size_1.y));
    int2 clamped = clamp(i_13, (int(0)).xx, asint(asuint(size_1) - asuint((int(1)).xx)));
    int x_16 = (((flags_3 & IMAGE_REPEAT_X) != 0u) ? wrapped.x : clamped.x);
    int y_2 = (((flags_3 & IMAGE_REPEAT_Y) != 0u) ? wrapped.y : clamped.y);
    const float4 _e42 = sprig_image(asint(asuint(base_3) + asuint(int2(x_16, y_2))), source_1);
    return _e42;
}

float4 layer_texel(float2 i_14, float2 size_2, float2 corner_1, uint source_3)
{
    bool local_36 = (bool)0;
    bool local_37 = (bool)0;
    bool local_38 = (bool)0;

    if (!((i_14.x < 0.0))) {
        local_36 = (i_14.y < 0.0);
    } else {
        local_36 = true;
    }
    bool _e14 = local_36;
    if (!(_e14)) {
        local_37 = (i_14.x >= size_2.x);
    } else {
        local_37 = true;
    }
    bool _e22 = local_37;
    if (!(_e22)) {
        local_38 = (i_14.y >= size_2.y);
    } else {
        local_38 = true;
    }
    bool _e30 = local_38;
    if (_e30) {
        return (0.0).xxxx;
    }
    const float4 _e35 = sprig_layer(naga_f2i32((i_14 + corner_1)), source_3);
    return _e35;
}

float4 projected_layer(float2 p_17, float2 corner_2, uint record, uint source_4)
{
    const Cold _e4 = sprig_cold(record);
    float w_2 = (((_e4.aux0_.z * p_17.x) + (_e4.aux0_.w * p_17.y)) + asfloat(_e4.aux1_.x));
    if (w_2 <= NEAR_W) {
        return (0.0).xxxx;
    }
    float2 q_5 = float2(((((_e4.radii.x * p_17.x) + (_e4.radii.z * p_17.y)) + _e4.aux0_.x) / w_2), ((((_e4.radii.y * p_17.x) + (_e4.radii.w * p_17.y)) + _e4.aux0_.y) / w_2));
    float2 origin_3 = float2(asfloat(_e4.aux1_.y), asfloat(_e4.aux1_.z));
    float2 size_8 = float2(asfloat(_e4.aux1_.w), asfloat(_e4.tail.x));
    float2 s_8 = ((q_5 - origin_3) - (0.5).xx);
    float2 i_22 = floor(s_8);
    float2 f_4 = (s_8 - i_22);
    const float4 _e69 = layer_texel(i_22, size_8, corner_2, source_4);
    const float4 _e74 = layer_texel((i_22 + float2(1.0, 0.0)), size_8, corner_2, source_4);
    const float4 _e79 = layer_texel((i_22 + float2(0.0, 1.0)), size_8, corner_2, source_4);
    const float4 _e84 = layer_texel((i_22 + float2(1.0, 1.0)), size_8, corner_2, source_4);
    return lerp(lerp(_e69, _e74, f_4.x), lerp(_e79, _e84, f_4.x), f_4.y);
}

float4 color_matrix(Cold m_1, float4 c_6)
{
    float a_12 = clamp(dot(asfloat(m_1.tail), c_6), 0.0, 1.0);
    float3 rgb = float3(dot(m_1.radii, c_6), dot(m_1.aux0_, c_6), dot(asfloat(m_1.aux1_), c_6));
    return float4(clamp(rgb, (0.0).xxx, (a_12).xxx), a_12);
}

float4 image_color(Varyings v_2, float2 point_)
{
    uint flags_4 = (uint)0;
    float2 c_7 = (float2)0;

    int2 base_5 = int2(uint2((v_2.aux1_.x & 65535u), (v_2.aux1_.x >> 16u)));
    int2 size_9 = int2(uint2((v_2.aux1_.y & 65535u), (v_2.aux1_.y >> 16u)));
    flags_4 = v_2.aux1_.z;
    c_7 = point_;
    float2 tile_size = (float2(size_9) / v_2.aux0_.zw);
    if (v_2.tile_gap.x > 0.0) {
        float period = (tile_size.x + v_2.tile_gap.x);
        float _e39 = c_7.x;
        float _e41 = c_7.x;
        c_7.x = (_e39 - (period * floor((((_e41 - v_2.aux0_.x) + (v_2.tile_gap.x * 0.5)) / period))));
        uint _e54 = flags_4;
        flags_4 = (_e54 & 4294967293u);
    }
    if (v_2.tile_gap.y > 0.0) {
        float period_1 = (tile_size.y + v_2.tile_gap.y);
        float _e66 = c_7.y;
        float _e68 = c_7.y;
        c_7.y = (_e66 - (period_1 * floor((((_e68 - v_2.aux0_.y) + (v_2.tile_gap.y * 0.5)) / period_1))));
        uint _e81 = flags_4;
        flags_4 = (_e81 & 4294967291u);
    }
    float2 _e84 = c_7;
    float2 u_3 = ((_e84 - v_2.aux0_.xy) * v_2.aux0_.zw);
    uint _e91 = flags_4;
    if ((_e91 & IMAGE_NEAREST) != 0u) {
        uint _e96 = flags_4;
        const float4 _e101 = image_texel(base_5, size_9, _e96, naga_f2i32(floor(u_3)), v_2.tail.z);
        return _e101;
    }
    float2 q_6 = (u_3 - (0.5).xx);
    float2 i_23 = floor(q_6);
    float2 f_5 = (q_6 - i_23);
    int2 k_13 = naga_f2i32(i_23);
    uint _e108 = flags_4;
    const float4 _e111 = image_texel(base_5, size_9, _e108, k_13, v_2.tail.z);
    uint _e112 = flags_4;
    const float4 _e119 = image_texel(base_5, size_9, _e112, asint(asuint(k_13) + asuint(int2(int(1), int(0)))), v_2.tail.z);
    float4 top_1 = lerp(_e111, _e119, f_5.x);
    uint _e122 = flags_4;
    const float4 _e129 = image_texel(base_5, size_9, _e122, asint(asuint(k_13) + asuint(int2(int(0), int(1)))), v_2.tail.z);
    uint _e130 = flags_4;
    const float4 _e137 = image_texel(base_5, size_9, _e130, asint(asuint(k_13) + asuint(int2(int(1), int(1)))), v_2.tail.z);
    float4 bottom_1 = lerp(_e129, _e137, f_5.x);
    return lerp(top_1, bottom_1, f_5.y);
}

float4 sample_(uint start, uint count, float t_2)
{
    uint i_15 = 1u;

    if (count == 0u) {
        return (0.0).xxxx;
    }
    const Stop _e7 = sprig_stop(start);
    if (t_2 <= _e7.offset) {
        const float4 _e11 = premul(_e7.color);
        return _e11;
    }
    uint2 loop_bound_11 = uint2(4294967295u, 4294967295u);
    bool loop_init_6 = true;
    while(true) {
        if (all(loop_bound_11 == uint2(0u, 0u))) { break; }
        loop_bound_11 -= uint2(loop_bound_11.y == 0u, 1u);
        if (!loop_init_6) {
            uint _e42 = i_15;
            i_15 = (_e42 + 1u);
        }
        loop_init_6 = false;
        uint _e14 = i_15;
        if (_e14 < count) {
        } else {
            break;
        }
        {
            uint _e16 = i_15;
            const Stop _e20 = sprig_stop(((start + _e16) - 1u));
            uint _e21 = i_15;
            const Stop _e23 = sprig_stop((start + _e21));
            if (t_2 <= _e23.offset) {
                float span_2 = (_e23.offset - _e20.offset);
                float f_6 = ((span_2 > 0.0) ? ((t_2 - _e20.offset) / span_2) : 1.0);
                const float4 _e37 = premul(_e20.color);
                const float4 _e39 = premul(_e23.color);
                return lerp(_e37, _e39, f_6);
            }
        }
    }
    const Stop _e47 = sprig_stop(((start + count) - 1u));
    const float4 _e49 = premul(_e47.color);
    return _e49;
}

float4 path_paint(Varyings v_3, float2 c_8)
{
    float t_3 = (float)0;
    bool local_39 = (bool)0;

    float4 m_5 = v_3.radii;
    float2 q_7 = float2((((m_5.x * c_8.x) + (m_5.z * c_8.y)) + v_3.aux0_.z), (((m_5.y * c_8.x) + (m_5.w * c_8.y)) + v_3.aux0_.w));
    t_3 = q_7.x;
    if (v_3.aux1_.z != 0u) {
        float2 f_7 = asfloat(v_3.aux1_.xy);
        float2 d_7 = (q_7 - f_7);
        float a_13 = dot(d_7, d_7);
        float b_7 = dot(f_7, d_7);
        float cc = (dot(f_7, f_7) - 1.0);
        float s_9 = ((-(b_7) + sqrt(max(((b_7 * b_7) - (a_13 * cc)), 0.0))) / a_13);
        if (a_13 > 0.0) {
            local_39 = (s_9 > 0.0);
        } else {
            local_39 = false;
        }
        bool _e57 = local_39;
        t_3 = (_e57 ? (1.0 / s_9) : 0.0);
    }
    switch(v_3.aux1_.w) {
        case 1u: {
            float _e62 = t_3;
            float _e63 = t_3;
            float r_9 = (_e62 - (2.0 * floor((_e63 / 2.0))));
            t_3 = ((r_9 > 1.0) ? (2.0 - r_9) : r_9);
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
    const float4 _e84 = sample_(v_3.tail.y, v_3.tail.w, _e83);
    return _e84;
}

float2 tiled(uint4 aux1_, float param, float2 gap, float2 lc_2)
{
    if ((aux1_.x & TILED) == 0u) {
        return lc_2;
    }
    float2 o_1 = asfloat(aux1_.yz);
    float2 s_10 = float2(asfloat(aux1_.w), param);
    float2 d_8 = (lc_2 - o_1);
    float2 period_2 = (s_10 + gap);
    float2 w_3 = ((o_1 + d_8) - (period_2 * floor(((d_8 + (gap * 0.5)) / period_2))));
    return float2((((aux1_.x & TILE_X) != 0u) ? w_3.x : lc_2.x), (((aux1_.x & TILE_Y) != 0u) ? w_3.y : lc_2.y));
}

float tile_cut(uint4 aux1_1, float param_1, float4 rect_7, uint x_12, float2 p_18)
{
    bool local_40 = (bool)0;
    bool local_41 = (bool)0;
    bool local_42 = (bool)0;
    bool local_43 = (bool)0;
    bool local_44 = (bool)0;
    bool local_45 = (bool)0;
    bool local_46 = (bool)0;

    if ((aux1_1.x & TILED) == 0u) {
        return 1.0;
    }
    float2 o_2 = asfloat(aux1_1.yz);
    float2 e_4 = (o_2 + float2(asfloat(aux1_1.w), param_1));
    float2 lo_9 = rect_7.xy;
    float2 hi_9 = (rect_7.xy + rect_7.zw);
    bool free_x = ((aux1_1.x & TILE_X) == 0u);
    bool free_y = ((aux1_1.x & TILE_Y) == 0u);
    if (free_x) {
        local_40 = (o_2.x > (lo_9.x + 0.001));
    } else {
        local_40 = false;
    }
    bool cut_x0_ = local_40;
    if (free_y) {
        local_41 = (o_2.y > (lo_9.y + 0.001));
    } else {
        local_41 = false;
    }
    bool cut_y0_ = local_41;
    if (free_x) {
        local_42 = (e_4.x < (hi_9.x - 0.001));
    } else {
        local_42 = false;
    }
    bool cut_x1_ = local_42;
    if (free_y) {
        local_43 = (e_4.y < (hi_9.y - 0.001));
    } else {
        local_43 = false;
    }
    bool cut_y1_ = local_43;
    if (!(cut_x0_)) {
        local_44 = cut_y0_;
    } else {
        local_44 = true;
    }
    bool _e71 = local_44;
    if (!(_e71)) {
        local_45 = cut_x1_;
    } else {
        local_45 = true;
    }
    bool _e76 = local_45;
    if (!(_e76)) {
        local_46 = cut_y1_;
    } else {
        local_46 = true;
    }
    bool _e81 = local_46;
    if (!(_e81)) {
        return 1.0;
    }
    float2 a_14 = float2((cut_x0_ ? o_2.x : (lo_9.x - 2.0)), (cut_y0_ ? o_2.y : (lo_9.y - 2.0)));
    float2 b_8 = float2((cut_x1_ ? e_4.x : (hi_9.x + 2.0)), (cut_y1_ ? e_4.y : (hi_9.y + 2.0)));
    const float _e113 = coverage_x(float4(a_14, max((b_8 - a_14), (0.0).xx)), (0.0).xxxx, x_12, p_18);
    return _e113;
}

float gap_integral(float at_4, float size_3, float gap_1)
{
    float period_3 = (size_3 + gap_1);
    float n_10 = floor((at_4 / period_3));
    return ((n_10 * gap_1) + clamp(((at_4 - (n_10 * period_3)) - size_3), 0.0, gap_1));
}

float gap_axis(float origin, float size_4, float gap_2, float lo_2, float hi_2, float p_19, float footprint)
{
    if (gap_2 <= 0.0) {
        return 1.0;
    }
    float a_15 = max((p_19 - (footprint * 0.5)), lo_2);
    float b_9 = min((p_19 + (footprint * 0.5)), hi_2);
    float len_4 = (b_9 - a_15);
    if (len_4 <= 0.0) {
        return 1.0;
    }
    float period_4 = (size_4 + gap_2);
    float d_9 = (a_15 - origin);
    float start_7 = (d_9 - (period_4 * floor((d_9 / period_4))));
    float full = floor((len_4 / period_4));
    float tail_2 = (len_4 - (full * period_4));
    const float _e34 = gap_integral((start_7 + tail_2), size_4, gap_2);
    const float _e36 = gap_integral(start_7, size_4, gap_2);
    float empty = (((full * gap_2) + _e34) - _e36);
    return clamp((1.0 - (empty / len_4)), 0.0, 1.0);
}

float tile_gaps(float2 origin_1, float2 size_5, float2 gap_3, float4 rect_8, uint x_13, float2 lc_3)
{
    bool local_47 = (bool)0;
    float2 footprint_1 = (1.0).xx;

    if (gap_3.x <= 0.0) {
        local_47 = (gap_3.y <= 0.0);
    } else {
        local_47 = false;
    }
    bool _e15 = local_47;
    if (_e15) {
        return 1.0;
    }
    if (x_13 != 0u) {
        const Xform _e22 = xform(x_13);
        footprint_1 = (abs(_e22.im.xy) + abs(_e22.im.zw));
    }
    float _e39 = footprint_1.x;
    const float _e40 = gap_axis(origin_1.x, size_5.x, gap_3.x, rect_8.x, (rect_8.x + rect_8.z), lc_3.x, _e39);
    float _e50 = footprint_1.y;
    const float _e51 = gap_axis(origin_1.y, size_5.y, gap_3.y, rect_8.y, (rect_8.y + rect_8.w), lc_3.y, _e50);
    return (_e40 * _e51);
}

TileSamples ConstructTileSamples(float3 arg0, float3 arg1) {
    TileSamples ret = (TileSamples)0;
    ret.points = arg0;
    ret.weights = arg1;
    return ret;
}

TileSamples tile_samples(float origin_2, float size_6, float gap_4, float lo_3, float hi_3, float p_20, float footprint_2, float placed)
{
    if (gap_4 <= 0.0) {
        const TileSamples tilesamples = ConstructTileSamples(float3(placed, 0.0, 0.0), float3(1.0, 0.0, 0.0));
        return tilesamples;
    }
    float a_16 = max((p_20 - (footprint_2 * 0.5)), lo_3);
    float b_10 = min((p_20 + (footprint_2 * 0.5)), hi_3);
    float len_5 = max((b_10 - a_16), 0.0);
    float period_5 = (size_6 + gap_4);
    float d_10 = (a_16 - origin_2);
    float start_8 = (d_10 - (period_5 * floor((d_10 / period_5))));
    float full_1 = floor((len_5 / period_5));
    float end_2 = ((start_8 + len_5) - (full_1 * period_5));
    float first_3 = max((min(end_2, size_6) - start_8), 0.0);
    float second = clamp((end_2 - period_5), 0.0, size_6);
    float3 weights = float3((full_1 * size_6), first_3, second);
    float sum_2 = ((weights.x + weights.y) + weights.z);
    float3 points = ((origin_2).xxx + float3((size_6 * 0.5), (start_8 + (first_3 * 0.5)), (second * 0.5)));
    if (sum_2 <= 0.0) {
        const TileSamples tilesamples_1 = ConstructTileSamples(points, (0.0).xxx);
        return tilesamples_1;
    }
    const TileSamples tilesamples_2 = ConstructTileSamples(points, (weights / (sum_2).xxx));
    return tilesamples_2;
}

float gradient_t(Varyings v_4, uint kind_2, float2 q)
{
    float t_4 = 0.0;

    if (kind_2 == LINEAR) {
        float2 d_11 = (v_4.aux0_.zw - v_4.aux0_.xy);
        float len2_ = dot(d_11, d_11);
        t_4 = ((len2_ > 0.0) ? (dot((q - v_4.aux0_.xy), d_11) / len2_) : 0.0);
    } else {
        if (kind_2 == RADIAL) {
            t_4 = length(((q - v_4.aux0_.xy) / v_4.aux0_.zw));
        } else {
            float a_17 = atan2(((q.x - v_4.aux0_.x) / v_4.aux0_.w), (v_4.aux0_.y - q.y));
            t_4 = ((a_17 - v_4.aux0_.z) / TAU);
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
    float d_12 = (t_5 - first_4);
    return ((first_4 + d_12) - (span_3 * floor((d_12 / span_3))));
}

float wrapped_t(Varyings v_5, uint kind_3, float2 q_1)
{
    const float _e3 = gradient_t(v_5, kind_3, q_1);
    if ((v_5.aux1_.x & REPEATING) != 0u) {
        const float _e14 = wrap(v_5.tail.y, v_5.tail.w, _e3);
        return _e14;
    }
    return _e3;
}

float4 gradient_segment(Stop a_5, Stop b_5, float lo_4, float hi_4)
{
    bool local_48 = (bool)0;

    float left = max(lo_4, a_5.offset);
    float right_1 = min(hi_4, b_5.offset);
    if (!((right_1 <= left))) {
        local_48 = (b_5.offset <= a_5.offset);
    } else {
        local_48 = true;
    }
    bool _e16 = local_48;
    if (_e16) {
        return (0.0).xxxx;
    }
    float mid_2 = ((((left - a_5.offset) + (right_1 - a_5.offset)) * 0.5) / (b_5.offset - a_5.offset));
    const float4 _e31 = premul(a_5.color);
    const float4 _e33 = premul(b_5.color);
    return (lerp(_e31, _e33, mid_2) * (right_1 - left));
}

float4 repeated_filtered(uint start_2, uint count_2, float t_6, float width)
{
    bool local_49 = (bool)0;
    float4 color = (0.0).xxxx;
    uint i_16 = 1u;
    bool local_50 = (bool)0;
    bool local_51 = (bool)0;
    bool local_52 = (bool)0;
    bool local_53 = (bool)0;
    bool local_54 = (bool)0;

    if (count_2 == 0u) {
        return (0.0).xxxx;
    }
    const Stop _e8 = sprig_stop(start_2);
    float first_5 = _e8.offset;
    const Stop _e13 = sprig_stop(((start_2 + count_2) - 1u));
    float last_1 = _e13.offset;
    float span_4 = (last_1 - first_5);
    if (!((span_4 <= 0.0))) {
        local_49 = (width <= 0.0);
    } else {
        local_49 = true;
    }
    bool _e24 = local_49;
    if (_e24) {
        const float4 _e25 = sample_(start_2, count_2, t_6);
        return _e25;
    }
    float full_2 = floor((width / span_4));
    float rest_1 = max((width - (full_2 * span_4)), 0.0);
    float phase = (((t_6 - (width * 0.5)) - first_5) / span_4);
    float lo_10 = (first_5 + ((phase - floor(phase)) * span_4));
    float hi_10 = (lo_10 + rest_1);
    float end_3 = (first_5 + max((hi_10 - last_1), 0.0));
    uint2 loop_bound_12 = uint2(4294967295u, 4294967295u);
    bool loop_init_7 = true;
    while(true) {
        if (all(loop_bound_12 == uint2(0u, 0u))) { break; }
        loop_bound_12 -= uint2(loop_bound_12.y == 0u, 1u);
        if (!loop_init_7) {
            uint _e122 = i_16;
            i_16 = (_e122 + 1u);
        }
        loop_init_7 = false;
        uint _e51 = i_16;
        if (_e51 < count_2) {
        } else {
            break;
        }
        {
            uint _e53 = i_16;
            const Stop _e57 = sprig_stop(((start_2 + _e53) - 1u));
            uint _e58 = i_16;
            const Stop _e60 = sprig_stop((start_2 + _e58));
            if (full_2 == 0.0) {
                local_50 = (lo_10 >= _e57.offset);
            } else {
                local_50 = false;
            }
            bool _e68 = local_50;
            if (_e68) {
                local_51 = (hi_10 <= _e60.offset);
            } else {
                local_51 = false;
            }
            bool _e74 = local_51;
            if (_e74) {
                local_52 = (_e60.offset > _e57.offset);
            } else {
                local_52 = false;
            }
            bool _e81 = local_52;
            if (_e81) {
                float mid_3 = (((lo_10 - _e57.offset) + (rest_1 * 0.5)) / (_e60.offset - _e57.offset));
                const float4 _e92 = premul(_e57.color);
                const float4 _e94 = premul(_e60.color);
                return lerp(_e92, _e94, mid_3);
            }
            float4 _e96 = color;
            const float4 _e98 = gradient_segment(_e57, _e60, lo_10, min(hi_10, last_1));
            const float4 _e99 = gradient_segment(_e57, _e60, first_5, end_3);
            color = (_e96 + (_e98 + _e99));
            if (full_2 > 0.0) {
                float4 _e104 = color;
                const float4 _e105 = gradient_segment(_e57, _e60, first_5, last_1);
                color = (_e104 + (full_2 * _e105));
            }
            if (full_2 == 0.0) {
                local_53 = (end_3 == first_5);
            } else {
                local_53 = false;
            }
            bool _e114 = local_53;
            if (_e114) {
                local_54 = (_e60.offset >= hi_10);
            } else {
                local_54 = false;
            }
            bool _e120 = local_54;
            if (_e120) {
                break;
            }
        }
    }
    float4 _e124 = color;
    return clamp((_e124 / (width).xxxx), (0.0).xxxx, (1.0).xxxx);
}

float4 gradient_color(Varyings v_6, uint kind_4, float2 q_2, float width_1)
{
    bool local_55 = (bool)0;

    if (kind_4 == LINEAR) {
        local_55 = (width_1 > 0.0);
    } else {
        local_55 = false;
    }
    bool _e11 = local_55;
    if (_e11) {
        const float _e16 = gradient_t(v_6, kind_4, q_2);
        const float4 _e17 = repeated_filtered(v_6.tail.y, v_6.tail.w, _e16, width_1);
        return _e17;
    }
    const float _e22 = wrapped_t(v_6, kind_4, q_2);
    const float4 _e23 = sample_(v_6.tail.y, v_6.tail.w, _e22);
    return _e23;
}

float pick3_(float3 v_7, uint i_17)
{
    return ((i_17 == 2u) ? v_7.z : ((i_17 == 1u) ? v_7.y : v_7.x));
}

float3 put3_(float3 v_8, uint i_18, float x_14)
{
    return float3(((i_18 == 0u) ? x_14 : v_8.x), ((i_18 == 1u) ? x_14 : v_8.y), ((i_18 == 2u) ? x_14 : v_8.z));
}

float4 sample_at(uint start_3, uint count_3, float t_7, uint at_5)
{
    const Stop _e4 = sprig_stop(start_3);
    if (t_7 <= _e4.offset) {
        const float4 _e8 = premul(_e4.color);
        return _e8;
    }
    if (at_5 >= count_3) {
        const Stop _e13 = sprig_stop(((start_3 + count_3) - 1u));
        const float4 _e15 = premul(_e13.color);
        return _e15;
    }
    const Stop _e19 = sprig_stop(((start_3 + at_5) - 1u));
    const Stop _e21 = sprig_stop((start_3 + at_5));
    float span_5 = (_e21.offset - _e19.offset);
    float f_8 = ((span_5 > 0.0) ? ((t_7 - _e19.offset) / span_5) : 1.0);
    const float4 _e33 = premul(_e19.color);
    const float4 _e35 = premul(_e21.color);
    return lerp(_e33, _e35, f_8);
}

float4 gradient_filtered(Varyings v_9, uint kind_5, float param_2, uint x_15, float2 lc_4)
{
    bool local_56 = (bool)0;
    float width_2 = 0.0;
    bool local_57 = (bool)0;
    float4 axes = float4(1.0, 0.0, 0.0, 1.0);
    float2 footprint_3 = (1.0).xx;
    float3 t0_1 = (0.0).xxx;
    float3 t1_ = (0.0).xxx;
    float3 t2_ = (0.0).xxx;
    uint n_4 = 0u;
    float3 at0_ = (1.0).xxx;
    float3 at1_ = (1.0).xxx;
    float3 at2_ = (1.0).xxx;
    uint k_11 = 1u;
    float4 color_1 = (0.0).xxxx;
    uint n_5 = 0u;

    const float2 _e7 = tiled(v_9.aux1_, param_2, v_9.tile_gap, lc_4);
    if (v_9.tile_gap.x <= 0.0) {
        local_56 = (v_9.tile_gap.y <= 0.0);
    } else {
        local_56 = false;
    }
    bool _e19 = local_56;
    if (_e19) {
        if (kind_5 == LINEAR) {
            local_57 = ((v_9.aux1_.x & REPEATING) != 0u);
        } else {
            local_57 = false;
        }
        bool _e33 = local_57;
        if (_e33) {
            float2 d_13 = (v_9.aux0_.zw - v_9.aux0_.xy);
            float len2_1 = dot(d_13, d_13);
            if (x_15 != 0u) {
                const Xform _e48 = xform(x_15);
                axes = _e48.im;
            }
            if (len2_1 > 0.0) {
                float4 _e52 = axes;
                float4 _e56 = axes;
                width_2 = ((abs(dot(d_13, _e52.xy)) + abs(dot(d_13, _e56.zw))) / len2_1);
            }
        }
        float _e62 = width_2;
        const float4 _e63 = gradient_color(v_9, kind_5, _e7, _e62);
        return _e63;
    }
    if (x_15 != 0u) {
        const Xform _e69 = xform(x_15);
        footprint_3 = (abs(_e69.im.xy) + abs(_e69.im.zw));
    }
    float2 origin_4 = asfloat(v_9.aux1_.yz);
    float2 size_10 = float2(asfloat(v_9.aux1_.w), param_2);
    float _e97 = footprint_3.x;
    const TileSamples _e99 = tile_samples(origin_4.x, size_10.x, v_9.tile_gap.x, v_9.rect.x, (v_9.rect.x + v_9.rect.z), lc_4.x, _e97, _e7.x);
    float _e113 = footprint_3.y;
    const TileSamples _e115 = tile_samples(origin_4.y, size_10.y, v_9.tile_gap.y, v_9.rect.y, (v_9.rect.y + v_9.rect.w), lc_4.y, _e113, _e7.y);
    if (v_9.tail.w == 0u) {
        return (0.0).xxxx;
    }
    uint2 loop_bound_13 = uint2(4294967295u, 4294967295u);
    bool loop_init_8 = true;
    while(true) {
        if (all(loop_bound_13 == uint2(0u, 0u))) { break; }
        loop_bound_13 -= uint2(loop_bound_13.y == 0u, 1u);
        if (!loop_init_8) {
            uint _e160 = n_4;
            n_4 = (_e160 + 1u);
        }
        loop_init_8 = false;
        uint _e133 = n_4;
        if (_e133 < 9u) {
        } else {
            break;
        }
        {
            uint _e136 = n_4;
            uint i_24 = naga_div(_e136, 3u);
            uint _e139 = n_4;
            uint j_1 = (_e139 - (i_24 * 3u));
            const float _e144 = pick3_(_e99.points, i_24);
            const float _e146 = pick3_(_e115.points, j_1);
            const float _e148 = wrapped_t(v_9, kind_5, float2(_e144, _e146));
            if (i_24 == 0u) {
                float3 _e151 = t0_1;
                const float3 _e152 = put3_(_e151, j_1, _e148);
                t0_1 = _e152;
            } else {
                if (i_24 == 1u) {
                    float3 _e155 = t1_;
                    const float3 _e156 = put3_(_e155, j_1, _e148);
                    t1_ = _e156;
                } else {
                    float3 _e157 = t2_;
                    const float3 _e158 = put3_(_e157, j_1, _e148);
                    t2_ = _e158;
                }
            }
        }
    }
    uint2 loop_bound_14 = uint2(4294967295u, 4294967295u);
    bool loop_init_9 = true;
    while(true) {
        if (all(loop_bound_14 == uint2(0u, 0u))) { break; }
        loop_bound_14 -= uint2(loop_bound_14.y == 0u, 1u);
        if (!loop_init_9) {
            uint _e209 = k_11;
            k_11 = (_e209 + 1u);
        }
        loop_init_9 = false;
        uint _e173 = k_11;
        if (_e173 < v_9.tail.w) {
        } else {
            break;
        }
        {
            uint _e179 = k_11;
            const Stop _e181 = sprig_stop((v_9.tail.y + _e179));
            float3 o_3 = (_e181.offset).xxx;
            float3 _e184 = at0_;
            float3 _e185 = t0_1;
            at0_ = (_e184 + ((1.0).xxx - float3((_e185 <= o_3))));
            float3 _e192 = at1_;
            float3 _e193 = t1_;
            at1_ = (_e192 + ((1.0).xxx - float3((_e193 <= o_3))));
            float3 _e200 = at2_;
            float3 _e201 = t2_;
            at2_ = (_e200 + ((1.0).xxx - float3((_e201 <= o_3))));
        }
    }
    uint2 loop_bound_15 = uint2(4294967295u, 4294967295u);
    bool loop_init_10 = true;
    while(true) {
        if (all(loop_bound_15 == uint2(0u, 0u))) { break; }
        loop_bound_15 -= uint2(loop_bound_15.y == 0u, 1u);
        if (!loop_init_10) {
            uint _e263 = n_5;
            n_5 = (_e263 + 1u);
        }
        loop_init_10 = false;
        uint _e216 = n_5;
        if (_e216 < 9u) {
        } else {
            break;
        }
        {
            uint _e219 = n_5;
            uint i_25 = naga_div(_e219, 3u);
            uint _e222 = n_5;
            uint j_2 = (_e222 - (i_25 * 3u));
            const float _e227 = pick3_(_e99.weights, i_25);
            const float _e229 = pick3_(_e115.weights, j_2);
            float weight = (_e227 * _e229);
            if (weight > 0.0) {
                float3 _e233 = t0_1;
                float3 _e234 = t1_;
                float3 _e238 = t2_;
                const float _e242 = pick3_(((i_25 == 2u) ? _e238 : ((i_25 == 1u) ? _e234 : _e233)), j_2);
                float3 _e243 = at0_;
                float3 _e244 = at1_;
                float3 _e248 = at2_;
                const float _e252 = pick3_(((i_25 == 2u) ? _e248 : ((i_25 == 1u) ? _e244 : _e243)), j_2);
                float4 _e253 = color_1;
                const float4 _e259 = sample_at(v_9.tail.y, v_9.tail.w, _e242, naga_f2u32(_e252));
                color_1 = (_e253 + (_e259 * weight));
            }
        }
    }
    float4 _e265 = color_1;
    return _e265;
}

float dot_coverage(float along, float across, float w, float len)
{
    float center_ = (float)0;

    float r_10 = (0.5 * w);
    float steps = max(floor((((len - w) / (2.0 * w)) + 0.5)), 0.0);
    center_ = (0.5 * len);
    if (steps > 0.0) {
        float step_2 = ((len - w) / steps);
        center_ = (r_10 + (clamp(floor((((along - r_10) / step_2) + 0.5)), 0.0, steps) * step_2));
    }
    float _e31 = center_;
    float dx_1 = (along - _e31);
    float dy_1 = (across - r_10);
    return clamp(((r_10 - sqrt(((dx_1 * dx_1) + (dy_1 * dy_1)))) + 0.5), 0.0, 1.0);
}

int naga_neg(int val) {
    return asint(-asuint(val));
}

int naga_f2i32(float value) {
    return int(clamp(value, -2147483600.0, 2147483500.0));
}

float4 shade(Varyings v_10)
{
    bool local_58 = (bool)0;
    float4 src = (0.0).xxxx;
    float cov = 0.0;
    uint side_1 = 0u;
    uint i_19 = 1u;
    bool local_59 = (bool)0;
    bool local_60 = (bool)0;
    bool local_61 = (bool)0;
    float along_1 = (float)0;
    float across_1 = (float)0;
    float len_1 = (float)0;
    float4 sum_1 = (0.0).xxxx;
    float total = 0.0;
    int i_20 = (int)0;
    bool local_62 = (bool)0;
    bool local_63 = (bool)0;
    bool local_64 = (bool)0;
    float m_2 = 0.0;
    bool local_65 = (bool)0;
    bool local_66 = (bool)0;
    bool local_67 = (bool)0;

    const Globals _e4 = sprig_globals();
    float2 p_24 = (floor(v_10.position.xy) + _e4.origin);
    float2 center_1 = (p_24 + (0.5).xx);
    uint color_2 = v_10.head.x;
    uint kind_7 = v_10.head.y;
    float sigma_3 = asfloat(v_10.tail.x);
    uint x_17 = v_10.head.w;
    if (x_17 != 0u) {
        const Xform _e23 = xform(x_17);
        local_58 = (_e23.t.z <= 0.0);
    } else {
        local_58 = false;
    }
    bool _e29 = local_58;
    if (_e29) {
        return (0.0).xxxx;
    }
    const float2 _e32 = local(x_17, center_1);
    switch(kind_7) {
        case 0u: {
            const float _e42 = fill_coverage(v_10.rect, v_10.radii, v_10.aux1_.x, x_17, p_24, _e32);
            cov = _e42;
            const float4 _e43 = premul(color_2);
            src = _e43;
            break;
        }
        case 1u:
        case 2u:
        case 10u: {
            const float _e48 = fill_coverage(v_10.rect, v_10.radii, v_10.aux1_.x, x_17, p_24, _e32);
            cov = _e48;
            const float _e51 = tile_cut(v_10.aux1_, sigma_3, v_10.rect, x_17, p_24);
            const float _e61 = tile_gaps(asfloat(v_10.aux1_.yz), float2(asfloat(v_10.aux1_.w), sigma_3), v_10.tile_gap, v_10.rect, x_17, _e32);
            float cut = (_e51 * _e61);
            const float4 _e63 = gradient_filtered(v_10, kind_7, sigma_3, x_17, _e32);
            src = (_e63 * cut);
            break;
        }
        case 3u: {
            float4 ws = v_10.aux0_;
            float4 inner = float4((v_10.rect.xy + ws.wx), max(((v_10.rect.zw - ws.yz) - ws.wx), (0.0).xx));
            const float _e82 = coverage_x(v_10.rect, v_10.radii, x_17, p_24);
            const float4 _e84 = inset_radii(v_10.radii, ws);
            const float _e85 = coverage_x(inner, _e84, x_17, p_24);
            cov = (_e82 - _e85);
            float4 r_11 = v_10.rect;
            float4 d_14 = float4(((_e32.y - r_11.y) / ws.x), (((r_11.x + r_11.z) - _e32.x) / ws.y), (((r_11.y + r_11.w) - _e32.y) / ws.z), ((_e32.x - r_11.x) / ws.w));
            uint2 loop_bound_16 = uint2(4294967295u, 4294967295u);
            bool loop_init_11 = true;
            while(true) {
                if (all(loop_bound_16 == uint2(0u, 0u))) { break; }
                loop_bound_16 -= uint2(loop_bound_16.y == 0u, 1u);
                if (!loop_init_11) {
                    uint _e144 = i_19;
                    i_19 = (_e144 + 1u);
                }
                loop_init_11 = false;
                uint _e117 = i_19;
                if (_e117 < 4u) {
                } else {
                    break;
                }
                {
                    uint _e120 = i_19;
                    if (ws[min(uint(_e120), 3u)] > 0.0) {
                        uint _e126 = side_1;
                        if (!((ws[min(uint(_e126), 3u)] <= 0.0))) {
                            uint _e133 = i_19;
                            uint _e135 = side_1;
                            local_60 = (d_14[min(uint(_e133), 3u)] < d_14[min(uint(_e135), 3u)]);
                        } else {
                            local_60 = true;
                        }
                        bool _e139 = local_60;
                        local_59 = _e139;
                    } else {
                        local_59 = false;
                    }
                    bool _e141 = local_59;
                    if (_e141) {
                        uint _e142 = i_19;
                        side_1 = _e142;
                    }
                }
            }
            uint _e148 = side_1;
            if (((v_10.tail.w >> _e148) & 1u) != 0u) {
                uint _e154 = side_1;
                float dw = max(ws[min(uint(_e154), 3u)], 1.0);
                float dash = (3.0 * dw);
                uint _e166 = side_1;
                float t_13 = ((naga_mod(_e166, 2u) == 0u) ? (_e32.x - r_11.x) : (_e32.y - r_11.y));
                uint _e174 = side_1;
                float corner_5 = ((naga_mod(_e174, 2u) == 0u) ? ws.w : ws.x);
                float m_6 = ((t_13 - corner_5) - (floor(((t_13 - corner_5) / (2.0 * dash))) * (2.0 * dash)));
                if (t_13 > corner_5) {
                    local_61 = (m_6 >= dash);
                } else {
                    local_61 = false;
                }
                bool _e195 = local_61;
                if (_e195) {
                    cov = 0.0;
                }
            }
            uint _e200 = side_1;
            if (((v_10.tail.w >> (5u + _e200)) & 1u) != 0u) {
                along_1 = (_e32.x - r_11.x);
                across_1 = (_e32.y - r_11.y);
                len_1 = r_11.z;
                uint _e217 = side_1;
                if (_e217 == 1u) {
                    along_1 = (_e32.y - r_11.y);
                    across_1 = ((r_11.x + r_11.z) - _e32.x);
                    len_1 = r_11.w;
                } else {
                    uint _e229 = side_1;
                    if (_e229 == 2u) {
                        across_1 = ((r_11.y + r_11.w) - _e32.y);
                    } else {
                        uint _e237 = side_1;
                        if (_e237 == 3u) {
                            along_1 = (_e32.y - r_11.y);
                            across_1 = (_e32.x - r_11.x);
                            len_1 = r_11.w;
                        }
                    }
                }
                float _e247 = cov;
                float _e248 = along_1;
                float _e249 = across_1;
                uint _e250 = side_1;
                float _e252 = len_1;
                const float _e253 = dot_coverage(_e248, _e249, ws[min(uint(_e250), 3u)], _e252);
                cov = min(_e247, _e253);
            }
            uint _e256 = side_1;
            const float4 _e267 = premul((((v_10.tail.w & ONE_COLOR) != 0u) ? v_10.head.x : v_10.aux1_[min(uint(_e256), 3u)]));
            src = _e267;
            break;
        }
        case 4u: {
            const float _e271 = coverage_x(v_10.aux0_, asfloat(v_10.aux1_), x_17, p_24);
            float outside = (1.0 - _e271);
            if (outside > 0.0) {
                const float _e278 = shadow_value(v_10.rect, v_10.radii, sigma_3, x_17, p_24);
                cov = (_e278 * outside);
            }
            const float4 _e280 = premul(color_2);
            src = _e280;
            break;
        }
        case 5u: {
            const float _e283 = coverage_x(v_10.rect, v_10.radii, x_17, p_24);
            if (_e283 > 0.0) {
                const float _e289 = shadow_value(v_10.aux0_, asfloat(v_10.aux1_), sigma_3, x_17, p_24);
                cov = ((1.0 - _e289) * _e283);
            }
            const float4 _e293 = premul(color_2);
            src = _e293;
            break;
        }
        case 6u: {
            if (x_17 == 0u) {
                int2 texel = naga_f2i32((v_10.aux0_.xy + (p_24 - v_10.rect.xy)));
                const float _e303 = sprig_atlas(texel);
                cov = _e303;
            } else {
                float2 u_4 = ((_e32 - v_10.rect.xy) - (0.5).xx);
                float2 i_26 = floor(u_4);
                float2 f_9 = (u_4 - i_26);
                float2 base_6 = v_10.aux0_.xy;
                float2 size_11 = v_10.rect.zw;
                const float _e316 = mask_texel(base_6, size_11, i_26);
                const float _e321 = mask_texel(base_6, size_11, (i_26 + float2(1.0, 0.0)));
                float top_2 = lerp(_e316, _e321, f_9.x);
                const float _e328 = mask_texel(base_6, size_11, (i_26 + float2(0.0, 1.0)));
                const float _e332 = mask_texel(base_6, size_11, (i_26 + (1.0).xx));
                float bottom_2 = lerp(_e328, _e332, f_9.x);
                cov = lerp(top_2, bottom_2, f_9.y);
            }
            if (v_10.tail.w != 0u) {
                const float4 _e341 = path_paint(v_10, _e32);
                src = _e341;
            } else {
                const float4 _e342 = premul(color_2);
                src = _e342;
            }
            break;
        }
        case 13u: {
            int2 base_7 = int2(uint2((v_10.aux1_.x & 65535u), (v_10.aux1_.x >> 16u)));
            int2 size_12 = int2(uint2((v_10.aux1_.y & 65535u), (v_10.aux1_.y >> 16u)));
            float2 q_8 = (((_e32 - v_10.rect.xy) * v_10.aux0_.z) - (0.5).xx);
            float2 i_27 = floor(q_8);
            float2 f_10 = (q_8 - i_27);
            int2 k_14 = naga_f2i32(i_27);
            const float4 _e378 = image_texel(base_7, size_12, 0u, k_14, v_10.tail.z);
            const float4 _e386 = image_texel(base_7, size_12, 0u, asint(asuint(k_14) + asuint(int2(int(1), int(0)))), v_10.tail.z);
            float4 top_3 = lerp(_e378, _e386, f_10.x);
            const float4 _e396 = image_texel(base_7, size_12, 0u, asint(asuint(k_14) + asuint(int2(int(0), int(1)))), v_10.tail.z);
            const float4 _e404 = image_texel(base_7, size_12, 0u, asint(asuint(k_14) + asuint(int2(int(1), int(1)))), v_10.tail.z);
            float4 bottom_3 = lerp(_e396, _e404, f_10.x);
            float4 s_11 = lerp(top_3, bottom_3, f_10.y);
            float d_15 = (max(min(s_11.x, s_11.y), min(max(s_11.x, s_11.y), s_11.z)) - 0.5);
            const Xform _e420 = xform(x_17);
            float scale = ((x_17 != 0u) ? _e420.t.z : 1.0);
            cov = clamp(((((d_15 * FIELD_RANGE) * scale) / v_10.aux0_.z) + 0.5), 0.0, 1.0);
            const float4 _e438 = premul(color_2);
            src = _e438;
            break;
        }
        case 7u: {
            int2 texel_1 = naga_f2i32(((p_24 - v_10.rect.xy) + v_10.radii.xy));
            cov = sigma_3;
            if ((v_10.tail.w & LAYER_PROJECT) != 0u) {
                const float4 _e458 = projected_layer(center_1, v_10.radii.xy, v_10.tail.y, v_10.tail.z);
                src = _e458;
            } else {
                const float4 _e461 = sprig_layer(texel_1, v_10.tail.z);
                src = _e461;
            }
            if ((v_10.tail.w & LAYER_TINT) != 0u) {
                const float4 _e468 = premul(color_2);
                float _e470 = src.w;
                src = (_e468 * _e470);
            } else {
                if ((v_10.tail.w & LAYER_MATRIX) != 0u) {
                    const Cold _e480 = sprig_cold(v_10.tail.y);
                    float4 _e481 = src;
                    const float4 _e482 = color_matrix(_e480, _e481);
                    src = _e482;
                }
            }
            break;
        }
        case 12u: {
            int reach = min(naga_f2i32(ceil((3.0 * sigma_3))), MAX_BLUR_REACH);
            float2 step_3 = (((v_10.tail.w & BLUR_DOWN) != 0u) ? float2(0.0, 1.0) : float2(1.0, 0.0));
            i_20 = naga_neg(reach);
            uint2 loop_bound_17 = uint2(4294967295u, 4294967295u);
            bool loop_init_12 = true;
            while(true) {
                if (all(loop_bound_17 == uint2(0u, 0u))) { break; }
                loop_bound_17 -= uint2(loop_bound_17.y == 0u, 1u);
                if (!loop_init_12) {
                    int _e566 = i_20;
                    i_20 = asint(asuint(_e566) + asuint(int(1)));
                }
                loop_init_12 = false;
                int _e509 = i_20;
                if (_e509 <= reach) {
                } else {
                    break;
                }
                {
                    int _e511 = i_20;
                    float x_18 = float(_e511);
                    float w_4 = exp((-((x_18 * x_18)) / max(((2.0 * sigma_3) * sigma_3), 1e-12)));
                    float _e522 = total;
                    total = (_e522 + w_4);
                    float2 q_9 = ((p_24 + (step_3 * x_18)) - v_10.aux0_.xy);
                    if (q_9.x >= 0.0) {
                        local_62 = (q_9.y >= 0.0);
                    } else {
                        local_62 = false;
                    }
                    bool _e538 = local_62;
                    if (_e538) {
                        local_63 = (q_9.x < v_10.aux0_.z);
                    } else {
                        local_63 = false;
                    }
                    bool _e546 = local_63;
                    if (_e546) {
                        local_64 = (q_9.y < v_10.aux0_.w);
                    } else {
                        local_64 = false;
                    }
                    bool _e554 = local_64;
                    if (_e554) {
                        float4 _e555 = sum_1;
                        const float4 _e562 = sprig_layer(naga_f2i32((q_9 + v_10.radii.xy)), v_10.tail.z);
                        sum_1 = (_e555 + (w_4 * _e562));
                    }
                }
            }
            float4 _e568 = sum_1;
            float _e569 = total;
            src = (_e568 / (_e569).xxxx);
            cov = 1.0;
            break;
        }
        case 9u: {
            float2 mp = (p_24 - v_10.aux0_.xy);
            if (mp.x >= 0.0) {
                local_65 = (mp.y >= 0.0);
            } else {
                local_65 = false;
            }
            bool _e587 = local_65;
            if (_e587) {
                local_66 = (mp.x < v_10.aux0_.z);
            } else {
                local_66 = false;
            }
            bool _e595 = local_66;
            if (_e595) {
                local_67 = (mp.y < v_10.aux0_.w);
            } else {
                local_67 = false;
            }
            bool _e603 = local_67;
            if (_e603) {
                const float4 _e608 = sprig_mask_layer(naga_f2i32((mp + v_10.radii.zw)));
                if ((v_10.tail.w & 1u) != 0u) {
                    m_2 = (((0.2125 * _e608.x) + (0.7154 * _e608.y)) + (0.0721 * _e608.z));
                } else {
                    m_2 = _e608.w;
                }
                float _e627 = m_2;
                m_2 = clamp(_e627, 0.0, 1.0);
            }
            if ((v_10.tail.w & 2u) != 0u) {
                float _e637 = m_2;
                m_2 = (1.0 - _e637);
            }
            float _e640 = m_2;
            cov = (sigma_3 * _e640);
            const float4 _e651 = sprig_layer(naga_f2i32(((p_24 - v_10.rect.xy) + v_10.radii.xy)), v_10.tail.z);
            src = _e651;
            break;
        }
        case 11u: {
            const float _e660 = joined_coverage(v_10.rect, v_10.radii, (naga_div(v_10.aux1_.z, IMAGE_JOIN_TOP) & 15u), x_17, p_24, _e32);
            cov = _e660;
            if ((v_10.aux1_.z & IMAGE_CUT) != 0u) {
                float2 size_13 = (float2(float((v_10.aux1_.y & 65535u)), float((v_10.aux1_.y >> 16u))) / v_10.aux0_.zw);
                uint flags_6 = ((TILED | (((v_10.aux1_.z & IMAGE_REPEAT_X) != 0u) ? TILE_X : 0u)) | (((v_10.aux1_.z & IMAGE_REPEAT_Y) != 0u) ? TILE_Y : 0u));
                float _e702 = cov;
                const float _e714 = tile_cut(uint4(flags_6, asuint(v_10.aux0_.x), asuint(v_10.aux0_.y), asuint(size_13.x)), size_13.y, v_10.rect, x_17, p_24);
                cov = (_e702 * _e714);
            }
            float2 tile_size_1 = (float2(float((v_10.aux1_.y & 65535u)), float((v_10.aux1_.y >> 16u))) / v_10.aux0_.zw);
            float _e730 = cov;
            const float _e735 = tile_gaps(v_10.aux0_.xy, tile_size_1, v_10.tile_gap, v_10.rect, x_17, _e32);
            cov = (_e730 * _e735);
            float4 t_14 = (float4(uint4((v_10.aux1_.w & 255u), ((v_10.aux1_.w >> 8u) & 255u), ((v_10.aux1_.w >> 16u) & 255u), (v_10.aux1_.w >> 24u))) / (255.0).xxxx);
            const float4 _e762 = image_color(v_10, _e32);
            src = (_e762 * float4((t_14.xyz * t_14.w), t_14.w));
            break;
        }
        case 8u: {
            int2 texel_2 = naga_f2i32((p_24 - v_10.aux0_.xy));
            const float _e775 = coverage(v_10.rect, v_10.radii, p_24);
            cov = _e775;
            const float4 _e778 = sprig_layer(texel_2, v_10.tail.z);
            src = _e778;
            const bool _e783 = host_masked(v_10.radii, v_10.alpha, v_10.head.z);
            if (!(_e783)) {
                float4 _e785 = src;
                return _e785;
            }
            break;
        }
        default: {
            break;
        }
    }
    float _e786 = cov;
    const float _e791 = clip_coverage(v_10.head.z, p_24);
    cov = (max(_e786, 0.0) * _e791);
    float4 _e793 = src;
    float _e794 = cov;
    return (_e793 * _e794);
}

float4 sprig_fragment(Varyings v_11)
{
    const float4 _e1 = shade(v_11);
    return (_e1 * v_11.alpha);
}

#endif // SPRIG_PAINT_HLSL
