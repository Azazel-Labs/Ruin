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
static const float WORLD_DOME = 2.0;
static const float WORLD_ABOUT_X = 1.0;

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
    float2 d_12 = _e21.t.xy;
    float2 t_22 = float2((((_e29.m.x * d_12.x) + (_e29.m.z * d_12.y)) + _e29.t.x), (((_e29.m.y * d_12.x) + (_e29.m.w * d_12.y)) + _e29.t.y));
    const Xform xform_13 = ConstructXform(_e29.m, float4(t_22, _e29.t.zw), _e29.im, float4((_e29.it.xy - d_12), 0.0, 0.0));
    return xform_13;
}

float4 world_dome_point(float3 h_2, float z)
{
    float wider = (float)0;
    float less = (float)0;

    const World _e2 = ruin_world();
    float r_17 = _e2.eye.w;
    float2 m_12 = (h_2.xy / ((r_17 - z)).xx);
    float up = ((r_17 - h_2.z) / (r_17 - z));
    float square = dot(m_12, m_12);
    wider = (1.0 + (square * (0.16666667 + (square * 0.075))));
    less = (-0.6666667 - (0.2 * square));
    if (max((square - 0.01), -(up)) > 0.0) {
        float sine = max(sqrt(square), 0.0001);
        wider = (atan2(sine, up) / sine);
        float _e38 = wider;
        less = ((up - _e38) / max(square, 1e-8));
    }
    float _e43 = wider;
    float _e46 = wider;
    float _e47 = less;
    return float4((m_12 * (_e43 * r_17)), _e46, _e47);
}

WorldSight world_dome_sight(float3 d_1, float z_1)
{
    WorldSight s_3 = (WorldSight)0;
    float3 h_3 = (float3)0;
    float4 dome = (float4)0;

    const World _e3 = ruin_world();
    float3 e_13 = _e3.eye.xyz;
    float r_18 = _e3.eye.w;
    float2 middle = (_e3.page.xy * 0.5);
    float3 c_38 = float3(e_13.xy, (e_13.z - r_18));
    float a_23 = dot(d_1, d_1);
    float b_42 = dot(c_38, d_1);
    float under = ((b_42 * b_42) - (a_23 * (dot(c_38, c_38) - ((r_18 - z_1) * (r_18 - z_1)))));
    if (under < 0.0) {
        WorldSight _e28 = s_3;
        const WorldSight worldsight = _e28;
        return worldsight;
    }
    float root = (float(sign(r_18)) * sqrt(under));
    h_3 = (e_13 + (d_1 * ((root - b_42) / a_23)));
    float3 _e37 = h_3;
    const float4 _e38 = world_dome_point(_e37, z_1);
    dome = _e38;
    float _e43 = dome.x;
    float _e48 = dome.y;
    if ((_e3.wear.w * max(max((abs(_e43) - middle.x), (abs(_e48) - middle.y)), (b_42 - root))) > 0.0) {
        float3 back_1 = (e_13 + (d_1 * ((-(root) - b_42) / a_23)));
        const float4 _e63 = world_dome_point(back_1, z_1);
        if (max(max((abs(_e63.x) - middle.x), (abs(_e63.y) - middle.y)), (b_42 + root)) < 0.0) {
            h_3 = back_1;
            dome = _e63;
        }
    }
    float3 _e77 = h_3;
    float2 m_13 = (_e77.xy / ((r_18 - z_1)).xx);
    float _e83 = h_3.z;
    float up_1 = ((r_18 - _e83) / (r_18 - z_1));
    float3 n_13 = float3(-(m_13), up_1);
    float _e90 = dome.w;
    float2 less_1 = (m_13 * _e90);
    float _e93 = dome.z;
    float3 t_23 = (float3((_e93 + (m_13.x * less_1.x)), (m_13.x * less_1.y), m_13.x) * (r_18 / (r_18 - z_1)));
    float _e110 = dome.z;
    float3 u_5 = (float3((m_13.y * less_1.x), (_e110 + (m_13.y * less_1.y)), m_13.y) * (r_18 / (r_18 - z_1)));
    float3 ray_x = _e3.ray_x.xyz;
    float3 ray_y = _e3.ray_y.xyz;
    float3 ray = _e3.ray.xyz;
    float4 _e127 = dome;
    float3 _e130 = h_3;
    float3 _e133 = h_3;
    float3 _e138 = h_3;
    s_3.eye = float3(((middle + _e127.xy) + float2(dot((e_13 - _e130), t_23), dot((e_13 - _e133), u_5))), (z_1 + dot((e_13 - _e138), n_13)));
    s_3.x = float3(dot(t_23, ray_x), dot(t_23, ray_y), dot(t_23, ray));
    s_3.y = float3(dot(u_5, ray_x), dot(u_5, ray_y), dot(u_5, ray));
    s_3.z = float3(dot(n_13, ray_x), dot(n_13, ray_y), dot(n_13, ray));
    s_3.shown = ((dot(n_13, d_1) <= 0.0) ? 1.0 : _e3.wear.w);
    WorldSight _e166 = s_3;
    const WorldSight worldsight_1 = _e166;
    return worldsight_1;
}

