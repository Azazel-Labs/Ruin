// What all of Ruin's passes in Unity share: where a draw lands in its texture, and what cuts it.

// The texture drawn into may be bigger than the pass's target, which is its top-left corner: how much of it the
// target is, across and down.
float2 _RuinReach;
// The texels a draw may change, in the texture's: x0, y0, x1, y1.
float4 _RuinScissor;

// A position in the clip space of the target, +y up, to that of the texture it's drawn in.
float4 RuinPlace(float4 position)
{
    position.x = (position.x + position.w) * _RuinReach.x - position.w;
    position.y = position.w - (position.w - position.y) * _RuinReach.y;
    #if defined(SHADER_API_GLCORE)
    position.y = -position.y;
    #endif
    return position;
}

// A position in a camera's view, whose texture has its bottom row first: clip space's top is row 0, but on OpenGL.
float4 RuinInView(float4 position)
{
    #if defined(SHADER_API_GLCORE)
    position.y = -position.y;
    // OpenGL's depth goes from -w to w, and the shader finds the page's in it as going from 0.
    position.z = 2 * position.z - position.w;
    #endif
    return position;
}

// The scissor, tested here rather than set on the command buffer, whose rectangle counts rows from the bottom on
// some graphics APIs. There's no depth for a discard to slow down.
void RuinCut(float2 at)
{
    if (any(at < _RuinScissor.xy) || any(at >= _RuinScissor.zw))
    {
        discard;
    }
}

// Corner `i` of a strip over the unit square.
float2 RuinCorner(uint i)
{
    return float2(i & 1, i >> 1);
}
