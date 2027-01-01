#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#include "rock.glsl"
#include "giants.glsl"
// Space: the stars, the sun, the gas giant and the second moon, behind the air and the clouds. With OVER only the giant and the moon, for when they stand before
// the planet: drawn over it.
layout(location = 0) in vec3 v_ray;
layout(location = 0) out vec4 out_color;

float star(vec3 d, float often, float few) {
    vec3 p = d * often, c = floor(p);
    uvec3 h = mash(uvec3(ivec3(c) + 1000));
    if (float(h.x) / 4294967295.0 > few) return 0.0;
    vec3 at = c + 0.3 + 0.4 * vec3(h & 1023u) / 1023.0;
    float off = length(cross(at, d));
    return smoothstep(0.16, 0.0, off) * (0.25 + 0.75 * pow(float(h.y) / 4294967295.0, 4.0));
}

void main() {
    vec3 d = normalize(v_ray);
    vec3 o = pc.eye.xyz;
    // (at.w: 0 neither, for when they are drawn once more over all this; 1 the giant alone, for when the moon has its ground; 2 both)
    vec4 there = pc.at.w > 0.5 ? bodies(o, d, pc.at.w > 1.5) : vec4(0.0);
#ifdef OVER
    // (what is thin covers more on the screen than in the light)
    float much = pow(there.a, 0.6);
    out_color = vec4(shown(there.rgb / max(there.a, 0.001)) * much, much);
    return;
#endif
    vec3 col = vec3(star(d, 150.0, 0.010) + 1.4 * star(d, 70.0, 0.010)) * vec3(0.9, 0.95, 1.0);
    // a veil of far stars
    float band = 1.0 - abs(dot(d, normalize(vec3(0.3, 0.75, 0.55))));
    col += vec3(0.050, 0.048, 0.060) * pow(band, 7.0) * fbm(d * 7.0, 4);
    // the sun
    float s = dot(d, pc.sun.xyz);
    vec3 left;
    vec3 glow = air(o, d, 1.0e6, 6, left);
    float seen = ball(o, d, R).x > 0.0 && ball(o, d, R).y > 0.0 ? 0.0 : 1.0;
    float daylight = dot(glow, vec3(0.33));
    col *= 1.0 - smoothstep(0.004, 0.07, daylight);
    col += SUN * seen * (smoothstep(0.99955, 0.99975, s) * 3.0 + 0.10 * pow(max(s, 0.0), 1800.0) + 0.012 * pow(max(s, 0.0), 120.0));
    // the planet's air lies before the giant, or, for an eye in the giant's clouds, behind them
    bool nearer = length(o - giant_at()) - GIANT < length(o);
    if (!nearer) col = col * (1.0 - there.a) + there.rgb;
    col = through(o, d, 1.0e6, col);
    if (nearer) col = col * (1.0 - there.a) + there.rgb;
    out_color = vec4(shown(col), 1.0);
}
