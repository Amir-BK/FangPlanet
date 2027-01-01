#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#ifndef BARE
#include "under.glsl"
#endif
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec4 v_color; // alpha: 1 plain; of the ship (vessel.rs): 0.93 satin, 0.84 clear coat, a half indoors, 0.39 of wood there, 0 it glows
layout(location = 0) out vec4 out_color;

void main() {
    dots();
    float far = length(v_rel);
    vec3 d = v_rel / far;
    vec3 p = v_rel + pc.eye.xyz;
    vec3 up = normalize(p);
    vec3 col = pow(v_color.rgb, vec3(2.2));
    if (v_color.a < 0.25) {
        col *= 2.2;
    } else if (v_color.a < 0.65) {
        col *= 0.85; // the light of the cabin is in the colour
        if (v_color.a < 0.45) {
            // planks, and the grain along them: across and along in metres (vessel.rs, `dress_all`)
            vec2 at = v_normal.xy * 127.0 / vec2(64.0, 8.0) + vec2(2.0, 0.0);
            float k = floor(at.x / 0.125);
            float f = fract(at.x / 0.125);
            float seen = 1.0 - smoothstep(0.02, 0.06, fwidth(at.x));
            float grain = noise(vec3(at.x * 70.0, at.y * 2.3 + k * 7.0, k * 3.1)) * 0.6 + noise(vec3(at.x * 190.0, at.y * 5.0, k)) * 0.4;
            col = mix(col, vec3(dot(col, vec3(0.3, 0.6, 0.1))), 0.18) * 1.35;
            col *= 1.0 + seen * (0.30 * (noise(vec3(k * 5.3, 1.7, 0.5)) - 0.5) + 0.55 * (grain - 0.5));
            col *= 1.0 - seen * 0.55 * (smoothstep(0.94, 0.985, f) + 1.0 - smoothstep(0.015, 0.05, f)) ;
        }
    } else {
        of_ship = v_color.a < 0.97;
        // corners without a normal have flat faces
        vec3 n = v_normal;
        bool flat_ = dot(n, n) < 0.05;
        if (flat_) n = cross(dFdx(v_rel), dFdy(v_rel));
        n = normalize(n);
        if (flat_ && dot(n, d) > 0.0) n = -n;
        if (flat_) col = snowed(col, p, up, normalize(n + up * 0.5), 0.62);
        vec3 l = light(p, up, n, 1.0);
        col *= l;
        if (of_ship) {
            bool coat = v_color.a < 0.89;
            float edge = 0.04 + 0.96 * pow(1.0 - max(dot(n, -d), 0.0), 5.0);
            col += mirrored(p, up, reflect(d, n)) * edge * (coat ? 0.8 : 0.25);
            float to_sun = max(dot(n, normalize(pc.sun.xyz - d)), 0.0) * step(0.0, dot(n, pc.sun.xyz));
            col += sun_here(p, up) * (16.0) * (coat ? pow(to_sun, 320.0) * 0.20 : pow(to_sun, 40.0) * 0.010);
        }
    }
#ifndef BARE
    if (pc.at.xyz == vec3(0.0)) col = in_water(round_person(), col, p, up, d); // (the person, and what they wear)
#endif
    col = through(pc.eye.xyz, d, far, col);
    out_color = vec4(shown(level_color(col)), 1.0);
}
