// Ruin's shader for 3D views, whole: written by ruin-capi-gen from crates/ruin/src/render/view3d.wgsl with
// naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.
//
// ruin.h's "3D views on the backend's GPU" says how each pipeline draws with it. Its uniforms are at register b0, and
// its vertices' attributes have the semantics LOC0 to LOC9. Positions have +y up, as Direct3D, Metal and wgpu want. Its one
// texture, that fs_hidden reads, is at register t0. With RUIN_OWN_UNIFORMS defined the uniforms are a variable, `cam`, that
// every entry point of yours sets before it calls one here, and the texture, `far_sides`, has no register of its own.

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

struct End {
    float4 position : SV_Position;
    nointerpolation float closed : LOC0;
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
static const float BEHIND_ON = 6.0;
static const float BEHIND_OFF = 5.0;
static const float MITER_LIMIT = 4.0;

#ifdef RUIN_OWN_UNIFORMS
static Camera cam;
#else
cbuffer cam : register(b0) { Camera cam; }
#endif
#ifdef RUIN_OWN_UNIFORMS
Texture2D<float> far_sides;
#else
Texture2D<float> far_sides : register(t0);
#endif

struct VertexOutput_vs_round {
    float3 normal_2 : LOC0;
    float3 world : LOC1;
    float4 color_7 : LOC2;
    float4 light_5 : LOC3;
    float4 position : SV_Position;
};

struct VertexOutput_vs_block {
    float3 normal_3 : LOC0;
    float3 world_1 : LOC1;
    float4 color_8 : LOC2;
    float4 light_6 : LOC3;
    float4 position_1 : SV_Position;
};

struct VertexOutput_vs_mesh {
    float3 normal_4 : LOC0;
    float3 world_2 : LOC1;
    float4 color_9 : LOC2;
    float4 light_7 : LOC3;
    float4 position_2 : SV_Position;
};

struct FragmentInput_fs_lit {
    float3 normal_5 : LOC0;
    float3 world_3 : LOC1;
    float4 color_10 : LOC2;
    float4 light_8 : LOC3;
    float4 position_3 : SV_Position;
};

struct VertexOutput_vs_flat {
    float4 color_11 : LOC0;
    float3 normal_6 : LOC1;
    float3 world_4 : LOC2;
    float3 light_9 : LOC3;
    noperspective float4 seg : LOC4;
    float4 dash : LOC5;
    nointerpolation uint flags : LOC6;
    float4 position_4 : SV_Position;
};

struct VertexOutput_vs_hidden {
    float4 color_12 : LOC0;
    float3 normal_7 : LOC1;
    float3 world_5 : LOC2;
    float3 light_10 : LOC3;
    noperspective float4 seg_1 : LOC4;
    float4 dash_1 : LOC5;
    nointerpolation uint flags_1 : LOC6;
    float4 position_5 : SV_Position;
};

struct FragmentInput_fs_flat {
    float4 color_13 : LOC0;
    float3 normal_8 : LOC1;
    float3 world_6 : LOC2;
    float3 light_11 : LOC3;
    noperspective float4 seg_2 : LOC4;
    float4 dash_2 : LOC5;
    nointerpolation uint flags_2 : LOC6;
    float4 position_6 : SV_Position;
};

struct VertexOutput_vs_block_far {
    float3 normal_9 : LOC0;
    float3 world_7 : LOC1;
    float4 color_14 : LOC2;
    float4 light_12 : LOC3;
    float4 position_7 : SV_Position;
};

struct VertexOutput_vs_mesh_far {
    nointerpolation float closed : LOC0;
    float4 position_8 : SV_Position;
};

struct FragmentInput_fs_mesh_far {
    nointerpolation float closed_1 : LOC0;
    float4 position_9 : SV_Position;
    bool near_1 : SV_IsFrontFace;
};

struct FragmentInput_fs_hidden {
    float4 color_15 : LOC0;
    float3 normal_10 : LOC1;
    float3 world_8 : LOC2;
    float3 light_13 : LOC3;
    noperspective float4 seg_3 : LOC4;
    float4 dash_3 : LOC5;
    nointerpolation uint flags_3 : LOC6;
    float4 position_10 : SV_Position;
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

float3 spin(float3 n)
{
    float4 _e3 = cam.turn;
    const float3 _e4 = spun(_e3, n);
    return _e4;
}

float3 facing(float3 n_1)
{
    float4 _e3 = cam.across;
    float3 a_2 = _e3.xyz;
    float4 _e7 = cam.rise;
    float3 b = _e7.xyz;
    float4 _e11 = cam.deep;
    float3 c_2 = _e11.xyz;
    return float3(dot(cross(b, c_2), n_1), dot(cross(c_2, a_2), n_1), dot(cross(a_2, b), n_1));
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

Lit block(float3 corner_2, float3 face_2, float4 center_taper_2, float4 across_2, float4 up_2, float4 deep_2, float4 color_4, float4 light_4, bool far)
{
    bool local_2 = (bool)0;
    bool local_3 = (bool)0;
    uint k = 0u;
    float3 n_2 = (float3)0;
    bool local_4 = (bool)0;
    Lit out_4 = (Lit)0;

    float3 c_4 = center_taper_2.xyz;
    float taper = center_taper_2.w;
    float3 u_2 = across_2.xyz;
    float3 v_5 = up_2.xyz;
    float3 w = deep_2.xyz;
    if (!((dot(u_2, u_2) == 0.0))) {
        local_2 = (dot(v_5, v_5) == 0.0);
    } else {
        local_2 = true;
    }
    bool _e24 = local_2;
    if (!(_e24)) {
        local_3 = (dot(w, w) == 0.0);
    } else {
        local_3 = true;
    }
    bool _e32 = local_3;
    if (_e32) {
        const Lit _e33 = nothing();
        const Lit lit_2 = _e33;
        return lit_2;
    }
    uint2 loop_bound = uint2(4294967295u, 4294967295u);
    bool loop_init = true;
    while(true) {
        if (all(loop_bound == uint2(0u, 0u))) { break; }
        loop_bound -= uint2(loop_bound.y == 0u, 1u);
        if (!loop_init) {
            uint _e85 = k;
            k = (_e85 + 1u);
        }
        loop_init = false;
        uint _e36 = k;
        if (_e36 < 8u) {
        } else {
            break;
        }
        {
            uint _e39 = k;
            float sx = (((_e39 & 1u) != 0u) ? 1.0 : -1.0);
            uint _e47 = k;
            float sy = (((_e47 & 2u) != 0u) ? 1.0 : -1.0);
            uint _e55 = k;
            float sz = (((_e55 & 4u) != 0u) ? 1.0 : -1.0);
            float x_2 = ((sy > 0.0) ? (sx * (1.0 - taper)) : sx);
            const float3 _e75 = put((((c_4 + (u_2 * x_2)) + (v_5 * sy)) + (w * sz)));
            const float3 _e76 = to_view(_e75);
            float _e81 = cam.eye.w;
            if (_e76.z < _e81) {
                const Lit _e83 = nothing();
                const Lit lit_3 = _e83;
                return lit_3;
            }
        }
    }
    float x_3 = ((corner_2.y > 0.0) ? (corner_2.x * (1.0 - taper)) : corner_2.x);
    const float3 _e104 = put((((c_4 + (u_2 * x_3)) + (v_5 * corner_2.y)) + (w * corner_2.z)));
    float ny = ((face_2.x != 0.0) ? (taper * 0.5) : face_2.y);
    n_2 = normalize(((((u_2 / (dot(u_2, u_2)).xxx) * face_2.x) + ((v_5 / (dot(v_5, v_5)).xxx) * ny)) + ((w / (dot(w, w)).xxx) * face_2.z)));
    if (face_2.y != 0.0) {
        local_4 = (face_2.x == 0.0);
    } else {
        local_4 = false;
    }
    bool _e147 = local_4;
    float3 side = (((u_2 * ((face_2.x != 0.0) ? corner_2.x : 0.0)) + (v_5 * (_e147 ? corner_2.y : 0.0))) + (w * ((face_2.z != 0.0) ? corner_2.z : 0.0)));
    float3 _e160 = n_2;
    if (dot(_e160, side) < 0.0) {
        float3 _e164 = n_2;
        n_2 = -(_e164);
    }
    const float3 _e180 = put((((c_4 + (u_2 * (face_2.x * (1.0 - (taper * 0.5))))) + (v_5 * face_2.y)) + (w * face_2.z)));
    float3 _e181 = n_2;
    const float3 _e182 = facing(_e181);
    const float3 _e183 = toward_eye(_e180);
    if ((dot(_e182, _e183) <= 0.0) != far) {
        const Lit _e188 = nothing();
        const Lit lit_4 = _e188;
        return lit_4;
    }
    const float3 _e191 = to_view(_e104);
    const float4 _e192 = to_clip(_e191);
    out_4.position = _e192;
    float3 _e194 = n_2;
    const float3 _e195 = spin(_e194);
    out_4.normal = _e195;
    out_4.world = _e104;
    float _e203 = cam.at.w;
    out_4.color = float4(color_4.xyz, (color_4.w * _e203));
    out_4.light = light_4;
    Lit _e207 = out_4;
    const Lit lit_5 = _e207;
    return lit_5;
}

float4 lit_(Lit in_6)
{
    float3 rgb = (float3)0;
    float spec = 0.0;
    bool local_5 = (bool)0;

    rgb = in_6.color.xyz;
    if (dot(in_6.light.xyz, in_6.light.xyz) >= 0.01) {
        float3 n_3 = normalize(in_6.normal);
        float3 l = normalize(in_6.light.xyz);
        const float3 _e17 = toward_eye(in_6.world);
        float3 v_6 = normalize(_e17);
        float diffuse = max(dot(n_3, l), 0.0);
        float3 h = (l + v_6);
        if (diffuse > 0.0) {
            local_5 = (dot(h, h) > 0.0);
        } else {
            local_5 = false;
        }
        bool _e33 = local_5;
        if (_e33) {
            spec = ((SHINE * (1.0 - in_6.light.w)) * pow(max(dot(n_3, normalize(h)), 0.0), SHININESS));
        }
        float k_1 = (AMBIENT + (0.7 * diffuse));
        float _e54 = spec;
        rgb = clamp(((in_6.color.xyz * k_1) + (_e54).xxx), (0.0).xxx, (1.0).xxx);
    }
    float3 _e62 = rgb;
    return float4((_e62 * in_6.color.w), in_6.color.w);
}

Flat no_flat()
{
    Flat out_5 = (Flat)0;

    out_5.position = float4(0.0, 0.0, -1.0, 1.0);
    out_5.color = (0.0).xxxx;
    out_5.normal = float3(0.0, 0.0, 1.0);
    out_5.world = (0.0).xxx;
    out_5.light = float3(0.0, 1.0, 0.0);
    out_5.seg = (0.0).xxxx;
    out_5.dash = (0.0).xxxx;
    out_5.flags = 0u;
    Flat _e31 = out_5;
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

Flat flat(FlatIn in_7, bool hidden)
{
    float4 color_5 = (float4)0;
    Placing shape = (Placing)0;
    bool local_6 = (bool)0;
    bool local_7 = (bool)0;
    bool local_8 = (bool)0;
    float3 a_1 = (float3)0;
    float3 u_1 = (float3)0;
    float3 v_4 = (float3)0;
    bool local_9 = (bool)0;
    float s_1 = (float)0;
    bool local_10 = (bool)0;
    bool local_11 = (bool)0;
    bool local_12 = (bool)0;
    Flat out_6 = (Flat)0;
    bool local_13 = (bool)0;
    float3 qb = (float3)0;
    bool local_14 = (bool)0;
    float depth_at = 0.0;
    float3 x_1 = (float3)0;
    bool local_15 = (bool)0;
    bool local_16 = (bool)0;
    bool local_17 = (bool)0;
    float3 qp = (float3)0;
    float3 qo = (float3)0;
    bool local_18 = (bool)0;
    bool joined = (bool)0;
    float along = (float)0;
    bool cut = false;
    float2 dir = (float2)0;
    float2 offset = (float2)0;
    float ext = 0.0;
    bool local_19 = (bool)0;
    bool local_20 = (bool)0;
    bool local_21 = (bool)0;
    float on = (float)0;
    float off = (float)0;
    float period = (float)0;
    bool local_22 = (bool)0;

    uint flags_4 = in_7.words.x;
    uint mode = (flags_4 & 15u);
    uint _e7 = in_7.words.y;
    color_5 = (float4(_e7 & 0xFF, _e7 >> 8 & 0xFF, _e7 >> 16 & 0xFF, _e7 >> 24) / 255.0);
    if (hidden) {
        if (in_7.dash_side_hidden.w <= 0.0) {
            const Flat _e14 = no_flat();
            const Flat flat_2 = _e14;
            return flat_2;
        }
        float _e16 = color_5.w;
        color_5.w = (_e16 * in_7.dash_side_hidden.w);
    }
    float _e21 = color_5.w;
    float _e25 = cam.at.w;
    color_5.w = (_e21 * _e25);
    bool world_9 = (in_7.u_unit.w == 0.0);
    if (world_9) {
        local_6 = ((flags_4 & FACING) == 0u);
    } else {
        local_6 = false;
    }
    bool _e40 = local_6;
    if (_e40) {
        local_7 = (mode != OUTLINE);
    } else {
        local_7 = false;
    }
    bool _e46 = local_7;
    if (_e46) {
        local_8 = (mode != HEAD);
    } else {
        local_8 = false;
    }
    bool _e52 = local_8;
    shape.local = _e52;
    const float3 _e55 = put(in_7.a_s.xyz);
    a_1 = _e55;
    u_1 = in_7.u_unit.xyz;
    v_4 = in_7.v_width.xyz;
    if ((flags_4 & FACING) != 0u) {
        float4 _e69 = cam.right;
        u_1 = _e69.xyz;
        float4 _e73 = cam.up;
        v_4 = _e73.xyz;
    } else {
        bool _e76 = shape.local;
        if (!(_e76)) {
            local_9 = (mode != HEAD);
        } else {
            local_9 = false;
        }
        bool _e83 = local_9;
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
    const float _e95 = units(in_7.a_s.w, in_7.u_unit.w, _e93.z);
    s_1 = _e95;
    if (mode == OUTLINE) {
        local_10 = world_9;
    } else {
        local_10 = false;
    }
    bool _e102 = local_10;
    if (_e102) {
        float _e103 = s_1;
        float _e107 = cam.across.w;
        s_1 = (_e103 * _e107);
    }
    bool _e110 = shape.local;
    if (_e110) {
        shape.a = in_7.a_s.xyz;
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
    const float3 _e124 = put(in_7.mid.xyz);
    const float3 _e125 = to_view(_e124);
    float zm = _e125.z;
    float3 c_5 = in_7.c_unit.xyz;
    float near_2 = cam.eye.w;
    if (!(((flags_4 & DASHED) != 0u))) {
        if (hidden) {
            local_12 = (in_7.dash_side_hidden.w < 1.0);
        } else {
            local_12 = false;
        }
        bool _e147 = local_12;
        local_11 = _e147;
    } else {
        local_11 = true;
    }
    bool dashed = local_11;
    const Flat _e150 = no_flat();
    out_6 = _e150;
    out_6.flags = flags_4;
    float4 _e154 = color_5;
    out_6.color = _e154;
    if (!((mode == FILL))) {
        local_13 = (mode == LIT);
    } else {
        local_13 = true;
    }
    bool _e163 = local_13;
    if (_e163) {
        Placing _e164 = shape;
        const float3 _e165 = placed(_e164, c_5);
        const float3 _e166 = to_view(_e165);
        const float4 _e168 = to_clip(_e166);
        const float _e171 = clip_nearer(_e166.z);
        const float _e173 = divisor(_e166.z);
        out_6.position = float4(_e168.xy, _e171, _e173);
        out_6.world = _e165;
        if (mode == LIT) {
            float3 _e178 = u_1;
            float3 _e182 = v_4;
            float3 _e187 = u_1;
            float3 _e188 = v_4;
            float3 n_4 = normalize((((_e178 * in_7.other_at.x) + (_e182 * in_7.other_at.y)) + (cross(_e187, _e188) * in_7.other_at.z)));
            const float3 _e196 = spin(n_4);
            bool _e198 = shape.local;
            out_6.normal = (_e198 ? _e196 : n_4);
            out_6.light = in_7.beyond_total.xyz;
        }
        Flat _e203 = out_6;
        const Flat flat_3 = _e203;
        return flat_3;
    }
    if (mode == HEAD) {
        float3 _e206 = a_1;
        const float3 _e207 = to_view(_e206);
        if (_e207.z < near_2) {
            const Flat _e210 = no_flat();
            const Flat flat_4 = _e210;
            return flat_4;
        }
        float3 _e211 = a_1;
        float3 _e212 = u_1;
        const float3 _e213 = put(_e212);
        float3 _e214 = a_1;
        const float3 _e219 = to_view((_e211 + ((_e213 - _e214) * 0.001)));
        qb = _e219;
        float _e222 = qb.z;
        if (_e222 < near_2) {
            qb = _e207;
        }
        const float2 _e224 = to_image(_e207);
        float3 _e225 = qb;
        const float2 _e226 = to_image(_e225);
        float2 d_2 = (_e224 - _e226);
        float l_1 = length(d_2);
        const float _e233 = pixels(in_7.a_s.w, in_7.u_unit.w, zm);
        if (!(!((l_1 > 0.0)))) {
            local_14 = !((_e233 > 0.0));
        } else {
            local_14 = true;
        }
        bool _e244 = local_14;
        if (_e244) {
            const Flat _e245 = no_flat();
            const Flat flat_5 = _e245;
            return flat_5;
        }
        float2 way_1 = (d_2 / (l_1).xx);
        const float2 _e252 = left(way_1);
        float2 p_4 = ((_e224 - ((way_1 * _e233) * c_5.x)) + ((_e252 * _e233) * c_5.y));
        const float4 _e260 = image_clip(p_4, _e207.z, _e207.z);
        out_6.position = _e260;
        Flat _e261 = out_6;
        const Flat flat_6 = _e261;
        return flat_6;
    }
    if (mode == OUTLINE) {
        float3 _e266 = a_1;
        const float3 _e267 = toward_eye(_e266);
        float d2_ = dot(_e267, _e267);
        float d_3 = sqrt(d2_);
        float3 axis = (_e267 / (d_3).xxx);
        float3 _e272 = a_1;
        const float3 _e273 = to_view(_e272);
        float _e275 = s_1;
        depth_at = (_e273.z - _e275);
        const bool _e277 = even();
        if (!(_e277)) {
            float _e279 = s_1;
            float _e280 = s_1;
            if (!((d2_ > (_e279 * _e280)))) {
                const Flat _e284 = no_flat();
                const Flat flat_7 = _e284;
                return flat_7;
            }
            float3 _e285 = a_1;
            float _e286 = s_1;
            float _e287 = s_1;
            a_1 = (_e285 + (_e267 * ((_e286 * _e287) / d2_)));
            float _e292 = s_1;
            float _e293 = s_1;
            float _e294 = s_1;
            s_1 = ((_e292 * sqrt((d2_ - (_e293 * _e294)))) / d_3);
        }
        float4 _e302 = cam.right;
        float4 _e306 = cam.right;
        x_1 = (_e302.xyz - (axis * dot(_e306.xyz, axis)));
        float3 _e312 = x_1;
        float3 _e313 = x_1;
        if (dot(_e312, _e313) < 1e-12) {
            float4 _e319 = cam.up;
            float4 _e323 = cam.up;
            x_1 = (_e319.xyz - (axis * dot(_e323.xyz, axis)));
        }
        float3 _e328 = x_1;
        u_1 = normalize(_e328);
        float3 _e330 = u_1;
        v_4 = cross(axis, _e330);
        float3 _e333 = a_1;
        shape.a = _e333;
        float _e335 = s_1;
        shape.s = _e335;
        float3 _e337 = u_1;
        shape.u = _e337;
        float3 _e339 = v_4;
        shape.v = _e339;
    }
    Placing _e340 = shape;
    const float3 _e341 = placed(_e340, c_5);
    Placing _e342 = shape;
    const float3 _e345 = placed(_e342, in_7.other_at.xyz);
    if ((flags_4 & EDGE) != 0u) {
        const float3 _e353 = toward_eye(((_e341 + _e345) * 0.5));
        const float3 _e356 = facing(in_7.beyond_total.xyz);
        const float3 _e359 = facing(in_7.second_normal.xyz);
        if (dot(_e356, _e356) > 0.0) {
            local_15 = (dot(_e356, _e353) > 0.0);
        } else {
            local_15 = false;
        }
        bool _e369 = local_15;
        if (!(_e369)) {
            if (dot(_e359, _e359) > 0.0) {
                local_17 = (dot(_e359, _e353) > 0.0);
            } else {
                local_17 = false;
            }
            bool _e382 = local_17;
            local_16 = _e382;
        } else {
            local_16 = true;
        }
        bool seen = local_16;
        if (!(seen)) {
            const Flat _e386 = no_flat();
            const Flat flat_8 = _e386;
            return flat_8;
        }
    }
    const float3 _e387 = to_view(_e341);
    qp = _e387;
    const float3 _e389 = to_view(_e345);
    qo = _e389;
    float lim = (near_2 * 1.0001);
    float _e394 = qp.z;
    if (_e394 < lim) {
        float _e399 = qo.z;
        local_18 = (_e399 < lim);
    } else {
        local_18 = false;
    }
    bool _e402 = local_18;
    if (_e402) {
        const Flat _e403 = no_flat();
        const Flat flat_9 = _e403;
        return flat_9;
    }
    bool second = ((flags_4 & SECOND) != 0u);
    joined = ((flags_4 & (second ? JOIN_SECOND : JOIN_FIRST)) != 0u);
    along = in_7.other_at.w;
    float _e421 = qp.z;
    if (_e421 < lim) {
        float _e424 = qp.z;
        float _e427 = qo.z;
        float _e429 = qp.z;
        float t = ((lim - _e424) / (_e427 - _e429));
        float3 _e432 = qp;
        float3 _e433 = qo;
        qp = lerp(_e432, _e433, t);
        float to_other = (length((in_7.other_at.xyz - c_5)) * (second ? -1.0 : 1.0));
        float _e443 = along;
        along = (_e443 + (t * to_other));
        cut = true;
        joined = false;
    } else {
        float _e449 = qo.z;
        if (_e449 < lim) {
            float3 _e451 = qo;
            float3 _e452 = qp;
            float _e454 = qo.z;
            float _e457 = qp.z;
            float _e459 = qo.z;
            qo = lerp(_e451, _e452, ((lim - _e454) / (_e457 - _e459)));
        }
    }
    float3 _e463 = qp;
    const float2 _e464 = to_image(_e463);
    float3 _e465 = qo;
    const float2 _e466 = to_image(_e465);
    const float _e471 = pixels(in_7.v_width.w, in_7.c_unit.w, zm);
    float _e478 = cam.forward.w;
    float hw = (max(_e471, (asfloat(in_7.words.w) * _e478)) * 0.5);
    if (!((hw > 0.0))) {
        const Flat _e486 = no_flat();
        const Flat flat_10 = _e486;
        return flat_10;
    }
    dir = (_e466 - _e464);
    float2 _e489 = dir;
    float len = length(_e489);
    if (len > 1e-6) {
        float2 _e493 = dir;
        dir = (_e493 / (len).xx);
    } else {
        dir = float2(1.0, 0.0);
    }
    float2 _e499 = dir;
    float2 _e500 = dir;
    float2 way_2 = (second ? -(_e500) : _e499);
    float side_1 = in_7.dash_side_hidden.z;
    const float2 _e505 = left(way_2);
    offset = ((_e505 * side_1) * hw);
    uint cap = ((flags_4 >> CAP_SHIFT) & 3u);
    bool _e515 = joined;
    if (_e515) {
        Placing _e516 = shape;
        const float3 _e519 = placed(_e516, in_7.beyond_total.xyz);
        const float3 _e520 = to_view(_e519);
        if (_e520.z >= lim) {
            const float2 _e523 = to_image(_e520);
            float2 nb = (!(second) ? (_e464 - _e523) : (_e523 - _e464));
            float lb = length(nb);
            if (lb > 1e-6) {
                local_19 = ((flags_4 & BEVEL) == 0u);
            } else {
                local_19 = false;
            }
            bool _e538 = local_19;
            if (_e538) {
                const float2 _e541 = left((nb / (lb).xx));
                float2 m = normalize((_e505 + _e541));
                float k_2 = dot(m, _e505);
                if (k_2 > 0.25) {
                    offset = (((m * side_1) * hw) / (k_2).xx);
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
            bool _e555 = cut;
            local_20 = !(_e555);
        } else {
            local_20 = false;
        }
        bool _e558 = local_20;
        if (_e558) {
            ext = hw;
        }
    }
    float2 _e559 = offset;
    float2 _e561 = dir;
    float _e562 = ext;
    float2 corner_3 = ((_e464 + _e559) - (_e561 * _e562));
    float2 first = (second ? _e466 : _e464);
    out_6.seg = float4(dot((corner_3 - first), way_2), len, hw, side_1);
    float _e572 = qp.z;
    float _e574 = qp.z;
    float _e575 = depth_at;
    if (mode == OUTLINE) {
        float _e580 = depth_at;
        local_21 = (_e580 > near_2);
    } else {
        local_21 = false;
    }
    bool _e583 = local_21;
    const float4 _e585 = image_clip(corner_3, _e572, (_e583 ? _e575 : _e574));
    out_6.position = _e585;
    const float _e588 = units(BEHIND_ON, 1.0, zm);
    on = _e588;
    const float _e592 = units(BEHIND_OFF, 1.0, zm);
    off = _e592;
    if ((flags_4 & DASHED) != 0u) {
        const float _e605 = units(in_7.dash_side_hidden.x, float((in_7.words.z & 3u)), zm);
        on = _e605;
        const float _e615 = units(in_7.dash_side_hidden.y, float(((in_7.words.z >> 2u) & 3u)), zm);
        off = _e615;
    }
    float _e616 = on;
    float _e617 = off;
    period = (_e616 + _e617);
    if ((flags_4 & CLOSED) != 0u) {
        float _e626 = period;
        local_22 = (_e626 > 0.0);
    } else {
        local_22 = false;
    }
    bool _e630 = local_22;
    if (_e630) {
        float _e633 = s_1;
        float total = (in_7.beyond_total.w * _e633);
        float _e635 = period;
        float _e641 = period;
        float fit = ((total / max(round((total / _e635)), 1.0)) / _e641);
        float _e643 = on;
        on = (_e643 * fit);
        float _e645 = period;
        period = (_e645 * fit);
    }
    float _e647 = ext;
    float _e651 = cam.right.w;
    float _e653 = qp.z;
    const float _e655 = divisor(max(_e653, near_2));
    float back = (_e647 / (_e651 / _e655));
    float _e659 = along;
    float _e660 = s_1;
    float _e665 = on;
    float _e666 = period;
    out_6.dash = float4(((_e659 * _e660) + (second ? back : -(back))), _e665, _e666, (dashed ? 1.0 : 0.0));
    Flat _e671 = out_6;
    const Flat flat_11 = _e671;
    return flat_11;
}

bool in_gap(Flat in_8)
{
    bool local_23 = (bool)0;

    if (in_8.dash.z > 0.0) {
        local_23 = ((in_8.dash.x - (floor((in_8.dash.x / in_8.dash.z)) * in_8.dash.z)) > in_8.dash.y);
    } else {
        local_23 = false;
    }
    bool _e23 = local_23;
    return _e23;
}

float4 inked(Flat in_9)
{
    float4 color_6 = (float4)0;
    bool local_24 = (bool)0;
    float spec_1 = 0.0;
    bool local_25 = (bool)0;
    bool local_26 = (bool)0;
    bool local_27 = (bool)0;
    bool local_28 = (bool)0;
    bool local_29 = (bool)0;
    bool local_30 = (bool)0;
    bool local_31 = (bool)0;
    bool local_32 = (bool)0;

    uint mode_1 = (in_9.flags & 15u);
    color_6 = in_9.color;
    if (mode_1 == LIT) {
        float3 n_5 = normalize(in_9.normal);
        if ((in_9.flags & CULL_BACK) != 0u) {
            const float3 _e18 = toward_eye(in_9.world);
            local_24 = (dot(n_5, _e18) < 0.0);
        } else {
            local_24 = false;
        }
        bool _e23 = local_24;
        if (_e23) {
            discard;
        }
        float3 l_2 = in_9.light;
        const float3 _e26 = toward_eye(in_9.world);
        float3 v_7 = normalize(_e26);
        float diffuse_1 = max(dot(n_5, l_2), 0.0);
        float3 h_1 = (l_2 + v_7);
        if ((in_9.flags & MATTE) == 0u) {
            local_25 = (diffuse_1 > 0.0);
        } else {
            local_25 = false;
        }
        bool _e44 = local_25;
        if (_e44) {
            local_26 = (dot(h_1, h_1) > 0.0);
        } else {
            local_26 = false;
        }
        bool _e51 = local_26;
        if (_e51) {
            spec_1 = (SHINE * pow(max(dot(n_5, normalize(h_1)), 0.0), SHININESS));
        }
        float k_3 = (AMBIENT + (0.7 * diffuse_1));
        float4 _e64 = color_6;
        float _e67 = spec_1;
        float _e76 = color_6.w;
        color_6 = float4(clamp(((_e64.xyz * k_3) + (_e67).xxx), (0.0).xxx, (1.0).xxx), _e76);
    }
    if (!((mode_1 == LINE))) {
        local_27 = (mode_1 == OUTLINE);
    } else {
        local_27 = true;
    }
    bool _e86 = local_27;
    if (_e86) {
        uint cap_1 = ((in_9.flags >> CAP_SHIFT) & 3u);
        if (cap_1 == 1u) {
            float t_1 = in_9.seg.x;
            float across_3 = (in_9.seg.w * in_9.seg.z);
            float hw2_ = (in_9.seg.z * in_9.seg.z);
            if ((in_9.flags & JOIN_FIRST) == 0u) {
                local_28 = (t_1 < 0.0);
            } else {
                local_28 = false;
            }
            bool _e116 = local_28;
            if (_e116) {
                local_29 = (((t_1 * t_1) + (across_3 * across_3)) > hw2_);
            } else {
                local_29 = false;
            }
            bool _e124 = local_29;
            if (_e124) {
                discard;
            }
            float past = (t_1 - in_9.seg.y);
            if ((in_9.flags & JOIN_SECOND) == 0u) {
                local_30 = (past > 0.0);
            } else {
                local_30 = false;
            }
            bool _e138 = local_30;
            if (_e138) {
                local_31 = (((past * past) + (across_3 * across_3)) > hw2_);
            } else {
                local_31 = false;
            }
            bool _e146 = local_31;
            if (_e146) {
                discard;
            }
        }
        if (in_9.dash.w > 0.5) {
            const bool _e153 = in_gap(in_9);
            local_32 = _e153;
        } else {
            local_32 = false;
        }
        bool _e155 = local_32;
        if (_e155) {
            discard;
        }
    }
    float4 _e156 = color_6;
    float _e159 = color_6.w;
    float _e162 = color_6.w;
    return float4((_e156.xyz * _e159), _e162);
}

int2 naga_f2i32(float2 value) {
    return int2(clamp(value, -2147483600.0, 2147483500.0));
}

Flat whole_inside(Flat in_10)
{
    Flat out_7 = (Flat)0;
    bool local_33 = (bool)0;
    bool local_34 = (bool)0;

    out_7 = in_10;
    float end = far_sides.Load(int3(naga_f2i32(in_10.position.xy), int(0))).x;
    if ((in_10.flags & DASHED) == 0u) {
        local_33 = (end > 0.0);
    } else {
        local_33 = false;
    }
    bool _e18 = local_33;
    if (_e18) {
        local_34 = (in_10.position.z > end);
    } else {
        local_34 = false;
    }
    bool _e25 = local_34;
    if (_e25) {
        out_7.dash.w = 0.0;
    }
    Flat _e29 = out_7;
    const Flat flat_12 = _e29;
    return flat_12;
}

VertexOutput_vs_round vs_round(float4 v : LOC0, float4 a_r : LOC1, float4 b_unit : LOC2, float4 color : LOC3, float4 light : LOC4)
{
    bool local = (bool)0;
    float3 z = (float3)0;
    float3 x = (float3)0;
    Lit out_ = (Lit)0;

    const float3 _e6 = put(a_r.xyz);
    const float3 _e8 = put(b_unit.xyz);
    bool world_10 = (b_unit.w == 0.0);
    float _e15 = cam.across.w;
    float grown = (world_10 ? _e15 : 1.0);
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
        const Lit lit_6 = _e44;
        const VertexOutput_vs_round lit_6_ = { lit_6.normal, lit_6.world, lit_6.color, lit_6.light, lit_6.position };
        return lit_6_;
    }
    float3 ab = (world_10 ? (b_unit.xyz - a_r.xyz) : (_e8 - _e6));
    const float3 _e50 = toward_eye(_e6);
    float4 _e53 = cam.turn;
    float _e59 = cam.turn.w;
    const float3 _e61 = spun(float4(-(_e53.xyz), _e59), _e50);
    z = normalize((world_10 ? _e61 : _e50));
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
    float3 p_5 = (((v.w > 0.5) ? _e8 : _e6) + (world_10 ? _e108 : (n_6 * _e27)));
    const float3 _e113 = to_view(p_5);
    const float4 _e114 = to_clip(_e113);
    out_.position = _e114;
    const float3 _e116 = spin(n_6);
    out_.normal = (world_10 ? _e116 : n_6);
    out_.world = p_5;
    float _e125 = cam.at.w;
    out_.color = float4(color.xyz, (color.w * _e125));
    out_.light = light;
    Lit _e129 = out_;
    const Lit lit_7 = _e129;
    const VertexOutput_vs_round lit_7_ = { lit_7.normal, lit_7.world, lit_7.color, lit_7.light, lit_7.position };
    return lit_7_;
}

VertexOutput_vs_block vs_block(float3 corner : LOC0, float3 face : LOC1, float4 center_taper : LOC2, float4 across : LOC3, float4 up : LOC4, float4 deep : LOC5, float4 color_1 : LOC6, float4 light_1 : LOC7)
{
    const Lit _e9 = block(corner, face, center_taper, across, up, deep, color_1, light_1, false);
    const Lit lit_8 = _e9;
    const VertexOutput_vs_block lit_8_ = { lit_8.normal, lit_8.world, lit_8.color, lit_8.light, lit_8.position };
    return lit_8_;
}

VertexOutput_vs_mesh vs_mesh(float3 at : LOC0, float4 color_2 : LOC1, float4 normal : LOC2, float4 light_2 : LOC3)
{
    Lit out_1 = (Lit)0;

    const float3 _e4 = put(at);
    const float3 _e7 = to_view(_e4);
    const float4 _e8 = to_clip(_e7);
    out_1.position = _e8;
    const float3 _e11 = spin(normal.xyz);
    out_1.normal = _e11;
    out_1.world = _e4;
    float _e19 = cam.at.w;
    out_1.color = float4(color_2.xyz, (color_2.w * _e19));
    out_1.light = light_2;
    Lit _e23 = out_1;
    const Lit lit_9 = _e23;
    const VertexOutput_vs_mesh lit_9_ = { lit_9.normal, lit_9.world, lit_9.color, lit_9.light, lit_9.position };
    return lit_9_;
}

float4 fs_lit(FragmentInput_fs_lit fragmentinput_fs_lit) : SV_Target0
{
    Lit in_ = { float4(fragmentinput_fs_lit.position_3.xyz, 1.0 / fragmentinput_fs_lit.position_3.w), fragmentinput_fs_lit.normal_5, fragmentinput_fs_lit.world_3, fragmentinput_fs_lit.color_10, fragmentinput_fs_lit.light_8 };
    const float4 _e1 = lit_(in_);
    return _e1;
}

VertexOutput_vs_flat vs_flat(FlatIn in_1)
{
    const Flat _e2 = flat(in_1, false);
    const Flat flat_13 = _e2;
    const VertexOutput_vs_flat flat_13_ = { flat_13.color, flat_13.normal, flat_13.world, flat_13.light, flat_13.seg, flat_13.dash, flat_13.flags, flat_13.position };
    return flat_13_;
}

VertexOutput_vs_hidden vs_hidden(FlatIn in_2)
{
    const Flat _e2 = flat(in_2, true);
    const Flat flat_14 = _e2;
    const VertexOutput_vs_hidden flat_14_ = { flat_14.color, flat_14.normal, flat_14.world, flat_14.light, flat_14.seg, flat_14.dash, flat_14.flags, flat_14.position };
    return flat_14_;
}

float4 fs_flat(FragmentInput_fs_flat fragmentinput_fs_flat) : SV_Target0
{
    Flat in_3 = { float4(fragmentinput_fs_flat.position_6.xyz, 1.0 / fragmentinput_fs_flat.position_6.w), fragmentinput_fs_flat.color_13, fragmentinput_fs_flat.normal_8, fragmentinput_fs_flat.world_6, fragmentinput_fs_flat.light_11, fragmentinput_fs_flat.seg_2, fragmentinput_fs_flat.dash_2, fragmentinput_fs_flat.flags_2 };
    const float4 _e1 = inked(in_3);
    return _e1;
}

VertexOutput_vs_block_far vs_block_far(float3 corner_1 : LOC0, float3 face_1 : LOC1, float4 center_taper_1 : LOC2, float4 across_1 : LOC3, float4 up_1 : LOC4, float4 deep_1 : LOC5, float4 color_3 : LOC6, float4 light_3 : LOC7)
{
    const Lit _e9 = block(corner_1, face_1, center_taper_1, across_1, up_1, deep_1, color_3, light_3, true);
    const Lit lit_10 = _e9;
    const VertexOutput_vs_block_far lit_10_ = { lit_10.normal, lit_10.world, lit_10.color, lit_10.light, lit_10.position };
    return lit_10_;
}

VertexOutput_vs_mesh_far vs_mesh_far(float3 at_1 : LOC0, float4 normal_1 : LOC2)
{
    End out_2 = (End)0;

    const float3 _e4 = put(at_1);
    const float3 _e5 = to_view(_e4);
    const float4 _e6 = to_clip(_e5);
    out_2.position = _e6;
    out_2.closed = normal_1.w;
    End _e9 = out_2;
    const End end_1 = _e9;
    const VertexOutput_vs_mesh_far end_1_ = { end_1.closed, end_1.position };
    return end_1_;
}

void fs_mesh_far(FragmentInput_fs_mesh_far fragmentinput_fs_mesh_far)
{
    End in_4 = { float4(fragmentinput_fs_mesh_far.position_9.xyz, 1.0 / fragmentinput_fs_mesh_far.position_9.w), fragmentinput_fs_mesh_far.closed_1 };
    bool near = fragmentinput_fs_mesh_far.near_1;
    bool local_1 = (bool)0;

    if (near) {
        local_1 = (in_4.closed > 0.5);
    } else {
        local_1 = false;
    }
    bool _e8 = local_1;
    if (_e8) {
        discard;
    }
    return;
}

float4 fs_hidden(FragmentInput_fs_hidden fragmentinput_fs_hidden) : SV_Target0
{
    Flat in_5 = { float4(fragmentinput_fs_hidden.position_10.xyz, 1.0 / fragmentinput_fs_hidden.position_10.w), fragmentinput_fs_hidden.color_15, fragmentinput_fs_hidden.normal_10, fragmentinput_fs_hidden.world_8, fragmentinput_fs_hidden.light_13, fragmentinput_fs_hidden.seg_3, fragmentinput_fs_hidden.dash_3, fragmentinput_fs_hidden.flags_3 };
    const Flat _e1 = whole_inside(in_5);
    const float4 _e2 = inked(_e1);
    return _e2;
}
