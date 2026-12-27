// A page as a panel in a 3D scene, drawn straight into the scene's frame: written by ruin-capi-gen from
// crates/ruin/src/render/world.wgsl with naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.
//
// It's an add-on: compile it after ruin_paint.hlsl, with RUIN_LINEAR_BLEND defined as 1 before that, as a scene is in linear
// light. It defines ruin_xform and ruin_clip itself, through the panel's place in the view, so the bindings define
// ruin_xform_record and ruin_clip_record in their place, and ruin_world and ruin_world_depths. Enter it through
// ruin_world_vertex and ruin_world_fragment, or a smaller one for each kind of run. docs/world.md says how.

#ifndef RUIN_WORLD_HLSL
#define RUIN_WORLD_HLSL

struct World {
    float4 clip_x;
    float4 clip_y;
    float4 clip_w;
    float4 eye;
    float4 ray;
    float4 ray_x;
    float4 ray_y;
    float4 page;
    float4 view;
    float4 depth_map;
    float4 glow;
    float4 wear;
    float4 mark;
    float4 mark_color;
};

struct WorldSight {
    float3 eye;
    int _pad1_0;
    float3 x;
    int _pad2_0;
    float3 y;
    int _pad3_0;
    float3 z;
    float shown;
};

struct WorldBox {
    Xform f;
    Rows rows;
};

struct WorldSides {
    float4 nx;
    float4 ny;
    float4 k;
};

struct WorldCorners {
    float4 x;
    float4 y;
};

struct Backdrop {
    float4 position : SV_Position;
    nointerpolation uint through : LOC0;
};

static const uint WORLD_PAGE = 4294967295u;

static bool world_pixel = false;
static uint world_xform_at = 0u;
static Xform world_xform_now = (Xform)0;
static Xform world_clip_now = (Xform)0;
static uint world_clip_at = 0u;
static float world_xform_depth = 0.0;
static float world_sight_z = 1e30;
static WorldSight world_sight_now = (WorldSight)0;
static WorldSight world_item = (WorldSight)0;
static float world_item_depth = 0.0;

// What the bindings define: each record or texel the math reads, by its index or position.
Clip ruin_clip_record(uint i);
Xform ruin_xform_record(uint i);
World ruin_world();
float4 ruin_world_depths(int2 p);

Xform ruin_xform(uint i_1)
{
    bool _e2 = world_pixel;
    if (!(_e2)) {
        const Xform _e4 = ruin_xform_record(i_1);
        const Xform xform_2 = _e4;
        return xform_2;
    }
    uint _e6 = world_xform_at;
    if (i_1 == _e6) {
        Xform _e9 = world_xform_now;
        const Xform xform_3 = _e9;
        return xform_3;
    }
    Xform _e11 = world_clip_now;
    const Xform xform_4 = _e11;
    return xform_4;
}

Xform world_record(uint i_7)
{
    if (i_7 == WORLD_PAGE) {
        const Xform xform_11 = ConstructXform(float4(1.0, 0.0, 0.0, 1.0), float4(0.0, 0.0, 1.0, 0.0), float4(1.0, 0.0, 0.0, 1.0), (0.0).xxxx);
        return xform_11;
    }
    const Xform _e21 = ruin_xform_record(i_7);
    if (_e21.it.w == 0.0) {
        const Xform xform_12 = _e21;
        return xform_12;
    }
    const Xform _e29 = ruin_xform_record(asuint(_e21.it.z));
    float2 d_11 = _e21.t.xy;
    float2 t_22 = float2((((_e29.m.x * d_11.x) + (_e29.m.z * d_11.y)) + _e29.t.x), (((_e29.m.y * d_11.x) + (_e29.m.w * d_11.y)) + _e29.t.y));
    const Xform xform_13 = ConstructXform(_e29.m, float4(t_22, _e29.t.zw), _e29.im, float4((_e29.it.xy - d_11), 0.0, 0.0));
    return xform_13;
}

WorldSight world_sight_at(float2 pixel, float z)
{
    WorldSight s_3 = (WorldSight)0;
    float3 h_2 = (float3)0;
    float2 round_ = (float2)0;
    float angle = (float)0;

    const World _e3 = ruin_world();
    float3 e_13 = _e3.eye.xyz;
    float3 ray_x = _e3.ray_x.xyz;
    float3 ray_y = _e3.ray_y.xyz;
    float3 ray = _e3.ray.xyz;
    float2 middle = (_e3.page.xy * 0.5);
    float r_17 = _e3.eye.w;
    s_3.y = float3(ray_x.y, ray_y.y, ray.y);
    if (r_17 == 0.0) {
        s_3.eye = float3((e_13.xy + middle), e_13.z);
        s_3.x = float3(ray_x.x, ray_y.x, ray.x);
        s_3.z = float3(ray_x.z, ray_y.z, ray.z);
        s_3.shown = ((e_13.z >= 0.0) ? 1.0 : _e3.wear.w);
        WorldSight _e48 = s_3;
        const WorldSight worldsight = _e48;
        return worldsight;
    }
    float3 d_12 = ((ray + (ray_x * pixel.x)) + (ray_y * pixel.y));
    float2 c_37 = float2(e_13.x, (e_13.z - r_17));
    float a_22 = dot(d_12.xz, d_12.xz);
    float b_41 = dot(c_37, d_12.xz);
    float under = ((b_41 * b_41) - (a_22 * (dot(c_37, c_37) - ((r_17 - z) * (r_17 - z)))));
    if (under < 0.0) {
        WorldSight _e74 = s_3;
        const WorldSight worldsight_1 = _e74;
        return worldsight_1;
    }
    float root = (float(sign(r_17)) * sqrt(under));
    h_2 = (e_13 + (d_12 * ((root - b_41) / a_22)));
    float _e84 = h_2.x;
    float _e86 = h_2.z;
    round_ = (float2(_e84, (r_17 - _e86)) / ((r_17 - z)).xx);
    float _e94 = round_.x;
    float _e96 = round_.y;
    angle = atan2(_e94, _e96);
    float half_turn = abs((middle.x / r_17));
    float _e104 = angle;
    if ((_e3.wear.w * max((abs(_e104) - half_turn), (b_41 - root))) > 0.0) {
        float3 back_1 = (e_13 + (d_12 * ((-(root) - b_41) / a_22)));
        float2 there = (float2(back_1.x, (r_17 - back_1.z)) / ((r_17 - z)).xx);
        float around = atan2(there.x, there.y);
        if (max((abs(around) - half_turn), (b_41 + root)) < 0.0) {
            h_2 = back_1;
            round_ = there;
            angle = around;
        }
    }
    float _e134 = round_.x;
    float _e137 = round_.y;
    float3 n_13 = float3(-(_e134), 0.0, _e137);
    float _e141 = round_.y;
    float _e143 = round_.x;
    float3 t_23 = (float3(_e141, 0.0, _e143) * (r_17 / (r_17 - z)));
    float _e151 = angle;
    float3 _e154 = h_2;
    float3 _e161 = h_2;
    s_3.eye = float3(((middle.x + (r_17 * _e151)) + dot((e_13 - _e154), t_23)), (e_13.y + middle.y), (z + dot((e_13 - _e161), n_13)));
    s_3.x = float3(dot(t_23, ray_x), dot(t_23, ray_y), dot(t_23, ray));
    s_3.z = float3(dot(n_13, ray_x), dot(n_13, ray_y), dot(n_13, ray));
    s_3.shown = ((dot(n_13, d_12) <= 0.0) ? 1.0 : _e3.wear.w);
    WorldSight _e184 = s_3;
    const WorldSight worldsight_2 = _e184;
    return worldsight_2;
}

