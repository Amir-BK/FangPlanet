#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#ifndef BARE
#include "wet.glsl"
#endif
// The ship's glass: what is behind it, a little darker from outside, and the sky in it; from inside one hardly sees it.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec3 v_ship;
layout(location = 3) in vec3 v_own;
layout(location = 4) in vec3 v_face;
layout(location = 5) in float v_tint;
layout(location = 6) flat in ivec2 v_is;
layout(location = 0) out vec4 out_color;

void main() {
    of_ship = true;
    float far = length(v_rel);
    vec3 d = v_rel / far;
    vec3 p = v_rel + pc.eye.xyz;
    vec3 up = normalize(p);
    vec3 n = normalize(from_ship(v_normal));
    bool inside = dot(n, d) > 0.0;
    if (inside) n = -n;
    float edge = 0.04 + 0.96 * pow(1.0 - max(dot(n, -d), 0.0), 5.0);
    vec3 r = reflect(d, n);
    vec3 col;
    float tint;
    if (inside) {
        col = vec3(0.9, 0.78, 0.62) * 0.05 * frame.v[SHIP + 1].w * edge;
        tint = 0.03;
    } else {
        float open = smoothstep(0.02, 0.45, open_at(v_ship + normalize(v_normal) * 0.2, to_ship(r)));
        col = mirrored(p, up, r) * edge * open;
        vec3 h = normalize(pc.sun.xyz - d);
        col += sun_here(p, up) * past_ship(v_ship + normalize(v_normal) * 0.1, to_ship(pc.sun.xyz), 0.05, 40) * 0.04 * 40.0 * pow(max(dot(n, h), 0.0), 900.0);
        tint = v_is.x == 8 ? 0.34 : 0.10;
    }
    float cover = tint + (1.0 - tint) * edge * (inside ? 0.1 : 0.9);
    vec3 over_ = shown(col) + vec3(0.030, 0.040, 0.044) * tint;
#ifndef BARE
    float wet = rained(p, up);
    if (wet > 0.0) {
        vec3 m = normalize(v_normal);
        vec3 b = beads(on_face(v_ship, m), wet, length(fwidth(v_ship)) * 0.7);
        if (b.z > 0.0) {
            // a drop is a small lens: the sky stands at its foot and the dark land at its head
            vec3 bright = mirrored(p, up, normalize(up + 0.3 * -d)) * 0.9 + light(p, up, up, 0.0) * 0.5, dull = light(p, up, up, 0.0) * 0.10;
            vec3 c = mix(dull, bright, smoothstep(-0.7, 0.9, b.y)) + bright * 0.9 * smoothstep(0.35, 0.10, length(b.xy - vec2(-0.25, -0.45)));
            float k = b.z * (0.34 + 0.40 * smoothstep(0.3, 1.0, length(b.xy)));
            over_ = mix(over_, shown(c), k);
            cover = mix(cover, 1.0, k);
        }
    }
#endif
    out_color = vec4(over_, cover);
}
