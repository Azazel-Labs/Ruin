"""Makes Content/Fireflies: the materials, and the Niagara system from Shaders/Swarm.hlsl. Build the project's editor
first, and run this after a change here or in Swarm.hlsl:

    UnrealEditor-Cmd Fireflies.uproject -run=pythonscript -script=Scripts/make_look.py
        -EnablePlugins=PythonScriptPlugin,EditorScriptingUtilities
"""

import pathlib

import unreal

lib = unreal.MaterialEditingLibrary
assets = unreal.EditorAssetLibrary
tools = unreal.AssetToolsHelpers.get_asset_tools()
FOLDER = "/Game/Fireflies"
PROJECT = pathlib.Path(unreal.Paths.convert_relative_path_to_full(unreal.Paths.project_dir()))
# The swarm is made anew each time. Its files go before Unreal has seen them: it can't save over one it hasn't loaded.
for name in ("NS_Fireflies", "Swarm"):
    (PROJECT / f"Content/Fireflies/{name}.uasset").unlink(missing_ok=True)
# Unreal looks for assets on a thread of its own as it starts, and wouldn't know yet what's here.
unreal.AssetRegistryHelpers.get_asset_registry().scan_paths_synchronous([FOLDER], True)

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
    // A row of firs: how high its tops reach at A, for trees Wide apart.
    float Firs(float A, float Wide, float Seed)
    {
        float High = 0;
        for (int Near = -1; Near <= 1; ++Near)
        {
            float Cell = floor(A / Wide) + Near;
            float Tall = 0.55 + 0.45 * Hash(float3(Cell, Seed, 3));
            float Middle = (Cell + 0.5 + (Hash(float3(Cell, Seed, 7)) - 0.5) * 0.7) * Wide;
            float Off = abs(A - Middle) / Wide;
            // Boughs: wider down each of them, and in again under it.
            float Slope = Tall - Off * 1.15;
            Slope += (frac(Slope * 9) - 0.5) * 0.1 * saturate(Off * 6);
            High = max(High, Slope);
        }
        return High;
    }
} N;
"""

# A firefly from above: a dark body, a tail that glows, wings that blur, and its light around it. Up is where it's going.
# From afar only the light is left.
FIREFLY = """
float2 P = float2(Uv.x * 2 - 1, 1 - Uv.y * 2);
float Pixels = 1 / max(fwidth(Uv.x), 0.0001);
float Close = smoothstep(16, 60, Pixels);
float R = length(P);
float Edge = saturate((1 - R) * 4);
float Beat = 0.5 + 0.5 * sin(Time * 71 + Look.x * 9);

float2 Tail = P - float2(0, lerp(0, -0.17, Close));
float Core = exp(-dot(Tail, Tail) * lerp(24, 60, Close));
float Halo = exp(-R * R * 6) * lerp(0.2, 0.09, Close) + exp(-R * R * 22) * 0.12;
float3 Light = Tint.rgb * (Core * lerp(1, 1.5, Close) + Halo) * Edge;

float2 B = (P - float2(0, 0.06)) / float2(0.075, 0.2);
float Body = smoothstep(1.15, 0.85, length(B));
float2 H = (P - float2(0, 0.27)) / float2(0.055, 0.05);
Body = max(Body, smoothstep(1.2, 0.8, length(H)));
float Lamp = smoothstep(-0.02, -0.09, P.y);
Body *= (1 - Lamp) * Close;

float Open = lerp(0.55, lerp(0.35, 1.35, Beat), saturate(Look.z + 0.25));
float2 W = float2(abs(P.x), P.y - 0.14);
float2 Along = float2(sin(Open), -cos(Open));
float2 Q = float2(dot(W, Along) - 0.25, dot(W, float2(Along.y, -Along.x)));
float Wing = smoothstep(1.1, 0.8, length(Q / float2(0.25, 0.085))) * Close;
float Vein = 0.6 + 0.4 * sin(Q.y * 130);
Light += Wing * (1 - Body) * (Tint.rgb * 0.035 * Vein + float3(0.004, 0.006, 0.008));
Light += Body * Tint.rgb * 0.02;
return float4(Light, saturate(Body * 0.93 + Wing * 0.18));
"""

NIGHT = NOISE + """
float3 D = -normalize(Eye);
float Up = D.z;
float Across = atan2(D.y, -D.x);
float Bright = 0.6 + 1.7 * Moon;
float3 Sky = lerp(float3(0.011, 0.026, 0.036), float3(0.0016, 0.0036, 0.0115), smoothstep(0, 0.42, Up)) * Bright;

