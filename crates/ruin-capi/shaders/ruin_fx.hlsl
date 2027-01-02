// Ruin's effect shader, its math: written by ruin-capi-gen from crates/ruin-layout/src/fx/fx.wgsl with
// naga. Don't edit it: change the WGSL and run `cargo run -p ruin-capi-gen`.
//
// It's the math the wgpu renderer runs, so the two can't drift. It compiles as HLSL 2018 and 2021 (dxc) and as
// Slang. It reads its uniform through ruin_fx_globals, which the binding defines (ruin_fx_bindings.hlsl binds it
// as the wgpu renderer does). Enter it through ruin_fx_vertex and ruin_fx_fragment.

#ifndef RUIN_FX_HLSL
#define RUIN_FX_HLSL

struct Globals {
    float2 size;
    float2 offset;
    float scale;
    float _p0_;
    float _p1_;
    float _p2_;
};

struct Inst {
    uint4 u : LOC0;
    float4 ab : LOC1;
    float4 pn : LOC2;
    float4 rg : LOC3;
    float4 dash : LOC4;
};

struct Vary {
    float4 pos : SV_Position;
    nointerpolation uint4 u : LOC0;
    nointerpolation float4 ab : LOC1;
    nointerpolation float4 pn : LOC2;
    nointerpolation float4 rg : LOC3;
    nointerpolation float4 dash : LOC4;
};

// Whether colors go past white, for a core that keeps them (ruin_core_set_keeps_light): define RUIN_HDR as 1 before this file
// if it does.
#ifndef RUIN_HDR
#define RUIN_HDR 0
#endif
static const bool HDR = RUIN_HDR != 0;
static const float LIGHT = 7.0;
static const uint SEGMENT = 0u;
static const uint DISC = 1u;
static const uint ARC = 2u;
static const uint PIE = 3u;
static const uint RECT = 4u;
static const uint KIND = 255u;
static const uint CAP_START = 8u;
static const uint CAP_END = 10u;
static const uint JOIN_START = 4096u;
static const uint JOIN_END = 8192u;
static const uint ADD = 16384u;
static const uint DASHED = 32768u;

// What the bindings define: each record or texel the math reads, by its index or position.
Globals ruin_fx_globals();

// Whether the target blends in linear light: define RUIN_LINEAR_BLEND as 1 before this file if it does.
#ifndef RUIN_LINEAR_BLEND
#define RUIN_LINEAR_BLEND 0
#endif
bool ruin_linear_blend() { return RUIN_LINEAR_BLEND != 0; }

float2 unit(float2 v_1)
{
    float l = length(v_1);
    if (l > 0.0) {
        return (v_1 / (l).xx);
    }
    return float2(1.0, 0.0);
}

float joint_side(float2 v_2, float2 d0_, float2 d1_, float2 p)
{
    float2 n = (float2)0;

    n = (d0_ + d1_);
    float2 _e6 = n;
    float2 _e7 = n;
    if (dot(_e6, _e7) < 1e-12) {
        n = d1_;
    }
    float2 _e12 = n;
    return dot((p - v_2), _e12);
}

float join_reach(float2 sum, float2 fallback, float2 dir, float r, float margin)
{
    float2 n_1 = (float2)0;

    n_1 = sum;
    float2 _e6 = n_1;
    float2 _e7 = n_1;
    if (dot(_e6, _e7) < 1e-12) {
        n_1 = fallback;
    }
    float2 _e11 = n_1;
    float along_1 = dot(_e11, dir);
    if (along_1 <= 0.0) {
        return r;
    }
    float _e16 = n_1.x;
    float _e20 = n_1.y;
    return min(r, (((r * abs(((_e16 * dir.y) - (_e20 * dir.x)))) / along_1) + margin));
}

float2 thin(float r_1, float scale)
{
    float px = (r_1 * scale);
    if (px < 0.5) {
        return float2((0.5 / scale), (2.0 * px));
    }
    return float2(r_1, 1.0);
}

