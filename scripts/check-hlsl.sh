#!/bin/bash
# Compiles ruin-capi's HLSL shaders (the math ruin-capi-gen writes, with the reference bindings) as each
# compiler here takes them, warnings as errors: dxc as HLSL 2021 and 2018 to DXIL, and, where it can, to SPIR-V
# for Vulkan; and slangc, when it's installed, with reference and Lumina GPU-pointer bindings.
# DXC names the dxc to use (CI: the Windows SDK's).
set -u
cd "$(dirname "$0")/../crates/ruin-capi/shaders" || exit 1
dxc=${DXC:-dxc}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failed=0
run() {
    if ! "$@" >"$work/log" 2>&1 || [ -s "$work/log" ]; then
        echo "FAILED: $*"
        head -30 "$work/log"
        failed=1
    fi
}
echo 'float4 main() : SV_Target0 { return 0; }' >"$work/probe.hlsl"
spirv=0
"$dxc" -nologo -spirv -T ps_6_0 -E main "$work/probe.hlsl" -Fo "$work/probe.spv" >/dev/null 2>&1 && spirv=1
# What draws a page into Lumina's world: each kind of run has an entry of its own.
if command -v slangc >/dev/null; then
    lumina=../../../examples/lumina/Source
    { printf '#define RUIN_WORLD 1\n#define RUIN_LINEAR_BLEND 1\n'
      cat ruin_paint.hlsl ruin_world.hlsl "$lumina/RuinPaint.slang" "$lumina/RuinWorld.slang"; } >"$work/lumina-world.slang"
    for entry in vertex:world_vs vertex:mark_vs vertex:backdrop_vs fragment:world_plain fragment:world_plain_gradients \
        fragment:world_boxes fragment:world_gradients fragment:world_pictures fragment:world_path fragment:world_whole \
        fragment:mark_fs fragment:backdrop_fs; do
        run slangc "$work/lumina-world.slang" -warnings-disable 39001 -target spirv -entry "${entry#*:}" -stage "${entry%:*}" -o "$work/lumina.spv"
    done
fi
for shader in paint fx; do
    printf '#include "ruin_%s.hlsl"\n#include "ruin_%s_bindings.hlsl"\n' "$shader" "$shader" >"$work/$shader.hlsl"
    # Lumina's textures are one heap, bound as each kind: its own shader compiler turns off 39001, their overlap, too.
    if command -v slangc >/dev/null; then
        case "$shader" in paint) lumina=RuinPaint ;; fx) lumina=RuinFx ;; esac
        cat "ruin_$shader.hlsl" "../../../examples/lumina/Source/$lumina.slang" >"$work/lumina-$shader.slang"
    fi
    for stage in "vs vs_6_0 vertex" "fs ps_6_0 fragment"; do
        set -- $stage
        for version in 2021 2018; do
            run "$dxc" -nologo -WX -HV "$version" -I . -T "$2" -E "$1" "$work/$shader.hlsl" -Fo "$work/out.dxil"
            run "$dxc" -nologo -WX -DRUIN_PICTURE -HV "$version" -I . -T "$2" -E "$1" "$work/$shader.hlsl" -Fo "$work/out.dxil"
            run "$dxc" -nologo -WX -DRUIN_HDR=1 -HV "$version" -I . -T "$2" -E "$1" "$work/$shader.hlsl" -Fo "$work/out.dxil"
        done
        if [ "$spirv" = 1 ]; then
            run "$dxc" -nologo -WX -spirv -DRUIN_CLIP_Y_DOWN -I . -T "$2" -E "$1" "$work/$shader.hlsl" -Fo "$work/out.spv"
        fi
        if command -v slangc >/dev/null; then
            run slangc "$work/$shader.hlsl" -I . -DRUIN_CLIP_Y_DOWN -target spirv -entry "$1" -stage "$3" -o "$work/slang.spv"
            run slangc "$work/lumina-$shader.slang" -warnings-disable 39001 -DRUIN_CLIP_Y_DOWN -target spirv -entry "$1" -stage "$3" -o "$work/lumina.spv"
            if [ "$shader" = paint ]; then
                if command -v spirv-dis >/dev/null; then
                    spirv-dis "$work/lumina.spv" >"$work/uniform.spvasm"
                    if grep -q 'OpCapability ShaderNonUniform' "$work/uniform.spvasm"; then
                        echo 'FAILED: fallback shader requires non-uniform indexing'
                        failed=1
                    fi
                fi
                run slangc "$work/lumina-$shader.slang" -warnings-disable 39001 -DRUIN_BINDLESS_TEXTURES -target spirv -entry "$1" -stage "$3" -o "$work/batched.spv"
                if [ "$3" = fragment ] && command -v spirv-dis >/dev/null; then
                    spirv-dis "$work/batched.spv" >"$work/batched.spvasm"
                    if ! grep -q 'OpCapability SampledImageArrayNonUniformIndexing' "$work/batched.spvasm" ||
                       ! grep -q 'OpDecorate .* NonUniform' "$work/batched.spvasm"; then
                        echo 'FAILED: bindless texture shader lacks non-uniform capability/decoration'
                        failed=1
                    fi
                fi
            fi
        fi
    done
