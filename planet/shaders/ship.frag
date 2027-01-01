#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#ifndef BARE
#include "under.glsl"
#include "wet.glsl"
#endif
// The ship's solid parts: the materials of vela/SPEC.md 15, the lamps of 16. The sun comes past the ship's own parts and through its windows, the sky as far as
// it is seen from there.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec3 v_ship;
layout(location = 3) in vec3 v_own;
layout(location = 4) in vec3 v_face;
layout(location = 5) in float v_tint;
layout(location = 6) flat in ivec2 v_is;
layout(location = 0) out vec4 out_color;

// colour, and in hundredths: rough, metal, coat
const uint HUE[42] = uint[42](0xE8E4D9u, 0xE8E4D9u, 0x34383Bu, 0x303438u, 0x121518u, 0x222426u, 0x656967u, 0x928A7Du, 0x353F43u, 0xB65325u, 0xDDE4E1u, 0xB9B6ACu, 0xDED6C5u, 0xB8AFA0u, 0xD2C5AEu, 0x998D7Du, 0xBC966Cu, 0x886545u, 0xCABDA5u, 0xDDD1B9u, 0xA36E53u, 0x424344u,
    0x77736Au, 0xD5CCB7u, 0x47392Bu, 0x556442u, 0x818461u, 0x171B1Bu, 0xB5A68Du, 0xB38A62u, 0x403C37u, 0x494642u, 0x514E47u, 0x8C887Eu, 0xFFE2B8u, 0xFF3020u, 0x30FF70u, 0xE8F0FFu, 0x0B1012u, 0x0B1012u, 0x0B1012u, 0xBC966Cu);
const ivec3 FEEL[42] = ivec3[42](ivec3(28, 0, 38), ivec3(28, 0, 38), ivec3(43, 10, 12), ivec3(32, 32, 18), ivec3(61, 4, 0), ivec3(74, 0, 0), ivec3(32, 88, 4), ivec3(27, 94, 3), ivec3(8, 0, 75), ivec3(30, 0, 35), ivec3(5, 0, 90), ivec3(26, 95, 5), ivec3(34, 0, 20), ivec3(47, 0, 8),
    ivec3(82, 0, 0), ivec3(56, 0, 4), ivec3(42, 0, 12), ivec3(49, 0, 8), ivec3(85, 0, 0), ivec3(86, 0, 0), ivec3(87, 0, 0), ivec3(70, 6, 0), ivec3(69, 5, 0), ivec3(62, 0, 5), ivec3(95, 0, 0), ivec3(60, 0, 4), ivec3(70, 0, 0), ivec3(12, 0, 58), ivec3(90, 0, 0), ivec3(47, 0, 8),
    ivec3(53, 0, 4), ivec3(91, 0, 0), ivec3(47, 15, 8), ivec3(54, 5, 4), ivec3(50, 0, 0), ivec3(50, 0, 0), ivec3(50, 0, 0), ivec3(50, 0, 0), ivec3(12, 0, 58), ivec3(12, 0, 58), ivec3(12, 0, 58), ivec3(42, 0, 14));

// The lamps: where, and how wide the room is that each lights (z from, to); the last two are at the hatch.
const int LAMPS = 14;
const vec4 LAMP[LAMPS] = vec4[LAMPS](vec4(-1.03, 3.43, -2.34, 1.0), vec4(1.03, 3.43, -2.34, 1.0), vec4(-1.03, 3.43, -0.72, 1.0), vec4(1.03, 3.43, -0.72, 1.0), vec4(-1.03, 3.43, 1.06, 1.0), vec4(1.03, 3.43, 1.06, 1.0),
    vec4(-0.72, 3.38, -4.36, 0.75), vec4(0.72, 3.38, -4.36, 0.75), vec4(-0.82, 3.42, 3.35, 1.3), vec4(0.82, 3.42, 3.35, 1.3), vec4(-0.82, 3.42, 5.57, 1.3), vec4(0.82, 3.42, 5.57, 1.3), vec4(-0.97, 3.40, 6.44, 0.7), vec4(0.97, 3.40, 6.44, 0.7));

float line(float d, float half_, float w) { return 1.0 - smoothstep(half_, half_ + w, abs(d)); }
float boxed(vec2 p, vec2 a, vec2 b, float r) {
    vec2 q = abs(p - (a + b) * 0.5) - (b - a) * 0.5 + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}
