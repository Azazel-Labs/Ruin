#!/bin/bash
# Compiles sprig-capi's HLSL shaders (the math sprig-capi-gen writes, with the reference bindings) as each
# compiler here takes them, warnings as errors: dxc as HLSL 2021 and 2018 to DXIL, and, where it can, to SPIR-V
# for Vulkan; and slangc, when it's installed, with reference and Lumina GPU-pointer bindings.
# DXC names the dxc to use (CI: the Windows SDK's).
set -u
cd "$(dirname "$0")/../crates/sprig-capi/shaders" || exit 1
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
for shader in paint fx; do
    printf '#include "sprig_%s.hlsl"\n#include "sprig_%s_bindings.hlsl"\n' "$shader" "$shader" >"$work/$shader.hlsl"
    if command -v slangc >/dev/null; then
        case "$shader" in paint) lumina=SprigPaint ;; fx) lumina=SprigFx ;; esac
        cat "sprig_$shader.hlsl" "../../../examples/lumina/Source/$lumina.slang" >"$work/lumina-$shader.slang"
    fi
    for stage in "vs vs_6_0 vertex" "fs ps_6_0 fragment"; do
        set -- $stage
        for version in 2021 2018; do
            run "$dxc" -nologo -WX -HV "$version" -I . -T "$2" -E "$1" "$work/$shader.hlsl" -Fo "$work/out.dxil"
        done
        if [ "$spirv" = 1 ]; then
            run "$dxc" -nologo -WX -spirv -DSPRIG_CLIP_Y_DOWN -I . -T "$2" -E "$1" "$work/$shader.hlsl" -Fo "$work/out.spv"
        fi
        if command -v slangc >/dev/null; then
            run slangc "$work/$shader.hlsl" -I . -DSPRIG_CLIP_Y_DOWN -target spirv -entry "$1" -stage "$3" -o "$work/slang.spv"
            run slangc "$work/lumina-$shader.slang" -DSPRIG_CLIP_Y_DOWN -target spirv -entry "$1" -stage "$3" -o "$work/lumina.spv"
            if [ "$shader" = paint ]; then
                if command -v spirv-dis >/dev/null; then
                    spirv-dis "$work/lumina.spv" >"$work/uniform.spvasm"
                    if grep -q 'OpCapability ShaderNonUniform' "$work/uniform.spvasm"; then
                        echo 'FAILED: fallback shader requires non-uniform indexing'
                        failed=1
                    fi
                fi
                run slangc "$work/lumina-$shader.slang" -DSPRIG_BINDLESS_TEXTURES -target spirv -entry "$1" -stage "$3" -o "$work/batched.spv"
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
# Compile the actual Unreal binding wrapper against the current generated math, without requiring the engine.
# Its Platform include establishes engine conventions but supplies none of this wrapper's HLSL identifiers.
for shader in paint fx; do
    case "$shader" in paint) unreal=Paint ;; fx) unreal=Fx ;; esac
    cat "sprig_$shader.hlsl" >"$work/unreal.hlsl"
    sed '/^#include "\/Engine\/Public\/Platform.ush"$/d; /^#include "\/Plugin\/SprigUnreal\/Private\/Sprig.*Math.ush"$/d' \
        "../../../examples/unreal/Plugins/SprigUnreal/Shaders/Private/Sprig$unreal.usf" >>"$work/unreal.hlsl"
    for stage in "MainVS vs_6_0" "MainPS ps_6_0"; do
        set -- $stage
        for version in 2021 2018; do
            run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" "$work/unreal.hlsl" -Fo "$work/unreal.dxil"
        done
    done
done

# The example's native canvas shader has its own coverage contract, with no Sprig math dependency.
sed '/^#include "\/Engine\/Public\/Platform.ush"$/d' \
    ../../../examples/unreal/Plugins/SprigUnreal/Shaders/Private/SprigDemoCanvas.usf >"$work/canvas.hlsl"
for stage in "MainVS vs_6_0" "MainPS ps_6_0"; do
    set -- $stage
    for version in 2021 2018; do
        run "$dxc" -nologo -WX -HV "$version" -T "$2" -E "$1" "$work/canvas.hlsl" -Fo "$work/canvas.dxil"
    done
done

echo "dxc: DXIL$([ "$spirv" = 1 ] && echo ' and SPIR-V'); slangc: $(command -v slangc >/dev/null && echo yes || echo 'not installed')"
[ "$failed" = 0 ] && echo "HLSL-OK"
exit "$failed"
