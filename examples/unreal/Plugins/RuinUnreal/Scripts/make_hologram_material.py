"""Makes Content/M_RuinHologram.uasset, the material URuinPanelComponent draws a page with. After a change here, delete
that file and run this:

    UnrealEditor-Cmd RuinUnreal.uproject -run=pythonscript -script=Plugins/RuinUnreal/Scripts/make_hologram_material.py
        -EnablePlugins=PythonScriptPlugin,EditorScriptingUtilities
"""

import unreal

CODE = """
// The page is premultiplied and sRGB-encoded, as Ruin blends it; the scene is linear.
float2 At = UV * PageSize.xy;
float2 Apart = float2(Fringe / max(PageSize.x, 1), 0);
float4 L = Texture2DSample(Page, PageSampler, UV - Apart);
float4 C = Texture2DSample(Page, PageSampler, UV);
float4 R = Texture2DSample(Page, PageSampler, UV + Apart);
float3 Cover = float3(L.a, C.a, R.a);
float3 Seen = saturate(float3(L.r, C.g, R.b) / max(Cover, 0.0001));
float3 Light = select(Seen > 0.04045, pow((Seen + 0.055) / 1.055, 2.4), Seen / 12.92) * Cover;
float Alpha = C.a;

// The pointer: a dot in a ring, which closes on it as it presses.
if (Pointer.z > 0)
{
    float D = length(At - Pointer.xy);
    float Soft = max(fwidth(D), 0.75);
    float Ring = lerp(11, 7, Pointer.w);
    float Mark = max(saturate((Ring + 1 - D) / Soft) * saturate((D - Ring + 1) / Soft), saturate((2.5 - D) / Soft));
    Light = lerp(Light, PointerColor.rgb, Mark * PointerColor.a);
    Alpha = max(Alpha, Mark * PointerColor.a);
}

// Scan lines, 3 CSS pixels each, gone where the screen is too coarse for them; and a brighter band that drifts down.
float Fine = saturate(1.6 - fwidth(At.y));
Light *= 1 - ScanLines * Fine * (0.5 + 0.5 * cos(At.y * 2.0943951));
float Band = (frac(UV.y * 0.6 - Time * 0.11) - 0.5) * 9;
Light *= 1 + 0.5 * ScanLines * exp(-Band * Band);

float Jump = frac(sin(floor(Time * 30) * 12.9898) * 43758.5453);
float Sway = 0.5 + 0.5 * sin(Time * 7.3) * sin(Time * 3.1);
Light *= 1 - Flicker * (0.65 * Jump * Jump + 0.35 * Sway);

float2 Edge = saturate(min(UV, 1 - UV) / max(fwidth(UV), 0.000001));
float Shown = Opacity * Edge.x * Edge.y * (Facing > 0 ? 1 : Behind) * Near;
return float4(Light * Brightness * Shown, Alpha * Shown);
"""

lib = unreal.MaterialEditingLibrary
assets = unreal.EditorAssetLibrary
PATH = "/RuinUnreal/M_RuinHologram"

if assets.does_asset_exist(PATH):
    # The plugin's classes have it open, so it can't be made again in place.
    raise RuntimeError("delete Content/M_RuinHologram.uasset first")
material = unreal.AssetToolsHelpers.get_asset_tools().create_asset(
    "M_RuinHologram", "/RuinUnreal", unreal.Material, unreal.MaterialFactoryNew()
)

material.set_editor_property("blend_mode", unreal.BlendMode.BLEND_ALPHA_COMPOSITE)
material.set_editor_property("shading_model", unreal.MaterialShadingModel.MSM_UNLIT)
material.set_editor_property("two_sided", True)
# After the frame is put together from earlier ones, so that text is sharp and leaves no trail as it moves.
material.set_editor_property("translucency_pass", unreal.MaterialTranslucencyPass.MTP_AFTER_MOTION_BLUR)


def make(kind, y, **properties):
    expression = lib.create_material_expression(material, kind, -900, y)
    for name, value in properties.items():
        expression.set_editor_property(name, value)
    return expression


def scalar(name, value, y):
    return make(unreal.MaterialExpressionScalarParameter, y, parameter_name=name, default_value=value)


def vector(name, value, y):
    return make(unreal.MaterialExpressionVectorParameter, y, parameter_name=name, default_value=unreal.LinearColor(*value))


facing = make(unreal.MaterialExpressionDotProduct, 1300)
lib.connect_material_expressions(make(unreal.MaterialExpressionCameraVectorWS, 1300), "", facing, "A")
lib.connect_material_expressions(make(unreal.MaterialExpressionVertexNormalWS, 1400), "", facing, "B")
page = make(unreal.MaterialExpressionTextureObjectParameter, 0, parameter_name="Page")
page.set_editor_property("texture", unreal.load_asset("/Engine/EngineResources/Black"))
page.set_editor_property("sampler_type", unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR)

INPUTS = {
    "UV": (make(unreal.MaterialExpressionTextureCoordinate, -100), ""),
    "Page": (page, ""),
    "PageSize": (vector("PageSize", (1280, 720, 0, 0), 100), "RGBA"),
    "Pointer": (vector("Pointer", (0, 0, 0, 0), 300), "RGBA"),
    "PointerColor": (vector("PointerColor", (1, 1, 1, 1), 500), "RGBA"),
    "Time": (make(unreal.MaterialExpressionTime, 700), ""),
    "Brightness": (scalar("Brightness", 4, 760), ""),
    "Opacity": (scalar("Opacity", 1, 840), ""),
    "ScanLines": (scalar("ScanLines", 0.35, 920), ""),
    "Flicker": (scalar("Flicker", 0.12, 1000), ""),
    "Fringe": (scalar("Fringe", 0.6, 1080), ""),
    "Behind": (scalar("Behind", 0.35, 1160), ""),
    "Facing": (facing, ""),
    # Fades out over the last 2 cm before something solid.
    "Near": (make(unreal.MaterialExpressionDepthFade, 1500, opacity_default=1.0, fade_distance_default=2.0), ""),
}

custom = lib.create_material_expression(material, unreal.MaterialExpressionCustom, -400, 0)
custom.set_editor_property("code", CODE.strip())
custom.set_editor_property("description", "Ruin hologram")
custom.set_editor_property("output_type", unreal.CustomMaterialOutputType.CMOT_FLOAT4)
names = []
for name in INPUTS:
    pin = unreal.CustomInput()
    pin.set_editor_property("input_name", name)
    names.append(pin)
custom.set_editor_property("inputs", names)
for name, (source, output) in INPUTS.items():
    if not lib.connect_material_expressions(source, output, custom, name):
        raise RuntimeError(f"can't connect {name}")


def part(y, prop, **channels):
    mask = lib.create_material_expression(material, unreal.MaterialExpressionComponentMask, -100, y)
    for channel in "rgba":
        mask.set_editor_property(channel, channel in channels)
    lib.connect_material_expressions(custom, "", mask, "")
    lib.connect_material_property(mask, "", prop)


part(0, unreal.MaterialProperty.MP_EMISSIVE_COLOR, r=1, g=1, b=1)
part(200, unreal.MaterialProperty.MP_OPACITY, a=1)

lib.layout_material_expressions(material)
lib.recompile_material(material)
assets.save_loaded_asset(material)
unreal.log("Ruin: made " + PATH)
