// Ruin's shader for 3D views, whole: written by ruin-capi-gen from crates/ruin/src/render/view3d.wgsl with
// naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.
//
// ruin.h's "3D views on the backend's GPU" says how each pipeline draws with it. Its uniforms are at register b0, and
// its vertices' attributes have the semantics LOC0 to LOC9. Positions have +y up, as Direct3D, Metal and wgpu want. With
// RUIN_OWN_UNIFORMS defined they're a variable, `cam`, that every entry point of yours sets before it calls one here.

struct Camera {
    float4 eye;
    float4 right;
    float4 up;
    float4 forward;
    float4 image;
    float4 at;
    float4 across;
    float4 rise;
    float4 deep;
    float4 turn;
};

struct Lit {
    float4 position : SV_Position;
    float3 normal : LOC0;
    float3 world : LOC1;
    float4 color : LOC2;
    float4 light : LOC3;
};

struct Flat {
    float4 position : SV_Position;
    float4 color : LOC0;
    float3 normal : LOC1;
    float3 world : LOC2;
    float3 light : LOC3;
    noperspective float4 seg : LOC4;
    float4 dash : LOC5;
    nointerpolation uint flags : LOC6;
};

struct FlatIn {
    float4 a_s : LOC0;
    float4 u_unit : LOC1;
    float4 v_width : LOC2;
    float4 c_unit : LOC3;
    float4 other_at : LOC4;
    float4 beyond_total : LOC5;
    float4 dash_side_hidden : LOC6;
    float4 mid : LOC7;
    float4 second_normal : LOC8;
    uint4 words : LOC9;
};

struct Placing {
    float3 a;
    float s;
    float3 u;
    int _pad3_0;
    float3 v;
    bool local;
};

static const float AMBIENT = 0.3;
static const float SHINE = 0.5;
static const float SHININESS = 32.0;
static const float EVEN_BIAS = 5e-7;
static const float DEPTH_BIAS = 0.0005;
static const uint FILL = 0u;
static const uint LINE = 1u;
static const uint OUTLINE = 2u;
static const uint HEAD = 3u;
static const uint LIT = 4u;
static const uint FACING = 16u;
static const uint CAP_SHIFT = 5u;
static const uint BEVEL = 256u;
static const uint DASHED = 512u;
static const uint CLOSED = 1024u;
static const uint CULL_BACK = 2048u;
static const uint EDGE = 4096u;
static const uint SECOND = 8192u;
static const uint JOIN_FIRST = 16384u;
static const uint JOIN_SECOND = 32768u;
static const uint MATTE = 65536u;
static const float MITER_LIMIT = 4.0;

#ifdef RUIN_OWN_UNIFORMS
static Camera cam;
#else
cbuffer cam : register(b0) { Camera cam; }
#endif

struct VertexOutput_vs_round {
    float3 normal_1 : LOC0;
    float3 world : LOC1;
    float4 color_5 : LOC2;
    float4 light_3 : LOC3;
    float4 position : SV_Position;
};

struct VertexOutput_vs_block {
    float3 normal_2 : LOC0;
    float3 world_1 : LOC1;
    float4 color_6 : LOC2;
    float4 light_4 : LOC3;
    float4 position_1 : SV_Position;
};

struct VertexOutput_vs_mesh {
    float3 normal_3 : LOC0;
    float3 world_2 : LOC1;
    float4 color_7 : LOC2;
    float4 light_5 : LOC3;
    float4 position_2 : SV_Position;
};

struct FragmentInput_fs_lit {
    float3 normal_4 : LOC0;
    float3 world_3 : LOC1;
    float4 color_8 : LOC2;
    float4 light_6 : LOC3;
    float4 position_3 : SV_Position;
};

struct VertexOutput_vs_flat {
    float4 color_9 : LOC0;
    float3 normal_5 : LOC1;
    float3 world_4 : LOC2;
    float3 light_7 : LOC3;
    noperspective float4 seg : LOC4;
    float4 dash : LOC5;
    nointerpolation uint flags : LOC6;
    float4 position_4 : SV_Position;
};

struct VertexOutput_vs_hidden {
    float4 color_10 : LOC0;
    float3 normal_6 : LOC1;
    float3 world_5 : LOC2;
    float3 light_8 : LOC3;
    noperspective float4 seg_1 : LOC4;
    float4 dash_1 : LOC5;
    nointerpolation uint flags_1 : LOC6;
    float4 position_5 : SV_Position;
};

struct FragmentInput_fs_flat {
    float4 color_11 : LOC0;
    float3 normal_7 : LOC1;
    float3 world_6 : LOC2;
    float3 light_9 : LOC3;
    noperspective float4 seg_2 : LOC4;
    float4 dash_2 : LOC5;
    nointerpolation uint flags_2 : LOC6;
    float4 position_6 : SV_Position;
};

float3 way(float3 v_1)
{
    float4 _e3 = cam.across;
    float4 _e8 = cam.rise;
    float4 _e13 = cam.deep;
    return float3(dot(_e3.xyz, v_1), dot(_e8.xyz, v_1), dot(_e13.xyz, v_1));
}

float3 put(float3 p)
{
    float4 _e3 = cam.at;
    const float3 _e5 = way(p);
    return (_e3.xyz + _e5);
}

float3 spun(float4 q, float3 v_2)
{
    return (v_2 + (2.0 * cross(q.xyz, (cross(q.xyz, v_2) + (q.w * v_2)))));
}

float3 spin(float3 n_1)
{
    float4 _e3 = cam.turn;
    const float3 _e4 = spun(_e3, n_1);
    return _e4;
}

