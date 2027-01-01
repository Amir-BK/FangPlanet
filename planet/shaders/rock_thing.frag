#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#ifdef BARE
#include "rock.glsl"
#endif
// The surface of a stone: its cracks, pits and grain are worked out in the stone's own space, so they stay on it; dust lies on what looks up, and at the foot the
// stone goes over into the ground. Each detail ends where it would be finer than a dot.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec3 v_own;
layout(location = 3) in vec4 v_info; // metres over the ground, open, broken, width
layout(location = 4) flat in vec3 v_right;
layout(location = 5) flat in vec3 v_high;
layout(location = 6) flat in vec4 v_ground;
layout(location = 7) flat in vec3 v_soil;
layout(location = 8) flat in vec2 v_dots;
layout(location = 9) in float v_edge;
layout(location = 0) out vec4 out_color;

// how much of a thing `len` metres across is to be seen where a dot covers `px` metres
float seen(float len, float px) { return 1.0 - smoothstep(0.22, 0.6, px / len); }

void main() {
    cover(v_dots.x, v_dots.y);
    float far = length(v_rel);
    vec3 d = v_rel / far, p = v_rel + pc.eye.xyz, up = normalize(p);
    vec3 o = v_own;
    float px = length(fwidth(v_own)) * 0.7 + 1e-5;
    float height = v_info.x, open = v_info.y, broken = v_info.z, size = v_info.w;

    // slopes and colour in the stone's own space
    vec3 slope = vec3(0.0);
    float shade = 1.0, pale = 0.0, deep = 1.0;

    // broad mottling, and the lumps of the surface
    float mottle = noise(o * 2.3) * 0.65 + noise(o * 7.1 + 9.0) * 0.35;
    shade *= 0.90 + 0.20 * mottle;
    // broken out of it: sharp ridges and flat-sided hollows where a warped noise turns back on itself
    {
        float len = clamp(size * 0.34, 0.09, 0.9);
        for (int i = 0; i < 3; i++) {
            float keep = seen(len * 0.6, px);
            if (keep > 0.0) {
                vec4 q = noised(o / len + noised(o * (0.9 / len)).xyz * 0.22 + float(i) * 19.0);
                float v = q.w - 0.5, soft = 0.012 + px / len;
                slope += q.xyz * (-clamp(v / soft, -1.0, 1.0) * keep * (i == 0 ? 0.08 : 0.11));
                shade *= 1.0 - keep * 0.10 * (1.0 - smoothstep(0.0, 0.07, abs(v)));
            }
            len *= 0.41;
        }
    }
    {
        float len = 0.2;
        for (int i = 0; i < 2; i++) {
            float keep = seen(len, px) * smoothstep(0.5, 1.5, size / len);
            if (keep > 0.0) {
                vec4 q = noised(o / len + float(i) * 13.7);
                slope += q.xyz * (keep * 0.06);
                shade *= 1.0 + keep * (q.w - 0.5) * 0.09;
            }
            len *= 0.17;
        }
    }
    // cracks: where a warped noise goes through its middle, in places only
    for (int i = 0; i < 2; i++) {
        float len = i == 0 ? clamp(size * 0.55, 0.25, 1.4) : 0.17;
        float keep = seen(len * 0.12, px);
        if (keep <= 0.0 || size < len) continue;
        vec3 w = o / len + (noised(o * (2.1 / len) + 31.0).xyz) * 0.18 + float(i) * 5.3;
        vec4 q = noised(w);
        float v = q.w - 0.5;
        float where_ = smoothstep(0.38, 0.56, noise(o * (0.8 / len) + 71.0 + float(i)));
        float wide = (i == 0 ? 0.034 : 0.040) + px / len * 0.6;
        float line = (1.0 - smoothstep(wide * 0.35, wide, abs(v))) * where_ * keep * (1.0 - smoothstep(0.5, 1.6, px / len * 20.0) * 0.5);
        shade *= 1.0 - 0.65 * line;
        deep *= 1.0 - 0.6 * line;
        float lip = (1.0 - smoothstep(wide, wide * 2.2, abs(v))) * where_ * keep;
        slope += q.xyz * (sign(v) * 0.30 * lip);
    }
    // pits: at most one in a cell, and small enough to stay in it
    for (int i = 0; i < 2; i++) {
        float len = i == 0 ? 0.13 : 0.036;
        float keep = seen(len * 0.35, px) * (1.0 - 0.7 * broken);
        if (keep <= 0.0) continue;
        vec3 w = o / len + float(i) * 3.1, c = floor(w);
        uvec3 h = mash(uvec3(ivec3(c) + 1000));
        vec3 r = vec3(h >> 8u) / 16777216.0;
        if (r.z < 0.55) continue;
        float rad = 0.10 + 0.17 * r.x * r.x;
        vec3 to = w - c - 0.5 - (r.yzx - 0.5) * 0.4;
        float k = length(to) / rad;
        float pit = (1.0 - smoothstep(0.6, 1.0, k)) * keep;
        shade *= 1.0 - 0.30 * pit;
        deep *= 1.0 - 0.3 * pit;
        slope -= to / rad * (pit * 0.9);
    }
    // grain: crystals of two sizes
    for (int i = 0; i < 2; i++) {
        float len = i == 0 ? 0.022 : 0.0075;
        float keep = seen(len, px);
        if (keep <= 0.0) continue;
        float g = dice(ivec3(floor(o / len + o.yzx / len * 0.13)) + 500 * (i + 1));
        shade *= 1.0 + keep * (g - 0.5) * (0.22 + 0.28 * broken);
        pale = max(pale, keep * smoothstep(0.94, 0.99, g) * (0.5 + 0.5 * broken));
        slope += noised(o / len + 4.0).xyz * (keep * 0.20);
    }

    // the slopes, turned into the world and laid on the surface
    vec3 n = normalize(v_normal);
    vec3 back = cross(v_right, v_high);
    vec3 w = v_right * slope.x + v_high * slope.y + back * slope.z;
    w -= n * dot(w, n);
    n = normalize(n - w);

    vec3 ground = normalize(v_ground.xyz);
#ifdef BARE
    vec3 bare = dust(up, 0.0);
    vec3 soil = mix(bare, vec3(0.46, 0.445, 0.42), v_ground.w * 0.75); // rock.glsl `dust`, its fresh part
    float small = noise(p * 0.7);
    soil *= 0.90 + 0.20 * small;
    // stone is darker than the dust that lies about; a fresh break darker and colder still
    vec3 stone = mix(bare, vec3(0.225, 0.217, 0.205), 0.6);
    stone = mix(stone, stone * vec3(0.80, 0.83, 0.90), smoothstep(0.2, 0.7, broken));
    stone = mix(stone, vec3(0.52, 0.52, 0.50), pale);
#else
    float red = v_ground.w;
    vec3 soil = v_soil * (0.90 + 0.20 * noise(p * 0.7));
    // (as ground.frag has it: dark under the blades near by, and snow where it is cold)
    float grassy = smoothstep(0.0, 0.03, v_soil.g - v_soil.r);
    soil *= mix(1.0, mix(0.45, 1.0, smoothstep(20.0, 150.0, far)), grassy);
    float cold = abs(up.y) + 0.07 * (fbm(p * 0.006, 3) - 0.5) * 2.0;
    float warmth = 1.12 - 1.25 * cold * cold - max(length(p) - R, 0.0) / 900.0;
    float snowy = smoothstep(0.215, 0.165, warmth);
    soil = mix(soil, vec3(0.80, 0.84, 0.90), snowy);
    // grey-brown stone; in the desert layered red and yellow, as the cliffs there are
    float layer = o.y * 7.0 + noise(o * 0.7) * 0.8 + noise(o * 5.0) * 0.18;
    vec3 rusty = mix(vec3(0.31, 0.125, 0.065), vec3(0.50, 0.27, 0.135), smoothstep(0.25, 0.75, noise(vec3(layer, 3.0, 9.0))));
    rusty *= 0.86 + 0.28 * noise(vec3(layer * 3.7, 1.0, 2.0));
    vec3 grey = mix(vec3(0.155, 0.135, 0.115), vec3(0.285, 0.255, 0.22), noise(o * 0.9 + 17.0));
    vec3 stone = mix(grey, rusty, red);
    stone = mix(stone, stone * 1.18, smoothstep(0.2, 0.7, broken));
    stone = mix(stone, vec3(0.50, 0.46, 0.40), pale * (1.0 - 0.6 * red));
    // lichen where it is not dry
    float lichen = smoothstep(0.60, 0.70, noise(o * 5.0 + 3.0) * 0.6 + noise(o * 23.0) * 0.4) * (1.0 - red) * (1.0 - broken) * seen(0.1, px);
    stone = mix(stone, vec3(0.33, 0.34, 0.22), 0.55 * lichen * smoothstep(-0.1, 0.5, dot(n, up)));
#endif
    // edges are knocked about and show the paler stone
    float worn = smoothstep(0.15, 0.75, v_edge + (noise(o * 13.0) - 0.5) * 0.5);
    vec3 col = stone * shade * (1.0 + 0.30 * worn);

    // dust on what looks up
    float ragged = noise(o * 4.0 + 5.0) * 0.7 + noise(o * 19.0) * 0.3 - 0.5;
    float dusty = smoothstep(0.52, 0.92, dot(n, ground) + ragged * 0.75) * (1.0 - 0.45 * broken) * (1.0 - 0.7 * worn);
#ifdef BARE
    col = mix(col, soil * (0.96 + 0.08 * shade), dusty * 0.80);
#else
    col = mix(col, soil * (0.96 + 0.08 * shade), dusty * 0.80 * (1.0 - 0.45 * red) * (1.0 - 0.8 * grassy * (1.0 - snowy)));
    // snow lies on what is level enough to hold it
    col = mix(col, vec3(0.80, 0.84, 0.90), snowy * smoothstep(0.35, 0.75, dot(n, up) + ragged * 0.4));
#endif
    // and at the foot the ground goes up the stone, unevenly
    float reach = 0.015 + 0.055 * size;
    float heaped = noise(o * 2.7 + 61.0) * 1.6 + noise(o * 11.0) * 0.7 - 1.15;
    float foot = 1.0 - smoothstep(-0.2, 1.3, height / reach + heaped + ragged * 0.8);
    col = mix(col, soil * (0.70 + 0.16 * shade), foot * 0.85);
    // right where they meet it is the ground itself, so that no line shows
    float meet = 1.0 - smoothstep(0.0, 1.0, (height - 0.015) / (0.02 + 0.012 * size) + ragged * 1.2);
    col = mix(col, soil * 0.84, meet);
    n = normalize(mix(n, ground, max(max(foot * 0.55, meet), dusty * 0.15)));

    // hollows and the underside are dim, what is next to the ground too
    float contact = mix(0.62, 1.0, smoothstep(0.0, 0.16 * size + 0.02, height - reach * 0.5));
    float ao = mix(mix(open * deep * contact, 0.9, foot * 0.7), 1.0, meet);
#ifdef BARE
    float back_light = 0.86 + 0.34 * pow(max(dot(-d, pc.sun.xyz), 0.0), 6.0);
    // the sun as it is; only the light from all round is held back by what hides the sky
    vec3 lit = light(p, up, n, 0.35 + 0.65 * ao);
    vec3 no_sun = light(p, up, n, 0.0);
    lit = (lit - no_sun) + no_sun * (ao * ao * 1.15);
    // the sunlit ground all round throws some of it back up at the sides
    lit += sun_here(p, up) * (0.075 * (1.0 - 0.75 * dot(n, ground)) * max(dot(up, pc.sun.xyz), 0.0) * ao);
    out_color = vec4(shown(col * lit * back_light), 1.0);
#else
    col = snowed(col, p, up, n, 0.8) * (1.0 - 0.38 * wet_at(p, up));
    vec3 lit = light(p, up, n, 0.35 + 0.65 * ao);
    vec3 no_sun = light(p, up, n, 0.0);
    lit = (lit - no_sun) + no_sun * (ao * 0.95);
    col *= lit;
    col = through(pc.eye.xyz, d, far, col);
    out_color = vec4(shown(col), 1.0);
#endif
}
