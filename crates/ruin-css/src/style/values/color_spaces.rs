//! CSS Color 4 and 5's color spaces: conversions between them through XYZ, and mapping a color outside sRGB's
//! gamut into it the way CSS does (reducing OkLCh chroma until it's within a just-noticeable difference of its
//! clipped self). Ruin draws in sRGB, so every color ends there, converted once as it's parsed. A color brighter than
//! white ([`to_light`]) goes on past 1 there, along sRGB's curve.

/// The spaces a color can be written or mixed in (`color()`'s and `color-mix()`'s `in`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    Srgb,
    SrgbLinear,
    DisplayP3,
    A98Rgb,
    ProphotoRgb,
    Rec2020,
    /// BT.2100's primaries in linear light, 1 being SDR's white (203 cd/m²).
    Rec2100Linear,
    /// BT.2100's perceptual quantizer: 1 is 10,000 cd/m².
    Rec2100Pq,
    /// BT.2100's hybrid log-gamma, as a display of 1,000 cd/m² shows it: white is at 0.75.
    Rec2100Hlg,
    XyzD50,
    XyzD65,
    Lab,
    Lch,
    Oklab,
    Oklch,
    Hsl,
    Hwb,
}

impl Space {
    /// The space a `color()` or `in` names.
    pub fn named(name: &str) -> Option<Space> {
        Some(match name {
            "srgb" => Space::Srgb,
            "srgb-linear" => Space::SrgbLinear,
            "display-p3" => Space::DisplayP3,
            "a98-rgb" => Space::A98Rgb,
            "prophoto-rgb" => Space::ProphotoRgb,
            "rec2020" => Space::Rec2020,
            "rec2100-linear" => Space::Rec2100Linear,
            "rec2100-pq" => Space::Rec2100Pq,
            "rec2100-hlg" => Space::Rec2100Hlg,
            "xyz" | "xyz-d65" => Space::XyzD65,
            "xyz-d50" => Space::XyzD50,
            "lab" => Space::Lab,
            "lch" => Space::Lch,
            "oklab" => Space::Oklab,
            "oklch" => Space::Oklch,
            "hsl" => Space::Hsl,
            "hwb" => Space::Hwb,
            _ => return None,
        })
    }

    /// Whether `color()` takes it: the rectangular spaces with no function of their own.
    pub fn in_color_function(self) -> bool {
        matches!(
            self,
            Space::Srgb
                | Space::SrgbLinear
                | Space::DisplayP3
                | Space::A98Rgb
                | Space::ProphotoRgb
                | Space::Rec2020
                | Space::Rec2100Linear
                | Space::Rec2100Pq
                | Space::Rec2100Hlg
                | Space::XyzD50
                | Space::XyzD65
        )
    }

    /// Whether colors can be mixed in it: BT.2100's curves are for signals, not for mixing.
    pub fn mixes(self) -> bool {
        !matches!(self, Space::Rec2100Pq | Space::Rec2100Hlg)
    }

    /// Which of its three channels is a hue, if one is.
    pub fn hue(self) -> Option<usize> {
        match self {
            Space::Lch | Space::Oklch => Some(2),
            Space::Hsl | Space::Hwb => Some(0),
            _ => None,
        }
    }

    /// Its channels' names, for relative colors (`oklch(from x l c h)`).
    pub fn channels(self) -> [&'static str; 3] {
        match self {
            Space::Srgb => ["r", "g", "b"],
            Space::Hsl => ["h", "s", "l"],
            Space::Hwb => ["h", "w", "b"],
            Space::Lab | Space::Oklab => ["l", "a", "b"],
            Space::Lch | Space::Oklch => ["l", "c", "h"],
            Space::XyzD50 | Space::XyzD65 => ["x", "y", "z"],
            _ => ["r", "g", "b"],
        }
    }
}

type V3 = [f64; 3];