WorldSight world_sight(float z_1)
{
    float _e2 = world_sight_z;
    if (z_1 != _e2) {
        world_sight_z = z_1;
        float2 _e7 = pixel_center;
        const WorldSight _e8 = world_sight_at(_e7, z_1);
        world_sight_now = _e8;
    }
    WorldSight _e10 = world_sight_now;
    const WorldSight worldsight_3 = _e10;
    return worldsight_3;
}

float3 world_lifted(Xform f_5, float2 p_2)
{
    float w_6 = (f_5.im.w / (((f_5.im.x * p_2.x) + (f_5.im.y * p_2.y)) + f_5.im.z));
    const World _e20 = ruin_world();
    return float3((p_2 * w_6), ((1.0 - w_6) * _e20.ray.w));
}

Xform world_xform(uint i_8)
{
    float z_2 = 0.0;
    float2 q = (0.0).xx;
    float3 a_3 = (0.0).xxx;
    float3 b_6 = (0.0).xxx;
    float3 w = (0.0).xxx;
    float3 toward = (float3)0;
    float k_6 = (float)0;
    float2 back = (float2)0;

    const Xform _e1 = world_record(i_8);
    world_xform_depth = 0.0;
    float2 _e5 = pixel_center;
    float3 c_38 = float3(_e5, 1.0);
    if (_e1.t.w == PROJECTIVE) {
        const World _e14 = ruin_world();
        if (_e14.eye.w != 0.0) {
            if ((abs(_e1.im.x) + abs(_e1.im.y)) > 0.0) {
                const WorldSight _e32 = world_sight(0.0);
                float on_2 = (-(_e32.eye.z) / dot(_e32.z, c_38));
                q = float2((_e32.eye.x + (dot(_e32.x, c_38) * on_2)), (_e32.eye.y + (dot(_e32.y, c_38) * on_2)));
            }
            float2 _e52 = q;
            const float3 _e53 = world_lifted(_e1, _e52);
            z_2 = _e53.z;
        }
    }
    float _e55 = z_2;
    const WorldSight _e56 = world_sight(_e55);
    toward = _e56.z;
    k_6 = -(_e56.eye.z);
    if (_e1.t.w == PROJECTIVE) {
        const World _e76 = ruin_world();
        float3 e_14 = float3(_e56.eye.xy, (1.0 - (_e56.eye.z / _e76.ray.w)));
        float3 deep = (_e56.z / (-(_e76.ray.w)).xxx);
        toward = (((_e1.im.x * _e56.x) + (_e1.im.y * _e56.y)) + (_e1.im.z * deep));
        k_6 = (_e1.im.w - dot(_e1.im.xyz, e_14));
        float3 _e112 = toward;
        float _e122 = k_6;
        a_3 = ((_e112 * dot(float3(_e1.m.x, _e1.m.z, _e1.t.x), e_14)) + (_e122 * (((_e1.m.x * _e56.x) + (_e1.m.z * _e56.y)) + (_e1.t.x * deep))));
        float3 _e138 = toward;
        float _e148 = k_6;
        b_6 = ((_e138 * dot(float3(_e1.m.y, _e1.m.w, _e1.t.y), e_14)) + (_e148 * (((_e1.m.y * _e56.x) + (_e1.m.w * _e56.y)) + (_e1.t.y * deep))));
        float3 _e166 = toward;
        w = (_e1.im.w * _e166);
    } else {
        back = _e1.it.xy;
        if (_e1.t.w == 0.0) {
            back = -(_e1.t.xy);
        }
        float3 _e178 = toward;
        float _e182 = k_6;
        float3 x_30 = ((_e178 * _e56.eye.x) + (_e182 * _e56.x));
        float3 _e186 = toward;
        float _e190 = k_6;
        float3 y_5 = ((_e186 * _e56.eye.y) + (_e190 * _e56.y));
        float _e202 = back.x;
        float3 _e203 = toward;
        a_3 = (((_e1.im.x * x_30) + (_e1.im.z * y_5)) + (_e202 * _e203));
        float _e214 = back.y;
        float3 _e215 = toward;
        b_6 = (((_e1.im.y * x_30) + (_e1.im.w * y_5)) + (_e214 * _e215));
        float3 _e218 = toward;
        w = _e218;
    }
    float _e219 = k_6;
    float way_1 = float(sign(_e219));
    float _e221 = k_6;
    float3 _e222 = toward;
    float depth_1 = (_e221 / dot(_e222, c_38));
    if (min(min(depth_1, _e56.shown), _e1.t.z) <= 0.0) {
        const Xform xform_14 = ConstructXform((0.0).xxxx, float4(0.0, 0.0, 0.0, 2.0), (0.0).xxxx, (0.0).xxxx);
        return xform_14;
    }
    world_xform_depth = depth_1;
    float3 _e245 = a_3;
    a_3 = (_e245 * way_1);
    float3 _e247 = b_6;
    b_6 = (_e247 * way_1);
    float3 _e249 = w;
    w = (_e249 * way_1);
    float _e252 = a_3.x;
    float _e254 = b_6.x;
    float _e256 = a_3.y;
    float _e258 = b_6.y;
    float _e261 = a_3.z;
    float _e263 = b_6.z;
    float3 _e268 = w;
    const Xform xform_15 = ConstructXform(float4(_e252, _e254, _e256, _e258), float4(_e261, _e263, _e1.t.z, PROJECTIVE), float4(_e268, 0.0), (0.0).xxxx);
    return xform_15;
}

Clip ruin_clip(uint i_9)
{
    Clip k_7 = (Clip)0;
    uint at_1 = (uint)0;

    const Clip _e1 = ruin_clip_record(i_9);
    k_7 = _e1;
    bool _e4 = world_pixel;
    if (_e4) {
        uint _e6 = k_7.xform;
        if (_e6 == 0u) {
            k_7.xform = WORLD_PAGE;
        }
        k_7.bounds = float4(-1000000000.0, -1000000000.0, 1000000000.0, 1000000000.0);
        uint _e18 = k_7.xform;
        at_1 = _e18;
        uint _e21 = k_7.flags;
        if ((_e21 & FADES) != 0u) {
            uint _e27 = world_clip_at;
            at_1 = _e27;
        }
        uint _e28 = at_1;
        uint _e30 = world_xform_at;
        if (_e28 == _e30) {
            uint _e33 = world_clip_at;
            at_1 = _e33;
        }
        uint _e34 = at_1;
        uint _e36 = world_clip_at;
        if (_e34 != _e36) {
            uint _e39 = at_1;
            world_clip_at = _e39;
            uint _e41 = at_1;
            const Xform _e42 = world_xform(_e41);
            world_clip_now = _e42;
        }
    }
    Clip _e43 = k_7;
    const Clip clip_5 = _e43;
    return clip_5;
}

float4 world_place(float2 page, float z_3)
{
    float4 p_41 = (float4)0;

    const World _e2 = ruin_world();
    float2 at_14 = (page - (_e2.page.xy * 0.5));
    float r_26 = _e2.eye.w;
    p_41 = float4(at_14, z_3, 1.0);
    if (r_26 != 0.0) {
        float angle_1 = (at_14.x / r_26);
        p_41 = float4(((r_26 - z_3) * sin(angle_1)), at_14.y, (r_26 - ((r_26 - z_3) * cos(angle_1))), 1.0);
    }
    float4 _e28 = p_41;
    float w_15 = dot(_e2.clip_w, _e28);
    float4 _e31 = p_41;
    float4 _e34 = p_41;
    return float4(dot(_e2.clip_x, _e31), dot(_e2.clip_y, _e34), (0.5 * w_15), w_15);
}

float2 world_view_pixel(float4 clip_3)
{
    const World _e12 = ruin_world();
    return ((((clip_3.xy / (clip_3.w).xx) * float2(0.5, -0.5)) + (0.5).xx) * _e12.page.zw);
}