float ggx(float nh, float r) { float a = r * r, k = nh * nh * (a * a - 1.0) + 1.0; return a * a / (3.1416 * k * k); }

// The seams in the white skin (SPEC.md 8.1), as how deep a groove is there.
float seams(vec3 s, vec3 n, float px) {
    float g = 0.0, w = max(px, 0.0012), ax = abs(s.x);
    float thin = 0.0016, far = clamp(0.004 / px, 0.0, 1.0);
    if (ax < 2.0 && abs(n.z) < 0.8) {
        g = max(g, line(s.z - 2.20, thin, w));
        g = max(g, line(s.z - 6.12, thin, w));
        if (s.y < 1.9 || n.y > 0.6) g = max(g, line(s.z + 3.00, thin, w));
        if (n.y > 0.5) g = max(g, line(boxed(s.xz, vec2(-0.90, -2.20), vec2(0.90, 4.50), 0.22), thin, w));
        if (n.y < 0.5 && n.y > -0.7 && s.z < -3.0) g = max(g, line(boxed(s.zy, vec2(-5.15, 1.30), vec2(-3.72, 1.80), 0.07), thin, w));
        if (n.y < -0.5) g = max(g, max(line(boxed(vec2(ax, s.z), vec2(0.48, -3.20), vec2(1.55, -0.65), 0.12), thin, w), max(line(boxed(s.xz, vec2(-0.58, -8.85), vec2(0.58, -7.65), 0.08), thin, w), line(boxed(s.xz, vec2(-0.82, 3.05), vec2(0.82, 5.48), 0.12), thin, w))));
    }
    if (ax > 2.1 && ax < 4.3 && abs(n.z) < 0.9) {
        g = max(g, line(s.z - 2.18, thin, w));
        g = max(g, line(s.z - 7.24, thin, w));
        if (ax > 3.3 && abs(n.x) > 0.45) g = max(g, line(boxed(s.zy, vec2(5.95, 1.98), vec2(7.05, 2.92), 0.12), thin, w));
    }
    return g * far;
}

// A number in seven strokes a figure, its right lower corner at 0; `size` is a figure's height.
float figures(vec2 q, float value, float size, float w) {
    const int STROKES[10] = int[10](0x3F, 0x06, 0x5B, 0x4F, 0x66, 0x6D, 0x7D, 0x07, 0x7F, 0x6F);
    vec2 t = vec2(-q.x, q.y) / size;
    float cell = 0.72, k = floor(t.x / cell);
    int whole = int(value + 0.5);
    if (t.y < -0.1 || t.y > 1.1 || k < 0.0 || k > 5.0) return 0.0;
    for (int i = 0; i < int(k); i++) whole /= 10;
    if (whole == 0 && k > 0.0) return 0.0;
    int on = STROKES[whole % 10];
    vec2 c = vec2(0.5 - (t.x - k * cell - 0.11), t.y); // 0 to 0.5 from the left, 0 to 1 up
    float d = 1.0;
    for (int i = 0; i < 7; i++) {
        if (((on >> i) & 1) == 0) continue;
        bool flat_ = i == 0 || i == 3 || i == 6;
        vec2 m = i == 0 ? vec2(0.25, 1.0) : i == 3 ? vec2(0.25, 0.0) : i == 6 ? vec2(0.25, 0.5) : vec2(i == 1 || i == 2 ? 0.5 : 0.0, i == 1 || i == 5 ? 0.75 : 0.25);
        vec2 o = abs(c - m) - (flat_ ? vec2(0.19, 0.0) : vec2(0.0, 0.19));
        d = min(d, length(max(o, 0.0)));
    }
    return 1.0 - smoothstep(0.045, 0.045 + max(w / size, 0.02), d);
}