// Stars, fewer where the moon is out.
float3 C = D * 190;
float3 I = floor(C);
float Kind = N.Hash(I);
float3 Place = float3(N.Hash(I + 11), N.Hash(I + 23), N.Hash(I + 37)) * 0.6 + 0.2;
float Star = Kind > 0.988 ? exp(-dot(frac(C) - Place, frac(C) - Place) * 60) : 0;
Star *= 0.55 + 0.45 * sin(Time * (1 + Kind * 3) + Kind * 9000);
Sky += Star * lerp(float3(0.6, 0.8, 1), float3(1, 0.85, 0.6), frac(Kind * 971)) * smoothstep(0.03, 0.25, Up) * (0.9 - 0.45 * Moon);
float Way = N.Deep(D * 5 + 3);
Sky += float3(0.006, 0.008, 0.013) * smoothstep(0.45, 0.8, Way) * (1 - 0.6 * Moon);

// The moon, with its seas, and clouds that cross it.
float3 To = normalize(float3(-1, 0.47, 0.285));
float Off = acos(saturate(dot(D, To)));
float Disc = smoothstep(0.0235, 0.0225, Off);
float Seas = 0.62 + 0.38 * smoothstep(0.35, 0.65, N.Deep(D * 95));
float Cloud = smoothstep(0.42, 0.75, N.Deep(D * float3(5, 5, 17) + float3(0, Time * 0.012, 0)));
float3 Pale = float3(0.86, 0.93, 1);
Sky += Pale * (Disc * Seas * 2.4 * (1 - Cloud * 0.75) + exp(-Off * 20) * 0.045 + exp(-Off * 5) * 0.013) * (0.06 + 0.94 * Moon);
Sky += Pale * Cloud * (0.0035 + 0.035 * exp(-Off * 7)) * Bright * smoothstep(0.02, 0.2, Up);