WorldBox world_box(uint x_26)
{
    WorldBox o_1 = (WorldBox)0;

    const Xform _e3 = world_record(x_26);
    o_1.f = _e3;
    float _e7 = o_1.f.t.w;
    if (_e7 == PROJECTIVE) {
        Xform _e12 = o_1.f;
        const Rows _e13 = forward(_e12);
        o_1.rows = _e13;
    }
    WorldBox _e14 = o_1;
    const WorldBox worldbox = _e14;
    return worldbox;
}

float4 world_box_place(WorldBox o_2, float2 p_42)
{
    if (o_2.f.t.w != PROJECTIVE) {
        const float2 _e8 = to_device(o_2.f, p_42);
        const float4 _e10 = world_place(_e8, 0.0);
        return _e10;
    }
    float3 l_8 = float3(p_42, 1.0);
    const float3 _e26 = world_lifted(o_2.f, (float2(dot(o_2.rows.r0_, l_8), dot(o_2.rows.r1_, l_8)) / (dot(o_2.rows.r2_, l_8)).xx));
    const float4 _e29 = world_place(_e26.xy, _e26.z);
    return _e29;
}

float4 world_page_bounds(uint x_27, float4 b_31)
{
    Xform f_12 = (Xform)0;
    float2 lo_9 = (1000000000.0).xx;
    float2 hi_9 = (-1000000000.0).xx;
    uint i_36 = 0u;

    const Xform _e3 = world_record(WORLD_PAGE);
    f_12 = _e3;
    if (x_27 != 0u) {
        const Xform _e7 = world_record(x_27);
        f_12 = _e7;
    }
    float _e10 = f_12.t.w;
    if (_e10 != PROJECTIVE) {
        const float4 _e13 = device_bounds(x_27, b_31);
        return _e13;
    }
    Xform _e14 = f_12;
    const Rows _e15 = forward(_e14);
    uint2 loop_bound_29 = uint2(4294967295u, 4294967295u);
    bool loop_init_24 = true;
    while(true) {
        if (all(loop_bound_29 == uint2(0u, 0u))) { break; }
        loop_bound_29 -= uint2(loop_bound_29.y == 0u, 1u);
        if (!loop_init_24) {
            uint _e67 = i_36;
            i_36 = (_e67 + 1u);
        }
        loop_init_24 = false;
        uint _e24 = i_36;
        if (_e24 < 4u) {
        } else {
            break;
        }
        {
            uint _e29 = i_36;
            uint _e37 = i_36;
            float3 l_9 = float3((((_e29 & 1u) != 0u) ? b_31.z : b_31.x), ((_e37 > 1u) ? b_31.w : b_31.y), 1.0);
            float w_16 = dot(_e15.r2_, l_9);
            if (w_16 <= 1e-6) {
                return float4(-1000000000.0, -1000000000.0, 1000000000.0, 1000000000.0);
            }
            Xform _e52 = f_12;
            const float3 _e60 = world_lifted(_e52, (float2(dot(_e15.r0_, l_9), dot(_e15.r1_, l_9)) / (w_16).xx));
            float2 p_54 = _e60.xy;
            float2 _e62 = lo_9;
            lo_9 = min(_e62, p_54);
            float2 _e64 = hi_9;
            hi_9 = max(_e64, p_54);
        }
    }
    float2 _e69 = lo_9;
    float2 _e73 = hi_9;
    return float4((_e69 - (1.0).xx), (_e73 + (1.0).xx));
}

float4 world_clip(float2 p_43)
{
    const World _e1 = ruin_world();
    float2 at_15 = (p_43 / _e1.page.zw);
    return float4(((at_15.x * 2.0) - 1.0), (1.0 - (at_15.y * 2.0)), 0.5, 1.0);
}

float world_pick(float4 v_51, uint i_37)
{
    return dot(v_51, float4(float((i_37 == 0u)), float((i_37 == 1u)), float((i_37 == 2u)), float((i_37 == 3u))));
}

float2 world_box_corner(float4 b_32, uint i_38)
{
    bool local_244 = (bool)0;

    uint k_36 = (i_38 & 3u);
    if (!((k_36 == 1u))) {
        local_244 = (k_36 == 2u);
    } else {
        local_244 = true;
    }
    bool _e14 = local_244;
    return float2((_e14 ? b_32.z : b_32.x), ((k_36 >= 2u) ? b_32.w : b_32.y));
}

float2 world_side_pixel(WorldBox o_3, float4 b_33, uint i_39, float t_17)
{
    const float2 _e4 = world_box_corner(b_33, i_39);
    const float2 _e7 = world_box_corner(b_33, (i_39 + 1u));
    const float4 _e9 = world_box_place(o_3, lerp(_e4, _e7, t_17));
    const float2 _e10 = world_view_pixel(_e9);
    return _e10;
}

float3 world_meet(WorldSides s_13, uint i_40)
{
    uint h_12 = ((i_40 + 3u) & 3u);
    const float _e7 = world_pick(s_13.nx, h_12);
    const float _e9 = world_pick(s_13.ny, h_12);
    const float _e11 = world_pick(s_13.k, h_12);
    float3 a_39 = float3(_e7, _e9, _e11);
    const float _e14 = world_pick(s_13.nx, i_40);
    const float _e16 = world_pick(s_13.ny, i_40);
    const float _e18 = world_pick(s_13.k, i_40);
    float3 b_49 = float3(_e14, _e16, _e18);
    float det_4 = ((a_39.x * b_49.y) - (a_39.y * b_49.x));
    if (abs(det_4) < 0.05) {
        return (0.0).xxx;
    }
    return float3((((a_39.z * b_49.y) - (b_49.z * a_39.y)) / det_4), (((a_39.x * b_49.z) - (b_49.x * a_39.z)) / det_4), 1.0);
}

WorldCorners ConstructWorldCorners(float4 arg0, float4 arg1) {
    WorldCorners ret = (WorldCorners)0;
    ret.x = arg0;
    ret.y = arg1;
    return ret;
}

WorldCorners world_corners(float4 p0_1, float4 p1_1, float4 p2_, float4 p3_)
{
    const float2 _e4 = world_view_pixel(p0_1);
    const float2 _e5 = world_view_pixel(p1_1);
    const float2 _e6 = world_view_pixel(p2_);
    const float2 _e7 = world_view_pixel(p3_);
    const WorldCorners worldcorners = ConstructWorldCorners(float4(_e4.x, _e5.x, _e6.x, _e7.x), float4(_e4.y, _e5.y, _e6.y, _e7.y));
    return worldcorners;
}

