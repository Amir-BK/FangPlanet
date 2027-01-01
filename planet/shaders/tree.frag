#version 450
#extension GL_GOOGLE_include_directive : require
#define NEAR_STEPS 3 // many leaves lie one behind the other, and all of them are near
#include "air.glsl"
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec4 v_color;
layout(location = 3) flat in vec2 v_dots;
layout(location = 0) out vec4 out_color;

void main() {
    cover(v_dots.x, v_dots.y);
    float far = length(v_rel);
    vec3 d = v_rel / far, p = v_rel + pc.eye.xyz, up = normalize(p);
    vec3 col = pow(v_color.rgb, vec3(2.2));
    vec3 n = normalize(v_normal);
    vec3 l;
    if (v_color.a > 0.25) {
        // as look.frag has it: light falls through leaves and from one to the next, so that the shaded side of a crown is a deep green and not black
        if (v_color.a > 0.75) col = mix(vec3(dot(col, vec3(0.30, 0.59, 0.11))), col, 0.78) * vec3(0.86, 0.80, 0.58);
        else n = normalize(n + up * 1.5);
        float wrap = 0.60, high = dot(n, pc.sun.xyz);
        float lit = max((high + wrap) / (1.0 + wrap), 0.0) + 0.30 * pow(max(dot(d, pc.sun.xyz), 0.0), 3.0);
        l = light(p, up, up, 0.0) + sun_here(p, up) * lit;
        l *= mix(0.82, 1.0, clamp(dot(n, up) * 0.5 + 0.5, 0.0, 1.0));
    } else {
        l = light(p, up, n, 1.0);
    }
    col = snowed(col, p, up, n, v_color.a > 0.25 ? 0.60 : 0.5);
    col *= l;
    col = through(pc.eye.xyz, d, far, col);
    out_color = vec4(shown(col), 1.0);
}