Vary ruin_fx_vertex(uint vi_1, Inst i_1)
{
    bool local = (bool)0;
    bool local_1 = (bool)0;
    bool local_2 = (bool)0;
    float2 p_1 = (float2)0;
    float before = (float)0;
    float past = (float)0;
    float2 half_ = (float2)0;
    Vary out_ = (Vary)0;

    const Globals _e2 = ruin_fx_globals();
    if (!((vi_1 == 1u))) {
        local = (vi_1 >= 4u);
    } else {
        local = true;
    }
    bool _e11 = local;
    if (!((vi_1 == 2u))) {
        local_1 = (vi_1 == 3u);
    } else {
        local_1 = true;
    }
    bool _e21 = local_1;
    if (!(_e21)) {
        local_2 = (vi_1 == 5u);
    } else {
        local_2 = true;
    }
    bool _e28 = local_2;
    float2 corner = float2(float(_e11), float(_e28));
    uint kind = (i_1.u.x & KIND);
    float pad = (i_1.rg.z + ((i_1.dash.w + 3.0) / _e2.scale));
    if (kind == SEGMENT) {
        float2 a = i_1.ab.xy;
        float2 d_1 = (i_1.ab.zw - a);
        float l_1 = length(d_1);
        const float2 _e53 = unit(d_1);
        float2 n_2 = float2(-(_e53.y), _e53.x);
        float r_2 = ((max(i_1.rg.x, i_1.rg.y) + pad) + (0.5 / _e2.scale));
        before = r_2;
        past = r_2;
        if ((i_1.u.x & JOIN_START) != 0u) {
            const float2 _e79 = unit((a - i_1.pn.xy));
            const float _e84 = join_reach((_e79 + _e53), _e53, _e53, r_2, (1.0 / _e2.scale));
            before = _e84;
        }
        if ((i_1.u.x & JOIN_END) != 0u) {
            const float2 _e96 = unit((i_1.pn.zw - i_1.ab.zw));
            const float2 _e103 = unit((i_1.pn.zw - i_1.ab.zw));
            const float _e107 = join_reach((_e53 + _e96), _e103, _e53, r_2, (1.0 / _e2.scale));
            past = _e107;
        }
        float _e108 = before;
        float _e110 = past;
        p_1 = ((a + (_e53 * lerp(-(_e108), (l_1 + _e110), corner.x))) + (n_2 * lerp(-(r_2), r_2, corner.y)));
    } else {
        float2 c = i_1.ab.xy;
        if (kind == RECT) {
            half_ = (i_1.ab.zw + (((i_1.rg.y + pad) + (0.5 / _e2.scale))).xx);
        } else {
            half_ = ((((i_1.rg.x + i_1.rg.y) + pad) + (0.5 / _e2.scale))).xx;
        }
        float2 _e148 = half_;
        float2 _e150 = half_;
        p_1 = (c + lerp(-(_e148), _e150, corner));
    }
    float2 _e153 = p_1;
    float2 px_1 = ((_e153 * _e2.scale) + _e2.offset);
    out_.pos = float4((((px_1 / _e2.size) * float2(2.0, -2.0)) + float2(-1.0, 1.0)), 0.0, 1.0);
    out_.u = i_1.u;
    out_.ab = i_1.ab;
    out_.pn = i_1.pn;
    out_.rg = i_1.rg;
    out_.dash = i_1.dash;
    Vary _e183 = out_;
    const Vary vary = _e183;
    return vary;
}

float fx_linear(float v_3)
{
    if (v_3 <= 0.04045) {
        return (v_3 / 12.92);
    }
    return pow(max(((v_3 + 0.055) / 1.055), 0.0), 2.4);
}

