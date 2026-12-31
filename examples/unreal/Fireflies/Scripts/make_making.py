"""Makes Content/Making: the materials of the film about how the menu works (Source/Fireflies/Making). Run it as make_look.py.

It also copies Cascadia Mono, which the film's code is written in, from Windows. Without it the code is in Ruin's own font."""

import os
import shutil

import unreal

FONT = os.path.join(os.environ.get("WINDIR", ""), "Fonts", "CascadiaMono.ttf")
if os.path.exists(FONT):
    shutil.copy(FONT, os.path.join(unreal.Paths.project_dir(), "Pages", "Making"))

lib = unreal.MaterialEditingLibrary
assets = unreal.EditorAssetLibrary
tools = unreal.AssetToolsHelpers.get_asset_tools()
FOLDER = "/Game/Making"
unreal.AssetRegistryHelpers.get_asset_registry().scan_paths_synchronous([FOLDER], True)

P = unreal.MaterialProperty
F3 = unreal.CustomMaterialOutputType.CMOT_FLOAT3
F4 = unreal.CustomMaterialOutputType.CMOT_FLOAT4
F1 = unreal.CustomMaterialOutputType.CMOT_FLOAT1
UNLIT = unreal.MaterialShadingModel.MSM_UNLIT
BLACK = unreal.load_asset("/Engine/EngineResources/Black")


def material(name, properties):
    path = f"{FOLDER}/{name}"
    made = assets.load_asset(path) if assets.does_asset_exist(path) else tools.create_asset(name, FOLDER, unreal.Material, unreal.MaterialFactoryNew())
    lib.delete_all_material_expressions(made)
    for key, value in properties.items():
        made.set_editor_property(key, value)
    return made


def custom(made, code, inputs, output, y=0):
    node = lib.create_material_expression(made, unreal.MaterialExpressionCustom, -300, y)
    node.set_editor_property("code", code.strip())
    node.set_editor_property("output_type", output)
    pins, sources = [], {}
    for index, (pin_name, (kind, settings, from_pin)) in enumerate(inputs.items()):
        source = lib.create_material_expression(made, kind, -700, y + index * 160)
        for key, value in settings.items():
            source.set_editor_property(key, value)
        pin = unreal.CustomInput()
        pin.set_editor_property("input_name", pin_name)
        pins.append(pin)
        sources[pin_name] = (source, from_pin)
    node.set_editor_property("inputs", pins)
    for pin_name, (source, from_pin) in sources.items():
        if not lib.connect_material_expressions(source, from_pin, node, pin_name):
            raise RuntimeError(f"{made.get_name()}: can't connect {pin_name}")
    return node


def scalar(name, value):
    return unreal.MaterialExpressionScalarParameter, {"parameter_name": name, "default_value": value}, ""


def vector(name, value):
    return unreal.MaterialExpressionVectorParameter, {"parameter_name": name, "default_value": unreal.LinearColor(*value)}, "RGBA"


def picture(name):
    return unreal.MaterialExpressionTextureObjectParameter, {"parameter_name": name, "texture": BLACK, "sampler_type": unreal.MaterialSamplerType.SAMPLERTYPE_LINEAR_COLOR}, ""


def uv(index):
    return unreal.MaterialExpressionTextureCoordinate, {"coordinate_index": index}, ""


def mine(index):
    return unreal.MaterialExpressionPerInstanceCustomData, {"data_index": index}, ""


def to(made, node, *properties):
    for each in properties:
        lib.connect_material_property(node, "", each)


def number(made, value, prop, y):
    node = lib.create_material_expression(made, unreal.MaterialExpressionConstant, 0, y)
    node.set_editor_property("r", value)
    to(made, node, prop)


def mask(made, source, channels, prop, y):
    part = lib.create_material_expression(made, unreal.MaterialExpressionComponentMask, 0, y)
    for channel in "rgba":
        part.set_editor_property(channel, channel in channels)
    lib.connect_material_expressions(source, "", part, "")
    to(made, part, prop)


def done(made):
    for problem in lib.recompile_material(made):
        unreal.log_error(f"Making: {made.get_name()}: {problem}")
    assets.save_loaded_asset(made)


WHERE = (unreal.MaterialExpressionWorldPosition, {}, "")
NORMAL = (unreal.MaterialExpressionVertexNormalWS, {}, "")
EYE = (unreal.MaterialExpressionCameraVectorWS, {}, "")
TIME = (unreal.MaterialExpressionTime, {}, "")
GRID = {"Page": picture("Page"), "U": mine(0), "V": mine(1), "Dice": mine(2)}

# What the page has at this piece's place: Lit from 0 to 1, and Color in linear light.
READ = """
float4 Texel = Texture2DSampleLevel(Page, PageSampler, float2(U, V), 0);
float Lit = smoothstep(0.06, 0.34, max(Texel.r, max(Texel.g, Texel.b)));
float3 Color = pow(saturate(Texel.rgb), 2.2);
"""

