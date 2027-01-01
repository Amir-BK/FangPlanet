#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// The shade of a tree on the ground: a fan of corners that all lie at its foot (patch.rs `shaded`), drawn out here to where the sun throws the crown.
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec4 in_normal; // the ground's; as long as the shade is dark
layout(location = 2) in vec4 in_color;  // the bearing, a turn; how high (32 m) and how wide (8 m) the tree is; 1 at the rim
layout(location = 0) out vec3 v_rel;
layout(location = 1) out float v_dark;

void main() {
    vec3 n = normalize(in_normal.xyz), foot = in_pos + pc.at.xyz, up = normalize(foot + pc.eye.xyz), sun = pc.sun.xyz;
    float high = in_color.g * 32.0, wide = in_color.b * 8.0;
    // where the ray through the top meets the ground
    vec3 off = up * high - sun * (high * dot(up, n) / max(dot(sun, n), 0.24));
    float l = length(off);
    if (l > high * 2.2) { off *= high * 2.2 / l; l = high * 2.2; }
    vec3 along = l > 0.01 ? off / l : normalize(cross(n, vec3(0.3, 0.8, 0.5)));
    vec3 across = cross(n, along);
    float a = in_color.r * 6.2832;
    v_rel = foot + off * 0.52 + (along * cos(a) * max(l * 0.55, wide) + across * sin(a) * wide) * in_color.a + n * 0.16;
    v_rel *= 0.997; // a little nearer than the ground
    vec4 c = pc.vp * vec4(v_rel, 1.0);
    gl_Position = vec4(c.x, -c.y, c.z, c.w);
    v_dark = min(length(in_normal.xyz), 1.0) * (1.0 - in_color.a) * smoothstep(0.03, 0.22, dot(sun, up)) * smoothstep(0.10, 0.38, dot(sun, n)) * (1.0 - smoothstep(250.0, 420.0, length(v_rel)));
}