done
# 3D views' shader, whole as it is.
for stage in "vs_block vs_6_0" "vs_round vs_6_0" "vs_mesh vs_6_0" "vs_flat vs_6_0" "vs_hidden vs_6_0" "fs_lit ps_6_0" \
    "fs_flat ps_6_0" "vs_block_far vs_6_0" "vs_mesh_far vs_6_0" "fs_mesh_far ps_6_0" "fs_hidden ps_6_0"; do
    set -- $stage
    for version in 2021 2018; do
        run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" ruin_view3d.hlsl -Fo "$work/view3d.dxil"
    done
done

# Compile the actual Unreal binding wrapper against the current generated math, without requiring the engine.
# Its Platform include establishes engine conventions but supplies none of this wrapper's HLSL identifiers.
for shader in paint fx; do
    case "$shader" in paint) unreal=Paint ;; fx) unreal=Fx ;; esac
    cat "ruin_$shader.hlsl" >"$work/unreal.hlsl"
    sed '/^#include "\/Engine\/Public\/Platform.ush"$/d; /^#include "\/Plugin\/RuinUnreal\/Private\/Ruin.*Math.ush"$/d' \
        "../../../examples/unreal/Plugins/RuinUnreal/Shaders/Private/Ruin$unreal.usf" >>"$work/unreal.hlsl"
    for stage in "MainVS vs_6_0" "MainPS ps_6_0"; do
        set -- $stage
        for version in 2021 2018; do
            run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" "$work/unreal.hlsl" -Fo "$work/unreal.dxil"
        done
    done
done

# Its panels in the world, with each part of the shader that a run draws with, and the passes of their own.
{
    echo '#define RUIN_LINEAR_BLEND 1'
    cat ruin_paint.hlsl ruin_world.hlsl
    sed '/^#include "\/Engine\/Public\/Platform.ush"$/d; /^#include "\/Plugin\/RuinUnreal\/Private\/Ruin.*Math.ush"$/d' \
        ../../../examples/unreal/Plugins/RuinUnreal/Shaders/Private/RuinPaint.usf
} >"$work/world.hlsl"
for stage in "MainVS vs_6_0" "MainPS ps_6_0 RUIN_PART=0" "MainPS ps_6_0 RUIN_PART=1" "MainPS ps_6_0 RUIN_PART=2" \
    "MainPS ps_6_0 RUIN_PART=3" "MainPS ps_6_0 RUIN_PART=4" "MainPS ps_6_0 RUIN_PART=5" "WorldVS vs_6_0" \
    "WorldPS ps_6_0" "WorldVS vs_6_0 RUIN_MARK=1" "WorldPS ps_6_0 RUIN_MARK=1"; do
    set -- $stage
    for version in 2021 2018; do
        run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" -D RUIN_WORLD=1 -D PIXELSHADER="$([ "$2" = ps_6_0 ] && echo 1 || echo 0)" \
            ${3:+-D "$3"} "$work/world.hlsl" -Fo "$work/world.dxil"
    done
done