line = material("M_Line", {"shading_model": UNLIT, "blend_mode": unreal.BlendMode.BLEND_ADDITIVE, "two_sided": True})
to(line, custom(line, "return Color.rgb * Glow;", {"Color": vector("Color", (1, 1, 1, 1)), "Glow": scalar("Glow", 1)}, F3), P.MP_EMISSIVE_COLOR)
done(line)

glow = material("M_Glow", {"shading_model": UNLIT})
to(glow, custom(glow, "return Color.rgb * Glow;", {"Color": vector("Color", (1, 1, 1, 1)), "Glow": scalar("Glow", 1)}, F3), P.MP_EMISSIVE_COLOR)
done(glow)

# A picture as it is: the page a moment ago.
plain = material("M_Picture", {"shading_model": UNLIT, "blend_mode": unreal.BlendMode.BLEND_ALPHA_COMPOSITE, "two_sided": True})
out = custom(
    plain,
    "float4 T = Texture2DSample(Page, PageSampler, float2(1 - Uv.x, Uv.y)); return float4(pow(saturate(T.rgb), 2.2) * Tint.rgb * Fade, Cover * Fade);",
    {"Page": picture("Page"), "Uv": uv(0), "Tint": vector("Tint", (1, 1, 1, 1)), "Fade": scalar("Fade", 1), "Cover": scalar("Cover", 1)},
    F4,
)
mask(plain, out, "rgb", P.MP_EMISSIVE_COLOR, 0)
mask(plain, out, "a", P.MP_OPACITY, 150)
done(plain)

# Metal, paint and wood that isn't there: one color, how rough, how much of a metal.
solid = material("M_Solid", {"used_with_instanced_static_meshes": True})
to(solid, custom(solid, "return Color.rgb;", {"Color": vector("Color", (0.5, 0.5, 0.5, 1))}, F3), P.MP_BASE_COLOR)
for name, value, prop, y in (("Rough", 0.35, P.MP_ROUGHNESS, 200), ("Metal", 1, P.MP_METALLIC, 300)):
    node = lib.create_material_expression(solid, unreal.MaterialExpressionScalarParameter, 0, y)
    node.set_editor_property("parameter_name", name)
    node.set_editor_property("default_value", value)
    to(solid, node, prop)
to(solid, custom(solid, "return Color.rgb * Glow;", {"Color": vector("Shine", (1, 1, 1, 1)), "Glow": scalar("Glow", 0)}, F3, 500), P.MP_EMISSIVE_COLOR)
done(solid)

wing = material("M_Wing", {"shading_model": UNLIT, "blend_mode": unreal.BlendMode.BLEND_TRANSLUCENT, "two_sided": True})
to(wing, custom(wing, "float2 P = Uv * 2 - 1; float V = pow(0.5 + 0.5 * sin(P.x * 24 + P.y * P.y * 9), 6); return Tint.rgb * (0.12 + 0.5 * V);", {"Uv": uv(0), "Tint": vector("Tint", (0.7, 0.85, 0.6, 1))}, F3), P.MP_EMISSIVE_COLOR)
number(wing, 0.16, P.MP_OPACITY, 300)
done(wing)

# The room for cutaways: near black, with soft lights behind the camera for metal to show.
studio = material("M_Studio", {"shading_model": UNLIT, "two_sided": True})
to(
    studio,
    custom(
        studio,
        """
float3 D = -normalize(Eye);
float3 Room = lerp(float3(0.0035, 0.0048, 0.006), float3(0.0007, 0.0009, 0.0013), smoothstep(-0.05, 0.5, abs(D.z)));
Room += float3(0.006, 0.0095, 0.0105) * exp(-dot(D.yz - float2(0, 0.06), D.yz - float2(0, 0.06)) * 5) * step(D.x, 0);
// Two tall ones and one above, seen only in what shines.
float Left = smoothstep(0.13, 0.09, abs(D.y - 0.55)) * smoothstep(0.62, 0.5, abs(D.z - 0.15)) * step(0.1, D.x);
float Right = smoothstep(0.08, 0.05, abs(D.y + 0.68)) * smoothstep(0.62, 0.5, abs(D.z - 0.2)) * step(0.1, D.x);
float Top = smoothstep(0.3, 0.22, abs(D.y)) * smoothstep(0.8, 0.86, D.z);
return Room + float3(1, 0.86, 0.66) * Left * 3.2 + float3(0.55, 0.75, 1) * Right * 2.4 + float3(1, 0.95, 0.88) * Top * 1.6;
""",
        {"Eye": EYE},
        F3,
    ),
    P.MP_EMISSIVE_COLOR,
)
done(studio)

LIFT = READ + "return Out.xyz * Lit * Rise;"