WorldSight world_sight_at(float2 pixel, float z_2)
{
    WorldSight s_4 = (WorldSight)0;
    float3 h_4 = (float3)0;
    float2 round_ = (float2)0;
    float angle = (float)0;

    const World _e3 = ruin_world();
    float3 e_14 = _e3.eye.xyz;
    float3 ray_x_1 = _e3.ray_x.xyz;
    float3 ray_y_1 = _e3.ray_y.xyz;
    float3 ray_1 = _e3.ray.xyz;
    float2 middle_1 = (_e3.page.xy * 0.5);
    float r_19 = _e3.eye.w;
    s_4.y = float3(ray_x_1.y, ray_y_1.y, ray_1.y);
    if (r_19 == 0.0) {
        s_4.eye = float3((e_14.xy + middle_1), e_14.z);
        s_4.x = float3(ray_x_1.x, ray_y_1.x, ray_1.x);
        s_4.z = float3(ray_x_1.z, ray_y_1.z, ray_1.z);
        s_4.shown = ((e_14.z >= 0.0) ? 1.0 : _e3.wear.w);
        WorldSight _e48 = s_4;
        const WorldSight worldsight_2 = _e48;
        return worldsight_2;
    }
    float3 d_13 = ((ray_1 + (ray_x_1 * pixel.x)) + (ray_y_1 * pixel.y));
    if (_e3.mark.w == WORLD_DOME) {
        const WorldSight _e59 = world_dome_sight(d_13, z_2);
        const WorldSight worldsight_3 = _e59;
        return worldsight_3;
    }
    bool about_x = (_e3.mark.w == WORLD_ABOUT_X);
    float2 half_3 = (about_x ? middle_1.yx : middle_1);
    float2 c_39 = float2(e_14.x, (e_14.z - r_19));
    float a_24 = dot(d_13.xz, d_13.xz);
    float b_43 = dot(c_39, d_13.xz);
    float under_1 = ((b_43 * b_43) - (a_24 * (dot(c_39, c_39) - ((r_19 - z_2) * (r_19 - z_2)))));
    if (under_1 < 0.0) {
        WorldSight _e85 = s_4;
        const WorldSight worldsight_4 = _e85;
        return worldsight_4;
    }
    float root_1 = (float(sign(r_19)) * sqrt(under_1));
    h_4 = (e_14 + (d_13 * ((root_1 - b_43) / a_24)));
    float _e95 = h_4.x;
    float _e97 = h_4.z;
    round_ = (float2(_e95, (r_19 - _e97)) / ((r_19 - z_2)).xx);
    float _e105 = round_.x;
    float _e107 = round_.y;
    angle = atan2(_e105, _e107);
    float half_turn = abs((half_3.x / r_19));
    float _e115 = angle;
    if ((_e3.wear.w * max((abs(_e115) - half_turn), (b_43 - root_1))) > 0.0) {
        float3 back_2 = (e_14 + (d_13 * ((-(root_1) - b_43) / a_24)));
        float2 there = (float2(back_2.x, (r_19 - back_2.z)) / ((r_19 - z_2)).xx);
        float around = atan2(there.x, there.y);
        if (max((abs(around) - half_turn), (b_43 + root_1)) < 0.0) {
            h_4 = back_2;
            round_ = there;
            angle = around;
        }
    }
    float _e145 = round_.x;
    float _e148 = round_.y;
    float3 n_14 = float3(-(_e145), 0.0, _e148);
    float _e152 = round_.y;
    float _e154 = round_.x;
    float3 t_24 = (float3(_e152, 0.0, _e154) * (r_19 / (r_19 - z_2)));
    float _e162 = angle;
    float3 _e165 = h_4;
    float3 _e172 = h_4;
    s_4.eye = float3(((half_3.x + (r_19 * _e162)) + dot((e_14 - _e165), t_24)), (e_14.y + half_3.y), (z_2 + dot((e_14 - _e172), n_14)));
    s_4.x = float3(dot(t_24, ray_x_1), dot(t_24, ray_y_1), dot(t_24, ray_1));
    if (about_x) {
        float3 _e184 = s_4.eye;
        s_4.eye = _e184.yxz;
        float3 along_3 = s_4.x;
        float3 _e190 = s_4.y;
        s_4.x = _e190;
        s_4.y = along_3;
    }
    s_4.z = float3(dot(n_14, ray_x_1), dot(n_14, ray_y_1), dot(n_14, ray_1));
    s_4.shown = ((dot(n_14, d_13) <= 0.0) ? 1.0 : _e3.wear.w);
    WorldSight _e205 = s_4;
    const WorldSight worldsight_5 = _e205;
    return worldsight_5;
}

WorldSight world_sight(float z_3)
{
    float _e2 = world_sight_z;
    if (z_3 != _e2) {
        world_sight_z = z_3;
        float2 _e7 = pixel_center;
        const WorldSight _e8 = world_sight_at(_e7, z_3);
        world_sight_now = _e8;
    }
    WorldSight _e10 = world_sight_now;
    const WorldSight worldsight_6 = _e10;
    return worldsight_6;
}

float3 world_lifted(Xform f_5, float2 p_2)
{
    float w_6 = (f_5.im.w / (((f_5.im.x * p_2.x) + (f_5.im.y * p_2.y)) + f_5.im.z));
    const World _e20 = ruin_world();
    return float3((p_2 * w_6), ((1.0 - w_6) * _e20.ray.w));
}

