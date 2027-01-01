#version 450
#extension GL_GOOGLE_include_directive : require
#define BARE
#include "air.glsl"
#include "rock.glsl"
// The ground of the second moon: dust and stone in a sun that no air softens. The corners carry the craters that are large enough for them; the slopes of the
// finer ones, down to a hand's width, are added here.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec4 v_told;
layout(location = 0) out vec4 out_color;

void main() {
    dots();
    float far = length(v_rel);
    vec3 d = v_rel / far, p = v_rel + pc.eye.xyz, up = normalize(p);
    float dot_ = length(fwidth(v_rel)) * 0.45;
    float apart = ROCK * 1.5708 / 32.0 / exp2(floor(pc.at.w / 65536.0)); // between two corners
    float fresh = 0.0, unused = 0.0;
    vec3 slope = vec3(0.0);
    for (int i = 0; i < 8; i++) {
        float cell = ROCK_CELL[i];
        float keep = (i < 6 ? 1.0 - smoothstep(6.0, 12.0, cell / apart) : 1.0) * (1.0 - smoothstep(0.03, 0.12, dot_ / cell));
        // (the large ones are looked up for their rays alone)
        if (i < 3) { vec3 s = crater_slope(up, i, fresh); slope += keep * s; }
        else if (keep > 0.0) { float f = 0.0; slope += keep * crater_slope(up, i, f); fresh = max(fresh, f * keep); }
    }
    vec3 col = dust(up, fresh);
    float small = noise(p * 0.7), specks = 1.0 - smoothstep(0.012, 0.09, dot_);
    col *= 0.90 + 0.20 * mix(0.5, small, 1.0 - smoothstep(0.3, 1.2, dot_));
    if (specks > 0.0) col *= 1.0 + specks * (0.55 * noise(p * 6.1) + 0.45 * noise(p * 21.0) - 0.5) * 0.7;
    // the unevenness of the dust
    vec3 b = vec3(0.0);
    float len = 3.0;
    for (int i = 0; i < 4; i++) {
        float keep = 1.0 - smoothstep(0.12, 0.5, dot_ / len);
        if (keep > 0.0) b += keep * noised(p * (2.0 / len) + float(i) * 17.0).xyz * 0.10;
        len *= 0.34;
    }
    slope += b;
    slope -= up * dot(slope, up);
    vec3 n = normalize(normalize(v_normal) - slope);
    // dust throws light back to where it came from: brightest with the sun behind one
    float back = 0.86 + 0.34 * pow(max(dot(-d, pc.sun.xyz), 0.0), 6.0);
    out_color = vec4(shown(level_color(col * light(p, up, n, 1.0) * back)), 1.0);
}
