import unreal

lib = unreal.MaterialEditingLibrary
tools = unreal.AssetToolsHelpers.get_asset_tools()
P = unreal.MaterialProperty
F3 = unreal.CustomMaterialOutputType.CMOT_FLOAT3


def material(name, **settings):
    path = f"/Game/Magpie/{name}"
    if unreal.EditorAssetLibrary.does_asset_exist(path):
        made = unreal.EditorAssetLibrary.load_asset(path)
        lib.delete_all_material_expressions(made)
    else:
        made = tools.create_asset(name, "/Game/Magpie", unreal.Material, unreal.MaterialFactoryNew())
    for key, value in settings.items():
        made.set_editor_property(key, value)
    return made


def node(made, kind, **settings):
    n = lib.create_material_expression(made, getattr(unreal, "MaterialExpression" + kind), 0, 0)
    for key, value in settings.items():
        n.set_editor_property(key, value)
    return n


def join(a, b, pin="", out=""):
    if not lib.connect_material_expressions(a, out, b, pin):
        raise RuntimeError(f"can't connect {a.get_name()} to {b.get_name()}.{pin}")


def custom(made, code, inputs, kind=F3):
    n = node(made, "Custom", code=code.strip(), output_type=kind)
    pins = []
    for name in inputs:
        pin = unreal.CustomInput()
        pin.set_editor_property("input_name", name)
        pins.append(pin)
    n.set_editor_property("inputs", pins)
    for name, source in inputs.items():
        join(source, n, name)
    return n


def out(made, n, prop, pin=""):
    if not lib.connect_material_property(n, pin, prop):
        raise RuntimeError(f"{made.get_name()}: no {prop}")


def done(made):
    for problem in lib.recompile_material(made):
        unreal.log_error(f"MAGPIE {made.get_name()}: {problem}")
    unreal.EditorAssetLibrary.save_loaded_asset(made)


GRAIN = """
float3 Q = Where * 6;
float3 I = floor(Q);
float H = frac(sin(dot(I, float3(12.9898, 78.233, 37.719))) * 43758.5453);
return clamp(Rough + (H - 0.5) * 0.035, 0.05, 1);
"""
F1 = unreal.CustomMaterialOutputType.CMOT_FLOAT1

slab = material("M_Slab", used_with_instanced_static_meshes=True, tangent_space_normal=False)
data = lambda i: node(slab, "PerInstanceCustomData", data_index=i, const_default_value=0.0)
three = lambda i: custom(slab, "return float3(A, B, C);", {"A": data(i), "B": data(i + 1), "C": data(i + 2)})
axis = lambda n, v: node(slab, "VectorParameter", parameter_name=n, default_value=unreal.LinearColor(*v))
axes = {"Out": axis("Out", (1, 0, 0, 0)), "Left": axis("Left", (0, 1, 0, 0)), "Up": axis("Up", (0, 0, 1, 0))}
uv = [node(slab, "TextureCoordinate", coordinate_index=i) for i in range(3)]
inputs = {"At": node(slab, "PreSkinnedPosition"), "Sign": uv[0], "Way": uv[1], "Edge": uv[2],
          "HalfW": data(0), "HalfH": data(1), "Deep": data(2), "Bevel": data(3), "Tl": data(4), "Tr": data(5), "Br": data(6), "Bl": data(7),
          "Scale": node(slab, "ScalarParameter", parameter_name="Scale", default_value=0.15), **axes}
place = custom(slab, """
float R = Sign.x > 0 ? (Sign.y > 0 ? Tl : Bl) : (Sign.y > 0 ? Tr : Br);
float In = Bevel * Edge.y;
float2 Side = Sign.xy * (float2(HalfW, HalfH) - max(R, In)) + Way.xy * max(R - In, 0);
float High = Edge.x < 0 ? 0 : Deep - Bevel * (1 - Edge.x);
float3 Off = float3(High, Side) - At * float3(Deep, HalfW * 2, HalfH * 2);
return (Out.xyz * Off.x + Left.xyz * Off.y + Up.xyz * Off.z) * Scale;
""", inputs)
out(slab, place, P.MP_WORLD_POSITION_OFFSET)
# A corner's normal is the same at any size: which way it is, and how far up the bevel.
turned = custom(slab, """
float Rise = Edge.x < -1.5 ? -1 : max(Edge.x, 0); // -2 is the back
float Flat = sqrt(saturate(1 - Rise * Rise));
return normalize(Out.xyz * Rise + (Left.xyz * Way.x + Up.xyz * Way.y) * Flat);
""", {"Way": uv[1], "Edge": uv[2], **axes})


def across(n):
    v = node(slab, "VertexInterpolator")
    join(n, v)
    return v


out(slab, custom(slab, "return normalize(N);", {"N": across(turned)}), P.MP_NORMAL)
color, feel = across(three(8)), across(three(11))
part = lambda i: custom(slab, f"return F[{i}];", {"F": feel}, F1)
out(slab, color, P.MP_BASE_COLOR)
out(slab, part(0), P.MP_METALLIC)
out(slab, custom(slab, GRAIN, {"Where": node(slab, "WorldPosition"), "Rough": part(1)}, F1), P.MP_ROUGHNESS)
out(slab, custom(slab, "return C * F.z;", {"C": color, "F": feel}), P.MP_EMISSIVE_COLOR)
done(slab)

solid = material("M_Solid")
color = node(solid, "VectorParameter", parameter_name="Color", default_value=unreal.LinearColor(0.5, 0.5, 0.5, 1))
value = lambda n, v: node(solid, "ScalarParameter", parameter_name=n, default_value=v)
out(solid, color, P.MP_BASE_COLOR)
out(solid, value("Metal", 0.0), P.MP_METALLIC)
out(solid, value("Rough", 0.45), P.MP_ROUGHNESS)
out(solid, custom(solid, "return C.rgb * G;", {"C": color, "G": value("Glow", 0.0)}), P.MP_EMISSIVE_COLOR)
done(solid)
unreal.log("MAGPIE made /Game/Magpie")