WorldSides world_sides(WorldBox o_4, float4 b_34, WorldCorners c_32, uint steps, float grow)
{
    WorldSides s_14 = (WorldSides)0;
    uint i_41 = 0u;
    bool local_245 = (bool)0;
    uint j_5 = (uint)0;

    float4 dx_3 = (c_32.x.yzwx - c_32.x);
    float4 dy_3 = (c_32.y.yzwx - c_32.y);
    float4 long_ = max(sqrt(((dx_3 * dx_3) + (dy_3 * dy_3))), (1e-6).xxxx);
    float turn_2 = (((c_32.x.z - c_32.x.x) * (c_32.y.w - c_32.y.y)) - ((c_32.y.z - c_32.y.x) * (c_32.x.w - c_32.x.y)));
    float way_2 = ((turn_2 >= 0.0) ? 1.0 : -1.0);
    s_14.nx = ((way_2 * dy_3) / long_);
    s_14.ny = ((-(way_2) * dx_3) / long_);
    float4 _e58 = s_14.nx;
    float4 _e62 = s_14.ny;
    s_14.k = ((_e58 * c_32.x) + (_e62 * c_32.y));
    uint2 loop_bound_30 = uint2(4294967295u, 4294967295u);
    bool loop_init_25 = true;
    while(true) {
        if (all(loop_bound_30 == uint2(0u, 0u))) { break; }
        loop_bound_30 -= uint2(loop_bound_30.y == 0u, 1u);
        if (!loop_init_25) {
            uint _e130 = i_41;
            i_41 = (_e130 + 1u);
        }
        loop_init_25 = false;
        uint _e68 = i_41;
        if (_e68 < 4u) {
            local_245 = (steps > 1u);
        } else {
            local_245 = false;
        }
        bool _e76 = local_245;
        if (_e76) {
        } else {
            break;
        }
        {
            uint _e77 = i_41;
            uint _e81 = i_41;
            uint _e85 = i_41;
            uint _e89 = i_41;
            float4 mine_1 = float4(float((_e77 == 0u)), float((_e81 == 1u)), float((_e85 == 2u)), float((_e89 == 3u)));
            j_5 = 1u;
            uint2 loop_bound_31 = uint2(4294967295u, 4294967295u);
            bool loop_init_26 = true;
            while(true) {
                if (all(loop_bound_31 == uint2(0u, 0u))) { break; }
                loop_bound_31 -= uint2(loop_bound_31.y == 0u, 1u);
                if (!loop_init_26) {
                    uint _e127 = j_5;
                    j_5 = (_e127 + 1u);
                }
                loop_init_26 = false;
                uint _e96 = j_5;
                if (_e96 < steps) {
                } else {
                    break;
                }
                {
                    uint _e98 = i_41;
                    uint _e99 = j_5;
                    const float2 _e103 = world_side_pixel(o_4, b_34, _e98, (float(_e99) / float(steps)));
                    float4 _e105 = s_14.nx;
                    float4 _e109 = s_14.ny;
                    float4 at_16 = ((_e105 * _e103.x) + (_e109 * _e103.y));
                    if (grow > 0.0) {
                        float4 _e117 = s_14.k;
                        s_14.k = max(_e117, at_16);
                    } else {
                        float4 _e121 = s_14.k;
                        float4 _e123 = s_14.k;
                        s_14.k = min(_e121, lerp(_e123, at_16, mine_1));
                    }
                }
            }
        }
    }
    float4 _e133 = s_14.k;
    s_14.k = (_e133 + (grow).xxxx);
    WorldSides _e136 = s_14;
    const WorldSides worldsides = _e136;
    return worldsides;
}

bool world_leaves(float4 b_35)
{
    bool local_246 = (bool)0;

    const World _e1 = ruin_world();
    float2 page_2 = _e1.page.xy;
    if (!((min(b_35.x, b_35.y) < -2.0))) {
        local_246 = (max((b_35.z - page_2.x), (b_35.w - page_2.y)) > 2.0);
    } else {
        local_246 = true;
    }
    bool _e22 = local_246;
    return _e22;
}

float4 world_corner(uint vi_4, Varyings v_52, WorldBox o_5, float4 b_36)
{
    uint quad_2 = (uint)0;
    uint steps_1 = 1u;
    float slack = 0.0;
    bool good = true;
    uint i_42 = 0u;
    bool local_247 = (bool)0;
    bool local_248 = (bool)0;
    bool local_249 = (bool)0;
    bool open = true;
    uint i_43 = 0u;
    bool local_250 = (bool)0;
    bool local_251 = (bool)0;
    float3 p_44 = (float3)0;
    float2 lo_10 = (1000000000.0).xx;
    float2 hi_10 = (-1000000000.0).xx;
    uint i_44 = 0u;
    uint j_6 = (uint)0;

    const World _e4 = ruin_world();
    quad_2 = vi_4;
    if (vi_4 >= 2u) {
        quad_2 = ((vi_4 == 2u) ? 3u : 2u);
    }
    const float4 _e14 = world_box_place(o_5, b_36.xy);
    const float4 _e16 = world_box_place(o_5, b_36.zy);
    const float4 _e18 = world_box_place(o_5, b_36.xw);
    const float4 _e20 = world_box_place(o_5, b_36.zw);
    if (min(min(_e14.w, _e16.w), min(_e18.w, _e20.w)) <= _e4.ray_x.w) {
        uint _e37 = quad_2;
        const float2 _e38 = world_box_corner((b_36 + float4(-4.0, -4.0, 4.0, 4.0)), _e37);
        const float4 _e39 = world_box_place(o_5, _e38);
        return _e39;
    }
    const WorldCorners _e40 = world_corners(_e14, _e16, _e20, _e18);
    float2 size_20 = (b_36.zw - b_36.xy);
    if (_e4.eye.w != 0.0) {
        float turn_3 = ((max(size_20.x, size_20.y) * o_5.f.t.z) / abs(_e4.eye.w));
        if (turn_3 > 0.02) {
            steps_1 = 8u;
            float across_6 = (length(float2((_e40.x.z - _e40.x.x), (_e40.y.z - _e40.y.x))) + length(float2((_e40.x.w - _e40.x.y), (_e40.y.w - _e40.y.y))));
            slack = ((across_6 * min(turn_3, 6.3)) / 512.0);
        }
    }
    uint _e96 = steps_1;
    float _e97 = slack;
    const WorldSides _e100 = world_sides(o_5, b_36, _e40, _e96, (2.0 + _e97));
    uint2 loop_bound_32 = uint2(4294967295u, 4294967295u);
    bool loop_init_27 = true;
    while(true) {
        if (all(loop_bound_32 == uint2(0u, 0u))) { break; }
        loop_bound_32 -= uint2(loop_bound_32.y == 0u, 1u);
        if (!loop_init_27) {
            uint _e119 = i_42;
            i_42 = (_e119 + 1u);
        }
        loop_init_27 = false;
        uint _e105 = i_42;
        if (_e105 < 4u) {
        } else {
            break;
        }
        {
            bool _e108 = good;
            if (_e108) {
                uint _e111 = i_42;
                const float3 _e112 = world_meet(_e100, _e111);
                local_247 = (_e112.z > 0.0);
            } else {
                local_247 = false;
            }
            bool _e117 = local_247;
            good = _e117;
        }
    }
    const float4 _e123 = hollow(v_52.head.y, v_52);
    bool _e124 = good;
    if (_e124) {
        local_248 = (_e123.z > _e123.x);
    } else {
        local_248 = false;
    }
    bool _e131 = local_248;
    if (_e131) {
        local_249 = (_e123.w > _e123.y);
    } else {
        local_249 = false;
    }
    bool _e138 = local_249;
    if (_e138) {
        const float4 _e140 = world_box_place(o_5, _e123.xy);
        const float4 _e142 = world_box_place(o_5, _e123.zy);
        const float4 _e144 = world_box_place(o_5, _e123.zw);
        const float4 _e146 = world_box_place(o_5, _e123.xw);
        const WorldCorners _e147 = world_corners(_e140, _e142, _e144, _e146);
        uint _e148 = steps_1;
        float _e149 = slack;
        const WorldSides _e152 = world_sides(o_5, _e123, _e147, _e148, (-2.0 - _e149));
        uint2 loop_bound_33 = uint2(4294967295u, 4294967295u);
        bool loop_init_28 = true;
        while(true) {
            if (all(loop_bound_33 == uint2(0u, 0u))) { break; }
            loop_bound_33 -= uint2(loop_bound_33.y == 0u, 1u);
            if (!loop_init_28) {
                uint _e193 = i_43;
                i_43 = (_e193 + 1u);
            }
            loop_init_28 = false;
            uint _e157 = i_43;
            if (_e157 < 4u) {
            } else {
                break;
            }
            {
                uint _e160 = i_43;
                const float3 _e161 = world_meet(_e152, _e160);
                float4 past = (((_e152.nx * _e161.x) + (_e152.ny * _e161.y)) - _e152.k);
                bool _e171 = open;
                if (_e171) {
                    local_250 = (_e161.z > 0.0);
                } else {
                    local_250 = false;
                }
                bool _e178 = local_250;
                if (_e178) {
                    local_251 = (max(max(past.x, past.y), max(past.z, past.w)) < 0.01);
                } else {
                    local_251 = false;
                }
                bool _e191 = local_251;
                open = _e191;
            }
        }
        bool _e195 = open;
        if (_e195) {
            uint ring = ((vi_4 >> 1u) & 3u);
            const float3 _e200 = world_meet(_e100, ring);
            p_44 = _e200;
            if ((vi_4 & 1u) != 0u) {
                const float3 _e206 = world_meet(_e152, ring);
                p_44 = _e206;
            }
            float3 _e207 = p_44;
            const float4 _e209 = world_clip(_e207.xy);
            return _e209;
        }
    }
    bool _e210 = good;
    if (_e210) {
        uint _e211 = quad_2;
        const float3 _e212 = world_meet(_e100, _e211);
        const float4 _e214 = world_clip(_e212.xy);
        return _e214;
    }
    uint2 loop_bound_34 = uint2(4294967295u, 4294967295u);
    bool loop_init_29 = true;
    while(true) {
        if (all(loop_bound_34 == uint2(0u, 0u))) { break; }
        loop_bound_34 -= uint2(loop_bound_34.y == 0u, 1u);
        if (!loop_init_29) {
            uint _e246 = i_44;
            i_44 = (_e246 + 1u);
        }
        loop_init_29 = false;
        uint _e223 = i_44;
        if (_e223 < 4u) {
        } else {
            break;
        }
        {
            j_6 = 0u;
            uint2 loop_bound_35 = uint2(4294967295u, 4294967295u);
            bool loop_init_30 = true;
            while(true) {
                if (all(loop_bound_35 == uint2(0u, 0u))) { break; }
                loop_bound_35 -= uint2(loop_bound_35.y == 0u, 1u);
                if (!loop_init_30) {
                    uint _e243 = j_6;
                    j_6 = (_e243 + 1u);
                }
                loop_init_30 = false;
                uint _e228 = j_6;
                uint _e229 = steps_1;
                if (_e228 < _e229) {
                } else {
                    break;
                }
                {
                    uint _e231 = i_44;
                    uint _e232 = j_6;
                    uint _e234 = steps_1;
                    const float2 _e237 = world_side_pixel(o_5, b_36, _e231, (float(_e232) / float(_e234)));
                    float2 _e238 = lo_10;
                    lo_10 = min(_e238, _e237);
                    float2 _e240 = hi_10;
                    hi_10 = max(_e240, _e237);
                }
            }
        }
    }
    float _e248 = slack;
    float reach_8 = (2.0 + _e248);
    float2 _e251 = lo_10;
    float2 _e254 = hi_10;
    uint _e258 = quad_2;
    const float2 _e259 = world_box_corner(float4((_e251 - (reach_8).xx), (_e254 + (reach_8).xx)), _e258);
    const float4 _e260 = world_clip(_e259);
    return _e260;
}

