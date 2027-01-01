#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
// The ship's panes and the helmet: what is behind them, a little darker, and the sky in them.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec4 v_color;
layout(location = 0) out vec4 out_color;

void main() {
    float far = length(v_rel);
    vec3 d = v_rel / far;
    vec3 p = v_rel + pc.eye.xyz;
    vec3 up = normalize(p);
    vec3 n = normalize(v_normal);
    if (dot(n, d) > 0.0) n = -n;
    float edge = 0.04 + 0.96 * pow(1.0 - max(dot(n, -d), 0.0), 5.0);
    // from close to one looks through it and hardly sees it
    float off = smoothstep(1.5, 7.0, far);
    vec3 col = mirrored(p, up, reflect(d, n)) * edge * mix(0.10, 1.0, off);
    col += SUN * sunlight(p) * pow(max(dot(n, normalize(pc.sun.xyz - d)), 0.0), 500.0) * 0.12;
    float tint = mix(0.04, 0.20, off);
    out_color = vec4(shown(col) + shown(pow(v_color.rgb, vec3(2.2)) * 0.05) * tint, tint + 0.6 * edge * off * (1.0 - tint));
}
