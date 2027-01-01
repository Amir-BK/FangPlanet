#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
// Light added to the picture: lightning (alpha 1), and the engines' fire (alpha 0), a jet of glowing gas that the eye looks through. vessel.rs puts a box round each
// jet; here a ray goes through it, so the fire is there from every side, and brightest from straight behind, where one looks into the whole length of it.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec4 v_color; // of a box: r which engine, g how much it burns (255 is 2.5)
layout(location = 0) out vec4 out_color;

const float THROAT = 0.66; // how wide the nozzle is open, and how far one sees into it

vec3 jet(vec3 o, vec3 d, float much) {
    float full = min(much, 1.0), long_ = 1.2 + 7.5 * full + 4.0 * max(much - 1.0, 0.0);
    vec3 inv = 1.0 / mix(d, vec3(1.0e-5), lessThan(abs(d), vec3(1.0e-5)));
    vec3 a = (vec3(-1.3, -1.3, -0.9) - o) * inv, b = (vec3(1.3, 1.3, long_) - o) * inv;
    vec3 lo = min(a, b), hi = max(a, b);
    float s = max(max(lo.x, lo.y), max(lo.z, 0.0)), end = min(hi.x, min(hi.y, hi.z));
    if (end <= s) return vec3(0.0);
    // into the nozzle one sees only through its mouth
    vec2 mouth = o.xy - d.xy * (o.z * inv.z);
    bool open = d.z < 0.0 && o.z > 0.0 && length(mouth) < THROAT;
    const int N = 30;
    float dt = (end - s) / float(N), t = pc.eye.w;
    s += dt * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    vec3 sum = vec3(0.0);
    for (int i = 0; i < N; i++, s += dt) {
        vec3 q = o + d * s;
        float r = length(q.xy);
        if (q.z < 0.0) {
            if (open && r < THROAT) sum += vec3(0.55, 0.62, 1.0) * (dt * (0.10 + 0.9 * full) * (1.0 - 0.6 * r / THROAT)) + vec3(1.0, 0.42, 0.12) * (dt * 0.9 * smoothstep(0.35, THROAT, r) * (0.25 + full));
            continue;
        }
        float x = q.z / long_;
        float stir = noise(vec3(q.xy * 3.1, q.z * 1.3 - t * 34.0)) - 0.5;
        float wide = THROAT * (0.80 - 0.42 * x) * (1.0 + 0.30 * stir * (0.3 + x));
        float core = exp(-3.0 * r * r / (wide * wide)), skirt = exp(-1.1 * r * r / (wide * wide));
        float on = (1.0 - x) * (1.0 - x) * (0.35 + 0.65 * exp(-2.5 * x));
        // the knots of a fast jet
        float knot = pow(0.5 + 0.5 * cos(q.z * (4.6 - 1.2 * full)), 6.0) * exp(-0.30 * q.z) * full;
        sum += dt * on * (skirt * mix(vec3(0.10, 0.28, 1.0), vec3(0.34, 0.16, 0.85), x) * 0.85 + core * vec3(0.50, 0.68, 1.0) * (0.55 + 2.4 * knot));
    }
    return 1.0 - exp(-sum * (0.45 + 1.25 * full));
}

void main() {
    float far = length(v_rel);
    vec3 d = v_rel / far;
    if (v_color.a < 0.5) {
        if (dot(v_normal, d) > 0.0) discard; // (the box has a front and a back: once is enough)
        vec3 nozzle = vec3(v_color.r > 0.5 ? 3.15 : -3.15, 2.46, 8.05);
        out_color = vec4(jet(to_ship(-frame.v[SHIP + 1].xyz) - nozzle, to_ship(d), v_color.g * 2.5), 0.0);
        return;
    }
    // what cloud stands before the lightning hides it
    float at;
    out_color = vec4(v_color.rgb * v_color.a * clouds(pc.eye.xyz, d, far, at).a, 0.0);
}