float3 facing(float3 n_2)
{
    float4 _e3 = cam.across;
    float3 a_2 = _e3.xyz;
    float4 _e7 = cam.rise;
    float3 b = _e7.xyz;
    float4 _e11 = cam.deep;
    float3 c_2 = _e11.xyz;
    return float3(dot(cross(b, c_2), n_2), dot(cross(c_2, a_2), n_2), dot(cross(a_2, b), n_2));
}

float3 to_view(float3 p_1)
{
    float4 _e3 = cam.eye;
    float3 d_1 = (p_1 - _e3.xyz);
    float4 _e8 = cam.right;
    float4 _e13 = cam.up;
    float4 _e18 = cam.forward;
    return float3(dot(d_1, _e8.xyz), dot(d_1, _e13.xyz), dot(d_1, _e18.xyz));
}

bool even()
{
    float _e3 = cam.rise.w;
    return (_e3 > 0.0);
}

float divisor(float z_1)
{
    const bool _e1 = even();
    return (_e1 ? 1.0 : z_1);
}

float3 toward_eye(float3 p_2)
{
    float4 _e3 = cam.eye;
    float4 _e8 = cam.forward;
    const bool _e11 = even();
    return (_e11 ? -(_e8.xyz) : (_e3.xyz - p_2));
}

float clip_depth(float z_2)
{
    const bool _e1 = even();
    if (_e1) {
        float _e5 = cam.eye.w;
        float _e10 = cam.rise.w;
        return (1.0 - ((z_2 - _e5) / _e10));
    }
    float _e17 = cam.eye.w;
    return _e17;
}

float clip_nearer(float z_3)
{
    const bool _e1 = even();
    if (_e1) {
        const float _e2 = clip_depth(z_3);
        return (_e2 + EVEN_BIAS);
    }
    float _e8 = cam.eye.w;
    return (_e8 * 1.0005);
}

float4 to_clip(float3 q_1)
{
    float4 _e3 = cam.image;
    float2 size = _e3.zw;
    float4 _e7 = cam.image;
    float2 c_3 = _e7.xy;
    float f_1 = cam.right.w;
    const float _e14 = divisor(q_1.z);
    const float _e46 = clip_depth(q_1.z);
    return float4((((((2.0 * c_3.x) / size.x) - 1.0) * _e14) + (((2.0 * f_1) / size.x) * q_1.x)), (((1.0 - ((2.0 * c_3.y) / size.y)) * _e14) + (((2.0 * f_1) / size.y) * q_1.y)), _e46, _e14);
}

float units(float value, float unit, float z_4)
{
    float _e6 = cam.right.w;
    float _e10 = cam.eye.w;
    const float _e12 = divisor(max(z_4, _e10));
    float per_unit = (_e6 / _e12);
    if (unit == 1.0) {
        float _e19 = cam.forward.w;
        return ((value * _e19) / per_unit);
    }
    if (unit == 2.0) {
        float _e27 = cam.up.w;
        return ((value * _e27) / per_unit);
    }
    return value;
}

Lit nothing()
{
    Lit out_3 = (Lit)0;

    out_3.position = float4(0.0, 0.0, -1.0, 1.0);
    out_3.normal = float3(0.0, 0.0, 1.0);
    out_3.world = (0.0).xxx;
    out_3.color = (0.0).xxxx;
    out_3.light = float4(0.0, 1.0, 0.0, 0.0);
    Lit _e24 = out_3;
    const Lit lit_1 = _e24;
    return lit_1;
}

float4 lit_(Lit in_4)
{
    float3 rgb = (float3)0;
    float spec = 0.0;
    bool local_4 = (bool)0;

    rgb = in_4.color.xyz;
    if (dot(in_4.light.xyz, in_4.light.xyz) >= 0.01) {
        float3 n_3 = normalize(in_4.normal);
        float3 l = normalize(in_4.light.xyz);
        const float3 _e17 = toward_eye(in_4.world);
        float3 v_5 = normalize(_e17);
        float diffuse = max(dot(n_3, l), 0.0);
        float3 h = (l + v_5);
        if (diffuse > 0.0) {
            local_4 = (dot(h, h) > 0.0);
        } else {
            local_4 = false;
        }
        bool _e33 = local_4;
        if (_e33) {
            spec = ((SHINE * (1.0 - in_4.light.w)) * pow(max(dot(n_3, normalize(h)), 0.0), SHININESS));
        }
        float k_1 = (AMBIENT + (0.7 * diffuse));
        float _e54 = spec;
        rgb = clamp(((in_4.color.xyz * k_1) + (_e54).xxx), (0.0).xxx, (1.0).xxx);
    }
    float3 _e62 = rgb;
    return float4((_e62 * in_4.color.w), in_4.color.w);
}

Flat no_flat()
{
    Flat out_4 = (Flat)0;

    out_4.position = float4(0.0, 0.0, -1.0, 1.0);
    out_4.color = (0.0).xxxx;
    out_4.normal = float3(0.0, 0.0, 1.0);
    out_4.world = (0.0).xxx;
    out_4.light = float3(0.0, 1.0, 0.0);
    out_4.seg = (0.0).xxxx;
    out_4.dash = (0.0).xxxx;
    out_4.flags = 0u;
    Flat _e31 = out_4;
    const Flat flat_1 = _e31;
    return flat_1;
}

float2 to_image(float3 q_2)
{
    float f_2 = cam.right.w;
    const float _e6 = divisor(q_2.z);
    float _e10 = cam.image.x;
    float _e18 = cam.image.y;
    return float2((_e10 + ((f_2 * q_2.x) / _e6)), (_e18 - ((f_2 * q_2.y) / _e6)));
}

