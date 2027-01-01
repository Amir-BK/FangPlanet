#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// A corner of the ground: its place, its normal folded into two numbers, and what patch.rs `told` says of it.
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec2 in_normal;
layout(location = 2) in vec4 in_told;
layout(location = 0) out vec3 v_rel; // from the eye
layout(location = 1) out vec3 v_normal;
layout(location = 2) out vec4 v_told;

void main() {
    v_rel = in_pos + pc.at.xyz;
    vec4 c = pc.vp * vec4(v_rel, 1.0);
    gl_Position = vec4(c.x, -c.y, c.z, c.w);
    vec3 n = vec3(in_normal, 1.0 - abs(in_normal.x) - abs(in_normal.y));
    if (n.z < 0.0) n.xy = (1.0 - abs(n.yx)) * vec2(n.x < 0.0 ? -1.0 : 1.0, n.y < 0.0 ? -1.0 : 1.0);
    v_normal = normalize(n);
    v_told = in_told;
}