Varyings ruin_world_vertex(uint vi_5, Instance inst_2)
{
    Varyings v_53 = (Varyings)0;
    float4 b_37 = (float4)0;
    bool local_252 = (bool)0;
    bool local_253 = (bool)0;
    bool local_254 = (bool)0;
    bool local_255 = (bool)0;
    bool local_256 = (bool)0;

    world_pixel = false;
    const Varyings _e5 = ruin_vertex(0u, inst_2);
    v_53 = _e5;
    uint kind_11 = v_53.head.y;
    float4 _e11 = v_53.rect;
    float4 _e14 = v_53.rect;
    float4 _e17 = v_53.rect;
    b_37 = float4(_e11.xy, (_e14.xy + _e17.zw));
    if (kind_11 == SHADOW) {
        uint _e26 = v_53.tail.x;
        float pad_1 = ((3.0 * asfloat(_e26)) + 1.0);
        float4 _e32 = b_37;
        b_37 = (_e32 + float4(-(pad_1), -(pad_1), pad_1, pad_1));
    } else {
        if (!((kind_11 == LINEAR))) {
            local_252 = (kind_11 == RADIAL);
        } else {
            local_252 = true;
        }
        bool _e45 = local_252;
        if (_e45) {
            Varyings _e46 = v_53;
            float4 _e47 = b_37;
            const float4 _e48 = gradient_reach(_e46, kind_11, _e47);
            b_37 = _e48;
        } else {
            if (kind_11 == GLYPH) {
                float4 _e51 = b_37;
                b_37 = (_e51 + float4(-0.5, -0.5, 0.5, 0.5));
            }
        }
    }
    float4 _e60 = b_37;
    const float4 _e61 = world_page_bounds(inst_2.head.z, _e60);
    v_53.head.z = inst_2.head.y;
    if (kind_11 != HOST) {
        const bool _e72 = clips_hold(inst_2.head.y, _e61);
        local_253 = _e72;
    } else {
        local_253 = false;
    }
    bool _e74 = local_253;
    if (_e74) {
        v_53.head.z = 0u;
    }
    uint _e80 = v_53.head.w;
    if (_e80 == 0u) {
        v_53.head.w = WORLD_PAGE;
    }
    if (kind_11 == FILL) {
        uint _e91 = v_53.head.x;
        const float4 _e92 = premul(_e91);
        const float4 _e93 = ink(_e92);
        float _e95 = v_53.alpha;
        v_53.aux0_ = (_e93 * _e95);
    }
    uint _e99 = v_53.head.w;
    const WorldBox _e100 = world_box(_e99);
    float _e102 = v_53.alpha;
    if (!((_e102 <= 0.0))) {
        local_254 = (_e100.f.t.z <= 0.0);
    } else {
        local_254 = true;
    }
    bool _e114 = local_254;
    if (!(_e114)) {
        float _e119 = b_37.z;
        float _e121 = b_37.x;
        local_255 = (_e119 <= _e121);
    } else {
        local_255 = true;
    }
    bool _e124 = local_255;
    if (!(_e124)) {
        float _e129 = b_37.w;
        float _e131 = b_37.y;
        local_256 = (_e129 <= _e131);
    } else {
        local_256 = true;
    }
    bool _e134 = local_256;
    if (_e134) {
        v_53.position = float4(0.0, 0.0, 0.0, 1.0);
        Varyings _e141 = v_53;
        const Varyings varyings_2 = _e141;
        return varyings_2;
    }
    Varyings _e143 = v_53;
    float4 _e144 = b_37;
    const float4 _e145 = world_corner(vi_5, _e143, _e100, _e144);
    v_53.position = _e145;
    const bool _e146 = world_leaves(_e61);
    if (_e146) {
        float _e149 = v_53.position.z;
        v_53.position.z = (_e149 * 0.5);
    }
    Varyings _e152 = v_53;
    const Varyings varyings_3 = _e152;
    return varyings_3;
}

Varyings world_start(Varyings v_54)
{
    Varyings o_6 = (Varyings)0;

    o_6 = v_54;
    const World _e4 = ruin_world();
    float2 at_17 = floor((v_54.position.xy - _e4.view.xy));
    pixel_center = (at_17 + (0.5).xx);
    const Globals _e17 = ruin_globals();
    o_6.position = float4(((at_17 + (0.5).xx) - _e17.origin), v_54.position.zw);
    world_pixel = true;
    world_xform_at = v_54.head.w;
    const Xform _e31 = world_xform(v_54.head.w);
    world_xform_now = _e31;
    WorldSight _e34 = world_sight_now;
    world_item = _e34;
    float _e37 = world_xform_depth;
    world_item_depth = _e37;
    Varyings _e38 = o_6;
    const Varyings varyings_4 = _e38;
    return varyings_4;
}

