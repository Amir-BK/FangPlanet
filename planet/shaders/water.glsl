// What the sea, the lakes, the rivers and their banks share: what water mirrors, how it dims what lies under it, and the stones of a bed.

// The sky in the direction r as water at p shows it, with the clouds that are there. `banks`: 1 where trees and hills stand round the water.
vec3 sky_in(vec3 p, vec3 up, vec3 r, float banks) {
    float high = max(dot(r, up), 0.0);
    float day = smoothstep(-0.12, 0.4, dot(up, pc.sun.xyz));
    vec3 left, sky = air(p, r, 1.0e6, 4, left) + vec3(0.0006, 0.0008, 0.0014);
    vec4 w = weather(up);
    sky = mix(sky, vec3(0.30, 0.42, 0.58) * day * max(overhead(w), 0.55), smoothstep(0.3, 0.9, w.x));
    if (high > 0.03) {
        vec3 q = p + r * ball(p, r, FEET + 70.0).y;
        vec4 there = over(normalize(q));
        float thick = heap(q, 70.0, there, 0), much = max(smoothstep(0.0, 0.85, thick), smoothstep(0.6, 0.95, there.x));
        sky = mix(sky, (vec3(0.27, 0.32, 0.39) * day + SUN * sunlight(q) * mix(0.060, 0.030, smoothstep(0.2, 1.0, thick))) * overhead(there), 0.72 * much * smoothstep(0.03, 0.16, high));
    }
    vec3 bank = mix(vec3(0.045, 0.070, 0.040), vec3(0.26, 0.30, 0.36), smoothstep(0.80, 0.90, abs(up.y))); // (trees, or snow)
    return mix(sky, bank * day, banks * smoothstep(0.30, 0.05, high));
}

#include "under.glsl"

// The slope of the smallest waves at p, which go with the wind. `more`: x the variance of the slopes that the dots do not show.
vec3 ripples(vec3 p, vec3 wind, float dot_, out vec2 more) {
    vec3 sum = vec3(0.0);
    more = vec2(0.0);
    float len = 1.9, t = pc.eye.w;
    for (int i = 0; i < 4; i++) {
        float keep = 1.0 - smoothstep(0.10, 0.42, dot_ / len);
        if (keep > 0.0) {
            vec3 go = (wind * 1.1 + vec3(0.21, -0.17, 0.13) * (i % 2 == 0 ? 1.0 : -1.0)) * (t * (0.55 + 0.30 * sqrt(len)));
            sum += noised((p - go) / len + float(i) * 11.0).xyz * (keep * 0.085);
        }
        more.x += 0.0013 * (1.0 - keep * keep);
        len *= 0.44;
    }
    return sum;
}

// The gas giant in it, as it stands in the sky there: a pale ball that the waves blur.
vec3 giant_in(vec3 up, vec3 r, float rough) {
#ifdef GIANT_SEEN
    vec4 g = frame.v[GIANT_SEEN];
    if (g.w <= 0.0) return vec3(0.0);
    float c = dot(r, g.xyz), blur = 0.02 + 1.2 * sqrt(rough);
    float off = acos(clamp(c, -1.0, 1.0)) / g.w, there = smoothstep(1.0 + blur / g.w, 1.0 - blur / g.w, off);
    if (there <= 0.0) return vec3(0.0);
    vec3 side = (r - g.xyz * c) / max(g.w, 0.01);
    vec3 n = normalize(side - g.xyz * sqrt(max(1.0 - dot(side, side), 0.02)));
    return vec3(0.62, 0.52, 0.47) * SUN * (0.055 * there * max(dot(n, pc.sun.xyz), 0.0)) * smoothstep(0.0, 0.10, dot(r, up)) * (1.0 - 0.9 * weather(up).x);
#else
    return vec3(0.0);
#endif
}

// The sun in it. `rough`: how much the waves finer than a dot spread it.
vec3 glitter(vec3 p, vec3 up, vec3 d, vec3 n, float rough, float shade) {
    vec3 h = normalize(pc.sun.xyz - d);
    float c = max(dot(n, h), 0.02);
    float t = (1.0 - c * c) / (c * c * rough);
    return SUN * sunlight(p) * (shade * exp(-t) / (3.14159 * rough * c * c * c * c) * (0.02 + 0.98 * pow(1.0 - max(dot(h, -d), 0.0), 5.0)) * 0.055 * step(0.0, dot(up, pc.sun.xyz) + 0.05));
}

// What is left of light after so many metres of clear fresh water.
vec3 dimmed(float metres) { return exp(-vec3(0.44, 0.135, 0.165) * metres); }