# And its 3D views' wrapper, every entry point of it.
{
    echo '#define RUIN_OWN_UNIFORMS'
    cat ruin_view3d.hlsl
    sed '/^#include "/d; /^#define RUIN_OWN_UNIFORMS$/d' \
        ../../../examples/unreal/Plugins/RuinUnreal/Shaders/Private/RuinView3D.usf
} >"$work/unreal3d.hlsl"
for stage in "BlockVS vs_6_0" "RoundVS vs_6_0" "MeshVS vs_6_0" "FlatVS vs_6_0" "HiddenVS vs_6_0" "LitPS ps_6_0" \
    "FlatPS ps_6_0" "BlockFarVS vs_6_0" "MeshFarVS vs_6_0" "FarPS ps_6_0" "MeshFarPS ps_6_0" "HiddenPS ps_6_0"; do
    set -- $stage
    for version in 2021 2018; do
        run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" "$work/unreal3d.hlsl" -Fo "$work/unreal3d.dxil"
    done
done

# And the Unity package's: each pass of its ShaderLab file but the last, which is Unity's own math, with the files it
# includes, the paint pass with each of its keywords.
unity=../../../examples/unity/Packages/com.azazel-labs.ruin/Runtime
for shader in Paint:RUIN_PLAIN Paint:RUIN_PAGE Paint:RUIN_PATH Paint:RUIN_FILTER Paint:RUIN_CLIPPED \
    Paint:RUIN_CLIPPED_FILTER Effect:RUIN_FX Texels:RUIN_FX Copy:RUIN_FX; do
    pass=${shader%:*}
    keyword=${shader#*:}
    case "$pass" in
        Effect) math=ruin_fx.hlsl ;;
        Texels | Copy) math= ;;
        *) math="ruin_paint.hlsl $unity/RuinPaint.hlsl" ;;
    esac
    # $math is a list.
    # shellcheck disable=SC2086
    {
        cat "$unity/RuinDraw.hlsl" $math
        sed -n "/Name \"$pass\"/,/ENDHLSL/p" "$unity/Resources/Ruin/RuinPage.shader" | sed '1,/HLSLPROGRAM/d'
    } | sed '/ENDHLSL/d; /#pragma/d; /#include "Packages/d' >"$work/unity.hlsl"
    for stage in "Vertex vs_6_0" "Fragment ps_6_0"; do
        # The keywords are the fragment stage's.
        case "$shader $stage" in Paint:RUIN_PLAIN\ V*) ;; Paint:*\ V*) continue ;; esac
        set -- $stage
        for version in 2021 2018; do
            run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" -D "$keyword" "$work/unity.hlsl" -Fo "$work/unity.dxil"
        done
    done
done

# And its 3D views' shader: every pass, with what each defines.
for pass in Block Round Mesh FadedBlock FadedRound FadedMesh Flat Hidden BlockFar RoundFar MeshFar; do
    {
        cat "$unity/RuinDraw.hlsl"
        sed -n "/Name \"$pass\"/,/ENDHLSL/p" "$unity/Resources/Ruin/RuinView3D.shader" | grep '#define'
        echo '#define RUIN_OWN_UNIFORMS'
        cat ruin_view3d.hlsl
        sed '/#include "Packages/d; /#define RUIN_OWN_UNIFORMS/d' "$unity/RuinView3D.hlsl"
    } >"$work/unity3d.hlsl"
    for stage in "Vertex vs_6_0" "Fragment ps_6_0"; do
        set -- $stage
        for version in 2021 2018; do
            run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" "$work/unity3d.hlsl" -Fo "$work/unity3d.dxil"
        done
    done
done

# The example's native canvas shader has its own coverage contract, with no Ruin math dependency.
sed '/^#include "\/Engine\/Public\/Platform.ush"$/d' \
    ../../../examples/unreal/Plugins/RuinUnreal/Shaders/Private/RuinDemoCanvas.usf >"$work/canvas.hlsl"
for stage in "MainVS vs_6_0" "MainPS ps_6_0"; do
    set -- $stage
    for version in 2021 2018; do
        run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" "$work/canvas.hlsl" -Fo "$work/canvas.dxil"
    done
done

echo "dxc: DXIL$([ "$spirv" = 1 ] && echo ' and SPIR-V'); slangc: $(command -v slangc >/dev/null && echo yes || echo 'not installed')"
[ "$failed" = 0 ] && echo "HLSL-OK"
exit "$failed"