fn mul(m: &[[f64; 3]; 3], v: V3) -> V3 {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// sRGB's transfer function and its inverse (the same curve serves Display P3), keeping the sign.
fn srgb_to_linear(c: f64) -> f64 {
    let a = c.abs();
    let v = if a <= 0.04045 {
        a / 12.92
    } else {
        ((a + 0.055) / 1.055).powf(2.4)
    };
    v.copysign(c)
}

fn linear_to_srgb(c: f64) -> f64 {
    let a = c.abs();
    let v = if a <= 0.0031308 {
        a * 12.92
    } else {
        1.055 * a.powf(1.0 / 2.4) - 0.055
    };
    v.copysign(c)
}

/// The luminance of SDR's white in BT.2100's curves, in cd/m² (CSS Color HDR's reference white, as BT.2408's).
const WHITE_NITS: f64 = 203.0;

/// PQ (SMPTE ST 2084) signal to linear light, 1 being SDR's white, and back.
pub fn pq_to_linear(v: f64) -> f64 {
    let p = v.clamp(0.0, 1.0).powf(1.0 / PQ_M2);
    ((p - PQ_C1).max(0.0) / (PQ_C2 - PQ_C3 * p)).powf(1.0 / PQ_M1) * 10_000.0 / WHITE_NITS
}

fn linear_to_pq(v: f64) -> f64 {
    let y = (v.max(0.0) * WHITE_NITS / 10_000.0).min(1.0).powf(PQ_M1);
    ((PQ_C1 + PQ_C2 * y) / (1.0 + PQ_C3 * y)).powf(PQ_M2)
}

const PQ_M1: f64 = 1305.0 / 8192.0;
const PQ_M2: f64 = 2523.0 / 32.0;
const PQ_C1: f64 = 107.0 / 128.0;
const PQ_C2: f64 = 2413.0 / 128.0;
const PQ_C3: f64 = 2392.0 / 128.0;

/// The display HLG's scene light is shown on, in cd/m², and the gamma that goes with it (BT.2100's reference).
const HLG_NITS: f64 = 1000.0;
const HLG_GAMMA: f64 = 1.2;
const HLG_A: f64 = 0.178_832_77;
const HLG_B: f64 = 1.0 - 4.0 * HLG_A;
const HLG_C: f64 = 0.559_910_73;

/// BT.2020's luminance.
fn luma2020(c: V3) -> f64 {
    0.2627 * c[0] + 0.678 * c[1] + 0.0593 * c[2]
}

/// An HLG channel as the scene's light, up to 1.
pub fn hlg_scene(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.5 {
        v * v / 3.0
    } else {
        (((v - HLG_C) / HLG_A).exp() + HLG_B) / 12.0
    }
}

/// The scene's light as the display shows it, 1 being SDR's white: what it does to one channel goes by all three.
pub fn hlg_shown(scene: V3) -> V3 {
    let y = luma2020(scene);
    let k = if y > 0.0 {
        y.powf(HLG_GAMMA - 1.0) * HLG_NITS / WHITE_NITS
    } else {
        0.0
    };
    scene.map(|v| v * k)
}

/// HLG signal to linear light, 1 being SDR's white, and back.
fn hlg_to_linear(c: V3) -> V3 {
    hlg_shown(c.map(hlg_scene))
}

fn linear_to_hlg(c: V3) -> V3 {
    let shown = c.map(|v| v.max(0.0) * WHITE_NITS / HLG_NITS);
    let y = luma2020(shown);
    let k = if y > 0.0 {
        y.powf((1.0 - HLG_GAMMA) / HLG_GAMMA)
    } else {
        0.0
    };
    shown.map(|v| {
        let v = (v * k).min(1.0);
        if v <= 1.0 / 12.0 {
            (3.0 * v).sqrt()
        } else {
            HLG_A * (12.0 * v - HLG_B).ln() + HLG_C
        }
    })
}

const SRGB_TO_XYZ: [[f64; 3]; 3] = [
    [506752.0 / 1228815.0, 87881.0 / 245763.0, 12673.0 / 70218.0],
    [87098.0 / 409605.0, 175762.0 / 245763.0, 12673.0 / 175545.0],
    [7918.0 / 409605.0, 87881.0 / 737289.0, 1001167.0 / 1053270.0],
];
const XYZ_TO_SRGB: [[f64; 3]; 3] = [
    [12831.0 / 3959.0, -329.0 / 214.0, -1974.0 / 3959.0],
    [-851781.0 / 878810.0, 1648619.0 / 878810.0, 36519.0 / 878810.0],
    [705.0 / 12673.0, -2585.0 / 12673.0, 705.0 / 667.0],
];
const P3_TO_XYZ: [[f64; 3]; 3] = [
    [608311.0 / 1250200.0, 189793.0 / 714400.0, 198249.0 / 1000160.0],
    [35783.0 / 156275.0, 247089.0 / 357200.0, 198249.0 / 2500400.0],
    [0.0, 32229.0 / 714400.0, 5220557.0 / 5000800.0],
];
const XYZ_TO_P3: [[f64; 3]; 3] = [
    [446124.0 / 178915.0, -333277.0 / 357830.0, -72051.0 / 178915.0],
    [-14852.0 / 17905.0, 63121.0 / 35810.0, 423.0 / 17905.0],
    [11844.0 / 330415.0, -50337.0 / 660830.0, 316169.0 / 330415.0],
];
const A98_TO_XYZ: [[f64; 3]; 3] = [
    [573536.0 / 994567.0, 263643.0 / 1420810.0, 187206.0 / 994567.0],
    [591459.0 / 1989134.0, 6239551.0 / 9945670.0, 374412.0 / 4972835.0],
    [53769.0 / 1989134.0, 351524.0 / 4972835.0, 4929758.0 / 4972835.0],
];
const XYZ_TO_A98: [[f64; 3]; 3] = [
    [1829569.0 / 896150.0, -506331.0 / 896150.0, -308931.0 / 896150.0],
    [-851781.0 / 878810.0, 1648619.0 / 878810.0, 36519.0 / 878810.0],
    [16779.0 / 1248040.0, -147721.0 / 1248040.0, 1266979.0 / 1248040.0],
];
const REC2020_TO_XYZ: [[f64; 3]; 3] = [
    [
        63426534.0 / 99577255.0,
        20160776.0 / 139408157.0,
        47086771.0 / 278816314.0,
    ],
    [
        26158966.0 / 99577255.0,
        472592308.0 / 697040785.0,
        8267143.0 / 139408157.0,
    ],
    [0.0, 19567812.0 / 697040785.0, 295819943.0 / 278816314.0],
];
const XYZ_TO_REC2020: [[f64; 3]; 3] = [
    [
        30757411.0 / 17917100.0,
        -6372589.0 / 17917100.0,
        -4539589.0 / 17917100.0,
    ],
    [-19765991.0 / 29648200.0, 47925759.0 / 29648200.0, 467509.0 / 29648200.0],
    [792561.0 / 44930125.0, -1921689.0 / 44930125.0, 42328811.0 / 44930125.0],
];
// ProPhoto is D50.
const PROPHOTO_TO_XYZ50: [[f64; 3]; 3] = [
    [0.7977666449006423, 0.13518129740053308, 0.0313477341283922],
    [0.2880748288194013, 0.711835234241873, 0.00008993693872564],
    [0.0, 0.0, 0.8251046025104602],
];
const XYZ50_TO_PROPHOTO: [[f64; 3]; 3] = [
    [1.3457868816471583, -0.25557208737979464, -0.05110186497554526],
    [-0.5446307051249019, 1.5082477428451468, 0.02052744743642139],
    [0.0, 0.0, 1.2119675456389452],
];
// Bradford chromatic adaptation between D65 and D50.
const D65_TO_D50: [[f64; 3]; 3] = [
    [1.0479297925449969, 0.022946870601609652, -0.05019226628920524],
    [0.02962780877005599, 0.9904344267538799, -0.017073799063418826],
    [-0.009243040646204504, 0.015055191490298152, 0.7518742814281371],
];
const D50_TO_D65: [[f64; 3]; 3] = [
    [0.955473421488075, -0.02309845494876471, 0.06325924320057072],
    [-0.0283697093338637, 1.0099953980813041, 0.021041441191917323],
    [0.012314014864481998, -0.020507649298898964, 1.330365926242124],
];
const D50: V3 = [0.3457 / 0.3585, 1.0, (1.0 - 0.3457 - 0.3585) / 0.3585];
// Oklab.
const XYZ_TO_LMS: [[f64; 3]; 3] = [
    [0.819022437996703, 0.3619062600528904, -0.1288737815209879],
    [0.0329836539323885, 0.9292868615863434, 0.0361446663506424],
    [0.0481771893596242, 0.2642395317527308, 0.6335478284694309],
];
const LMS_TO_XYZ: [[f64; 3]; 3] = [
    [1.2268798758459243, -0.5578149944602171, 0.2813910456659647],
    [-0.0405757452148008, 1.112286803280317, -0.0717110580655164],
    [-0.0763729366746601, -0.4214933324022432, 1.5869240198367816],
];
const LMS_TO_OKLAB: [[f64; 3]; 3] = [
    [0.210454268309314, 0.7936177747023054, -0.0040720430116193],
    [1.9779985324311684, -2.42859224204858, 0.450593709617411],
    [0.0259040424655478, 0.7827717124575296, -0.8086757549230774],
];
const OKLAB_TO_LMS: [[f64; 3]; 3] = [
    [1.0, 0.3963377773761749, 0.2158037573099136],
    [1.0, -0.1055613458156586, -0.0638541728258133],
    [1.0, -0.0894841775298119, -1.2914855480194092],
];

fn polar(lab: V3) -> V3 {
    let c = (lab[1] * lab[1] + lab[2] * lab[2]).sqrt();
    let h = lab[2].atan2(lab[1]).to_degrees().rem_euclid(360.0);
    [lab[0], c, h]
}

fn rectangular(lch: V3) -> V3 {
    let h = lch[2].to_radians();
    [lch[0], lch[1] * h.cos(), lch[1] * h.sin()]
}

fn hsl_to_srgb([h, s, l]: V3) -> V3 {
    let (s, l) = (s / 100.0, l / 100.0);
    let f = |n: f64| {
        let k = (n + h / 30.0).rem_euclid(12.0);
        let a = s * l.min(1.0 - l);
        l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    [f(0.0), f(8.0), f(4.0)]
}

fn srgb_to_hsl([r, g, b]: V3) -> V3 {
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    let d = max - min;
    let (mut h, mut s) = (f64::NAN, 0.0);
    if d > 1e-9 {
        s = if l <= 0.0 || l >= 1.0 {
            0.0
        } else {
            (max - l) / l.min(1.0 - l)
        };
        h = if max == r {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        } * 60.0;
    }
    // A negative saturation (out of gamut) turns the hue around.
    if s < 0.0 {
        h += 180.0;
        s = s.abs();
    }
    [if h.is_nan() { 0.0 } else { h.rem_euclid(360.0) }, s * 100.0, l * 100.0]
}

fn hwb_to_srgb([h, w, b]: V3) -> V3 {
    let (w, b) = (w / 100.0, b / 100.0);
    if w + b >= 1.0 {
        let gray = w / (w + b);
        return [gray; 3];
    }
    hsl_to_srgb([h, 100.0, 50.0]).map(|c| c * (1.0 - w - b) + w)
}

fn srgb_to_hwb(rgb: V3) -> V3 {
    let h = srgb_to_hsl(rgb)[0];
    let w = rgb[0].min(rgb[1]).min(rgb[2]);
    let b = 1.0 - rgb[0].max(rgb[1]).max(rgb[2]);
    [h, w * 100.0, b * 100.0]
}

/// `c`, in `space`, as D65 XYZ.
pub fn to_xyz(space: Space, c: V3) -> V3 {
    match space {
        Space::Srgb => mul(&SRGB_TO_XYZ, c.map(srgb_to_linear)),
        Space::SrgbLinear => mul(&SRGB_TO_XYZ, c),
        Space::DisplayP3 => mul(&P3_TO_XYZ, c.map(srgb_to_linear)),
        Space::A98Rgb => mul(&A98_TO_XYZ, c.map(|v| v.abs().powf(563.0 / 256.0).copysign(v))),
        Space::ProphotoRgb => {
            let lin = c.map(|v| {
                let a = v.abs();
                (if a <= 16.0 / 512.0 { a / 16.0 } else { a.powf(1.8) }).copysign(v)
            });
            mul(&D50_TO_D65, mul(&PROPHOTO_TO_XYZ50, lin))
        }
        Space::Rec2020 => {
            let (a, b) = (1.09929682680944, 0.018053968510807);
            let lin = c.map(|v| {
                let x = v.abs();
                (if x < b * 4.5 {
                    x / 4.5
                } else {
                    ((x + a - 1.0) / a).powf(1.0 / 0.45)
                })
                .copysign(v)
            });
            mul(&REC2020_TO_XYZ, lin)
        }
        Space::Rec2100Linear => mul(&REC2020_TO_XYZ, c),
        Space::Rec2100Pq => mul(&REC2020_TO_XYZ, c.map(pq_to_linear)),
        Space::Rec2100Hlg => mul(&REC2020_TO_XYZ, hlg_to_linear(c)),
        Space::XyzD65 => c,
        Space::XyzD50 => mul(&D50_TO_D65, c),
        Space::Lab => mul(&D50_TO_D65, lab_to_xyz50(c)),
        Space::Lch => mul(&D50_TO_D65, lab_to_xyz50(rectangular(c))),
        Space::Oklab => oklab_to_xyz(c),
        Space::Oklch => oklab_to_xyz(rectangular(c)),
        Space::Hsl => to_xyz(Space::Srgb, hsl_to_srgb(c)),
        Space::Hwb => to_xyz(Space::Srgb, hwb_to_srgb(c)),
    }
}

/// D65 XYZ `xyz` in `space`.
pub fn from_xyz(space: Space, xyz: V3) -> V3 {
    match space {
        Space::Srgb => mul(&XYZ_TO_SRGB, xyz).map(linear_to_srgb),
        Space::SrgbLinear => mul(&XYZ_TO_SRGB, xyz),
        Space::DisplayP3 => mul(&XYZ_TO_P3, xyz).map(linear_to_srgb),
        Space::A98Rgb => mul(&XYZ_TO_A98, xyz).map(|v| v.abs().powf(256.0 / 563.0).copysign(v)),
        Space::ProphotoRgb => mul(&XYZ50_TO_PROPHOTO, mul(&D65_TO_D50, xyz)).map(|v| {
            let a = v.abs();
            (if a >= 1.0 / 512.0 { a.powf(1.0 / 1.8) } else { 16.0 * a }).copysign(v)
        }),
        Space::Rec2020 => {
            let (a, b) = (1.09929682680944, 0.018053968510807);
            mul(&XYZ_TO_REC2020, xyz).map(|v| {
                let x = v.abs();
                (if x > b { a * x.powf(0.45) - (a - 1.0) } else { 4.5 * x }).copysign(v)
            })
        }
        Space::Rec2100Linear => mul(&XYZ_TO_REC2020, xyz),
        Space::Rec2100Pq => mul(&XYZ_TO_REC2020, xyz).map(linear_to_pq),
        Space::Rec2100Hlg => linear_to_hlg(mul(&XYZ_TO_REC2020, xyz)),
        Space::XyzD65 => xyz,
        Space::XyzD50 => mul(&D65_TO_D50, xyz),
        Space::Lab => xyz50_to_lab(mul(&D65_TO_D50, xyz)),
        Space::Lch => polar(xyz50_to_lab(mul(&D65_TO_D50, xyz))),
        Space::Oklab => xyz_to_oklab(xyz),
        Space::Oklch => polar(xyz_to_oklab(xyz)),
        Space::Hsl => srgb_to_hsl(from_xyz(Space::Srgb, xyz)),
        Space::Hwb => srgb_to_hwb(from_xyz(Space::Srgb, xyz)),
    }
}

const KAPPA: f64 = 24389.0 / 27.0;
const EPSILON: f64 = 216.0 / 24389.0;

fn lab_to_xyz50([l, a, b]: V3) -> V3 {
    let f1 = (l + 16.0) / 116.0;
    let f0 = a / 500.0 + f1;
    let f2 = f1 - b / 200.0;
    let x = if f0.powi(3) > EPSILON {
        f0.powi(3)
    } else {
        (116.0 * f0 - 16.0) / KAPPA
    };
    let y = if l > KAPPA * EPSILON {
        ((l + 16.0) / 116.0).powi(3)
    } else {
        l / KAPPA
    };
    let z = if f2.powi(3) > EPSILON {
        f2.powi(3)
    } else {
        (116.0 * f2 - 16.0) / KAPPA
    };
    [x * D50[0], y * D50[1], z * D50[2]]
}

fn xyz50_to_lab(xyz: V3) -> V3 {
    let f = |i: usize| {
        let v = xyz[i] / D50[i];
        if v > EPSILON {
            v.cbrt()
        } else {
            (KAPPA * v + 16.0) / 116.0
        }
    };
    let (f0, f1, f2) = (f(0), f(1), f(2));
    [116.0 * f1 - 16.0, 500.0 * (f0 - f1), 200.0 * (f1 - f2)]
}

fn oklab_to_xyz(lab: V3) -> V3 {
    mul(&LMS_TO_XYZ, mul(&OKLAB_TO_LMS, lab).map(|v| v * v * v))
}

fn xyz_to_oklab(xyz: V3) -> V3 {
    mul(&LMS_TO_OKLAB, mul(&XYZ_TO_LMS, xyz).map(f64::cbrt))
}

/// `c` in `from` as `to` has it.
pub fn convert(from: Space, to: Space, c: V3) -> V3 {
    if from == to {
        return c;
    }
    // Within sRGB's own forms, directly: through XYZ, white comes back a hair off grey, and HSL's saturation
    // divides by how far its lightness is from white.
    let direct = |s: Space| matches!(s, Space::Srgb | Space::Hsl | Space::Hwb);
    if direct(from) && direct(to) {
        let rgb = match from {
            Space::Hsl => hsl_to_srgb(c),
            Space::Hwb => hwb_to_srgb(c),
            _ => c,
        };
        return match to {
            Space::Hsl => srgb_to_hsl(rgb),
            Space::Hwb => srgb_to_hwb(rgb),
            _ => rgb,
        };
    }
    from_xyz(to, to_xyz(from, c))
}

/// `c`, in `space`, as sRGB within its gamut: as it is when it's in, else mapped as CSS Color 4 says (OkLCh
/// chroma reduced, by halving, until clipping it moves it less than a just-noticeable difference).
pub fn to_srgb_gamut(space: Space, c: V3) -> V3 {
    let rgb = convert(space, Space::Srgb, c);
    const EPS: f64 = 1e-5;
    if rgb.iter().all(|&v| (-EPS..=1.0 + EPS).contains(&v)) {
        return rgb.map(|v| v.clamp(0.0, 1.0));
    }
    let lch = convert(space, Space::Oklch, c);
    if lch[0] >= 1.0 {
        return [1.0; 3];
    }
    if lch[0] <= 0.0 {
        return [0.0; 3];
    }
    let clip = |c: V3| c.map(|v| v.clamp(0.0, 1.0));
    let delta = |a: V3, b: V3| {
        let (a, b) = (
            convert(Space::Srgb, Space::Oklab, a),
            convert(Space::Srgb, Space::Oklab, b),
        );
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    };
    const JND: f64 = 0.02;
    let (mut lo, mut hi) = (0.0, lch[1]);
    let mut current = convert(Space::Oklch, Space::Srgb, lch);
    let clipped = clip(current);
    if delta(clipped, current) < JND {
        return clipped;
    }
    let mut min_in = true;
    while hi - lo > 1e-4 {
        let chroma = (lo + hi) / 2.0;
        current = convert(Space::Oklch, Space::Srgb, [lch[0], chroma, lch[2]]);
        let inside = current.iter().all(|&v| (-EPS..=1.0 + EPS).contains(&v));
        if min_in && inside {
            lo = chroma;
            continue;
        }
        let clipped = clip(current);
        let e = delta(clipped, current);
        if e < JND {
            if JND - e < 1e-4 {
                return clipped;
            }
            min_in = false;
            lo = chroma;
        } else {
            hi = chroma;
        }
    }
    clip(current)
}

/// How many times as bright as SDR's white `c`'s brightest channel is, in linear light in `space`'s own primaries
/// (sRGB's, for a space with none): over 1, it's past white, however vivid it is. A color that's only outside sRGB's
/// gamut isn't.
fn brightness(space: Space, c: V3) -> f64 {
    let linear = match space {
        Space::SrgbLinear | Space::Rec2100Linear => c,
        Space::Srgb | Space::DisplayP3 => c.map(srgb_to_linear),
        Space::A98Rgb => c.map(|v| v.max(0.0).powf(563.0 / 256.0)),
        Space::ProphotoRgb => c.map(|v| v.max(0.0).powf(1.8)),
        Space::Rec2020 | Space::Rec2100Pq | Space::Rec2100Hlg => mul(&XYZ_TO_REC2020, to_xyz(space, c)),
        _ => mul(&XYZ_TO_SRGB, to_xyz(space, c)),
    };
    linear[0].max(linear[1]).max(linear[2])
}

/// `c`, in `space`, in sRGB: as [`to_srgb_gamut`] has it, unless it's brighter than white. Then it's the color it is at
/// white's brightness, mapped into the gamut the same way, made that many times as bright again: its channels go past 1
/// along sRGB's curve, and none is below 0.
pub fn to_light(space: Space, c: V3) -> V3 {
    /// How far past white a color goes before it's taken as past it: conversions are this inexact.
    const EPS: f64 = 1e-4;
    let k = brightness(space, c);
    // NaN too: nothing's as bright as that.
    if !(k > 1.0 + EPS && k.is_finite()) {
        return to_srgb_gamut(space, c);
    }
    let at_white = to_srgb_gamut(Space::XyzD65, to_xyz(space, c).map(|v| v / k));
    at_white.map(|v| linear_to_srgb(srgb_to_linear(v) * k.min(MAX_LIGHT)))
}

/// The brightest a color is, in SDR whites: PQ's 10,000 cd/m² is 49 of them.
const MAX_LIGHT: f64 = 128.0;