// A place on the ground as two numbers: the planet seen along the axis that stands most upright there.
vec2 planar(vec3 p, vec3 up) {
    vec3 a = abs(up);
    return a.x > a.y && a.x > a.z ? p.yz : a.y > a.z ? p.zx : p.xy;
}
vec3 unplanar(vec2 q, vec3 up) {
    vec3 a = abs(up);
    return a.x > a.y && a.x > a.z ? vec3(0.0, q) : a.y > a.z ? vec3(q.y, 0.0, q.x) : vec3(q, 0.0);
}

// Round stones, up to `size` metres wide, with room between them: how high a place is on its stone (0 beside them, 1 on top), the slope there, and a number of
// the stone's own. `many`: the part of the places that have one.
float cobbles(vec2 q, float size, float many, int key, out vec2 slope, out float own) {
    q /= size;
    vec2 c = floor(q);
    float top = 0.0;
    slope = vec2(0.0);
    own = 0.0;
    for (int j = -1; j <= 1; j++) for (int i = -1; i <= 1; i++) {
        vec2 k = c + vec2(i, j);
        uvec3 h = mash(uvec3(ivec3(k, key)));
        float r = float(h.x ^ h.z) * (1.0 / 4294967295.0);
        if (r > many) continue;
        vec2 at = q - (k + 0.5 + 0.34 * (vec2(h.xy) * (2.0 / 4294967295.0) - 1.0));
        // long stones, each of its own size and lying its own way
        float a = float(h.z) * (6.2832 / 4294967295.0), s = 0.34 + 0.34 * fract(r * 37.0);
        vec2 e = vec2(cos(a), sin(a)), g = vec2(-e.y, e.x);
        vec2 l = vec2(dot(at, e), dot(at, g) * 1.45) / s;
        // neither round nor square
        vec2 m = l * l;
        float far = sqrt(sqrt(m.x * m.x + m.y * m.y + 1.3 * m.x * m.y)), high = (1.0 - far * far) * (0.7 + 0.3 * fract(r * 91.0));
        if (high > top) { top = high; own = fract(r * 53.0); slope = (e * l.x + g * l.y * 1.45) * 0.9; }
    }
    return top;
}

// A bed or a bank of stones and sand at p: its colour, and in `bump` its slope. `dot_`: how much of it a dot covers, metres; `sandy`: 0 to 1.
vec3 gravel(vec3 p, vec3 up, float dot_, float sandy, out vec3 bump) {
    vec2 q = planar(p, up);
    float mid = noise(p * 0.45);
    vec3 col = mix(vec3(0.205, 0.180, 0.140), vec3(0.300, 0.255, 0.180), sandy) * (0.82 + 0.36 * mid);
    bump = vec3(0.0);
    vec2 s;
    float own;
    float fine = 1.0 - smoothstep(0.012, 0.05, dot_), some = 1.0 - smoothstep(0.03, 0.13, dot_), large = 1.0 - smoothstep(0.08, 0.40, dot_);
    col *= 1.0 - 0.30 * some;
    if (fine > 0.0) {
        float h = cobbles(q, 0.085, 1.0 - 0.6 * sandy, 3, s, own), there = fine * smoothstep(0.0, 0.25, h);
        col = mix(col, mix(vec3(0.12, 0.112, 0.10), vec3(0.36, 0.32, 0.26), own) * (0.55 + 0.5 * h), there);
        bump = unplanar(s, up) * there * 0.8;
    }
    if (some > 0.0) {
        float h = cobbles(q + 1.3, 0.27, 0.80 - 0.6 * sandy, 4, s, own), there = some * smoothstep(0.0, 0.14, h);
        col = mix(col * (1.0 - 0.3 * some * (1.0 - there)), mix(vec3(0.13, 0.125, 0.115), vec3(0.37, 0.34, 0.29), own * own) * (0.60 + 0.45 * h), there);
        bump = mix(bump, unplanar(s, up) * 0.75, there);
    }
    if (large > 0.0) {
        float h = cobbles(q + 3.7, 0.95, 0.42 * smoothstep(0.35, 0.65, mid) * (1.0 - 0.5 * sandy), 5, s, own), there = large * smoothstep(0.0, 0.10, h);
        float grain = noise(p * 9.0) * 0.5 + noise(p * 31.0) * 0.5;
        col = mix(col, mix(vec3(0.15, 0.145, 0.135), vec3(0.33, 0.305, 0.265), own) * (0.58 + 0.35 * h + 0.3 * grain), there);
        bump = mix(bump, unplanar(s, up) * 0.7, there);
    }
    return col;
}