float4 image_clip(float2 p_3, float z_5, float depth)
{
    float nearer = (float)0;

    float4 _e5 = cam.image;
    float2 size_1 = _e5.zw;
    const float _e7 = divisor(z_5);
    const float _e8 = clip_nearer(depth);
    nearer = _e8;
    const bool _e10 = even();
    if (_e10) {
        float _e11 = nearer;
        nearer = min(_e11, 1.0);
    }
    float _e30 = nearer;
    const float _e32 = divisor(depth);
    return float4(((((2.0 * p_3.x) / size_1.x) - 1.0) * _e7), ((1.0 - ((2.0 * p_3.y) / size_1.y)) * _e7), ((_e30 * _e7) / _e32), _e7);
}

float pixels(float value_1, float unit_1, float z_6)
{
    if (unit_1 == 1.0) {
        float _e8 = cam.forward.w;
        return (value_1 * _e8);
    }
    if (unit_1 == 2.0) {
        float _e15 = cam.up.w;
        return (value_1 * _e15);
    }
    float _e20 = cam.right.w;
    float _e25 = cam.eye.w;
    const float _e27 = divisor(max(z_6, _e25));
    return ((value_1 * _e20) / _e27);
}

float3 place(float3 a, float s, float3 u, float3 v_3, float3 c)
{
    return (a + (s * (((u * c.x) + (v_3 * c.y)) + (cross(u, v_3) * c.z))));
}

float3 placed(Placing f, float3 c_1)
{
    const float3 _e6 = place(f.a, f.s, f.u, f.v, c_1);
    if (f.local) {
        const float3 _e8 = put(_e6);
        return _e8;
    }
    return _e6;
}

float2 left(float2 d)
{
    return float2(-(d.y), d.x);
}

