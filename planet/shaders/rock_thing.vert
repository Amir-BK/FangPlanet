#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// Stones (rocks.rs): from binding 0 a shape one metre wide with its middle at the origin, from binding 1 a record for each stone. In pc.at.w stands how high
// the shape is. A stone leans with the ground and a little of its own, and a part of it is in the ground.
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec4 in_normal; // w: how much of it is a fresh break
layout(location = 2) in vec4 in_color;  // r: how open to the sky
layout(location = 3) in vec4 in_foot;   // where it stands, from the eye, and its width
layout(location = 4) in vec4 in_form;   // cos and sin of the turn; how the ground leans, east and north
layout(location = 5) in vec4 in_leaf;   // the ground round it (a square root); from which dots
layout(location = 6) in vec4 in_bark;   // the desert's red or the moon's bright dust, how deep it is sunk, a number of its own; up to which dots
layout(location = 0) out vec3 v_rel;
layout(location = 1) out vec3 v_normal;
layout(location = 2) out vec3 v_own;        // metres, in the stone's own space: where its grain is
layout(location = 3) out vec4 v_info;       // metres over the ground, open, broken, width
layout(location = 4) flat out vec3 v_right; // the stone's own axes
layout(location = 5) flat out vec3 v_high;
layout(location = 6) flat out vec4 v_ground; // the ground's normal there, and what stands in bark.r
layout(location = 7) flat out vec3 v_soil;
layout(location = 8) flat out vec2 v_dots;
layout(location = 9) out float v_edge;

float odd(float k) { return fract(sin(k * 91.7 + 13.1) * 4375.85); }

void main() {
    float size = in_foot.w, seed = floor(in_bark.b * 255.0 + 0.5), sink = in_bark.g;
    vec3 foot = in_foot.xyz;
    vec3 up = normalize(foot + pc.eye.xyz);
    vec3 e = normalize(cross(abs(up.y) > 0.999 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0), up)), n = cross(up, e);
    vec3 ground = normalize(up * sqrt(max(1.0 - dot(in_form.zw, in_form.zw), 0.05)) + e * in_form.z + n * in_form.w);
    vec3 tilt = (e * (odd(seed) - 0.5) + n * (odd(seed + 7.0) - 0.5)) * 0.55;
    vec3 high = normalize(mix(up, ground, 0.7) + tilt);
    vec3 right = e * in_form.x + n * in_form.y;
    right = normalize(right - high * dot(right, high));
    vec3 back = cross(right, high);
    float h = pc.at.w;
    float stretch = 0.85 + 0.3 * odd(seed + 3.0); // (no two of one shape quite alike)
    if (ship_size() > 0.0) {
        // nothing lies through the ship: under it stones go down into the ground
        vec3 o = foot - pc.ship.xyz;
        float over = -dot(o, up), tall = h * size;
        size *= 1.0 - (1.0 - smoothstep(8.5, 11.5, length(o + up * over))) * smoothstep(tall + 6.0, tall + 1.0, over);
    }
    vec3 q = (right * in_pos.x + high * (in_pos.y * stretch) + back * in_pos.z) * size;
    v_rel = foot + ground * (h * stretch * size * (0.5 - sink)) + q;
    vec3 m = normalize(vec3(in_normal.x, in_normal.y / stretch, in_normal.z));
    v_normal = right * m.x + high * m.y + back * m.z;
    v_own = vec3(in_pos.x, in_pos.y * stretch, in_pos.z) * size + vec3(odd(seed + 1.0), odd(seed + 2.0), odd(seed + 5.0)) * 40.0;
    v_info = vec4(dot(v_rel - foot, ground), in_color.r, in_normal.w, size);
    v_right = right;
    v_high = high;
    v_ground = vec4(ground, in_bark.r);
    v_soil = in_leaf.rgb * in_leaf.rgb;
    v_edge = in_color.g;
    v_dots = vec2(in_leaf.a, in_bark.a) * 255.0;
    vec4 g = pc.vp * vec4(v_rel, 1.0);
    gl_Position = vec4(g.x, -g.y, g.z, g.w);
}