// The three pictures on the instruments (vela/src/flight.rs): on the left where one is heading, in the middle the horizon, on the right what the ship does.
vec3 picture(int which, vec3 s, vec3 up, float px) {
    const vec3 ink = vec3(0.50, 0.80, 0.78), warm = vec3(1.0, 0.42, 0.13);
    float w = max(px, 0.0007);
    vec4 dial = frame.v[DIALS];
    vec3 u = to_ship(up);
    vec3 north = normalize(to_ship(vec3(0.0, 1.0, 0.0)) - u * up.y + vec3(1.0e-5, 0.0, 0.0)), east = cross(north, u);
    vec3 c = vec3(0.006, 0.011, 0.014);
    if (which == 39) {
        vec2 q = vec2(s.x, s.y - 1.891);
        vec3 v = normalize(vec3(q, -0.30));
        float up_by = asin(clamp(dot(v, u), -1.0, 1.0));
        c = up_by > 0.0 ? mix(vec3(0.030, 0.11, 0.17), vec3(0.008, 0.030, 0.060), min(up_by * 2.2, 1.0)) : mix(vec3(0.085, 0.060, 0.036), vec3(0.030, 0.022, 0.015), min(-up_by * 2.2, 1.0));
        vec2 over = normalize(u.xy + vec2(0.0, 1.0e-4));
        float x = dot(q, vec2(over.y, -over.x)), wa = w * 3.2;
        c += ink * 0.9 * line(up_by, 0.0018, wa);
        float step_ = 0.08727, rung = round(up_by / step_);
        if (rung != 0.0) c += ink * 0.55 * line(up_by - rung * step_, 0.0009, wa) * step(abs(x), mod(rung, 2.0) == 0.0 ? 0.058 : 0.030) * step(0.016, abs(x));
        // where the nose points
        c = mix(c, warm, max(line(length(q) - 0.0085, 0.0009, w), line(q.y, 0.0009, w) * step(0.0085, abs(q.x)) * step(abs(q.x), 0.032)));
        // the way round along the top
        float way = atan(dot(v, east), dot(v, north)), ten = 0.17453;
        float band = smoothstep(0.088, 0.088 + w, q.y);
        c = mix(c, vec3(0.006, 0.011, 0.014), 0.75 * band);
        float mark = round(way / ten);
        c += ink * band * line(way - mark * ten, 0.0016, wa) * step(mod(mark, 3.0) == 0.0 ? 0.103 : 0.112, q.y) * 0.8;
        c = mix(c, warm, band * line(q.x, 0.0010, w) * step(q.y, 0.106));
        // speed on the left, height on the right
        for (int k = 0; k < 2; k++) {
            vec2 t = q - vec2(k == 0 ? -0.255 : 0.345, -0.014);
            float in_ = smoothstep(w, -w, boxed(t, vec2(-0.094, -0.014), vec2(0.010, 0.042), 0.006));
            c = mix(c, vec3(0.006, 0.011, 0.014), 0.8 * in_);
            c += ink * 0.35 * line(boxed(t, vec2(-0.094, -0.014), vec2(0.010, 0.042), 0.006), 0.0005, w);
            c += ink * 1.1 * figures(t, min(k == 0 ? dial.x : dial.y, 99999.0), 0.028, w);
        }
    } else if (which == 38) {
        // the rose, which turns under the ship
        vec2 q = vec2(s.x + 0.655, s.y - 1.868);
        float r = length(q), ahead = atan(-east.z, -north.z);
        float a = atan(q.x, q.y) + ahead, tick = 6.28319 / 36.0, k = round(a / tick);
        bool big = mod(k, 9.0) == 0.0;
        c += ink * line(r - 0.100, 0.0006, w) * 0.5;
        c += ink * line(r - 0.050, 0.0004, w) * 0.22;
        c += (big ? vec3(1.1) : ink * 0.6) * line((a - k * tick) * r, big ? 0.0013 : 0.0006, w) * step(r, 0.098) * step(big ? 0.078 : 0.088, r);
        vec2 n_ = vec2(sin(-ahead), cos(-ahead)), b = vec2(dot(q, n_), dot(q, vec2(n_.y, -n_.x)));
        c = mix(c, warm, smoothstep(w, -w, max(abs(b.y) * 1.4 + b.x - 0.074, 0.056 - b.x)));
        // the sun
        vec3 l = to_ship(pc.sun.xyz);
        vec2 at = normalize(vec2(l.x, -l.z) + 1.0e-5) * 0.064 * length(vec2(l.x, l.z));
        c += vec3(1.0, 0.86, 0.6) * smoothstep(0.0055 + w, 0.0055 - w, length(q - at)) * (dot(l, u) > 0.0 ? 1.0 : 0.25);
        // oneself
        c = mix(c, vec3(1.0), smoothstep(w, -w, max(abs(q.x) * 2.2 + q.y - 0.013, -0.009 - q.y + abs(q.x) * 0.5)));
    } else {
        // thrust: a bow that fills; the legs below it
        vec2 q = vec2(s.x - 0.655, s.y - 1.868);
        vec2 t = q - vec2(-0.085, 0.004);
        float r = length(t), a = atan(t.x, t.y) / 2.2; // -1 to 1 over the bow
        float bow = smoothstep(w, -w, abs(r - 0.074) - 0.0075) * step(abs(a), 1.0);
        float full = step(a * 0.5 + 0.5, clamp(dial.z * 0.8, 0.0, 1.0));
        c += bow * mix(ink * 0.10, dial.z > 1.02 ? warm : ink, full) * (0.75 + 0.25 * step(0.10, fract((a + 1.0) * 10.0)));
        c += ink * 1.1 * figures(t - vec2(0.030, -0.013), min(dial.z, 9.0) * 100.0, 0.026, w);
        // the three legs, full when they are out
        for (int k = 0; k < 3; k++) {
            vec2 g = q - (k == 0 ? vec2(0.110, 0.040) : vec2(k == 1 ? 0.072 : 0.148, -0.036));
            float d = boxed(g, vec2(-0.015, -0.021), vec2(0.015, 0.021), 0.005);
            bool moves = dial.w > 0.01 && dial.w < 0.99;
            vec3 hue = moves ? warm : ink;
            c += hue * 0.6 * line(d, 0.0007, w);
            c += hue * 0.55 * smoothstep(w, -w, d + 0.004) * step((g.y + 0.017) / 0.034, dial.w);
        }
        c += ink * 0.25 * (line(length(vec2((q.x - 0.110) * 1.0, q.y)) - 0.006, 0.0005, w));
    }
    return c;
}

