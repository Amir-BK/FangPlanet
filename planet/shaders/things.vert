#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// Trees, stones, grass and the ship: shape.rs `corner`.
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec4 in_normal;
layout(location = 2) in vec4 in_color;
layout(location = 0) out vec3 v_rel;
layout(location = 1) out vec3 v_normal;
layout(location = 2) out vec4 v_color;

void main() {
    v_rel = in_pos + pc.at.xyz;
    vec4 c = pc.vp * vec4(v_rel, 1.0);
    gl_Position = vec4(c.x, -c.y, c.z, c.w);
    v_normal = in_normal.xyz;
    v_color = in_color;
}