Flat flat(FlatIn in_5, bool hidden)
{
    float4 color_3 = (float4)0;
    Placing shape = (Placing)0;
    bool local_5 = (bool)0;
    bool local_6 = (bool)0;
    bool local_7 = (bool)0;
    float3 a_1 = (float3)0;
    float3 u_1 = (float3)0;
    float3 v_4 = (float3)0;
    bool local_8 = (bool)0;
    float s_1 = (float)0;
    bool local_9 = (bool)0;
    Flat out_5 = (Flat)0;
    bool local_10 = (bool)0;
    float3 qb = (float3)0;
    bool local_11 = (bool)0;
    float depth_at = 0.0;
    float3 x_1 = (float3)0;
    bool local_12 = (bool)0;
    bool local_13 = (bool)0;
    bool local_14 = (bool)0;
    float3 qp = (float3)0;
    float3 qo = (float3)0;
    bool local_15 = (bool)0;
    bool joined = (bool)0;
    float along = (float)0;
    bool cut = false;
    float2 dir = (float2)0;
    float2 offset = (float2)0;
    float ext = 0.0;
    bool local_16 = (bool)0;
    bool local_17 = (bool)0;
    bool local_18 = (bool)0;
    float on = (float)0;
    float off = (float)0;
    float period = (float)0;
    float at_1 = (float)0;
    bool local_19 = (bool)0;

    uint flags_3 = in_5.words.x;
    uint mode = (flags_3 & 15u);
    uint _e7 = in_5.words.y;
    color_3 = (float4(_e7 & 0xFF, _e7 >> 8 & 0xFF, _e7 >> 16 & 0xFF, _e7 >> 24) / 255.0);
    if (hidden) {
        if (in_5.dash_side_hidden.w <= 0.0) {
            const Flat _e14 = no_flat();
            const Flat flat_2 = _e14;
            return flat_2;
        }
        float _e16 = color_3.w;
        color_3.w = (_e16 * in_5.dash_side_hidden.w);
    }
    float _e21 = color_3.w;
    float _e25 = cam.at.w;
    color_3.w = (_e21 * _e25);
    bool world_7 = (in_5.u_unit.w == 0.0);
    if (world_7) {
        local_5 = ((flags_3 & FACING) == 0u);
    } else {
        local_5 = false;
    }
    bool _e40 = local_5;
    if (_e40) {
        local_6 = (mode != OUTLINE);
    } else {
        local_6 = false;
    }
    bool _e46 = local_6;
    if (_e46) {
        local_7 = (mode != HEAD);
    } else {
        local_7 = false;
    }
    bool _e52 = local_7;
    shape.local = _e52;
    const float3 _e55 = put(in_5.a_s.xyz);
    a_1 = _e55;
    u_1 = in_5.u_unit.xyz;
    v_4 = in_5.v_width.xyz;
    if ((flags_3 & FACING) != 0u) {
        float4 _e69 = cam.right;
        u_1 = _e69.xyz;
        float4 _e73 = cam.up;
        v_4 = _e73.xyz;
    } else {
        bool _e76 = shape.local;
        if (!(_e76)) {
            local_8 = (mode != HEAD);
        } else {
            local_8 = false;
        }
        bool _e83 = local_8;
        if (_e83) {
            float3 _e84 = u_1;
            const float3 _e85 = spin(_e84);
            u_1 = _e85;
            float3 _e86 = v_4;
            const float3 _e87 = spin(_e86);
            v_4 = _e87;
        }
    }
    float3 _e92 = a_1;
    const float3 _e93 = to_view(_e92);
    const float _e95 = units(in_5.a_s.w, in_5.u_unit.w, _e93.z);
    s_1 = _e95;
    if (mode == OUTLINE) {
        local_9 = world_7;
    } else {
        local_9 = false;
    }
    bool _e102 = local_9;
    if (_e102) {
        float _e103 = s_1;
        float _e107 = cam.across.w;
        s_1 = (_e103 * _e107);
    }
    bool _e110 = shape.local;
    if (_e110) {
        shape.a = in_5.a_s.xyz;
    } else {
        float3 _e115 = a_1;
        shape.a = _e115;
    }
    float _e117 = s_1;
    shape.s = _e117;
    float3 _e119 = u_1;
    shape.u = _e119;
    float3 _e121 = v_4;
    shape.v = _e121;
    const float3 _e124 = put(in_5.mid.xyz);
    const float3 _e125 = to_view(_e124);
    float zm = _e125.z;
    float3 c_4 = in_5.c_unit.xyz;
    float near = cam.eye.w;
    const Flat _e133 = no_flat();
    out_5 = _e133;
    out_5.flags = flags_3;
    float4 _e137 = color_3;
    out_5.color = _e137;
    if (!((mode == FILL))) {
        local_10 = (mode == LIT);
    } else {
        local_10 = true;
    }
    bool _e146 = local_10;
    if (_e146) {
        Placing _e147 = shape;
        const float3 _e148 = placed(_e147, c_4);
        const float3 _e149 = to_view(_e148);
        const float4 _e151 = to_clip(_e149);
        const float _e154 = clip_nearer(_e149.z);
        const float _e156 = divisor(_e149.z);
        out_5.position = float4(_e151.xy, _e154, _e156);
        out_5.world = _e148;
        if (mode == LIT) {
            float3 _e161 = u_1;
            float3 _e165 = v_4;
            float3 _e170 = u_1;
            float3 _e171 = v_4;
            float3 n_4 = normalize((((_e161 * in_5.other_at.x) + (_e165 * in_5.other_at.y)) + (cross(_e170, _e171) * in_5.other_at.z)));
            const float3 _e179 = spin(n_4);
            bool _e181 = shape.local;
            out_5.normal = (_e181 ? _e179 : n_4);
            out_5.light = in_5.beyond_total.xyz;
        }
        Flat _e186 = out_5;
        const Flat flat_3 = _e186;
        return flat_3;
    }
    if (mode == HEAD) {
        float3 _e189 = a_1;
        const float3 _e190 = to_view(_e189);
        if (_e190.z < near) {
            const Flat _e193 = no_flat();
            const Flat flat_4 = _e193;
            return flat_4;
        }
        float3 _e194 = a_1;
        float3 _e195 = u_1;
        const float3 _e196 = put(_e195);
        float3 _e197 = a_1;
        const float3 _e202 = to_view((_e194 + ((_e196 - _e197) * 0.001)));
        qb = _e202;
        float _e205 = qb.z;
        if (_e205 < near) {
            qb = _e190;
        }
        const float2 _e207 = to_image(_e190);
        float3 _e208 = qb;
        const float2 _e209 = to_image(_e208);
        float2 d_2 = (_e207 - _e209);
        float l_1 = length(d_2);
        const float _e216 = pixels(in_5.a_s.w, in_5.u_unit.w, zm);
        if (!(!((l_1 > 0.0)))) {
            local_11 = !((_e216 > 0.0));
        } else {
            local_11 = true;
        }
        bool _e227 = local_11;
        if (_e227) {
            const Flat _e228 = no_flat();
            const Flat flat_5 = _e228;
            return flat_5;
        }
        float2 way_1 = (d_2 / (l_1).xx);
        const float2 _e235 = left(way_1);
        float2 p_4 = ((_e207 - ((way_1 * _e216) * c_4.x)) + ((_e235 * _e216) * c_4.y));
        const float4 _e243 = image_clip(p_4, _e190.z, _e190.z);
        out_5.position = _e243;
        Flat _e244 = out_5;
        const Flat flat_6 = _e244;
        return flat_6;
    }
    if (mode == OUTLINE) {
        float3 _e249 = a_1;
        const float3 _e250 = toward_eye(_e249);
        float d2_ = dot(_e250, _e250);
        float d_3 = sqrt(d2_);
        float3 axis = (_e250 / (d_3).xxx);
        float3 _e255 = a_1;
        const float3 _e256 = to_view(_e255);
        float _e258 = s_1;
        depth_at = (_e256.z - _e258);
        const bool _e260 = even();
        if (!(_e260)) {
            float _e262 = s_1;
            float _e263 = s_1;
            if (!((d2_ > (_e262 * _e263)))) {
                const Flat _e267 = no_flat();
                const Flat flat_7 = _e267;
                return flat_7;
            }
            float3 _e268 = a_1;
            float _e269 = s_1;
            float _e270 = s_1;
            a_1 = (_e268 + (_e250 * ((_e269 * _e270) / d2_)));
            float _e275 = s_1;
            float _e276 = s_1;
            float _e277 = s_1;
            s_1 = ((_e275 * sqrt((d2_ - (_e276 * _e277)))) / d_3);
        }
        float4 _e285 = cam.right;
        float4 _e289 = cam.right;
        x_1 = (_e285.xyz - (axis * dot(_e289.xyz, axis)));
        float3 _e295 = x_1;
        float3 _e296 = x_1;
        if (dot(_e295, _e296) < 1e-12) {
            float4 _e302 = cam.up;
            float4 _e306 = cam.up;
            x_1 = (_e302.xyz - (axis * dot(_e306.xyz, axis)));
        }
        float3 _e311 = x_1;
        u_1 = normalize(_e311);
        float3 _e313 = u_1;
        v_4 = cross(axis, _e313);
        float3 _e316 = a_1;
        shape.a = _e316;
        float _e318 = s_1;
        shape.s = _e318;
        float3 _e320 = u_1;
        shape.u = _e320;
        float3 _e322 = v_4;
        shape.v = _e322;
    }
    Placing _e323 = shape;
    const float3 _e324 = placed(_e323, c_4);
    Placing _e325 = shape;
    const float3 _e328 = placed(_e325, in_5.other_at.xyz);
    if ((flags_3 & EDGE) != 0u) {
        const float3 _e336 = toward_eye(((_e324 + _e328) * 0.5));
        const float3 _e339 = facing(in_5.beyond_total.xyz);
        const float3 _e342 = facing(in_5.second_normal.xyz);
        if (dot(_e339, _e339) > 0.0) {
            local_12 = (dot(_e339, _e336) > 0.0);
        } else {
            local_12 = false;
        }
        bool _e352 = local_12;
        if (!(_e352)) {
            if (dot(_e342, _e342) > 0.0) {
                local_14 = (dot(_e342, _e336) > 0.0);
            } else {
                local_14 = false;
            }
            bool _e365 = local_14;
            local_13 = _e365;
        } else {
            local_13 = true;
        }
        bool seen = local_13;
        if (!(seen)) {
            const Flat _e369 = no_flat();
            const Flat flat_8 = _e369;
            return flat_8;
        }
    }
    const float3 _e370 = to_view(_e324);
    qp = _e370;
    const float3 _e372 = to_view(_e328);
    qo = _e372;
    float lim = (near * 1.0001);
    float _e377 = qp.z;
    if (_e377 < lim) {
        float _e382 = qo.z;
        local_15 = (_e382 < lim);
    } else {
        local_15 = false;
    }
    bool _e385 = local_15;
    if (_e385) {
        const Flat _e386 = no_flat();
        const Flat flat_9 = _e386;
        return flat_9;
    }
    bool second = ((flags_3 & SECOND) != 0u);
    joined = ((flags_3 & (second ? JOIN_SECOND : JOIN_FIRST)) != 0u);
    along = in_5.other_at.w;
    float _e404 = qp.z;
    if (_e404 < lim) {
        float _e407 = qp.z;
        float _e410 = qo.z;
        float _e412 = qp.z;
        float t = ((lim - _e407) / (_e410 - _e412));
        float3 _e415 = qp;
        float3 _e416 = qo;
        qp = lerp(_e415, _e416, t);
        float to_other = (length((in_5.other_at.xyz - c_4)) * (second ? -1.0 : 1.0));
        float _e426 = along;
        along = (_e426 + (t * to_other));
        cut = true;
        joined = false;
    } else {
        float _e432 = qo.z;
        if (_e432 < lim) {
            float3 _e434 = qo;
            float3 _e435 = qp;
            float _e437 = qo.z;
            float _e440 = qp.z;
            float _e442 = qo.z;
            qo = lerp(_e434, _e435, ((lim - _e437) / (_e440 - _e442)));
        }
    }
    float3 _e446 = qp;
    const float2 _e447 = to_image(_e446);
    float3 _e448 = qo;
    const float2 _e449 = to_image(_e448);
    const float _e454 = pixels(in_5.v_width.w, in_5.c_unit.w, zm);
    float _e461 = cam.forward.w;
    float hw = (max(_e454, (asfloat(in_5.words.w) * _e461)) * 0.5);
    if (!((hw > 0.0))) {
        const Flat _e469 = no_flat();
        const Flat flat_10 = _e469;
        return flat_10;
    }
    dir = (_e449 - _e447);
    float2 _e472 = dir;
    float len = length(_e472);
    if (len > 1e-6) {
        float2 _e476 = dir;
        dir = (_e476 / (len).xx);
    } else {
        dir = float2(1.0, 0.0);
    }
    float2 _e482 = dir;
    float2 _e483 = dir;
    float2 way_2 = (second ? -(_e483) : _e482);
    float side = in_5.dash_side_hidden.z;
    const float2 _e488 = left(way_2);
    offset = ((_e488 * side) * hw);
    uint cap = ((flags_3 >> CAP_SHIFT) & 3u);
    bool _e498 = joined;
    if (_e498) {
        Placing _e499 = shape;
        const float3 _e502 = placed(_e499, in_5.beyond_total.xyz);
        const float3 _e503 = to_view(_e502);
        if (_e503.z >= lim) {
            const float2 _e506 = to_image(_e503);
            float2 nb = (!(second) ? (_e447 - _e506) : (_e506 - _e447));
            float lb = length(nb);
            if (lb > 1e-6) {
                local_16 = ((flags_3 & BEVEL) == 0u);
            } else {
                local_16 = false;
            }
            bool _e521 = local_16;
            if (_e521) {
                const float2 _e524 = left((nb / (lb).xx));
                float2 m = normalize((_e488 + _e524));
                float k_2 = dot(m, _e488);
                if (k_2 > 0.25) {
                    offset = (((m * side) * hw) / (k_2).xx);
                } else {
                    ext = hw;
                }
            } else {
                ext = hw;
            }
        } else {
            ext = hw;
        }
    } else {
        if (cap != 0u) {
            bool _e538 = cut;
            local_17 = !(_e538);
        } else {
            local_17 = false;
        }
        bool _e541 = local_17;
        if (_e541) {
            ext = hw;
        }
    }
    float2 _e542 = offset;
    float2 _e544 = dir;
    float _e545 = ext;
    float2 corner_1 = ((_e447 + _e542) - (_e544 * _e545));
    float2 first = (second ? _e449 : _e447);
    out_5.seg = float4(dot((corner_1 - first), way_2), len, hw, side);
    float _e555 = qp.z;
    float _e557 = qp.z;
    float _e558 = depth_at;
    if (mode == OUTLINE) {
        float _e563 = depth_at;
        local_18 = (_e563 > near);
    } else {
        local_18 = false;
    }
    bool _e566 = local_18;
    const float4 _e568 = image_clip(corner_1, _e555, (_e566 ? _e558 : _e557));
    out_5.position = _e568;
    if ((flags_3 & DASHED) != 0u) {
        const float _e580 = units(in_5.dash_side_hidden.x, float((in_5.words.z & 3u)), zm);
        on = _e580;
        const float _e591 = units(in_5.dash_side_hidden.y, float(((in_5.words.z >> 2u) & 3u)), zm);
        off = _e591;
        float _e593 = on;
        float _e594 = off;
        period = (_e593 + _e594);
        float _e597 = along;
        float _e598 = s_1;
        at_1 = (_e597 * _e598);
        if ((flags_3 & CLOSED) != 0u) {
            float _e607 = period;
            local_19 = (_e607 > 0.0);
        } else {
            local_19 = false;
        }
        bool _e611 = local_19;
        if (_e611) {
            float _e614 = s_1;
            float total = (in_5.beyond_total.w * _e614);
            float _e616 = period;
            float _e622 = period;
            float fit = ((total / max(round((total / _e616)), 1.0)) / _e622);
            float _e624 = on;
            on = (_e624 * fit);
            float _e626 = period;
            period = (_e626 * fit);
        }
        float _e628 = ext;
        float _e632 = cam.right.w;
        float _e634 = qp.z;
        const float _e636 = divisor(max(_e634, near));
        float back = (_e628 / (_e632 / _e636));
        float _e639 = at_1;
        at_1 = (_e639 + (second ? back : -(back)));
        float _e644 = at_1;
        float _e645 = on;
        float _e646 = period;
        out_5.dash = float4(_e644, _e645, _e646, 1.0);
    }
    Flat _e649 = out_5;
    const Flat flat_11 = _e649;
    return flat_11;
}

