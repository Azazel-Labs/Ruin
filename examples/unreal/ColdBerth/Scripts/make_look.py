"""Makes Content/Berth, the ship's materials (BerthLook.h names them). Run it after a change here:

    UnrealEditor-Cmd ColdBerth.uproject -run=pythonscript -script=Scripts/make_look.py
        -EnablePlugins=PythonScriptPlugin,EditorScriptingUtilities
"""

import unreal

lib = unreal.MaterialEditingLibrary
assets = unreal.EditorAssetLibrary
tools = unreal.AssetToolsHelpers.get_asset_tools()
FOLDER = "/Game/Berth"

NOISE = """
struct FNoise
{
    float Hash(float3 P) { P = frac(P * 0.3183099 + 0.1); P *= 17; return frac(P.x * P.y * P.z * (P.x + P.y + P.z)); }
    float At(float3 P)
    {
        float3 I = floor(P), F = frac(P);
        F = F * F * (3 - 2 * F);
        return lerp(lerp(lerp(Hash(I), Hash(I + float3(1, 0, 0)), F.x), lerp(Hash(I + float3(0, 1, 0)), Hash(I + float3(1, 1, 0)), F.x), F.y),
            lerp(lerp(Hash(I + float3(0, 0, 1)), Hash(I + float3(1, 0, 1)), F.x), lerp(Hash(I + float3(0, 1, 1)), Hash(I + float3(1, 1, 1)), F.x), F.y), F.z);
    }
    float Deep(float3 P) { return At(P) * 0.5 + At(P * 2.1) * 0.27 + At(P * 4.3) * 0.15 + At(P * 9.1) * 0.08; }
} N;
"""

# Painted metal that's been used: grime in patches, streaks down the walls, and bare metal where it's worn.
DECK = NOISE + """
float3 P = Where + 1000;
float Grime = smoothstep(0.35, 0.75, N.Deep(P * 0.021));
float Streak = smoothstep(0.45, 0.8, N.Deep(P * float3(0.09, 0.09, 0.006)));
float Bare = smoothstep(0.7, 0.74, N.Deep(P * 0.09)) * Wear;
float Stripe = Striped * step(0.5, frac((Where.x + Where.y + Where.z) / 22));
float3 Paint = lerp(Color.rgb, float3(0.012, 0.012, 0.013), Stripe);
Paint *= lerp(1, 0.45, Grime * 0.7 + Streak * 0.3);
float3 Base = lerp(Paint, float3(0.2, 0.2, 0.2), Bare);
return float4(Base, saturate(Rough + Grime * 0.22 - Bare * 0.12 + (N.At(P * 0.6) - 0.5) * 0.08));
"""

GHOST = """
float Rim = pow(1 - saturate(abs(dot(normalize(Normal), normalize(Eye)))), 1.7);
float Line = 0.72 + 0.28 * cos(Where.z * 7.5 - Time * 5);
float Sweep = exp(-pow((frac(Where.z * 0.035 - Time * 0.25) - 0.5) * 12, 2));
return Color.rgb * (0.09 + Rim * 1.25 + Sweep * 0.35) * Line * Strength;
"""


def fresh(name, factory, kind):
    path = f"{FOLDER}/{name}"
    if assets.does_asset_exist(path):
        return assets.load_asset(path)
    return tools.create_asset(name, FOLDER, kind, factory)


def material(name, code, inputs, output, properties):
    made = fresh(name, unreal.MaterialFactoryNew(), unreal.Material)
    lib.delete_all_material_expressions(made)
    for key, value in properties.items():
        made.set_editor_property(key, value)
    custom = lib.create_material_expression(made, unreal.MaterialExpressionCustom, -300, 0)
    custom.set_editor_property("code", code.strip())
    custom.set_editor_property("output_type", output)
    pins, sources = [], {}
    for index, (pin_name, (kind, settings)) in enumerate(inputs.items()):
        source = lib.create_material_expression(made, kind, -700, index * 160)
        for key, value in settings.items():
            source.set_editor_property(key, value)
        pin = unreal.CustomInput()
        pin.set_editor_property("input_name", pin_name)
        pins.append(pin)
        sources[pin_name] = source
    custom.set_editor_property("inputs", pins)
    for pin_name, source in sources.items():
        if not lib.connect_material_expressions(source, "", custom, pin_name):
            raise RuntimeError(f"{name}: can't connect {pin_name}")
    return made, custom


def scalar(name, value):
    return unreal.MaterialExpressionScalarParameter, {"parameter_name": name, "default_value": value}


def color(value):
    return unreal.MaterialExpressionVectorParameter, {"parameter_name": "Color", "default_value": unreal.LinearColor(*value, 1)}