float world_seen(float2 pixel_1, float depth)
{
    const World _e2 = ruin_world();
    float2 q_27 = (((pixel_1 * _e2.depth_map.xy) + _e2.depth_map.zw) - (0.5).xx);
    float2 i_57 = floor(q_27);
    float2 f_26 = (q_27 - i_57);
    const float4 _e15 = ruin_world_depths(naga_f2i32(i_57));
    float4 shows = clamp(((_e15 - (depth).xxxx) / (_e2.glow.w).xxxx), (0.0).xxxx, (1.0).xxxx);
    return lerp(lerp(shows.x, shows.y, f_26.x), lerp(shows.z, shows.w, f_26.x), f_26.y);
}

float4 world_slide(WorldSight s_15, float far)
{
    float2 _e3 = pixel_center;
    float3 at_18 = float3(_e3, 1.0);
    float2 across_7 = (float2(dot(s_15.x, at_18), dot(s_15.y, at_18)) / (dot(s_15.z, at_18)).xx);
    return (float4((float2(s_15.x.x, s_15.y.x) - (across_7 * s_15.z.x)), (float2(s_15.x.y, s_15.y.y) - (across_7 * s_15.z.y))) * far);
}

float world_page_holds()
{
    float2 _e1 = pixel_center;
    float3 at_19 = float3(_e1, 1.0);
    float3 _e6 = world_item.eye;
    float3 _e10 = world_item.x;
    float3 _e14 = world_item.y;
    float _e18 = world_item_depth;
    float2 q_28 = (_e6.xy + (float2(dot(_e10, at_19), dot(_e14, at_19)) * _e18));
    WorldSight _e22 = world_item;
    float _e24 = world_item_depth;
    const float4 _e25 = world_slide(_e22, _e24);
    float2 wide_1 = max(float2(length(_e25.xz), length(_e25.yw)), (1e-6).xx);
    const World _e34 = ruin_world();
    float2 inside_2 = clamp(((min(q_28, (_e34.page.xy - q_28)) / wide_1) + (0.5).xx), (0.0).xx, (1.0).xx);
    return (inside_2.x * inside_2.y);
}

float4 world_light(Varyings v_55, float4 c_33)
{
    float least = 0.0;
    bool local_257 = (bool)0;
    float shown = (float)0;
    float light = (float)0;

    if (c_33.w <= 0.0) {
        return (0.0).xxxx;
    }
    const World _e7 = ruin_world();
    if (!((v_55.head.y == GLYPH))) {
        local_257 = (v_55.head.y == FIELD);
    } else {
        local_257 = true;
    }
    bool _e22 = local_257;
    if (_e22) {
        least = _e7.glow.z;
    }
    float _e29 = world_item.shown;
    float _e31 = least;
    float2 _e33 = pixel_center;
    float _e35 = world_item_depth;
    const float _e36 = world_seen(_e33, _e35);
    shown = ((_e7.glow.y * _e29) * lerp(_e31, 1.0, _e36));
    if (v_55.position.z < 0.375) {
        float _e45 = shown;
        const float _e46 = world_page_holds();
        shown = (_e45 * _e46);
    }
    light = (_e7.glow.x * _e7.wear.y);
    if (_e7.wear.x > 0.0) {
        float2 _e59 = pixel_center;
        float3 at_20 = float3(_e59, 1.0);
        float far_2 = world_item_depth;
        float3 _e66 = world_item.y;
        float down_4 = dot(_e66, at_20);
        float _e71 = world_item.eye.y;
        float y_7 = (_e71 + (down_4 * far_2));
        WorldSight _e75 = world_item;
        const float4 _e76 = world_slide(_e75, far_2);
        float step_5 = (length(_e76.yw) * _e7.ray_y.w);
        float _e82 = light;
        light = (_e82 * (1.0 - ((_e7.wear.x * clamp((1.6 - step_5), 0.0, 1.0)) * (0.5 + (0.5 * cos((((y_7 * _e7.ray_y.w) * TAU) / 3.0)))))));
        float band_2 = ((frac((((y_7 / _e7.page.y) * 0.6) - (_e7.wear.z * 0.11))) - 0.5) * 9.0);
        float _e122 = light;
        light = (_e122 * (1.0 + ((0.5 * _e7.wear.x) * exp((-(band_2) * band_2)))));
    }
    float _e135 = light;
    float3 lit_ = (c_33.xyz * _e135);
    float bright = max(((max(lit_.x, max(lit_.y, lit_.z)) / max(c_33.w, 0.0001)) - 1.0), 0.0);
    float _e160 = shown;
    return (float4((lit_ / ((1.0 + (bright * (1.0 - c_33.w)))).xxx), c_33.w) * _e160);
}

float4 world_mask_texel(float2 i_45, float2 size_8, float2 corner_5)
{
    bool local_258 = (bool)0;
    bool local_259 = (bool)0;
    bool local_260 = (bool)0;

    if (!((i_45.x < 0.0))) {
        local_258 = (i_45.y < 0.0);
    } else {
        local_258 = true;
    }
    bool _e13 = local_258;
    if (!(_e13)) {
        local_259 = (i_45.x >= size_8.x);
    } else {
        local_259 = true;
    }
    bool _e21 = local_259;
    if (!(_e21)) {
        local_260 = (i_45.y >= size_8.y);
    } else {
        local_260 = true;
    }
    bool _e29 = local_260;
    if (_e29) {
        return (0.0).xxxx;
    }
    const float4 _e34 = ruin_mask_layer(naga_f2i32((i_45 + corner_5)));
    return _e34;
}

float4 world_layer(float2 q_8, float2 size_9, float2 corner_6, uint source_7, bool mask_1)
{
    float2 i_58 = floor((q_8 - (0.5).xx));
    float2 f_27 = ((q_8 - (0.5).xx) - i_58);
    float2 right_5 = float2(1.0, 0.0);
    float2 down_5 = float2(0.0, 1.0);
    if (mask_1) {
        const float4 _e19 = world_mask_texel(i_58, size_9, corner_6);
        const float4 _e21 = world_mask_texel((i_58 + right_5), size_9, corner_6);
        const float4 _e25 = world_mask_texel((i_58 + down_5), size_9, corner_6);
        const float4 _e29 = world_mask_texel((i_58 + (1.0).xx), size_9, corner_6);
        return lerp(lerp(_e19, _e21, f_27.x), lerp(_e25, _e29, f_27.x), f_27.y);
    }
    const float4 _e34 = layer_texel(i_58, size_9, corner_6, source_7);
    const float4 _e36 = layer_texel((i_58 + right_5), size_9, corner_6, source_7);
    const float4 _e40 = layer_texel((i_58 + down_5), size_9, corner_6, source_7);
    const float4 _e44 = layer_texel((i_58 + (1.0).xx), size_9, corner_6, source_7);
    return lerp(lerp(_e34, _e36, f_27.x), lerp(_e40, _e44, f_27.x), f_27.y);
}