float4 inked(Flat in_6)
{
    float4 color_4 = (float4)0;
    bool local_20 = (bool)0;
    float spec_1 = 0.0;
    bool local_21 = (bool)0;
    bool local_22 = (bool)0;
    bool local_23 = (bool)0;
    bool local_24 = (bool)0;
    bool local_25 = (bool)0;
    bool local_26 = (bool)0;
    bool local_27 = (bool)0;
    bool local_28 = (bool)0;

    uint mode_1 = (in_6.flags & 15u);
    color_4 = in_6.color;
    if (mode_1 == LIT) {
        float3 n_5 = normalize(in_6.normal);
        if ((in_6.flags & CULL_BACK) != 0u) {
            const float3 _e18 = toward_eye(in_6.world);
            local_20 = (dot(n_5, _e18) < 0.0);
        } else {
            local_20 = false;
        }
        bool _e23 = local_20;
        if (_e23) {
            discard;
        }
        float3 l_2 = in_6.light;
        const float3 _e26 = toward_eye(in_6.world);
        float3 v_6 = normalize(_e26);
        float diffuse_1 = max(dot(n_5, l_2), 0.0);
        float3 h_1 = (l_2 + v_6);
        if ((in_6.flags & MATTE) == 0u) {
            local_21 = (diffuse_1 > 0.0);
        } else {
            local_21 = false;
        }
        bool _e44 = local_21;
        if (_e44) {
            local_22 = (dot(h_1, h_1) > 0.0);
        } else {
            local_22 = false;
        }
        bool _e51 = local_22;
        if (_e51) {
            spec_1 = (SHINE * pow(max(dot(n_5, normalize(h_1)), 0.0), SHININESS));
        }
        float k_3 = (AMBIENT + (0.7 * diffuse_1));
        float4 _e64 = color_4;
        float _e67 = spec_1;
        float _e76 = color_4.w;
        color_4 = float4(clamp(((_e64.xyz * k_3) + (_e67).xxx), (0.0).xxx, (1.0).xxx), _e76);
    }
    if (!((mode_1 == LINE))) {
        local_23 = (mode_1 == OUTLINE);
    } else {
        local_23 = true;
    }
    bool _e86 = local_23;
    if (_e86) {
        uint cap_1 = ((in_6.flags >> CAP_SHIFT) & 3u);
        if (cap_1 == 1u) {
            float t_1 = in_6.seg.x;
            float across_1 = (in_6.seg.w * in_6.seg.z);
            float hw2_ = (in_6.seg.z * in_6.seg.z);
            if ((in_6.flags & JOIN_FIRST) == 0u) {
                local_24 = (t_1 < 0.0);
            } else {
                local_24 = false;
            }
            bool _e116 = local_24;
            if (_e116) {
                local_25 = (((t_1 * t_1) + (across_1 * across_1)) > hw2_);
            } else {
                local_25 = false;
            }
            bool _e124 = local_25;
            if (_e124) {
                discard;
            }
            float past = (t_1 - in_6.seg.y);
            if ((in_6.flags & JOIN_SECOND) == 0u) {
                local_26 = (past > 0.0);
            } else {
                local_26 = false;
            }
            bool _e138 = local_26;
            if (_e138) {
                local_27 = (((past * past) + (across_1 * across_1)) > hw2_);
            } else {
                local_27 = false;
            }
            bool _e146 = local_27;
            if (_e146) {
                discard;
            }
        }
        if ((in_6.flags & DASHED) != 0u) {
            local_28 = (in_6.dash.z > 0.0);
        } else {
            local_28 = false;
        }
        bool _e159 = local_28;
        if (_e159) {
            float m_1 = (in_6.dash.x - (floor((in_6.dash.x / in_6.dash.z)) * in_6.dash.z));
            if (m_1 > in_6.dash.y) {
                discard;
            }
        }
    }
    float4 _e175 = color_4;
    float _e178 = color_4.w;
    float _e181 = color_4.w;
    return float4((_e175.xyz * _e178), _e181);
}

