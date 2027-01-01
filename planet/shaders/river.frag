#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#include "water.glsl"
// The water of a river: clear, with its stones under it, ripples and foam that go with the stream; the curtains of a fall, and the spray at its foot. The colour
// goes out multiplied by how much it covers.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec2 v_uv;
layout(location = 2) in vec4 v_how;
layout(location = 3) flat in float v_kind;
layout(location = 0) out vec4 out_color;

// Value noise on a river, 0 to 1, and its slope. It repeats after 512 m along, as the way along a river does (waters.rs WRAP); `per`: in cells.
vec3 flow(vec2 q, int per, int key) {
    vec2 c = floor(q), f = q - c;
    ivec2 i = ivec2(c);
    int x = i.x & (per - 1), y = (i.x + 1) & (per - 1);
    vec2 u = f * f * (3.0 - 2.0 * f), du = 6.0 * f * (1.0 - f);
    float a = dice(ivec3(x, i.y, key)), b = dice(ivec3(y, i.y, key)), d = dice(ivec3(x, i.y + 1, key)), e = dice(ivec3(y, i.y + 1, key));
    return vec3(du * vec2(mix(b - a, e - d, u.y), mix(d - a, e - b, u.x)), mix(mix(a, b, u.x), mix(d, e, u.x), u.y));
}

// The same, carried along by water that is faster here than there: two pictures of it that each go for a moment, one fading in while the other fades out.
vec3 carried(vec2 uv, vec2 many, int per, int key, float speed) {
    const float LASTS = 2.6;
    float t = pc.eye.w / LASTS + 0.37 * float(key);
    float a = fract(t), b = fract(t + 0.5);
    int na = int(floor(t)) & 63, nb = int(floor(t + 0.5)) & 63;
    vec2 back = vec2(speed * LASTS, 0.0);
    vec3 p = flow((uv - back * (a - 0.5)) * many + vec2(0.0, float(na) * 17.0), per, key);
    vec3 q = flow((uv - back * (b - 0.5)) * many + vec2(0.0, float(nb) * 29.0), per, key + 1);
    vec3 v = mix(q, p, 1.0 - abs(2.0 * a - 1.0));
    v.z = (v.z - 0.5) * 1.25 + 0.5; // (the mean of two is flatter than one)
    return vec3(v.xy * many, v.z);
}