void main() {
    of_ship = true;
    int m = v_is.x, grain = v_is.y & 3;
    bool indoors = (v_is.y & 4) != 0;
    float far = length(v_rel);
    vec3 d = v_rel / far;
    vec3 p = v_rel + pc.eye.xyz;
    vec3 up = normalize(p);
    vec3 s = v_ship, n = normalize(v_normal);
    vec3 e = to_ship(-d); // towards the eye
    if (!gl_FrontFacing && dot(n, e) < 0.0) n = -n;
    float px = length(fwidth(v_own)) * 0.7;
    vec3 col = pow(vec3((HUE[m] >> 16) & 255u, (HUE[m] >> 8) & 255u, HUE[m] & 255u) / 255.0, vec3(2.2)) * v_tint;
    float rough = float(FEEL[m].x) * 0.01, metal = float(FEEL[m].y) * 0.01, coat = float(FEEL[m].z) * 0.01;
    float power = frame.v[SHIP + 1].w;
    vec3 glow = vec3(0.0);

    // along the grain, and across it: of the two other axes the one that the face lies in
    vec3 o = v_own, f = abs(normalize(v_face));
    float along = grain == 0 ? o.x : grain == 1 ? o.y : o.z;
    float across = grain == 0 ? (f.y > f.z ? o.z : o.y) : grain == 1 ? (f.x > f.z ? o.z : o.x) : (f.y > f.x ? o.x : o.y);
    float third = o.x + o.y + o.z - along - across;
    if (grain == 3) { along = atan(o.y, o.x) * length(o.xy); across = f.z > 0.7 ? length(o.xy) : o.z; third = 0.0; }
    float near = smoothstep(0.0030, 0.0008, px), close = smoothstep(0.0009, 0.0002, px); // what is so fine is seen only from here
    vec3 bump = vec3(0.0);

    if (m == 1 || m == 2 || m == 3 || m == 9) {
        if (m == 1 && !indoors) {
            // the orange mark under the lounge's windows
            float z = s.z;
            if (abs(s.x) > 1.2 && abs(s.x) < 2.6 && z > -3.5 && z < 1.6) {
                float lo = z < -1.8 ? mix(1.765, 1.790, smoothstep(-3.46, -1.80, z)) : mix(1.790, 1.882, (z + 1.80) / 3.38);
                float hi = mix(1.765, 1.885, sqrt(clamp((z + 3.46) / 0.54, 0.0, 1.0)));
                float w = max(px, 0.0008);
                col = mix(col, pow(vec3(0xB6, 0x53, 0x25) / 255.0, vec3(2.2)), smoothstep(-w, w, min(s.y - lo, hi - s.y)));
            }
        }
        if (v_is.y < 4) {
            float g = seams(s, n, px);
            col *= 1.0 - 0.55 * g;
            rough += 0.15 * g;
            // dust gathers low down
            col *= 1.0 - 0.05 * smoothstep(0.55, 0.85, noise(s * vec3(1.1, 2.0, 0.7))) * smoothstep(2.6, 1.2, s.y);
        }
        rough += 0.02 * (noise(o * 9.0) - 0.5);
    } else if (m == 6 || m == 7 || m == 11) {
        // brushed along the grain
        float b = noise(vec3(across * 900.0, along * 14.0, third * 200.0)) - 0.5;
        float b2 = noise(vec3(across * 260.0, along * 5.0, third * 60.0)) - 0.5;
        col *= 1.0 + 0.16 * b * near + 0.10 * b2;
        rough += 0.07 * b2 + 0.05 * b * near;
        if (m == 7) col *= mix(vec3(1.0), mix(vec3(1.10, 0.96, 0.84), vec3(0.84, 0.94, 1.10), smoothstep(8.2, 8.75, s.z)), 0.7);
    } else if (m == 16 || m == 17 || m == 41) {
        float a = across, l = along, k = 0.0, gap = 0.0;
        if (m == 41) {
            float board = floor(a / 0.145);
            float off = fract(board * 0.382) * 1.9;
            float piece = floor((l + off) / 1.9);
            k = board * 7.1 + piece * 3.3;
            float e1 = min(fract(a / 0.145), 1.0 - fract(a / 0.145)) * 0.145, e2 = min(fract((l + off) / 1.9), 1.0 - fract((l + off) / 1.9)) * 1.9;
            gap = 1.0 - smoothstep(0.0009, 0.0009 + max(px, 0.0008), min(e1, e2));
            gap *= clamp(0.003 / px, 0.0, 1.0);
            col *= 0.93 + 0.16 * fract(sin(k * 12.9898) * 43758.5);
            l += k * 1.7;
        }
        float warp = 0.006 * noise(vec3(11.0 * a, 0.8 * l, k)) + 0.0016 * noise(vec3(35.0 * a, 2.2 * l, k));
        float rings = sin(6.2832 * (a + third * 0.4 + warp) / 0.0095);
        float fine = noise(vec3(380.0 * a, 6.0 * l, k)) - 0.5;
        float broad = noise(vec3(20.0 * a, 0.7 * l, k + 3.0)) - 0.5;
        float pores = smoothstep(0.80, 0.93, noise(vec3(520.0 * a, 17.0 * l, k + 9.0)));
        col *= 1.0 + (0.045 * rings * near + 0.11 * fine * near + 0.16 * broad) * (m == 17 ? 1.4 : 1.0);
        col *= mix(vec3(1.0), vec3(0.80, 0.74, 0.68), pores * near * 0.8);
        col *= mix(vec3(1.0), vec3(1.05, 0.98, 0.90), 0.5 + broad);
        col *= 1.0 - 0.62 * gap;
        rough += 0.06 * pores * near + 0.25 * gap;
    } else if (m == 14 || m == 18 || m == 19 || m == 20 || m == 28 || m == 31) {
        // woven: two ways of thread, over and under
        float pitch = m == 28 ? 0.0030 : m == 31 ? 0.0040 : m == 20 ? 0.0044 : 0.0019;
        vec2 t = vec2(across, along) / pitch;
        float seen = smoothstep(0.55, 0.15, px / pitch);
        vec2 c = cos(t * 6.2832);
        float over_ = step(0.5, fract((floor(t.x) + floor(t.y)) * 0.5));
        float weave = mix(c.x, c.y, over_);
        col *= 1.0 + 0.16 * weave * seen;
        col *= 1.0 + 0.10 * (noise(vec3(t * 0.11, 2.0)) - 0.5) + 0.09 * (noise(vec3(across * 9.0, along * 9.0, third * 9.0)) - 0.5);
        if (m == 20) col *= 1.0 - 0.28 * smoothstep(0.10, 0.03, abs(fract(along / 0.16) - 0.5) - 0.06);
        if (m == 28) col *= 1.0 - 0.16 * step(0.75, fract(along / 0.24));
        if (m == 31) col *= 1.0 + 0.5 * (noise(o * 420.0) - 0.5) * near;
        float rim = 1.0 - max(dot(n, e), 0.0);
        col *= 1.0 + 0.35 * rim * rim * rim;
    } else if (m == 29 || m == 30) {
        vec4 a = noised(o * 620.0), b = noised(o * 1400.0);
        bump = (a.xyz * 0.05 + b.xyz * 0.03) * close;
        col *= 1.0 + 0.12 * (a.w - 0.5) * near + 0.12 * (noise(o * 7.0) - 0.5);
        rough += 0.05 * (noise(o * 24.0) - 0.5);
    } else if (m == 21) {
        // raised lozenges
        vec2 t = vec2(across, along) / 0.046;
        vec2 c = fract(t) - 0.5;
        if (mod(floor(t.x) + floor(t.y), 2.0) > 0.5) c = c.yx;
        float l = smoothstep(0.03, -0.03, length(c * vec2(1.0, 3.4)) - 0.36) * smoothstep(0.012, 0.004, px);
        col *= 1.0 + 0.55 * l;
        rough -= 0.15 * l;
    } else if (m == 22 || m == 32 || m == 33 || m == 15 || m == 13) {
        float g = noise(o * 700.0) - 0.5;
        col *= 1.0 + 0.10 * g * near + 0.07 * (noise(o * 5.0) - 0.5);
        if (m == 22) col *= 1.0 - 0.10 * smoothstep(0.5, 0.8, noise(vec3(o.x * 3.0, 1.0, o.z * 1.2)));
    } else if (m == 24) {
        col *= 0.6 + 0.8 * noise(o * 190.0);
    } else if (m == 25 || m == 26) {
        col *= 0.75 + 0.5 * noise(o * 23.0);
    } else if (m == 34) {
        glow = vec3(1.0, 0.80, 0.55) * (0.9 + 2.2 * power);
    } else if (m == 35 || m == 36 || m == 37) {
        col = mix(vec3(0.02), col, 0.3);
        glow = pow(vec3((HUE[m] >> 16) & 255u, (HUE[m] >> 8) & 255u, HUE[m] & 255u) / 255.0, vec3(2.2)) * (0.15 + 1.6 * power);
    } else if (m >= 38 && m <= 40) {
        glow = picture(m, s, up, px) * (1.25 - 0.85 * smoothstep(0.55, 1.0, power));
    }
    if (close > 0.0 && dot(bump, bump) > 0.0) n = normalize(n - (bump - n * dot(bump, n)));

#ifndef BARE
    if (!indoors) {
        // rain: what is wet is darker and shines, with beads on it
        float wet = rained(p, up) * smoothstep(-0.55, 0.25, dot(from_ship(n), up));
        if (wet > 0.0) {
            vec3 b = beads(on_face(s, n), wet, px);
            vec3 t1 = abs(n.y) > 0.75 ? vec3(1.0, 0.0, 0.0) : abs(n.x) > abs(n.z) ? vec3(0.0, 0.0, 1.0) : vec3(1.0, 0.0, 0.0);
            n = normalize(n + (t1 * b.x + cross(n, t1) * b.y) * (0.45 * b.z));
            col *= 1.0 - 0.30 * wet * (1.0 - metal);
            rough = mix(rough, 0.07, 0.85 * wet);
            coat = max(coat, wet);
        }
    }
#endif

    // ---- light
    vec3 w = from_ship(n);
    vec3 l = to_ship(pc.sun.xyz);
    vec3 r = reflect(-e, n);
    rough = clamp(rough, 0.06, 1.0);
    // how dark the corner is
    float a1 = solid_at(s + n * 0.14) / 0.14, a2 = solid_at(s + n * 0.40) / 0.40, a3 = solid_at(s + n * 0.95) / 0.95;
    float corner = clamp(0.36 + 0.64 * (0.34 * min(a1, 1.0) + 0.36 * min(a2, 1.0) + 0.30 * min(a3, 1.0)) / 0.97, 0.0, 1.0);
    vec3 lift = s + n * 0.16;
    float open = open_at(lift, n);
    float facing = dot(n, l);
    float lit = facing > 0.0 ? past_ship(s + n * (0.075 + 0.07 * (1.0 - facing) * (1.0 - facing)), l, 0.05, 64) : 0.0;
    vec3 sun = sun_here(p, up);
    vec3 whole = light(p, up, w, 0.0); // the sky, if all of it were seen
    vec3 f0 = mix(vec3(0.04), col, metal);
    vec3 body = col * (1.0 - metal);
    vec3 out_ = vec3(0.0), shine = vec3(0.0);
    float ne = max(dot(n, e), 0.02);
    vec3 fres = f0 + (max(vec3(1.0 - rough), f0) - f0) * pow(1.0 - ne, 5.0);
    float cf = (0.04 + 0.96 * pow(1.0 - ne, 5.0)) * coat;

    out_ += body * sun * max(facing, 0.0) * lit;
    vec3 h = normalize(l + e);
    float nh = max(dot(n, h), 0.0);
    vec3 glint = sun * lit * step(0.0, facing);
    shine += glint * (f0 * ggx(nh, max(rough, 0.16)) * 0.55 + coat * 0.04 * ggx(nh, 0.17) * 0.8) * max(facing, 0.0) * 3.1416 * 0.5;

    vec3 round_ = whole * open * (indoors ? 1.0 : corner) + sun * 0.045 * open_at(lift, l) * (indoors ? 1.6 : 0.4);
    if (indoors) {
        // and what the floor and the seats throw back up: the more, the more window there is in the room
        float window = s.z < -3.05 ? 1.0 : mix(0.75, 0.16, smoothstep(1.9, 2.5, s.z));
        round_ += (whole * 0.22 + sun * 0.050 * max(l.y, 0.0)) * vec3(1.0, 0.93, 0.84) * window * (0.75 - 0.35 * n.y) * mix(0.5, 1.0, corner);
    }
    // what is open above the ramp sends its light in, and the floor and the walls hand it on
    vec3 room = vec3(0.0);
    if (indoors || (abs(s.x) < 1.6 && s.z > 6.3 && s.z < 9.8)) {
        float zone = s.z < -3.05 ? 0.0 : s.z < 2.2 ? 1.0 : 2.0;
        float inside_ = indoors ? 1.0 : smoothstep(1.5, 1.0, abs(s.x)) * smoothstep(9.6, 7.0, s.z);
        for (int k = 0; k < LAMPS; k++) {
            float z = LAMP[k].z < -3.05 ? 0.0 : LAMP[k].z < 2.2 ? 1.0 : 2.0;
            float way = z == zone ? 1.0 : 0.25;
            vec3 to = LAMP[k].xyz - s;
            float q = dot(to, to);
            vec3 t = to / sqrt(q);
            float cone = mix(0.22, 1.0, smoothstep(0.35, 0.85, t.y));
            float much = LAMP[k].w * way * cone / (0.35 + q);
            room += much * max(dot(n, t) * 0.9 + 0.1, 0.0) * vec3(1.0, 0.76, 0.50);
            vec3 h2 = normalize(t + e);
            shine += much * vec3(1.0, 0.76, 0.50) * power * 0.30 * (f0 * ggx(max(dot(n, h2), 0.0), max(rough, 0.2)) + coat * 0.04 * ggx(max(dot(n, h2), 0.0), 0.2)) * max(dot(n, t), 0.0) * inside_;
        }
        // and what the walls and the ceiling give back
        room = room * 0.34 + vec3(1.0, 0.82, 0.62) * (0.10 + 0.05 * n.y) ;
        room *= power * inside_ * mix(0.35, 1.0, corner);
    }
    out_ += body * (round_ + room);

    // what is mirrored: the sky where it is open, else the room
    float seen = open_at(lift, r);
    vec3 sky = mirrored(p, up, from_ship(normalize(mix(r, n, rough * rough)))) * smoothstep(0.02, 0.5, seen) * mix(1.0, 0.45, rough);
    vec3 env = sky * (indoors ? 0.8 : corner) + (indoors ? vec3(0.0) : (whole * 0.30 + sun * 0.02) * corner) * (1.0 - 0.7 * seen) + (indoors ? vec3(0.9, 0.78, 0.62) * 0.11 * power * corner : vec3(0.0));
    shine += env * (fres * (1.0 - 0.5 * rough) + cf);
    col = out_ * (1.0 - 0.5 * cf) + shine + glow;
#ifndef BARE
    if (!indoors) {
        float white = white_at(p, up);
        if (white > 0.0) col = mix(col, vec3(0.80, 0.84, 0.90) * (whole * open + sun * max(facing, 0.0) * lit), smoothstep(0.55, 0.85, dot(w, up)) * smoothstep(0.3, 0.9, white) * smoothstep(0.3, 0.8, open));
    }
#endif
#ifndef BARE
    if (!indoors) col = in_water(round_ship(), col, p, up, d);
#endif
    col = through(pc.eye.xyz, d, far, col);
    out_color = vec4(shown(col), 1.0);
}