def mask(made, source, channels, y):
    part = lib.create_material_expression(made, unreal.MaterialExpressionComponentMask, 0, y)
    for channel in "rgba":
        part.set_editor_property(channel, channel in channels)
    lib.connect_material_expressions(source, "", part, "")
    return part


def done(made):
    lib.recompile_material(made)
    assets.save_loaded_asset(made)


WHERE = (unreal.MaterialExpressionWorldPosition, {})
P = unreal.MaterialProperty

deck, out = material(
    "M_Deck",
    DECK,
    {"Where": WHERE, "Color": color((0.1, 0.11, 0.12)), "Rough": scalar("Rough", 0.45), "Wear": scalar("Wear", 1), "Striped": scalar("Striped", 0)},
    unreal.CustomMaterialOutputType.CMOT_FLOAT4,
    {"used_with_instanced_static_meshes": True},
)
lib.connect_material_property(mask(deck, out, "rgb", 0), "", P.MP_BASE_COLOR)
lib.connect_material_property(mask(deck, out, "a", 150), "", P.MP_ROUGHNESS)
metal = lib.create_material_expression(deck, unreal.MaterialExpressionScalarParameter, 0, 300)
metal.set_editor_property("parameter_name", "Metal")
metal.set_editor_property("default_value", 0.6)
lib.connect_material_property(metal, "", P.MP_METALLIC)
done(deck)

light, out = material(
    "M_Light",
    "return Color.rgb * Strength;",
    {"Color": color((1, 1, 1)), "Strength": scalar("Strength", 10)},
    unreal.CustomMaterialOutputType.CMOT_FLOAT3,
    {"used_with_instanced_static_meshes": True, "shading_model": unreal.MaterialShadingModel.MSM_UNLIT},
)
lib.connect_material_property(out, "", P.MP_EMISSIVE_COLOR)
done(light)

ghost, out = material(
    "M_Ghost",
    GHOST,
    {
        "Where": WHERE,
        "Normal": (unreal.MaterialExpressionPixelNormalWS, {}),
        "Eye": (unreal.MaterialExpressionCameraVectorWS, {}),
        "Time": (unreal.MaterialExpressionTime, {}),
        "Color": color((0.28, 0.85, 1)),
        "Strength": scalar("Strength", 2.2),
    },
    unreal.CustomMaterialOutputType.CMOT_FLOAT3,
    {
        "shading_model": unreal.MaterialShadingModel.MSM_UNLIT,
        "blend_mode": unreal.BlendMode.BLEND_ADDITIVE,
        "translucency_pass": unreal.MaterialTranslucencyPass.MTP_AFTER_MOTION_BLUR,
    },
)
lib.connect_material_property(out, "", P.MP_EMISSIVE_COLOR)
done(ghost)


def instance(name, parent, rgb=None, **scalars):
    made = fresh(name, unreal.MaterialInstanceConstantFactoryNew(), unreal.MaterialInstanceConstant)
    lib.set_material_instance_parent(made, parent)
    if rgb:
        lib.set_material_instance_vector_parameter_value(made, "Color", unreal.LinearColor(*rgb, 1))
    for key, value in scalars.items():
        lib.set_material_instance_scalar_parameter_value(made, key, value)
    lib.update_material_instance(made)
    assets.save_loaded_asset(made)
    return made


instance("MI_Hull", deck, (0.075, 0.088, 0.1), Rough=0.42, Metal=0.35, Wear=0.55)
instance("MI_Trim", deck, (0.03, 0.032, 0.036), Rough=0.38, Metal=0.7, Wear=0.35)
instance("MI_Floor", deck, (0.065, 0.068, 0.072), Rough=0.26, Metal=0.65, Wear=0.5)
instance("MI_Hazard", deck, (0.55, 0.27, 0.03), Rough=0.5, Metal=0.1, Wear=0.6, Striped=1)
instance("MI_LightCold", light, (0.5, 0.85, 1), Strength=9)
instance("MI_LightWarm", light, (1, 0.45, 0.12), Strength=9)
instance("MI_LightRed", light, (1, 0.06, 0.03), Strength=24)

# The pilot's suit: Epic's mannequin in dark paint, with its own lights off.
for slot in (1, 2):
    manny = assets.load_asset(f"/Game/Characters/Mannequins/Materials/Manny/MI_Manny_0{slot}_New")
    suit = instance(f"MI_Suit{slot}", manny, MetalPaintMetallic=0.55, MetalPaintRoughness=0.42, EmissivePower=0)
    lib.set_material_instance_vector_parameter_value(suit, "Paint Tint", unreal.LinearColor(0.035, 0.045, 0.055, 1))
    lib.set_material_instance_vector_parameter_value(suit, "LogoTint", unreal.LinearColor(0.02, 0.02, 0.02, 1))
    lib.update_material_instance(suit)
    assets.save_loaded_asset(suit)
unreal.log("Berth: made " + FOLDER)