float4 world_shade_layer(Varyings v_56)
{
    float cov_5 = (float)0;
    float4 src_5 = (0.0).xxxx;
    float m_7 = (float)0;

    const Xform _e3 = ruin_xform(v_56.head.w);
    float2 _e5 = pixel_center;
    const PixelFrame _e6 = frame(_e3, _e5);
    if (_e6.w <= 0.0) {
        return (0.0).xxxx;
    }
    float2 q_29 = _e6.l;
    float2 _e14 = pixel_center;
    float2 p_55 = (_e14 - (0.5).xx);
    cov_5 = asfloat(v_56.tail.x);
    if (v_56.head.y == HOST) {
        const float _e33 = coverage_x(v_56.rect, v_56.radii, v_56.head.w, p_55);
        cov_5 = _e33;
        const float4 _e50 = world_layer((q_29 - v_56.aux0_.xy), ((v_56.rect.xy + v_56.rect.zw) - v_56.aux0_.xy), (0.0).xx, v_56.tail.z, false);
        src_5 = _e50;
    } else {
        if (v_56.head.y == LAYER) {
            if ((v_56.tail.w & LAYER_PROJECT) != 0u) {
                const float4 _e67 = projected_layer(q_29, v_56.radii.xy, v_56.tail.y, v_56.tail.z);
                src_5 = _e67;
            } else {
                if ((v_56.tail.w & LAYER_GROW) != 0u) {
                    const float4 _e77 = grown_layer(v_56, (q_29 - (0.5).xx));
                    src_5 = _e77;
                } else {
                    const float4 _e88 = world_layer((q_29 - v_56.rect.xy), v_56.rect.zw, v_56.radii.xy, v_56.tail.z, false);
                    src_5 = _e88;
                }
            }
            if ((v_56.tail.w & LAYER_TINT) != 0u) {
                const float4 _e97 = premul(v_56.head.x);
                float _e99 = src_5.w;
                src_5 = (_e97 * _e99);
            } else {
                if ((v_56.tail.w & LAYER_MATRIX) != 0u) {
                    const Cold _e109 = ruin_cold(v_56.tail.y);
                    float4 _e110 = src_5;
                    const float4 _e111 = color_matrix(_e109, _e110);
                    src_5 = _e111;
                }
            }
            if ((v_56.tail.w & LAYER_TRITONE) != 0u) {
                const Cold _e130 = ruin_cold((v_56.tail.y + (((v_56.tail.w & LAYER_MATRIX) != 0u) ? 1u : 0u)));
                float4 _e131 = src_5;
                const float4 _e132 = tritone(_e130, _e131);
                src_5 = _e132;
            }
        } else {
            const float4 _e143 = world_layer((q_29 - v_56.rect.xy), v_56.rect.zw, v_56.radii.xy, v_56.tail.z, false);
            src_5 = _e143;
            if ((v_56.tail.w & MASKED_BLEND) != 0u) {
                const float4 _e159 = world_layer((q_29 - v_56.rect.xy), v_56.rect.zw, v_56.radii.zw, 0u, true);
                float4 _e164 = src_5;
                const float4 _e165 = blend_mixed((v_56.tail.w >> MASKED_BLEND_SHIFT), _e159, _e164);
                src_5 = _e165;
            } else {
                const float4 _e175 = world_layer((q_29 - v_56.aux0_.xy), v_56.aux0_.zw, v_56.radii.zw, 0u, true);
                m_7 = _e175.w;
                if ((v_56.tail.w & 1u) != 0u) {
                    m_7 = (((0.2125 * _e175.x) + (0.7154 * _e175.y)) + (0.0721 * _e175.z));
                }
                float _e195 = m_7;
                m_7 = clamp(_e195, 0.0, 1.0);
                if ((v_56.tail.w & 2u) != 0u) {
                    float _e205 = m_7;
                    m_7 = (1.0 - _e205);
                }
                float _e208 = cov_5;
                float _e209 = m_7;
                cov_5 = (_e208 * _e209);
            }
        }
    }
    float4 _e211 = src_5;
    const float4 _e212 = ink(_e211);
    float _e213 = cov_5;
    return (_e212 * (max(_e213, 0.0) * v_56.alpha));
}

float3 ruin_world_backdrop_pixel(uint x_28, float2 q_9)
{
    const WorldBox _e2 = world_box(x_28);
    const float4 _e3 = world_box_place(_e2, q_9);
    const World _e5 = ruin_world();
    if (_e3.w <= _e5.ray_x.w) {
        return (0.0).xxx;
    }
    const float2 _e11 = world_view_pixel(_e3);
    return float3(_e11, _e3.w);
}

float4 ruin_world_backdrop_color(float3 light_1)
{
    const World _e1 = ruin_world();
    const float4 _e18 = encoded(float4(clamp((light_1 / (max((_e1.glow.x * _e1.wear.y), 0.0001)).xxx), (0.0).xxx, (1.0).xxx), 1.0));
    return _e18;
}

float4 ruin_world_mark_vertex(uint vi_6)
{
    float2 lo_11 = (1000000000.0).xx;
    float2 hi_11 = (-1000000000.0).xx;
    float near_3 = 1000000000.0;
    uint i_46 = 0u;
    bool local_261 = (bool)0;

    const World _e1 = ruin_world();
    float reach_9 = (_e1.mark.z + (2.0 / _e1.ray_y.w));
    uint2 loop_bound_36 = uint2(4294967295u, 4294967295u);
    bool loop_init_31 = true;
    while(true) {
        if (all(loop_bound_36 == uint2(0u, 0u))) { break; }
        loop_bound_36 -= uint2(loop_bound_36.y == 0u, 1u);
        if (!loop_init_31) {
            uint _e41 = i_46;
            i_46 = (_e41 + 1u);
        }
        loop_init_31 = false;
        uint _e19 = i_46;
        if (_e19 < 4u) {
        } else {
            break;
        }
        {
            uint _e27 = i_46;
            const float2 _e28 = world_box_corner(float4(-(reach_9), -(reach_9), reach_9, reach_9), _e27);
            const float4 _e31 = world_place((_e1.mark.xy + _e28), 0.0);
            const float2 _e32 = world_view_pixel(_e31);
            float2 _e33 = lo_11;
            lo_11 = min(_e33, _e32);
            float2 _e35 = hi_11;
            hi_11 = max(_e35, _e32);
            float _e37 = near_3;
            near_3 = min(_e37, _e31.w);
        }
    }
    if (!((_e1.mark.z <= 0.0))) {
        float _e50 = near_3;
        local_261 = (_e50 <= _e1.ray_x.w);
    } else {
        local_261 = true;
    }
    bool _e55 = local_261;
    if (_e55) {
        return float4(0.0, 0.0, 0.0, 1.0);
    }
    float2 _e61 = lo_11;
    float2 _e65 = hi_11;
    const float2 _e75 = world_box_corner(float4((_e61 - (1.0).xx), (_e65 + (1.0).xx)), ((vi_6 >= 2u) ? (5u - vi_6) : vi_6));
    const float4 _e76 = world_clip(_e75);
    return _e76;
}

float4 ruin_world_mark_fragment(float4 position_1)
{
    Varyings v_57 = (Varyings)0;

    const World _e1 = ruin_world();
    v_57.position = position_1;
    v_57.head = uint4(0u, 0u, 0u, 4294967295u);
    Varyings _e10 = v_57;
    const Varyings _e11 = world_start(_e10);
    float2 _e13 = pixel_center;
    float3 at_21 = float3(_e13, 1.0);
    float3 _e18 = world_item.eye;
    float3 _e22 = world_item.x;
    float3 _e26 = world_item.y;
    float _e30 = world_item_depth;
    float2 q_30 = (_e18.xy + (float2(dot(_e22, at_21), dot(_e26, at_21)) * _e30));
    WorldSight _e34 = world_item;
    float _e36 = world_item_depth;
    const float4 _e37 = world_slide(_e34, _e36);
    float px = (1.0 / _e1.ray_y.w);
    float soft = max(max(length(_e37.xy), length(_e37.zw)), 1e-6);
    float d_34 = length((q_30 - _e1.mark.xy));
    float ring_1 = clamp((((px - abs((d_34 - _e1.mark.z))) / soft) + 0.5), 0.0, 1.0);
    float dot_in = clamp(((((2.5 * px) - d_34) / soft) + 0.5), 0.0, 1.0);
    const float4 _e76 = world_light(_e11, (_e1.mark_color * max(ring_1, dot_in)));
    return _e76;
}

