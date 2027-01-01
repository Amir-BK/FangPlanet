#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
#include "hold.glsl"
// The ship (vessel.rs): every corner says which part it belongs to, and the frame's numbers say where that part is.
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec4 in_normal;
layout(location = 2) in vec4 in_color; // the material, the tint, the grain (and whether it is indoors), the part
layout(location = 0) out vec3 v_rel;
layout(location = 1) out vec3 v_normal; // in the ship's frame
layout(location = 2) out vec3 v_ship;
layout(location = 3) out vec3 v_own; // in the part's own frame, and the normal there
layout(location = 4) out vec3 v_face;
layout(location = 5) out float v_tint;
layout(location = 6) flat out ivec2 v_is;

void main() {
    ivec4 c = ivec4(in_color * 255.0 + 0.5);
    vec4 q = frame.v[SHIP + 2 + 2 * c.w], at = frame.v[SHIP + 3 + 2 * c.w];
    v_own = in_pos;
    v_face = in_normal.xyz;
    v_ship = turned(q, in_pos) + at.xyz;
    v_normal = turned(q, in_normal.xyz);
    v_rel = from_ship(v_ship) + frame.v[SHIP + 1].xyz;
    vec4 p = pc.vp * vec4(v_rel, 1.0);
    gl_Position = at.w > 0.5 ? vec4(p.x, -p.y, p.z, p.w) : vec4(2.0, 2.0, 2.0, 1.0);
    v_tint = float(c.y) / 100.0;
    v_is = c.xz;
}