void main() {
    dots();
    float far = length(v_rel);
    vec3 d = v_rel / far;
    vec3 p = v_rel + pc.eye.xyz;
    vec3 up = normalize(p);
    float dot_ = length(fwidth(v_rel)) * 0.7;
    float half_ = v_how.x, white = v_how.y, speed = v_how.z, there = v_how.w;

    if (v_kind > 1.5) {
        float r = length(v_uv);
        if (r > 1.0) discard;
        float n = noise(vec3(v_uv * 1.7, white * 90.0 + pc.eye.w * 0.35)) * 0.65 + noise(vec3(v_uv * 4.1, white * 50.0 - pc.eye.w * 0.5)) * 0.35;
        float a = smoothstep(1.0, 0.15, r + 0.55 * (n - 0.35)) * sin(3.1416 * clamp(speed, 0.0, 1.0)) * 0.40 * smoothstep(1.0, 4.0, far);
        vec3 c = through(pc.eye.xyz, d, far, vec3(0.88, 0.92, 0.95) * light(p, up, up, 0.8));
        out_color = vec4(shown(c) * a, a);
        return;
    }

    // which way is along: from how the two numbers change over the picture
    vec3 px = dFdx(v_rel), py = dFdy(v_rel);
    vec2 ux = dFdx(v_uv), uy = dFdy(v_uv);
    float det = ux.x * uy.y - uy.x * ux.y;
    vec3 along = (px * uy.y - py * ux.y) * sign(det), side = (py * ux.x - px * uy.x) * sign(det);
    along = normalize(along + up * 1.0e-9);
    vec3 face = normalize(cross(px, py));
    if (dot(face, d) > 0.0) face = -face;
    side = normalize(side - along * dot(side, along));

    if (v_kind > 0.5) {
        // a curtain: threads that fall faster and faster, thick at the lip and torn further down
        float t = pc.eye.w * speed, down = clamp(white * 2.0, 0.0, 1.0);
        vec2 q = vec2(v_uv.x - t, v_uv.y);
        float keep = 1.0 - smoothstep(0.10, 0.40, dot_);
        vec3 a = flow(q * vec2(0.25, 2.3), 128, 41), b = flow(q * vec2(0.5, 6.5), 256, 42), c = flow(vec2(v_uv.x - t * 0.93, v_uv.y) * vec2(1.0, 1.1), 512, 43);
        float n = a.z * 0.45 + mix(0.5, b.z, keep) * 0.30 + c.z * 0.25;
        float rim = smoothstep(half_, half_ - 0.5, abs(v_uv.y) + 0.5 * (a.z - 0.5));
        float body = smoothstep(0.30 + 0.16 * down + 0.10 * (1.0 - there), 0.56 + 0.10 * down, n + 0.25 * (1.0 - down));
        float alpha = rim * body * mix(0.96, 0.85, down) * smoothstep(0.0, 0.5, there);
        vec3 nn = normalize(normalize(up * dot(d, up) - d + up * 0.01) + face * 0.25 + side * ((a.y * 0.35 + b.y * 0.20 * keep)) * 0.5 + up * 0.4);
        vec3 l = light(p, up, nn, 1.0) * 0.72 + light(p, up, up, 0.0) * 0.45;
        // glassy and green where it goes over the lip, white soon after
        float foam = smoothstep(0.02, 0.30, white * 2.0 + 0.5 * (n - 0.5));
        vec3 col = mix(vec3(0.10, 0.23, 0.22), vec3(0.80, 0.86, 0.89) * (0.70 + 0.5 * n), foam) * l;
        col = through(pc.eye.xyz, d, far, col);
        out_color = vec4(shown(col) * alpha, alpha);
        return;
    }

    // ---- the river itself -----
    float x = v_uv.y / max(half_, 0.1);
    // its edge wanders in and out between the stones
    float m = abs(v_uv.y) - half_ + 0.55 * (noise(p * 0.9) - 0.5) + 0.22 * (noise(p * 3.1) - 0.5) + 0.10 * sin(pc.eye.w * 1.1 + v_uv.x * 1.7);
    float edge = smoothstep(0.10 + dot_, -0.12 - dot_, m);
    if (edge * there <= 0.003) discard;
    float deep = max(-m, 0.0) / max(half_, 0.5);
    deep = (0.4 + 0.35 * min(half_, 6.0)) * sqrt(clamp(deep * (2.0 - min(deep, 1.0)), 0.0, 1.0)) * (0.65 + 0.7 * noise(p * 0.35));

    // ripples
    vec2 s = vec2(0.0);
    float quick = clamp(speed * 0.45, 0.25, 1.6);
    float k0 = 1.0 - smoothstep(0.25, 1.0, dot_), k1 = 1.0 - smoothstep(0.10, 0.40, dot_), k2 = 1.0 - smoothstep(0.035, 0.14, dot_);
    vec3 a = carried(v_uv, vec2(0.5, 0.9), 256, 1, speed * 0.85);
    s += a.xy * 0.075 * quick * k0;
    vec3 b = vec3(0.0, 0.0, 0.5), c = b;
    if (k1 > 0.0) { b = carried(v_uv, vec2(1.0, 2.6), 512, 3, speed); s += b.xy * 0.040 * quick * k1; }
    if (k2 > 0.0) { c = carried(v_uv, vec2(4.0, 6.5), 2048, 5, speed * 1.05); s += c.xy * 0.014 * quick * k2; }
    // and waves that stand where it goes over something
    s.x += white * 0.5 * (flow(v_uv * vec2(0.5, 0.55), 256, 9).x) * k0;
    vec3 n = normalize(face - along * s.x - side * s.y);

    // the bed, seen through the surface
    vec3 into = refract(d, n, 0.75);
    float path = deep / max(-dot(into, up), 0.35);
    vec3 under = p + into * path, bump;
    float shade = cloud_shade(p);
    vec3 bed = gravel(under, up, dot_, 0.35, bump) * 0.72;
    bed = mix(bed, bed * vec3(0.55, 0.72, 0.38), 0.55 * smoothstep(0.35, 0.75, noise(under * 0.8)) * smoothstep(0.1, 0.5, deep)); // (weed)
    vec3 l = light(p, up, up, 1.0);
    vec3 lb = light(p, up, normalize(up - (bump - up * dot(bump, up)) * 0.8), 1.0);
    // light that the ripples have gathered
    float net = k1 * smoothstep(0.02, 0.35, deep) * exp(-deep * 0.8);
    float line_ = 1.0 - abs(2.0 * carried(v_uv + into.xy * 0.3, vec2(1.0, 2.0), 512, 11, speed * 0.55).z - 1.0);
    lb *= 1.0 + net * 1.6 * (pow(line_, 5.0) - 0.22) * max(dot(up, pc.sun.xyz), 0.0);
    vec3 down = dimmed(path + deep * 0.6);
    vec3 col = bed * lb * down + vec3(0.020, 0.058, 0.050) * l * (1.0 - dimmed(path * 1.3).g) * 1.3;

    // what it mirrors
    float view = max(dot(n, -d), 0.02);
    float mirror = 0.02 + 0.98 * pow(1.0 - view, 5.0) * 0.8;
    vec3 r = reflect(d, n);
    if (dot(r, up) < 0.02) r = normalize(r + up * (0.04 - dot(r, up)));
    col = mix(col, sky_in(p, up, r, 0.85), mirror);
    col += glitter(p, up, d, n, mix(0.012, 0.09, smoothstep(0.05, 3.0, dot_)), shade) * 0.8;

    // foam: streaks in the stream, more where it is steep, and a little along the banks
    float streak = flow(vec2(v_uv.x - pc.eye.w * speed * 0.0, v_uv.y) * vec2(0.125, 0.8), 64, 21).z;
    float fine = mix(0.5, a.z * 0.45 + b.z * 0.35 + c.z * 0.20, k0);
    // (bubbles: what foam is made of, where one is near enough to see it torn)
    float torn = k2 > 0.0 ? 0.30 * k2 * (carried(v_uv, vec2(8.0, 11.0), 4096, 7, speed).z + 0.6 * c.z - 0.8) : 0.0;
    float w = clamp(white * (0.72 + 0.5 * streak), 0.0, 1.0);
    float foam = smoothstep(0.78 - 0.62 * w, 0.93 - 0.50 * w, fine + torn + 0.18 * w) * smoothstep(0.08, 0.30, w);
    foam *= mix(1.0, 0.45 + 0.75 * smoothstep(0.30, 0.62, c.z + torn), k2 * (1.0 - 0.7 * w));
    foam = mix(foam, w * 0.62, 1.0 - k0);
    float rim = smoothstep(-0.55, -0.05, m) * smoothstep(0.50, 0.66, fine + torn + 0.08 * quick - 0.06) * clamp(speed * 0.7, 0.0, 1.0) * k1;
    foam = clamp(max(foam, 0.55 * rim), 0.0, 1.0);
    col = mix(col, vec3(0.84, 0.88, 0.90) * l * (0.72 + 0.4 * b.z), foam * 0.92);

    col = through(pc.eye.xyz, d, far, col);
    float alpha = edge * there;
    out_color = vec4(shown(level_color(col)) * alpha, alpha);
}