VertexOutput_vs_round vs_round(float4 v : LOC0, float4 a_r : LOC1, float4 b_unit : LOC2, float4 color : LOC3, float4 light : LOC4)
{
    bool local = (bool)0;
    float3 z = (float3)0;
    float3 x = (float3)0;
    Lit out_ = (Lit)0;

    const float3 _e6 = put(a_r.xyz);
    const float3 _e8 = put(b_unit.xyz);
    bool world_8 = (b_unit.w == 0.0);
    float _e15 = cam.across.w;
    float grown = (world_8 ? _e15 : 1.0);
    const float3 _e18 = to_view(_e6);
    float za = _e18.z;
    const float3 _e20 = to_view(_e8);
    float zb = _e20.z;
    const float _e27 = units(a_r.w, b_unit.w, ((za + zb) * 0.5));
    if (!(!((_e27 > 0.0)))) {
        float _e40 = cam.eye.w;
        local = ((min(za, zb) - (_e27 * grown)) < _e40);
    } else {
        local = true;
    }
    bool _e43 = local;
    if (_e43) {
        const Lit _e44 = nothing();
        const Lit lit_2 = _e44;
        const VertexOutput_vs_round lit_2_ = { lit_2.normal, lit_2.world, lit_2.color, lit_2.light, lit_2.position };
        return lit_2_;
    }
    float3 ab = (world_8 ? (b_unit.xyz - a_r.xyz) : (_e8 - _e6));
    const float3 _e50 = toward_eye(_e6);
    float4 _e53 = cam.turn;
    float _e59 = cam.turn.w;
    const float3 _e61 = spun(float4(-(_e53.xyz), _e59), _e50);
    z = normalize((world_8 ? _e61 : _e50));
    if (dot(ab, ab) > 0.0) {
        z = normalize(ab);
    }
    float3 _e69 = z;
    x = cross(_e69, float3(0.0, 1.0, 0.0));
    float3 _e76 = x;
    float3 _e77 = x;
    if (dot(_e76, _e77) < 1e-12) {
        float3 _e81 = z;
        x = cross(_e81, float3(1.0, 0.0, 0.0));
    }
    float3 _e87 = x;
    x = normalize(_e87);
    float3 _e89 = z;
    float3 _e90 = x;
    float3 y = cross(_e89, _e90);
    float3 _e92 = x;
    float3 _e98 = z;
    float3 n_6 = (((_e92 * v.x) + (y * v.y)) + (_e98 * v.z));
    const float3 _e108 = way((n_6 * _e27));
    float3 p_5 = (((v.w > 0.5) ? _e8 : _e6) + (world_8 ? _e108 : (n_6 * _e27)));
    const float3 _e113 = to_view(p_5);
    const float4 _e114 = to_clip(_e113);
    out_.position = _e114;
    const float3 _e116 = spin(n_6);
    out_.normal = (world_8 ? _e116 : n_6);
    out_.world = p_5;
    float _e125 = cam.at.w;
    out_.color = float4(color.xyz, (color.w * _e125));
    out_.light = light;
    Lit _e129 = out_;
    const Lit lit_3 = _e129;
    const VertexOutput_vs_round lit_3_ = { lit_3.normal, lit_3.world, lit_3.color, lit_3.light, lit_3.position };
    return lit_3_;
}