float4 ruin_fx_fragment(Vary v_4)
{
    float alpha = 1.0;
    float t = 0.0;
    float d = (float)0;
    bool local_3 = (bool)0;
    bool local_4 = (bool)0;
    float along = (float)0;
    float da = (float)0;
    uint cap = (uint)0;
    bool local_5 = (bool)0;
    float2 q = (float2)0;
    float box_d = (float)0;
    float glow = 0.0;
    float4 c0_ = (float4)0;
    float4 c1_ = (float4)0;
    float out_a = (float)0;
    float3 rgb = (float3)0;

    const Globals _e1 = ruin_fx_globals();
    float2 p_2 = ((v_4.pos.xy - _e1.offset) / (_e1.scale).xx);
    float scale_1 = _e1.scale;
    uint flags = v_4.u.x;
    uint kind_1 = (flags & KIND);
    if (kind_1 == SEGMENT) {
        float2 a_1 = v_4.ab.xy;
        float2 b = v_4.ab.zw;
        float2 dv = (b - a_1);
        float l_2 = length(dv);
        const float2 _e27 = unit(dv);
        if ((flags & JOIN_START) != 0u) {
            const float2 _e37 = unit((a_1 - v_4.pn.xy));
            const float _e38 = joint_side(a_1, _e37, _e27, p_2);
            local_3 = (_e38 < 0.0);
        } else {
            local_3 = false;
        }
        bool _e42 = local_3;
        if (_e42) {
            return (0.0).xxxx;
        }
        if ((flags & JOIN_END) != 0u) {
            const float2 _e54 = unit((v_4.pn.zw - b));
            const float _e55 = joint_side(b, _e27, _e54, p_2);
            local_4 = (_e55 >= 0.0);
        } else {
            local_4 = false;
        }
        bool _e59 = local_4;
        if (_e59) {
            return (0.0).xxxx;
        }
        float2 q_1 = (p_2 - a_1);
        float u_2 = dot(q_1, _e27);
        float perp = abs(((q_1.x * _e27.y) - (q_1.y * _e27.x)));
        if (l_2 > 0.0) {
            t = clamp((u_2 / l_2), 0.0, 1.0);
        }
        float _e85 = t;
        const float2 _e88 = thin((v_4.rg.x + ((v_4.rg.y - v_4.rg.x) * _e85)), scale_1);
        float r_3 = _e88.x;
        alpha = _e88.y;
        along = max(-(u_2), (u_2 - l_2));
        if ((flags & DASHED) != 0u) {
            float on = v_4.dash.x;
            float off = v_4.dash.y;
            float period = (on + off);
            float s = (v_4.dash.z + clamp(u_2, 0.0, l_2));
            float m = (s - (period * floor((s / period))));
            if (m <= on) {
                da = -(min(m, (on - m)));
            } else {
                da = min((m - on), (period - m));
            }
            float _e121 = along;
            float _e122 = da;
            along = max(_e121, _e122);
        }
        if (u_2 < (l_2 * 0.5)) {
            cap = ((flags >> CAP_START) & 3u);
        } else {
            cap = ((flags >> CAP_END) & 3u);
        }
        uint _e136 = cap;
        if (_e136 == 1u) {
            float _e139 = along;
            d = max(_e139, (perp - r_3));
        } else {
            uint _e142 = cap;
            if (_e142 == 2u) {
                float _e145 = along;
                d = max((_e145 - r_3), (perp - r_3));
            } else {
                float _e149 = along;
                d = (length(float2(max(_e149, 0.0), perp)) - r_3);
            }
        }
    } else {
        if (kind_1 == DISC) {
            float dist = length((p_2 - v_4.ab.xy));
            if (v_4.rg.y > 0.0) {
                const float2 _e167 = thin(v_4.rg.y, scale_1);
                alpha = _e167.y;
                d = (abs((dist - v_4.rg.x)) - _e167.x);
            } else {
                const float2 _e177 = thin(v_4.rg.x, scale_1);
                alpha = (_e177.y * _e177.y);
                d = (dist - _e177.x);
                if (_e177.x > 0.0) {
                    t = min((dist / _e177.x), 1.0);
                }
            }
        } else {
            if (!((kind_1 == ARC))) {
                local_5 = (kind_1 == PIE);
            } else {
                local_5 = true;
            }
            bool _e198 = local_5;
            if (_e198) {
                float2 mid = v_4.pn.xy;
                float2 sc = v_4.pn.zw;
                float2 q0_ = (p_2 - v_4.ab.xy);
                q = float2(dot(q0_, mid), ((-(q0_.x) * mid.y) + (q0_.y * mid.x)));
                float half_1 = atan2(sc.y, sc.x);
                float _e221 = q.y;
                float _e223 = q.x;
                float angle = atan2(_e221, _e223);
                float _e227 = q.y;
                q.y = abs(_e227);
                float _e231 = q.y;
                float _e235 = q.x;
                float cross_ = ((sc.x * _e231) - (sc.y * _e235));
                float r_4 = v_4.rg.x;
                if (kind_1 == ARC) {
                    if (half_1 > 0.0) {
                        t = clamp((0.5 + (angle / (2.0 * half_1))), 0.0, 1.0);
                    }
                    const float2 _e254 = thin(v_4.rg.y, scale_1);
                    alpha = _e254.y;
                    if (cross_ > 0.0) {
                        float2 _e258 = q;
                        d = (length((_e258 - (sc * r_4))) - _e254.x);
                    } else {
                        float2 _e264 = q;
                        d = (abs((length(_e264) - r_4)) - _e254.x);
                    }
                } else {
                    if (r_4 > 0.0) {
                        float2 _e272 = q;
                        t = min((length(_e272) / r_4), 1.0);
                    }
                    float2 _e277 = q;
                    float l_3 = (length(_e277) - r_4);
                    float2 _e280 = q;
                    float k = clamp(dot(_e280, sc), 0.0, r_4);
                    float2 _e284 = q;
                    float m_1 = length((_e284 - (sc * k)));
                    d = max(l_3, (m_1 * float(sign(cross_))));
                }
            } else {
                float r_5 = v_4.rg.x;
                float2 q_2 = ((abs((p_2 - v_4.ab.xy)) - v_4.ab.zw) + (r_5).xx);
                box_d = ((length(max(q_2, (0.0).xx)) + min(max(q_2.x, q_2.y), 0.0)) - r_5);
                if (v_4.rg.y > 0.0) {
                    const float2 _e320 = thin(v_4.rg.y, scale_1);
                    alpha = _e320.y;
                    float _e322 = box_d;
                    box_d = (abs(_e322) - _e320.x);
                }
                float _e326 = box_d;
                d = _e326;
            }
        }
    }
    float _e327 = d;
    float px_2 = (_e327 * scale_1);
    float ramp = (1.0 + v_4.dash.w);
    float _e339 = alpha;
    float cover = (clamp((0.5 - (px_2 / ramp)), 0.0, 1.0) * _e339);
    if (v_4.rg.z > 0.0) {
        float k_1 = clamp((1.0 - (max(px_2, 0.0) / (v_4.rg.z * scale_1))), 0.0, 1.0);
        float _e362 = alpha;
        glow = ((((k_1 * k_1) * v_4.rg.w) * _e362) * (1.0 - cover));
    }
    uint _e368 = v_4.u.y;
    c0_ = (float4(_e368 & 0xFF, _e368 >> 8 & 0xFF, _e368 >> 16 & 0xFF, _e368 >> 24) / 255.0);
    uint _e372 = v_4.u.z;
    c1_ = (float4(_e372 & 0xFF, _e372 >> 8 & 0xFF, _e372 >> 16 & 0xFF, _e372 >> 24) / 255.0);
    if (HDR) {
        uint _e377 = v_4.u.w;
        float2 k_2 = ((1.0).xx + ((float2(_e377 & 0xFFFF, _e377 >> 16) / 65535.0) * LIGHT));
        float4 _e384 = c0_;
        float _e389 = c0_.w;
        c0_ = float4((_e384.xyz * k_2.x), _e389);
        float4 _e391 = c1_;
        float _e396 = c1_.w;
        c1_ = float4((_e391.xyz * k_2.y), _e396);
    }
    float4 _e398 = c0_;
    float4 _e399 = c1_;
    float _e400 = t;
    float4 col = lerp(_e398, _e399, _e400);
    float a_2 = (col.w * cover);
    float _e405 = glow;
    float light = (a_2 + (col.w * _e405));
    out_a = a_2;
    if ((flags & ADD) != 0u) {
        out_a = 0.0;
    }
    rgb = col.xyz;
    const bool _e416 = ruin_linear_blend();
    if (_e416) {
        float _e418 = rgb.x;
        const float _e419 = fx_linear(_e418);
        float _e421 = rgb.y;
        const float _e422 = fx_linear(_e421);
        float _e424 = rgb.z;
        const float _e425 = fx_linear(_e424);
        rgb = float3(_e419, _e422, _e425);
    }
    float3 _e427 = rgb;
    float _e429 = out_a;
    return float4((_e427 * light), _e429);
}

#endif // RUIN_FX_HLSL