Xform world_xform(uint i_8)
{
    float z_4 = 0.0;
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
    float3 c_40 = float3(_e5, 1.0);
    if (_e1.t.w == PROJECTIVE) {
        const World _e14 = ruin_world();
        if (_e14.eye.w != 0.0) {
            if ((abs(_e1.im.x) + abs(_e1.im.y)) > 0.0) {
                const WorldSight _e32 = world_sight(0.0);
                float on_2 = (-(_e32.eye.z) / dot(_e32.z, c_40));
                q = float2((_e32.eye.x + (dot(_e32.x, c_40) * on_2)), (_e32.eye.y + (dot(_e32.y, c_40) * on_2)));
            }
            float2 _e52 = q;
            const float3 _e53 = world_lifted(_e1, _e52);
            z_4 = _e53.z;
        }
    }
    float _e55 = z_4;
    const WorldSight _e56 = world_sight(_e55);
    toward = _e56.z;
    k_6 = -(_e56.eye.z);
    if (_e1.t.w == PROJECTIVE) {
        const World _e76 = ruin_world();
        float3 e_15 = float3(_e56.eye.xy, (1.0 - (_e56.eye.z / _e76.ray.w)));
        float3 deep = (_e56.z / (-(_e76.ray.w)).xxx);
        toward = (((_e1.im.x * _e56.x) + (_e1.im.y * _e56.y)) + (_e1.im.z * deep));
        k_6 = (_e1.im.w - dot(_e1.im.xyz, e_15));
        float3 _e112 = toward;
        float _e122 = k_6;
        a_3 = ((_e112 * dot(float3(_e1.m.x, _e1.m.z, _e1.t.x), e_15)) + (_e122 * (((_e1.m.x * _e56.x) + (_e1.m.z * _e56.y)) + (_e1.t.x * deep))));
        float3 _e138 = toward;
        float _e148 = k_6;
        b_6 = ((_e138 * dot(float3(_e1.m.y, _e1.m.w, _e1.t.y), e_15)) + (_e148 * (((_e1.m.y * _e56.x) + (_e1.m.w * _e56.y)) + (_e1.t.y * deep))));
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
    float depth_1 = (_e221 / dot(_e222, c_40));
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

float4 world_place(float2 page, float z_5)
{
    float2 at_9 = (float2)0;
    float4 p_41 = (float4)0;

    const World _e2 = ruin_world();
    at_9 = (page - (_e2.page.xy * 0.5));
    float r_28 = _e2.eye.w;
    float2 _e11 = at_9;
    p_41 = float4(_e11, z_5, 1.0);
    if (_e2.mark.w == WORLD_DOME) {
        float2 _e19 = at_9;
        float far_2 = length(_e19);
        float angle_1 = (far_2 / r_28);
        float2 _e22 = at_9;
        p_41 = float4((_e22 * (((r_28 - z_5) * sin(angle_1)) / max(far_2, 1e-6))), (r_28 - ((r_28 - z_5) * cos(angle_1))), 1.0);
    } else {
        if (r_28 != 0.0) {
            if (_e2.mark.w == WORLD_ABOUT_X) {
                float2 _e42 = at_9;
                at_9 = _e42.yx;
            }
            float _e45 = at_9.x;
            float angle_2 = (_e45 / r_28);
            float _e51 = at_9.y;
            p_41 = float4(((r_28 - z_5) * sin(angle_2)), _e51, (r_28 - ((r_28 - z_5) * cos(angle_2))), 1.0);
        }
    }
    float4 _e59 = p_41;
    float w_15 = dot(_e2.clip_w, _e59);
    float4 _e62 = p_41;
    float4 _e65 = p_41;
    return float4(dot(_e2.clip_x, _e62), dot(_e2.clip_y, _e65), (0.5 * w_15), w_15);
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
    float3 l_9 = float3(p_42, 1.0);
    const float3 _e26 = world_lifted(o_2.f, (float2(dot(o_2.rows.r0_, l_9), dot(o_2.rows.r1_, l_9)) / (dot(o_2.rows.r2_, l_9)).xx));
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
    bool loop_init_25 = true;
    while(true) {
        if (all(loop_bound_29 == uint2(0u, 0u))) { break; }
        loop_bound_29 -= uint2(loop_bound_29.y == 0u, 1u);
        if (!loop_init_25) {
            uint _e67 = i_36;
            i_36 = (_e67 + 1u);
        }
        loop_init_25 = false;
        uint _e24 = i_36;
        if (_e24 < 4u) {
        } else {
            break;
        }
        {
            uint _e29 = i_36;
            uint _e37 = i_36;
            float3 l_10 = float3((((_e29 & 1u) != 0u) ? b_31.z : b_31.x), ((_e37 > 1u) ? b_31.w : b_31.y), 1.0);
            float w_16 = dot(_e15.r2_, l_10);
            if (w_16 <= 1e-6) {
                return float4(-1000000000.0, -1000000000.0, 1000000000.0, 1000000000.0);
            }
            Xform _e52 = f_12;
            const float3 _e60 = world_lifted(_e52, (float2(dot(_e15.r0_, l_10), dot(_e15.r1_, l_10)) / (w_16).xx));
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
    bool local_249 = (bool)0;

    uint k_36 = (i_38 & 3u);
    if (!((k_36 == 1u))) {
        local_249 = (k_36 == 2u);
    } else {
        local_249 = true;
    }
    bool _e14 = local_249;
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

float3 world_meet(WorldSides s_15, uint i_40)
{
    uint h_14 = ((i_40 + 3u) & 3u);
    const float _e7 = world_pick(s_15.nx, h_14);
    const float _e9 = world_pick(s_15.ny, h_14);
    const float _e11 = world_pick(s_15.k, h_14);
    float3 a_42 = float3(_e7, _e9, _e11);
    const float _e14 = world_pick(s_15.nx, i_40);
    const float _e16 = world_pick(s_15.ny, i_40);
    const float _e18 = world_pick(s_15.k, i_40);
    float3 b_51 = float3(_e14, _e16, _e18);
    float det_4 = ((a_42.x * b_51.y) - (a_42.y * b_51.x));
    if (abs(det_4) < 0.05) {
        return (0.0).xxx;
    }
    return float3((((a_42.z * b_51.y) - (b_51.z * a_42.y)) / det_4), (((a_42.x * b_51.z) - (b_51.x * a_42.z)) / det_4), 1.0);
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

WorldSides world_sides(WorldBox o_4, float4 b_34, WorldCorners c_33, uint steps, float grow)
{
    WorldSides s_16 = (WorldSides)0;
    uint i_41 = 0u;
    bool local_250 = (bool)0;
    uint j_5 = (uint)0;

    float4 dx_3 = (c_33.x.yzwx - c_33.x);
    float4 dy_3 = (c_33.y.yzwx - c_33.y);
    float4 long_ = max(sqrt(((dx_3 * dx_3) + (dy_3 * dy_3))), (1e-6).xxxx);
    float turn_3 = (((c_33.x.z - c_33.x.x) * (c_33.y.w - c_33.y.y)) - ((c_33.y.z - c_33.y.x) * (c_33.x.w - c_33.x.y)));
    float way_2 = ((turn_3 >= 0.0) ? 1.0 : -1.0);
    s_16.nx = ((way_2 * dy_3) / long_);
    s_16.ny = ((-(way_2) * dx_3) / long_);
    float4 _e58 = s_16.nx;
    float4 _e62 = s_16.ny;
    s_16.k = ((_e58 * c_33.x) + (_e62 * c_33.y));
    uint2 loop_bound_30 = uint2(4294967295u, 4294967295u);
    bool loop_init_26 = true;
    while(true) {
        if (all(loop_bound_30 == uint2(0u, 0u))) { break; }
        loop_bound_30 -= uint2(loop_bound_30.y == 0u, 1u);
        if (!loop_init_26) {
            uint _e130 = i_41;
            i_41 = (_e130 + 1u);
        }
        loop_init_26 = false;
        uint _e68 = i_41;
        if (_e68 < 4u) {
            local_250 = (steps > 1u);
        } else {
            local_250 = false;
        }
        bool _e76 = local_250;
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
            bool loop_init_27 = true;
            while(true) {
                if (all(loop_bound_31 == uint2(0u, 0u))) { break; }
                loop_bound_31 -= uint2(loop_bound_31.y == 0u, 1u);
                if (!loop_init_27) {
                    uint _e127 = j_5;
                    j_5 = (_e127 + 1u);
                }
                loop_init_27 = false;
                uint _e96 = j_5;
                if (_e96 < steps) {
                } else {
                    break;
                }
                {
                    uint _e98 = i_41;
                    uint _e99 = j_5;
                    const float2 _e103 = world_side_pixel(o_4, b_34, _e98, (float(_e99) / float(steps)));
                    float4 _e105 = s_16.nx;
                    float4 _e109 = s_16.ny;
                    float4 at_16 = ((_e105 * _e103.x) + (_e109 * _e103.y));
                    if (grow > 0.0) {
                        float4 _e117 = s_16.k;
                        s_16.k = max(_e117, at_16);
                    } else {
                        float4 _e121 = s_16.k;
                        float4 _e123 = s_16.k;
                        s_16.k = min(_e121, lerp(_e123, at_16, mine_1));
                    }
                }
            }
        }
    }
    float4 _e133 = s_16.k;
    s_16.k = (_e133 + (grow).xxxx);
    WorldSides _e136 = s_16;
    const WorldSides worldsides = _e136;
    return worldsides;
}

bool world_leaves(float4 b_35)
{
    bool local_251 = (bool)0;

    const World _e1 = ruin_world();
    float2 page_2 = _e1.page.xy;
    if (!((min(b_35.x, b_35.y) < -2.0))) {
        local_251 = (max((b_35.z - page_2.x), (b_35.w - page_2.y)) > 2.0);
    } else {
        local_251 = true;
    }
    bool _e22 = local_251;
    return _e22;
}

float4 world_inside(WorldBox o_5, float4 b_36, uint i_42)
{
    const float4 _e20 = world_box_place(o_5, lerp(b_36.xy, b_36.zw, (float2(float((naga_mod(i_42, 7u) + 1u)), float((naga_div(i_42, 7u) + 1u))) / (8.0).xx)));
    return _e20;
}

float4 world_corner(uint vi_4, Varyings v_52, WorldBox o_6, float4 b_37)
{
    uint quad_2 = (uint)0;
    uint steps_1 = 1u;
    float slack = 0.0;
    WorldSides sides = (WorldSides)0;
    uint i_43 = 0u;
    bool local_252 = (bool)0;
    bool good = true;
    uint i_44 = 0u;
    bool local_253 = (bool)0;
    bool local_254 = (bool)0;
    bool local_255 = (bool)0;
    bool open = true;
    uint i_45 = 0u;
    bool local_256 = (bool)0;
    bool local_257 = (bool)0;
    float3 p_44 = (float3)0;
    float2 lo_10 = (1000000000.0).xx;
    float2 hi_10 = (-1000000000.0).xx;
    uint i_46 = 0u;
    uint j_6 = (uint)0;
    uint i_47 = 0u;
    bool local_258 = (bool)0;

    const World _e4 = ruin_world();
    quad_2 = vi_4;
    if (vi_4 >= 2u) {
        quad_2 = ((vi_4 == 2u) ? 3u : 2u);
    }
    const float4 _e14 = world_box_place(o_6, b_37.xy);
    const float4 _e16 = world_box_place(o_6, b_37.zy);
    const float4 _e18 = world_box_place(o_6, b_37.xw);
    const float4 _e20 = world_box_place(o_6, b_37.zw);
    if (min(min(_e14.w, _e16.w), min(_e18.w, _e20.w)) <= _e4.ray_x.w) {
        uint _e37 = quad_2;
        const float2 _e38 = world_box_corner((b_37 + float4(-4.0, -4.0, 4.0, 4.0)), _e37);
        const float4 _e39 = world_box_place(o_6, _e38);
        return _e39;
    }
    const WorldCorners _e40 = world_corners(_e14, _e16, _e20, _e18);
    float2 size_20 = (b_37.zw - b_37.xy);
    if (_e4.eye.w != 0.0) {
        float turn_4 = ((max(size_20.x, size_20.y) * o_6.f.t.z) / abs(_e4.eye.w));
        if (turn_4 > 0.02) {
            steps_1 = 8u;
            float across_6 = (length(float2((_e40.x.z - _e40.x.x), (_e40.y.z - _e40.y.x))) + length(float2((_e40.x.w - _e40.x.y), (_e40.y.w - _e40.y.y))));
            slack = ((across_6 * min(turn_4, 6.3)) / 512.0);
        }
    }
    uint _e96 = steps_1;
    float _e97 = slack;
    const WorldSides _e100 = world_sides(o_6, b_37, _e40, _e96, (2.0 + _e97));
    sides = _e100;
    if (_e4.mark.w == WORLD_DOME) {
        uint2 loop_bound_32 = uint2(4294967295u, 4294967295u);
        bool loop_init_28 = true;
        while(true) {
            if (all(loop_bound_32 == uint2(0u, 0u))) { break; }
            loop_bound_32 -= uint2(loop_bound_32.y == 0u, 1u);
            if (!loop_init_28) {
                uint _e142 = i_43;
                i_43 = (_e142 + 1u);
            }
            loop_init_28 = false;
            uint _e108 = i_43;
            if (_e108 < 49u) {
                uint _e113 = steps_1;
                local_252 = (_e113 > 1u);
            } else {
                local_252 = false;
            }
            bool _e117 = local_252;
            if (_e117) {
            } else {
                break;
            }
            {
                uint _e118 = i_43;
                const float4 _e119 = world_inside(o_6, b_37, _e118);
                const float2 _e120 = world_view_pixel(_e119);
                float4 _e123 = sides.k;
                float4 _e125 = sides.nx;
                float4 _e129 = sides.ny;
                float _e133 = slack;
                sides.k = max(_e123, (((_e125 * _e120.x) + (_e129 * _e120.y)) + ((2.0 + (2.0 * _e133))).xxxx));
            }
        }
    }
    uint2 loop_bound_33 = uint2(4294967295u, 4294967295u);
    bool loop_init_29 = true;
    while(true) {
        if (all(loop_bound_33 == uint2(0u, 0u))) { break; }
        loop_bound_33 -= uint2(loop_bound_33.y == 0u, 1u);
        if (!loop_init_29) {
            uint _e163 = i_44;
            i_44 = (_e163 + 1u);
        }
        loop_init_29 = false;
        uint _e148 = i_44;
        if (_e148 < 4u) {
        } else {
            break;
        }
        {
            bool _e151 = good;
            if (_e151) {
                WorldSides _e154 = sides;
                uint _e155 = i_44;
                const float3 _e156 = world_meet(_e154, _e155);
                local_253 = (_e156.z > 0.0);
            } else {
                local_253 = false;
            }
            bool _e161 = local_253;
            good = _e161;
        }
    }
    const float4 _e167 = hollow(v_52.head.y, v_52);
    bool _e168 = good;
    if (_e168) {
        local_254 = (_e167.z > _e167.x);
    } else {
        local_254 = false;
    }
    bool _e175 = local_254;
    if (_e175) {
        local_255 = (_e167.w > _e167.y);
    } else {
        local_255 = false;
    }
    bool _e182 = local_255;
    if (_e182) {
        const float4 _e184 = world_box_place(o_6, _e167.xy);
        const float4 _e186 = world_box_place(o_6, _e167.zy);
        const float4 _e188 = world_box_place(o_6, _e167.zw);
        const float4 _e190 = world_box_place(o_6, _e167.xw);
        const WorldCorners _e191 = world_corners(_e184, _e186, _e188, _e190);
        uint _e192 = steps_1;
        float _e193 = slack;
        const WorldSides _e196 = world_sides(o_6, _e167, _e191, _e192, (-2.0 - _e193));
        uint2 loop_bound_34 = uint2(4294967295u, 4294967295u);
        bool loop_init_30 = true;
        while(true) {
            if (all(loop_bound_34 == uint2(0u, 0u))) { break; }
            loop_bound_34 -= uint2(loop_bound_34.y == 0u, 1u);
            if (!loop_init_30) {
                uint _e237 = i_45;
                i_45 = (_e237 + 1u);
            }
            loop_init_30 = false;
            uint _e201 = i_45;
            if (_e201 < 4u) {
            } else {
                break;
            }
            {
                uint _e204 = i_45;
                const float3 _e205 = world_meet(_e196, _e204);
                float4 past = (((_e196.nx * _e205.x) + (_e196.ny * _e205.y)) - _e196.k);
                bool _e215 = open;
                if (_e215) {
                    local_256 = (_e205.z > 0.0);
                } else {
                    local_256 = false;
                }
                bool _e222 = local_256;
                if (_e222) {
                    local_257 = (max(max(past.x, past.y), max(past.z, past.w)) < 0.01);
                } else {
                    local_257 = false;
                }
                bool _e235 = local_257;
                open = _e235;
            }
        }
        bool _e239 = open;
        if (_e239) {
            uint ring = ((vi_4 >> 1u) & 3u);
            WorldSides _e244 = sides;
            const float3 _e245 = world_meet(_e244, ring);
            p_44 = _e245;
            if ((vi_4 & 1u) != 0u) {
                const float3 _e251 = world_meet(_e196, ring);
                p_44 = _e251;
            }
            float3 _e252 = p_44;
            const float4 _e254 = world_clip(_e252.xy);
            return _e254;
        }
    }
    bool _e255 = good;
    if (_e255) {
        WorldSides _e256 = sides;
        uint _e257 = quad_2;
        const float3 _e258 = world_meet(_e256, _e257);
        const float4 _e260 = world_clip(_e258.xy);
        return _e260;
    }
    uint2 loop_bound_35 = uint2(4294967295u, 4294967295u);
    bool loop_init_31 = true;
    while(true) {
        if (all(loop_bound_35 == uint2(0u, 0u))) { break; }
        loop_bound_35 -= uint2(loop_bound_35.y == 0u, 1u);
        if (!loop_init_31) {
            uint _e292 = i_46;
            i_46 = (_e292 + 1u);
        }
        loop_init_31 = false;
        uint _e269 = i_46;
        if (_e269 < 4u) {
        } else {
            break;
        }
        {
            j_6 = 0u;
            uint2 loop_bound_36 = uint2(4294967295u, 4294967295u);
            bool loop_init_32 = true;
            while(true) {
                if (all(loop_bound_36 == uint2(0u, 0u))) { break; }
                loop_bound_36 -= uint2(loop_bound_36.y == 0u, 1u);
                if (!loop_init_32) {
                    uint _e289 = j_6;
                    j_6 = (_e289 + 1u);
                }
                loop_init_32 = false;
                uint _e274 = j_6;
                uint _e275 = steps_1;
                if (_e274 < _e275) {
                } else {
                    break;
                }
                {
                    uint _e277 = i_46;
                    uint _e278 = j_6;
                    uint _e280 = steps_1;
                    const float2 _e283 = world_side_pixel(o_6, b_37, _e277, (float(_e278) / float(_e280)));
                    float2 _e284 = lo_10;
                    lo_10 = min(_e284, _e283);
                    float2 _e286 = hi_10;
                    hi_10 = max(_e286, _e283);
                }
            }
        }
    }
    if (_e4.mark.w == WORLD_DOME) {
        uint2 loop_bound_37 = uint2(4294967295u, 4294967295u);
        bool loop_init_33 = true;
        while(true) {
            if (all(loop_bound_37 == uint2(0u, 0u))) { break; }
            loop_bound_37 -= uint2(loop_bound_37.y == 0u, 1u);
            if (!loop_init_33) {
                uint _e318 = i_47;
                i_47 = (_e318 + 1u);
            }
            loop_init_33 = false;
            uint _e300 = i_47;
            if (_e300 < 49u) {
                uint _e305 = steps_1;
                local_258 = (_e305 > 1u);
            } else {
                local_258 = false;
            }
            bool _e309 = local_258;
            if (_e309) {
            } else {
                break;
            }
            {
                uint _e310 = i_47;
                const float4 _e311 = world_inside(o_6, b_37, _e310);
                const float2 _e312 = world_view_pixel(_e311);
                float2 _e313 = lo_10;
                lo_10 = min(_e313, _e312);
                float2 _e315 = hi_10;
                hi_10 = max(_e315, _e312);
            }
        }
    }
    float _e320 = slack;
    float reach_8 = (2.0 + (2.0 * _e320));
    float2 _e325 = lo_10;
    float2 _e328 = hi_10;
    uint _e332 = quad_2;
    const float2 _e333 = world_box_corner(float4((_e325 - (reach_8).xx), (_e328 + (reach_8).xx)), _e332);
    const float4 _e334 = world_clip(_e333);
    return _e334;
}

Varyings ruin_world_vertex(uint vi_5, Instance inst_2)
{
    Varyings v_53 = (Varyings)0;
    float4 b_38 = (float4)0;
    bool local_259 = (bool)0;
    bool local_260 = (bool)0;
    bool local_261 = (bool)0;
    bool local_262 = (bool)0;
    bool local_263 = (bool)0;

    world_pixel = false;
    const Varyings _e5 = ruin_vertex(0u, inst_2);
    v_53 = _e5;
    uint kind_11 = v_53.head.y;
    float4 _e11 = v_53.rect;
    float4 _e14 = v_53.rect;
    float4 _e17 = v_53.rect;
    b_38 = float4(_e11.xy, (_e14.xy + _e17.zw));
    if (kind_11 == SHADOW) {
        uint _e26 = v_53.tail.x;
        float pad_1 = ((3.0 * asfloat(_e26)) + 1.0);
        float4 _e32 = b_38;
        b_38 = (_e32 + float4(-(pad_1), -(pad_1), pad_1, pad_1));
    } else {
        if (!((kind_11 == LINEAR))) {
            local_259 = (kind_11 == RADIAL);
        } else {
            local_259 = true;
        }
        bool _e45 = local_259;
        if (_e45) {
            Varyings _e46 = v_53;
            float4 _e47 = b_38;
            const float4 _e48 = gradient_reach(_e46, kind_11, _e47);
            b_38 = _e48;
        } else {
            if (kind_11 == GLYPH) {
                float4 _e51 = b_38;
                b_38 = (_e51 + float4(-0.5, -0.5, 0.5, 0.5));
            }
        }
    }
    float4 _e60 = b_38;
    const float4 _e61 = world_page_bounds(inst_2.head.z, _e60);
    v_53.head.z = inst_2.head.y;
    if (kind_11 != HOST) {
        const bool _e72 = clips_hold(inst_2.head.y, _e61);
        local_260 = _e72;
    } else {
        local_260 = false;
    }
    bool _e74 = local_260;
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
        local_261 = (_e100.f.t.z <= 0.0);
    } else {
        local_261 = true;
    }
    bool _e114 = local_261;
    if (!(_e114)) {
        float _e119 = b_38.z;
        float _e121 = b_38.x;
        local_262 = (_e119 <= _e121);
    } else {
        local_262 = true;
    }
    bool _e124 = local_262;
    if (!(_e124)) {
        float _e129 = b_38.w;
        float _e131 = b_38.y;
        local_263 = (_e129 <= _e131);
    } else {
        local_263 = true;
    }
    bool _e134 = local_263;
    if (_e134) {
        v_53.position = float4(0.0, 0.0, 0.0, 1.0);
        Varyings _e141 = v_53;
        const Varyings varyings_2 = _e141;
        return varyings_2;
    }
    Varyings _e143 = v_53;
    float4 _e144 = b_38;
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
    Varyings o_7 = (Varyings)0;

    o_7 = v_54;
    const World _e4 = ruin_world();
    float2 at_17 = floor((v_54.position.xy - _e4.view.xy));
    pixel_center = (at_17 + (0.5).xx);
    const Globals _e17 = ruin_globals();
    o_7.position = float4(((at_17 + (0.5).xx) - _e17.origin), v_54.position.zw);
    world_pixel = true;
    world_xform_at = v_54.head.w;
    const Xform _e31 = world_xform(v_54.head.w);
    world_xform_now = _e31;
    WorldSight _e34 = world_sight_now;
    world_item = _e34;
    float _e37 = world_xform_depth;
    world_item_depth = _e37;
    Varyings _e38 = o_7;
    const Varyings varyings_4 = _e38;
    return varyings_4;
}

float world_seen(float2 pixel_1, float depth)
{
    const World _e2 = ruin_world();
    float2 q_27 = (((pixel_1 * _e2.depth_map.xy) + _e2.depth_map.zw) - (0.5).xx);
    float2 i_60 = floor(q_27);
    float2 f_26 = (q_27 - i_60);
    const float4 _e15 = ruin_world_depths(naga_f2i32(i_60));
    float4 shows = clamp(((_e15 - (depth).xxxx) / (_e2.glow.w).xxxx), (0.0).xxxx, (1.0).xxxx);
    return lerp(lerp(shows.x, shows.y, f_26.x), lerp(shows.z, shows.w, f_26.x), f_26.y);
}

float4 world_slide(WorldSight s_17, float far)
{
    float2 _e3 = pixel_center;
    float3 at_18 = float3(_e3, 1.0);
    float2 across_7 = (float2(dot(s_17.x, at_18), dot(s_17.y, at_18)) / (dot(s_17.z, at_18)).xx);
    return (float4((float2(s_17.x.x, s_17.y.x) - (across_7 * s_17.z.x)), (float2(s_17.x.y, s_17.y.y) - (across_7 * s_17.z.y))) * far);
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

float4 world_light(Varyings v_55, float4 c_34)
{
    float least = 0.0;
    bool local_264 = (bool)0;
    float shown = (float)0;
    float light = (float)0;

    if (c_34.w <= 0.0) {
        return (0.0).xxxx;
    }
    const World _e7 = ruin_world();
    if (!((v_55.head.y == GLYPH))) {
        local_264 = (v_55.head.y == FIELD);
    } else {
        local_264 = true;
    }
    bool _e22 = local_264;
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
        float far_3 = world_item_depth;
        float3 _e66 = world_item.y;
        float down_4 = dot(_e66, at_20);
        float _e71 = world_item.eye.y;
        float y_8 = (_e71 + (down_4 * far_3));
        WorldSight _e75 = world_item;
        const float4 _e76 = world_slide(_e75, far_3);
        float step_5 = (length(_e76.yw) * _e7.ray_y.w);
        float _e82 = light;
        light = (_e82 * (1.0 - ((_e7.wear.x * clamp((1.6 - step_5), 0.0, 1.0)) * (0.5 + (0.5 * cos((((y_8 * _e7.ray_y.w) * TAU) / 3.0)))))));
        float band_2 = ((frac((((y_8 / _e7.page.y) * 0.6) - (_e7.wear.z * 0.11))) - 0.5) * 9.0);
        float _e122 = light;
        light = (_e122 * (1.0 + ((0.5 * _e7.wear.x) * exp((-(band_2) * band_2)))));
    }
    float _e135 = light;
    float3 lit_ = (c_34.xyz * _e135);
    float bright = max(((max(lit_.x, max(lit_.y, lit_.z)) / max(c_34.w, 0.0001)) - 1.0), 0.0);
    float _e160 = shown;
    return (float4((lit_ / ((1.0 + (bright * (1.0 - c_34.w)))).xxx), c_34.w) * _e160);
}

float4 world_mask_texel(float2 i_48, float2 size_8, float2 corner_5)
{
    bool local_265 = (bool)0;
    bool local_266 = (bool)0;
    bool local_267 = (bool)0;

    if (!((i_48.x < 0.0))) {
        local_265 = (i_48.y < 0.0);
    } else {
        local_265 = true;
    }
    bool _e13 = local_265;
    if (!(_e13)) {
        local_266 = (i_48.x >= size_8.x);
    } else {
        local_266 = true;
    }
    bool _e21 = local_266;
    if (!(_e21)) {
        local_267 = (i_48.y >= size_8.y);
    } else {
        local_267 = true;
    }
    bool _e29 = local_267;
    if (_e29) {
        return (0.0).xxxx;
    }
    const float4 _e34 = ruin_mask_layer(naga_f2i32((i_48 + corner_5)));
    return _e34;
}

float4 world_layer(float2 q_8, float2 size_9, float2 corner_6, uint source_7, bool mask_1)
{
    float2 i_61 = floor((q_8 - (0.5).xx));
    float2 f_27 = ((q_8 - (0.5).xx) - i_61);
    float2 right_5 = float2(1.0, 0.0);
    float2 down_5 = float2(0.0, 1.0);
    if (mask_1) {
        const float4 _e19 = world_mask_texel(i_61, size_9, corner_6);
        const float4 _e21 = world_mask_texel((i_61 + right_5), size_9, corner_6);
        const float4 _e25 = world_mask_texel((i_61 + down_5), size_9, corner_6);
        const float4 _e29 = world_mask_texel((i_61 + (1.0).xx), size_9, corner_6);
        return lerp(lerp(_e19, _e21, f_27.x), lerp(_e25, _e29, f_27.x), f_27.y);
    }
    const float4 _e34 = layer_texel(i_61, size_9, corner_6, source_7);
    const float4 _e36 = layer_texel((i_61 + right_5), size_9, corner_6, source_7);
    const float4 _e40 = layer_texel((i_61 + down_5), size_9, corner_6, source_7);
    const float4 _e44 = layer_texel((i_61 + (1.0).xx), size_9, corner_6, source_7);
    return lerp(lerp(_e34, _e36, f_27.x), lerp(_e40, _e44, f_27.x), f_27.y);
}

float4 world_shade_layer(Varyings v_56)
{
    float cov_5 = (float)0;
    float4 src_5 = (0.0).xxxx;
    float m_8 = (float)0;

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
                m_8 = _e175.w;
                if ((v_56.tail.w & 1u) != 0u) {
                    m_8 = (((0.2125 * _e175.x) + (0.7154 * _e175.y)) + (0.0721 * _e175.z));
                }
                float _e195 = m_8;
                m_8 = clamp(_e195, 0.0, 1.0);
                if ((v_56.tail.w & 2u) != 0u) {
                    float _e205 = m_8;
                    m_8 = (1.0 - _e205);
                }
                float _e208 = cov_5;
                float _e209 = m_8;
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
    uint i_49 = 0u;
    bool local_268 = (bool)0;

    const World _e1 = ruin_world();
    float reach_9 = (_e1.mark.z + (2.0 / _e1.ray_y.w));
    uint2 loop_bound_38 = uint2(4294967295u, 4294967295u);
    bool loop_init_34 = true;
    while(true) {
        if (all(loop_bound_38 == uint2(0u, 0u))) { break; }
        loop_bound_38 -= uint2(loop_bound_38.y == 0u, 1u);
        if (!loop_init_34) {
            uint _e41 = i_49;
            i_49 = (_e41 + 1u);
        }
        loop_init_34 = false;
        uint _e19 = i_49;
        if (_e19 < 4u) {
        } else {
            break;
        }
        {
            uint _e27 = i_49;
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
        local_268 = (_e50 <= _e1.ray_x.w);
    } else {
        local_268 = true;
    }
    bool _e55 = local_268;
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
    float d_35 = length((q_30 - _e1.mark.xy));
    float ring_1 = clamp((((px - abs((d_35 - _e1.mark.z))) / soft) + 0.5), 0.0, 1.0);
    float dot_in = clamp(((((2.5 * px) - d_35) / soft) + 0.5), 0.0, 1.0);
    const float4 _e76 = world_light(_e11, (_e1.mark_color * max(ring_1, dot_in)));
    return _e76;
}

float4 world_clipped(Varyings o_8, float4 color_2, bool paths_3)
{
    float2 _e6 = pixel_center;
    const float _e10 = clip_coverage(o_8.head.z, (_e6 - (0.5).xx), paths_3);
    const float4 _e12 = world_light(o_8, (color_2 * _e10));
    return _e12;
}

float4 ruin_world_fragment(Varyings v_58)
{
    float4 color_3 = (0.0).xxxx;
    bool local_269 = (bool)0;
    bool local_270 = (bool)0;

    const Varyings _e1 = world_start(v_58);
    if (!((_e1.head.y == LAYER))) {
        local_269 = (_e1.head.y == MASKED);
    } else {
        local_269 = true;
    }
    bool _e17 = local_269;
    if (!(_e17)) {
        local_270 = (_e1.head.y == HOST);
    } else {
        local_270 = true;
    }
    bool _e26 = local_270;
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
    bool local_271 = (bool)0;

    const Varyings _e1 = world_start(v_63);
    if (!((_e1.head.y == LAYER))) {
        local_271 = (_e1.head.y == MASKED);
    } else {
        local_271 = true;
    }
    bool _e17 = local_271;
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