VertexOutput_vs_block vs_block(float3 corner : LOC0, float3 face : LOC1, float4 center_taper : LOC2, float4 across : LOC3, float4 up : LOC4, float4 deep : LOC5, float4 color_1 : LOC6, float4 light_1 : LOC7)
{
    bool local_1 = (bool)0;
    bool local_2 = (bool)0;
    uint k = 0u;
    float3 n = (float3)0;
    bool local_3 = (bool)0;
    Lit out_1 = (Lit)0;

    float3 c_5 = center_taper.xyz;
    float taper = center_taper.w;
    float3 u_2 = across.xyz;
    float3 v_7 = up.xyz;
    float3 w = deep.xyz;
    if (!((dot(u_2, u_2) == 0.0))) {
        local_1 = (dot(v_7, v_7) == 0.0);
    } else {
        local_1 = true;
    }
    bool _e23 = local_1;
    if (!(_e23)) {
        local_2 = (dot(w, w) == 0.0);
    } else {
        local_2 = true;
    }
    bool _e31 = local_2;
    if (_e31) {
        const Lit _e32 = nothing();
        const Lit lit_4 = _e32;
        const VertexOutput_vs_block lit_4_ = { lit_4.normal, lit_4.world, lit_4.color, lit_4.light, lit_4.position };
        return lit_4_;
    }
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e84 = k;
            k = (_e84 + 1u);
        }
        loop_init = false;
        uint _e35 = k;
        if (_e35 < 8u) {
        } else {
            break;
        }
        {
            uint _e38 = k;
            float sx = (((_e38 & 1u) != 0u) ? 1.0 : -1.0);
            uint _e46 = k;
            float sy = (((_e46 & 2u) != 0u) ? 1.0 : -1.0);
            uint _e54 = k;
            float sz = (((_e54 & 4u) != 0u) ? 1.0 : -1.0);
            float x_2 = ((sy > 0.0) ? (sx * (1.0 - taper)) : sx);
            const float3 _e74 = put((((c_5 + (u_2 * x_2)) + (v_7 * sy)) + (w * sz)));
            const float3 _e75 = to_view(_e74);
            float _e80 = cam.eye.w;
            if (_e75.z < _e80) {
                const Lit _e82 = nothing();
                const Lit lit_5 = _e82;
                const VertexOutput_vs_block lit_5_ = { lit_5.normal, lit_5.world, lit_5.color, lit_5.light, lit_5.position };
                return lit_5_;
            }
        }
    }
    float x_3 = ((corner.y > 0.0) ? (corner.x * (1.0 - taper)) : corner.x);
    const float3 _e103 = put((((c_5 + (u_2 * x_3)) + (v_7 * corner.y)) + (w * corner.z)));
    float ny = ((face.x != 0.0) ? (taper * 0.5) : face.y);
    n = normalize(((((u_2 / (dot(u_2, u_2)).xxx) * face.x) + ((v_7 / (dot(v_7, v_7)).xxx) * ny)) + ((w / (dot(w, w)).xxx) * face.z)));
    if (face.y != 0.0) {
        local_3 = (face.x == 0.0);
    } else {
        local_3 = false;
    }
    bool _e146 = local_3;
    float3 side_1 = (((u_2 * ((face.x != 0.0) ? corner.x : 0.0)) + (v_7 * (_e146 ? corner.y : 0.0))) + (w * ((face.z != 0.0) ? corner.z : 0.0)));
    float3 _e159 = n;
    if (dot(_e159, side_1) < 0.0) {
        float3 _e163 = n;
        n = -(_e163);
    }
    const float3 _e179 = put((((c_5 + (u_2 * (face.x * (1.0 - (taper * 0.5))))) + (v_7 * face.y)) + (w * face.z)));
    float3 _e180 = n;
    const float3 _e181 = facing(_e180);
    const float3 _e182 = toward_eye(_e179);
    if (dot(_e181, _e182) <= 0.0) {
        const Lit _e186 = nothing();
        const Lit lit_6 = _e186;
        const VertexOutput_vs_block lit_6_ = { lit_6.normal, lit_6.world, lit_6.color, lit_6.light, lit_6.position };
        return lit_6_;
    }
    const float3 _e189 = to_view(_e103);
    const float4 _e190 = to_clip(_e189);
    out_1.position = _e190;
    float3 _e192 = n;
    const float3 _e193 = spin(_e192);
    out_1.normal = _e193;
    out_1.world = _e103;
    float _e201 = cam.at.w;
    out_1.color = float4(color_1.xyz, (color_1.w * _e201));
    out_1.light = light_1;
    Lit _e205 = out_1;
    const Lit lit_7 = _e205;
    const VertexOutput_vs_block lit_7_ = { lit_7.normal, lit_7.world, lit_7.color, lit_7.light, lit_7.position };
    return lit_7_;
}