# The page as a landscape: a tile for every fourth pixel each way, as high as it's bright.
# Unlit, as the swarm's own lamps would drown it.
relief = material("M_Relief", {"shading_model": UNLIT, "used_with_instanced_static_meshes": True})
to(
    relief,
    custom(
        relief,
        READ + "float Top = saturate(dot(N, Out.xyz)); float Side = 0.05 + 0.2 * saturate(dot(N, normalize(float3(0, 0.5, 1)))); Color = lerp(Color, dot(Color, float3(0.3, 0.6, 0.1)) * float3(1, 1, 1), Gray); return Color * Lit * Glow * lerp(Side, 1, Top) + float3(0.004, 0.0052, 0.0066) * (0.5 + Dice) * (0.3 + 0.7 * Top);",
        {**GRID, "N": NORMAL, "Out": vector("Out", (1, 0, 0, 0)), "Glow": scalar("Glow", 1), "Gray": scalar("Gray", 0)},
        F3,
        400,
    ),
    P.MP_EMISSIVE_COLOR,
)
to(relief, custom(relief, LIFT, {**GRID, "Out": vector("Out", (1, 0, 0, 0)), "Rise": scalar("Rise", 0)}, F3, 1400), P.MP_WORLD_POSITION_OFFSET)
done(relief)

# What Motion Design's cloners make many of: it has each one's color.
bead = material("M_Bead", {"used_with_niagara_mesh_particles": True})
SHADE = (unreal.MaterialExpressionParticleColor, {}, "RGBA")
to(bead, custom(bead, "return Shade.rgb * 0.55;", {"Shade": SHADE}, F3), P.MP_BASE_COLOR)
to(bead, custom(bead, "return Shade.rgb * Glow;", {"Shade": SHADE, "Glow": scalar("Glow", 0.12)}, F3, 400), P.MP_EMISSIVE_COLOR)
number(bead, 0.16, P.MP_ROUGHNESS, 200)
number(bead, 0.35, P.MP_METALLIC, 300)
done(bead)

# Flowers: buds down in the grass until they're called up. The letter's color picks the kind.
flowers = material("M_Flowers", {"shading_model": unreal.MaterialShadingModel.MSM_TWO_SIDED_FOLIAGE, "two_sided": True, "used_with_instanced_static_meshes": True})
# Each has the color of the letter it's in, and how far it has come up.
SEEDS = {"R": mine(0), "G": mine(1), "B": mine(2), "Lit": mine(3), "Dice": mine(4), "Lift": mine(5)}
KIND = """
float3 Texel = float3(R, G, B);
float Warm = Texel.r / max(Texel.g, 0.01);
float3 Petal = lerp(float3(0.30, 0.34, 1.0), float3(0.95, 0.9, 1.0), smoothstep(1.0, 1.1, Warm));
Petal = lerp(Petal, float3(1.0, 0.36, 0.03), smoothstep(1.16, 1.28, Warm));
Petal *= 0.75 + 0.5 * Dice;
float Heart = smoothstep(0.32, 0.12, Part.x);
Petal = lerp(Petal, float3(1, 0.72, 0.1), Heart);
float3 All = Part.y > 0.5 ? Petal : float3(0.03, 0.075, 0.018);
"""
to(flowers, custom(flowers, KIND + "return All * (Part.y > 0.5 ? 0.25 + 0.75 * Lit : 1);", {**SEEDS, "Part": uv(0)}, F3), P.MP_BASE_COLOR, P.MP_SUBSURFACE_COLOR)
to(flowers, custom(flowers, KIND + "return Part.y > 0.5 ? All * Lit * Glow * (0.35 + 0.65 * Part.x) : 0;", {**SEEDS, "Part": uv(0), "Glow": scalar("Glow", 0.55)}, F3, 600), P.MP_EMISSIVE_COLOR)
to(
    flowers,
    custom(
        flowers,
        """
float Open = smoothstep(0.15 + Dice * 0.25, 0.75 + Dice * 0.25, Lit);
float3 Shut = float3(At1.xy, At2.x) * (1 - Open);
float High = At2.y;
float Sway = sin(Time * 1.3 + Where.y * 0.013 + Where.x * 0.008) * 2.2 + sin(Time * 2.9 + Dice * 30) * 0.7;
return Shut + float3(0, 0, High * (Grow * (Open * (0.85 + 0.3 * Dice) - 0.55) + Lift * Open)) + float3(0.3, 1, 0) * Sway * High * Open;
""",
        {**SEEDS, "At1": uv(1), "At2": uv(2), "Where": WHERE, "Time": TIME, "Grow": scalar("Grow", 34)},
        F3,
        1400,
    ),
    P.MP_WORLD_POSITION_OFFSET,
)
number(flowers, 0.6, P.MP_ROUGHNESS, 200)
done(flowers)
unreal.log("Making: made " + FOLDER)