// Trees, the further ones paler in the mist.
float3 Mist = float3(0.012, 0.028, 0.037) * Bright;
float Far = 0.052 + 0.03 * N.At(float3(Across * 5, 1, 0)) + 0.034 * N.Firs(Across, 0.021, 1);
float Mid = 0.03 + 0.035 * N.At(float3(Across * 4, 9, 0)) + 0.062 * N.Firs(Across, 0.037, 2);
float Near = 0.055 * smoothstep(0.2, 0.55, abs(Across)) + 0.075 * N.Firs(Across, 0.061, 5) * smoothstep(0.1, 0.5, abs(Across));
Sky = lerp(Sky, Mist * 0.72, smoothstep(0.0012, -0.0012, Up - Far));
Sky = lerp(Sky, Mist * 0.4, smoothstep(0.0012, -0.0012, Up - Mid));
Sky = lerp(Sky, Mist * 0.13, smoothstep(0.0012, -0.0012, Up - Near));
Sky += Mist * 0.9 * exp(-max(Up, 0) * 42) * (0.6 + 0.8 * N.Deep(float3(Across * 6 + Time * 0.02, Up * 30, Time * 0.03)));
return Sky;
"""

# Mist that thickens with the distance, up to what the sky has at the horizon.
MIST = """
float Thick = smoothstep(500, 3200, length(Where.xy - float2(262, 0)));
return float3(0.0155, 0.036, 0.048) * (0.6 + 1.7 * Moon) * Thick * smoothstep(90, -10, Where.z);
"""

GRASS = NOISE + """
float Dry = N.Deep(Where * 0.013);
float3 Blade = lerp(float3(0.028, 0.055, 0.014), float3(0.075, 0.085, 0.026), saturate(Dry * 1.1 + Uv.x * 0.35 - 0.15));
return Blade * lerp(0.18, 1.2, Uv.y);
"""

WIND = """
float Bend = Uv.y * Uv.y;
float Gust = sin(Time * 1.1 + Where.y * 0.011 + Where.x * 0.006) * 0.5 + 0.5;
Gust = Gust * Gust * 0.9 + 0.1;
float Flutter = sin(Time * 5.3 + Where.y * 0.13 + Uv.x * 20) * 0.18 + sin(Time * 2.1 + Where.x * 0.05 + Uv.x * 9) * 0.3;
float Push = (Gust * 24 + Flutter * 9) * Wind * Bend + Flutter * 1.2 * Bend;
return float3(0.35, 1, 0) * Push - float3(0, 0, 1) * abs(Push) * 0.28;
"""


def fresh(name, factory, kind):
    path = f"{FOLDER}/{name}"
    if assets.does_asset_exist(path):
        return assets.load_asset(path)
    return tools.create_asset(name, FOLDER, kind, factory)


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


def material(name, properties):
    made = fresh(name, unreal.MaterialFactoryNew(), unreal.Material)
    lib.delete_all_material_expressions(made)
    for key, value in properties.items():
        made.set_editor_property(key, value)
    return made


def mask(made, source, channels, y):
    part = lib.create_material_expression(made, unreal.MaterialExpressionComponentMask, 0, y)
    for channel in "rgba":
        part.set_editor_property(channel, channel in channels)
    lib.connect_material_expressions(source, "", part, "")
    return part


def scalar(name, value):
    return unreal.MaterialExpressionScalarParameter, {"parameter_name": name, "default_value": value}, ""


def number(made, value, y):
    node = lib.create_material_expression(made, unreal.MaterialExpressionConstant, 0, y)
    node.set_editor_property("r", value)
    return node


def done(made):
    for problem in lib.recompile_material(made):
        unreal.log_error(f"Fireflies: {made.get_name()}: {problem}")
    assets.save_loaded_asset(made)


WHERE = (unreal.MaterialExpressionWorldPosition, {}, "")
UV = (unreal.MaterialExpressionTextureCoordinate, {}, "")
TIME = (unreal.MaterialExpressionTime, {}, "")
EYE = (unreal.MaterialExpressionCameraVectorWS, {}, "")
P = unreal.MaterialProperty
UNLIT = unreal.MaterialShadingModel.MSM_UNLIT
F3 = unreal.CustomMaterialOutputType.CMOT_FLOAT3
F4 = unreal.CustomMaterialOutputType.CMOT_FLOAT4

firefly = material(
    "M_Firefly",
    {"shading_model": UNLIT, "blend_mode": unreal.BlendMode.BLEND_ALPHA_COMPOSITE, "two_sided": True, "used_with_niagara_sprites": True},
)
out = custom(
    firefly,
    FIREFLY,
    {"Uv": UV, "Tint": (unreal.MaterialExpressionParticleColor, {}, ""), "Time": TIME, "Look": (unreal.MaterialExpressionDynamicParameter, {}, "RGBA")},
    F4,
)
lib.connect_material_property(mask(firefly, out, "rgb", 0), "", P.MP_EMISSIVE_COLOR)
lib.connect_material_property(mask(firefly, out, "a", 150), "", P.MP_OPACITY)
done(firefly)

night = material("M_Night", {"shading_model": UNLIT, "two_sided": True})
out = custom(night, NIGHT, {"Eye": EYE, "Time": TIME, "Moon": scalar("Moon", 0.6)}, F3)
lib.connect_material_property(out, "", P.MP_EMISSIVE_COLOR)
done(night)

grass = material(
    "M_Grass",
    {"shading_model": unreal.MaterialShadingModel.MSM_TWO_SIDED_FOLIAGE, "two_sided": True, "used_with_instanced_static_meshes": True},
)
out = custom(grass, GRASS, {"Where": WHERE, "Uv": UV}, F3)
lib.connect_material_property(out, "", P.MP_BASE_COLOR)
lib.connect_material_property(out, "", P.MP_SUBSURFACE_COLOR)
lib.connect_material_property(number(grass, 0.55, 150), "", P.MP_ROUGHNESS)
lib.connect_material_property(number(grass, 0.35, 250), "", P.MP_SPECULAR)
out = custom(grass, MIST, {"Where": WHERE, "Moon": scalar("Moon", 0.6)}, F3, 1200)
lib.connect_material_property(out, "", P.MP_EMISSIVE_COLOR)
out = custom(grass, WIND, {"Where": WHERE, "Uv": UV, "Time": TIME, "Wind": scalar("Wind", 0.35)}, F3, 600)
lib.connect_material_property(out, "", P.MP_WORLD_POSITION_OFFSET)
done(grass)

ground = material("M_Ground", {})
out = custom(ground, NOISE + "return float3(0.008, 0.012, 0.005) * (0.5 + N.Deep(Where * 0.02)) * smoothstep(3000, 900, length(Where.xy));", {"Where": WHERE}, F3)
lib.connect_material_property(out, "", P.MP_BASE_COLOR)
out = custom(ground, MIST, {"Where": WHERE, "Moon": scalar("Moon", 0.6)}, F3, 500)
lib.connect_material_property(out, "", P.MP_EMISSIVE_COLOR)
lib.connect_material_property(number(ground, 0.95, 150), "", P.MP_ROUGHNESS)
lib.connect_material_property(number(ground, 0, 250), "", P.MP_SPECULAR)
done(ground)

# The swarm: a copy of Niagara's empty module with the code in it, and the system that runs it.
code = (PROJECT / "Shaders/Swarm.hlsl").read_text(encoding="utf-8")
module = tools.duplicate_asset("Swarm", FOLDER, unreal.load_object(None, "/Niagara/DefaultAssets/DefaultModule.DefaultModule"))
problems = unreal.SwarmMaker.write_module(module, code)
if problems:
    unreal.log_error("Fireflies: the module: " + problems)
assets.save_loaded_asset(module)
system, problems = unreal.SwarmMaker.make_system("NS_Fireflies", FOLDER, module, firefly)
if problems:
    unreal.log_error("Fireflies: the system: " + problems)
if system:
    assets.save_loaded_asset(system)
unreal.log("Fireflies: made " + FOLDER)