VertexOutput_vs_mesh vs_mesh(float3 at : LOC0, float4 color_2 : LOC1, float4 normal : LOC2, float4 light_2 : LOC3)
{
    Lit out_2 = (Lit)0;

    const float3 _e4 = put(at);
    const float3 _e7 = to_view(_e4);
    const float4 _e8 = to_clip(_e7);
    out_2.position = _e8;
    const float3 _e11 = spin(normal.xyz);
    out_2.normal = _e11;
    out_2.world = _e4;
    float _e19 = cam.at.w;
    out_2.color = float4(color_2.xyz, (color_2.w * _e19));
    out_2.light = light_2;
    Lit _e23 = out_2;
    const Lit lit_8 = _e23;
    const VertexOutput_vs_mesh lit_8_ = { lit_8.normal, lit_8.world, lit_8.color, lit_8.light, lit_8.position };
    return lit_8_;
}

float4 fs_lit(FragmentInput_fs_lit fragmentinput_fs_lit) : SV_Target0
{
    Lit in_ = { float4(fragmentinput_fs_lit.position_3.xyz, 1.0 / fragmentinput_fs_lit.position_3.w), fragmentinput_fs_lit.normal_4, fragmentinput_fs_lit.world_3, fragmentinput_fs_lit.color_8, fragmentinput_fs_lit.light_6 };
    const float4 _e1 = lit_(in_);
    return _e1;
}

VertexOutput_vs_flat vs_flat(FlatIn in_1)
{
    const Flat _e2 = flat(in_1, false);
    const Flat flat_12 = _e2;
    const VertexOutput_vs_flat flat_12_ = { flat_12.color, flat_12.normal, flat_12.world, flat_12.light, flat_12.seg, flat_12.dash, flat_12.flags, flat_12.position };
    return flat_12_;
}

VertexOutput_vs_hidden vs_hidden(FlatIn in_2)
{
    const Flat _e2 = flat(in_2, true);
    const Flat flat_13 = _e2;
    const VertexOutput_vs_hidden flat_13_ = { flat_13.color, flat_13.normal, flat_13.world, flat_13.light, flat_13.seg, flat_13.dash, flat_13.flags, flat_13.position };
    return flat_13_;
}

float4 fs_flat(FragmentInput_fs_flat fragmentinput_fs_flat) : SV_Target0
{
    Flat in_3 = { float4(fragmentinput_fs_flat.position_6.xyz, 1.0 / fragmentinput_fs_flat.position_6.w), fragmentinput_fs_flat.color_11, fragmentinput_fs_flat.normal_7, fragmentinput_fs_flat.world_6, fragmentinput_fs_flat.light_9, fragmentinput_fs_flat.seg_2, fragmentinput_fs_flat.dash_2, fragmentinput_fs_flat.flags_2 };
    const float4 _e1 = inked(in_3);
    return _e1;
}