float4 world_clipped(Varyings o_7, float4 color_2, bool paths_3)
{
    float2 _e6 = pixel_center;
    const float _e10 = clip_coverage(o_7.head.z, (_e6 - (0.5).xx), paths_3);
    const float4 _e12 = world_light(o_7, (color_2 * _e10));
    return _e12;
}

float4 ruin_world_fragment(Varyings v_58)
{
    float4 color_3 = (0.0).xxxx;
    bool local_262 = (bool)0;
    bool local_263 = (bool)0;

    const Varyings _e1 = world_start(v_58);
    if (!((_e1.head.y == LAYER))) {
        local_262 = (_e1.head.y == MASKED);
    } else {
        local_262 = true;
    }
    bool _e17 = local_262;
    if (!(_e17)) {
        local_263 = (_e1.head.y == HOST);
    } else {
        local_263 = true;
    }
    bool _e26 = local_263;
    if (_e26) {
        const float4 _e27 = world_shade_layer(_e1);
        color_3 = _e27;
    } else {
        if (_e1.head.y == PATH) {
            const float4 _e33 = path_shade(_e1, NO_CLIPS);
            color_3 = _e33;
        } else {
            const float4 _e36 = shade(_e1, NO_CLIPS, WHOLE);
            color_3 = (_e36 * _e1.alpha);
        }
    }
    float4 _e39 = color_3;
    const float4 _e41 = world_clipped(_e1, _e39, true);
    return _e41;
}

float world_box_coverage(float4 rect_12, float4 radii_9, PixelFrame fr)
{
    const float3 _e4 = edge(rect_12, radii_9, fr.l);
    const float _e25 = affine_edge_coverage(_e4.x, float2(((fr.j.x * _e4.y) + (fr.j.y * _e4.z)), ((fr.j.z * _e4.y) + (fr.j.w * _e4.z))));
    return _e25;
}

float4 ruin_world_plain_fragment(Varyings v_59)
{
    float cov_6 = 0.0;
    float4 rect_13 = (float4)0;
    float side_2 = 1.0;

    const Varyings _e1 = world_start(v_59);
    Xform _e3 = world_xform_now;
    float2 _e5 = pixel_center;
    const PixelFrame _e6 = frame(_e3, _e5);
    if (_e6.w <= 0.0) {
        return (0.0).xxxx;
    }
    if (_e1.head.y == FIELD) {
        float det_5 = abs(((_e6.j.x * _e6.j.w) - (_e6.j.y * _e6.j.z)));
        const float _e38 = field_coverage(_e1, _e6.l, ((det_5 > 0.0) ? (1.0 / sqrt(det_5)) : 0.0));
        cov_6 = _e38;
    } else {
        rect_13 = _e1.rect;
        uint joins_1 = (naga_div(_e1.aux1_.x, FILL_JOIN_TOP) & 15u);
        if (_e1.head.y == FILL) {
            if (joins_1 != 0u) {
                float4 _e55 = rect_13;
                const float _e57 = joined_side(_e55, joins_1, _e6.l);
                side_2 = _e57;
                float4 _e58 = rect_13;
                const float4 _e59 = joined_rect(_e58, joins_1);
                rect_13 = _e59;
            }
        }
        float _e60 = side_2;
        float4 _e61 = rect_13;
        const float _e63 = world_box_coverage(_e61, _e1.radii, _e6);
        cov_6 = (_e60 * _e63);
        if (_e1.head.y == BORDER) {
            float4 w_17 = _e1.aux0_;
            float4 _e70 = rect_13;
            float4 _e74 = rect_13;
            float4 inner_3 = float4((_e70.xy + w_17.wx), max(((_e74.zw - w_17.yz) - w_17.wx), (0.0).xx));
            float _e84 = cov_6;
            const float4 _e86 = inset_radii(_e1.radii, w_17);
            const float _e87 = world_box_coverage(inner_3, _e86, _e6);
            cov_6 = (_e84 - _e87);
        }
    }
    if (_e1.head.y == FILL) {
        float _e94 = cov_6;
        const float4 _e98 = world_light(_e1, (_e1.aux0_ * max(_e94, 0.0)));
        return _e98;
    }
    const float4 _e101 = premul(_e1.head.x);
    const float4 _e102 = ink(_e101);
    float _e103 = cov_6;
    const float4 _e109 = world_light(_e1, (_e102 * (max(_e103, 0.0) * _e1.alpha)));
    return _e109;
}

float4 ruin_world_plain_gradients_fragment(Varyings v_60)
{
    float4 rect_14 = (float4)0;
    float side_3 = 1.0;

    const Varyings _e1 = world_start(v_60);
    Xform _e3 = world_xform_now;
    float2 _e5 = pixel_center;
    const PixelFrame _e6 = frame(_e3, _e5);
    if (_e6.w <= 0.0) {
        return (0.0).xxxx;
    }
    const float _e25 = gradient_t(_e1, _e1.head.y, _e6.l);
    const float4 _e26 = ramp(_e1.tail.y, _e1.tail.w, ((_e1.aux1_.x & GRADIENT_RAMP) != 0u), _e25);
    if (_e26.w <= 0.0) {
        return (0.0).xxxx;
    }
    uint joins_2 = (naga_div(_e1.aux1_.x, FILL_JOIN_TOP) & 15u);
    rect_14 = _e1.rect;
    if (joins_2 != 0u) {
        float4 _e44 = rect_14;
        const float _e46 = joined_side(_e44, joins_2, _e6.l);
        side_3 = _e46;
        float4 _e47 = rect_14;
        const float4 _e48 = joined_rect(_e47, joins_2);
        rect_14 = _e48;
    }
    float _e49 = side_3;
    float4 _e50 = rect_14;
    const float _e52 = world_box_coverage(_e50, _e1.radii, _e6);
    float cov_7 = (_e49 * _e52);
    const float4 _e54 = ink(_e26);
    const float4 _e60 = world_light(_e1, (_e54 * (max(cov_7, 0.0) * _e1.alpha)));
    return _e60;
}

float4 ruin_world_boxes_fragment(Varyings v_61)
{
    const Varyings _e1 = world_start(v_61);
    const float4 _e4 = shade(_e1, NO_CLIPS, BOXES);
    const float4 _e8 = world_clipped(_e1, (_e4 * _e1.alpha), false);
    return _e8;
}

float4 ruin_world_gradients_fragment(Varyings v_62)
{
    const Varyings _e1 = world_start(v_62);
    const float4 _e4 = shade(_e1, NO_CLIPS, GRADIENTS);
    const float4 _e8 = world_clipped(_e1, (_e4 * _e1.alpha), false);
    return _e8;
}

float4 ruin_world_pictures_fragment(Varyings v_63)
{
    float4 color_4 = (0.0).xxxx;
    bool local_264 = (bool)0;

    const Varyings _e1 = world_start(v_63);
    if (!((_e1.head.y == LAYER))) {
        local_264 = (_e1.head.y == MASKED);
    } else {
        local_264 = true;
    }
    bool _e17 = local_264;
    if (_e17) {
        const float4 _e18 = world_shade_layer(_e1);
        color_4 = _e18;
    } else {
        const float4 _e21 = shade(_e1, NO_CLIPS, PICTURES);
        color_4 = (_e21 * _e1.alpha);
    }
    float4 _e24 = color_4;
    const float4 _e26 = world_clipped(_e1, _e24, true);
    return _e26;
}

float4 ruin_world_path_fragment(Varyings v_64)
{
    const Varyings _e1 = world_start(v_64);
    const float4 _e3 = path_shade(_e1, NO_CLIPS);
    const float4 _e5 = world_clipped(_e1, _e3, true);
    return _e5;
}

Backdrop ConstructBackdrop(float4 arg0, uint arg1) {
    Backdrop ret = (Backdrop)0;
    ret.position = arg0;
    ret.through = arg1;
    return ret;
}

#endif // RUIN_WORLD_HLSL
