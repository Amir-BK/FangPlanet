#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#include "water.glsl"
#include "waves.glsl"
// The ground and the sea. The corners only say what kind of place it is; the colours, the small bumps, the ripples and the waves are made here, dot by dot,
// out of the place itself, and each of them ends where it would be finer than the dots.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec4 v_told;
layout(location = 0) out vec4 out_color;

void main() {
    dots();
    float far = length(v_rel);
    vec3 d = v_rel / far;
    vec3 p = v_rel + pc.eye.xyz;
    vec3 up = normalize(p);
    float dot_ = length(fwidth(v_rel)) * 0.7; // how much ground a dot covers, metres
    float raw = v_told.x * 2.0 - 1.0; // over the nearest water (patch.rs `told`)
    raw = sign(raw) * (abs(raw) < 0.5 ? abs(raw) * 6.4 : 3.2 * exp2((abs(raw) * 2.0 - 1.0) * 3.321928));
    float high = length(p) - R, h = max(high, 0.0);
    float inland = smoothstep(0.35, 1.1, high - raw); // (the water there is a lake or a river)
    vec3 n = normalize(v_normal);

    float big = fbm(p * 0.006, 3), mid = noise(p * 0.045), small = noise(p * 0.31);
    float shore = raw;
    vec3 col;
    if (shore < 0.0) {
        // the bed of the sea or of a lake, as one sees it through the water. (What the surface itself does is sea.frag's.)
        float deep = -shore;
        bool lake = inland > 0.5;
        float cold = abs(up.y), warm = 1.12 - 1.25 * cold * cold - h / 900.0;
        vec3 own = body_of(clamp(warm, 0.0, 1.0), lake);
        if (deep > 10.5) { // nothing of it is seen
            // (but at its horizon a look that goes in over the shallows before it meets it)
            vec3 c = own * light(p, up, up, 1.0);
            if (far > 600.0 && dot(d, up) > -0.27) c = through(pc.eye.xyz, d, far, c);
            else {
                // (down a steep bank one sees it through the shallows too: then with the air before it, or the shore has a black rim)
                vec3 left, glow = air(pc.eye.xyz, d, far, 5, left);
                c = c * left + glow;
            }
            out_color = vec4(shown(c), 1.0);
            return;
        }
        // where the ray went in, and how the ripples there have bent it
        float down = max(-dot(d, up), 0.12);
        vec3 in_ = p - d * (deep / down);
        vec2 none;
        vec3 wind = frame.v[WAVES + 1].xyz, bend = ripples(in_, wind, dot_, none) * (0.30 + 0.9 * frame.v[WAVES + 1].w);
        bend -= up * dot(bend, up);
        vec3 q = p + bend * (min(deep, 3.0) * 0.55);
        float path = deep / sqrt(1.0 - (1.0 - down * down) * 0.5625);
        vec3 bump = vec3(0.0);
        float patch_ = noise(q * 0.055) * 0.6 + noise(q * 0.19) * 0.4;
        if (lake) {
            // stones at the edge, and soon mud and weed
            vec3 stones = gravel(q, up, dot_, 0.55, bump) * 1.15;
            float soft = smoothstep(0.5, 2.6, deep + (small - 0.5) * 1.6);
            vec3 mud = mix(mix(vec3(0.240, 0.235, 0.215), vec3(0.205, 0.170, 0.115), smoothstep(0.15, 0.40, warm)), vec3(0.085, 0.098, 0.045), smoothstep(0.42, 0.66, patch_)) * (0.75 + 0.5 * noise(q * 1.3));
            col = mix(stones, mud, soft);
            bump *= 1.0 - soft;
        } else {
            vec3 sand = mix(vec3(0.50, 0.42, 0.29), vec3(0.60, 0.53, 0.39), noise(q * 0.4)) * mix(0.72, 1.0, smoothstep(0.1, 0.7, clamp(warm, 0.0, 1.0)));
            // the waves have drawn ridges into it
            float fine = 1.0 - smoothstep(0.02, 0.10, dot_);
            if (fine > 0.0) {
                vec4 w = noised(q * 0.7);
                vec4 r = noised(vec3(planar(q, up) * vec2(7.5, 2.0) + w.xy * 1.2, 3.0));
                sand *= 1.0 + 0.30 * fine * (abs(2.0 * r.w - 1.0) - 0.45);
            }
            // weed and rock in patches, where the surf does not reach
            float dark = smoothstep(0.50, 0.60, patch_ + 0.06 * (noise(q * 1.1) - 0.5)) * smoothstep(1.4, 3.2, deep);
            col = mix(sand, mix(vec3(0.060, 0.075, 0.030), vec3(0.11, 0.10, 0.075), noise(q * 0.8)) * (0.6 + 0.8 * noise(q * 2.6)), dark * 0.88);
        }
        vec3 lit = light(p, up, normalize(n - bump * 0.5), 1.0);
        // the net of light that the waves throw on it
        float net = (1.0 - smoothstep(0.05, 0.35, dot_)) * smoothstep(0.03, 0.40, deep) * exp(-deep * 0.28) * max(dot(up, pc.sun.xyz), 0.0) * cloud_shade(p);
        if (net > 0.01) {
            float t = pc.eye.w, k = 1.0 / (0.55 + 0.16 * min(deep, 4.0));
            vec3 w = noised(q * (k * 0.6) + vec3(0.0, t * 0.22, t * 0.15)).xyz * 0.45;
            float a = 1.0 - abs(2.0 * noise(q * k + w + vec3(t * 0.33, 0.0, -t * 0.21)) - 1.0), b = 1.0 - abs(2.0 * noise(q * (k * 1.27) - w.zxy + vec3(-t * 0.27, t * 0.18, 5.0)) - 1.0);
            lit *= 1.0 + net * (2.6 * pow(min(a, b) * 1.12, 5.0) - 0.35);
        }
        col = through_water(col * lit, clamp(warm, 0.0, 1.0), lake, path, deep) + own * (light(p, up, up, 1.0) - 1.0) * (1.0 - exp(-vec3(0.30, 0.26, 0.24) * (path + 0.5 * deep)));
    } else {
        // on a tableland (dry land), where a level top breaks off into a cliff one triangle has the slopes of both, which blended from corner to corner gives saw teeth: there the normal keeps
        // the side it faces, which is even all along the cliff, and gets the steepness of the triangle
        vec3 flat_ = cross(dFdx(v_rel), dFdy(v_rel)), side = n - up * dot(n, up);
        float size_ = length(flat_), out_ = length(side);
        float table = smoothstep(0.35, 0.15, v_told.y);
        if (table > 0.0 && size_ > 0.0 && out_ > 0.01) {
            float slope = abs(dot(flat_, up)) / size_;
            float steep = smoothstep(0.88, 0.66, slope);
            n = normalize(mix(n, side / out_ * sqrt(1.0 - slope * slope) + up * slope, table * steep * smoothstep(0.0, 0.05, dot(n, up) - slope)));
        }
        float lean = dot(n, up); // 1 level
        float kind = v_told.y * 2.0 - 1.0;
        float dry = clamp(-kind, 0.0, 1.0), wood = clamp(kind, 0.0, 1.0), bare = max(v_told.z * 2.0 - 1.004, 0.0), wheat = max(1.0 - v_told.z * 2.0, 0.0), fresh = max(v_told.w - 0.6, 0.0) * 2.5;
        float hollow = clamp((v_told.w - 0.3) * 4.0, -1.0, 1.0) * smoothstep(0.62, 0.56, v_told.w); // (a ridge below 0)
        // borders are broken up
        float ragged = (mid - 0.5) * 0.35 + (small - 0.5) * 0.25 + (big - 0.5) * 0.3;
        dry = smoothstep(0.30, 0.70, dry + ragged * 0.6);
        bare = smoothstep(0.25, 0.75, bare + ragged * 0.5);
        // (along a lake or a river the water has washed it off the stones)
        fresh = smoothstep(0.12, 0.85, fresh + ragged * 0.45) * mix(1.0, smoothstep(0.35, 1.5, raw + ragged * 1.5), inland);
        float cold = abs(up.y) + 0.07 * (big - 0.5) * 2.0;
        float warmth = 1.12 - 1.25 * cold * cold - h / 900.0;

        // (fields.rs `tone` has the colours of the grass and of the wheat too)
        vec3 grass = mix(vec3(0.088, 0.142, 0.030), vec3(0.190, 0.215, 0.055), smoothstep(0.3, 0.72, big + (mid - 0.5) * 0.3));
        grass = mix(grass, vec3(0.30, 0.25, 0.09), smoothstep(0.05, 0.45, clamp(-kind, 0.0, 1.0)) * 0.75);
        vec3 ripe = mix(vec3(0.370, 0.270, 0.100), vec3(0.560, 0.410, 0.180), smoothstep(0.32, 0.66, big * 0.6 + mid * 0.4));
        float field = smoothstep(0.42, 0.58, wheat + (small - 0.5) * 0.12);
        grass = mix(grass, ripe, field);
        grass *= 0.78 + 0.44 * small;
        // under the blades it is dark; where they end the ground has their colour
        grass *= mix(0.45, 1.0, smoothstep(20.0, 150.0, far));
        // a forest floor, and from afar, where no tree is drawn, the crowns
        float crowns = noise(p * 0.21);
        float afar = smoothstep(1300.0, 3000.0, far);
        vec3 forest = mix(vec3(0.050, 0.062, 0.022), vec3(0.030, 0.058, 0.020) * (0.55 + 0.9 * crowns), afar);
        forest = mix(forest, vec3(0.020, 0.044, 0.026) * (0.7 + 0.6 * crowns), smoothstep(0.62, 0.36, warmth) * afar);
        vec3 sand = mix(vec3(0.50, 0.29, 0.125), vec3(0.62, 0.41, 0.20), big) * (0.92 + 0.16 * small);
        // stone: grey, here cooler and there warmer, in beds that lie aslant
        float tilt = h + dot(p, vec3(0.21, -0.13, 0.17)) + 14.0 * (big - 0.5);
        float bed = noise(vec3(tilt * 0.13, 4.0, 8.0)) * 0.6 + noise(vec3(tilt * 0.47, 1.0, 5.0)) * 0.4;
        vec3 stone = mix(vec3(0.140, 0.141, 0.145), vec3(0.285, 0.270, 0.250), bed * 0.75 + 0.25 * small);
        stone = mix(stone, stone * vec3(1.14, 0.98, 0.80), smoothstep(0.42, 0.68, big * 0.7 + mid * 0.3));
        vec3 ash = mix(vec3(0.155, 0.140, 0.135), vec3(0.27, 0.245, 0.225), big * 0.7 + mid * 0.3) * (0.85 + 0.3 * small);

        col = mix(grass, forest, smoothstep(0.25, 0.7, wood + ragged * 0.4));
        col = mix(col, sand, dry);
        col = mix(col, ash, bare);
        // a beach by the sea; by fresh water stones, wet where the water reaches
        col = mix(col, vec3(0.55, 0.46, 0.31), smoothstep(4.2, 1.6, raw + ragged * 3.0) * (1.0 - bare) * (1.0 - inland));
        vec3 pebbles = vec3(0.0);
        float stony = inland * smoothstep(1.9, 1.0, raw + ragged * 1.3);
        if (stony > 0.0) {
            vec3 g = gravel(p, up, dot_, 0.25 + 0.5 * dry, pebbles);
            col = mix(col, g * mix(vec3(1.0), vec3(1.25, 1.0, 0.75), dry) * mix(0.60, 1.40, smoothstep(0.12, 1.3, raw)), stony);
            pebbles *= stony;
        }
        // dry sand: pale and dark drifts, the wind's small ridges, grains, and here and there a shell
        float beach = smoothstep(4.2, 1.6, raw + ragged * 3.0) * (1.0 - bare) * (1.0 - inland);
        if (beach > 0.0) {
            vec2 q = planar(p, up);
            vec4 drift = noised(p * 0.55);
            col *= 1.0 + beach * (0.22 * (mid - 0.5) + 0.16 * (small - 0.5) + 0.14 * (drift.w - 0.5));
            float ridged = 1.0 - smoothstep(0.02, 0.09, dot_);
            if (ridged > 0.0) {
                vec4 r = noised(vec3(q * vec2(5.2, 1.5) + drift.xy * 0.9, 7.0));
                pebbles += unplanar(r.xy * vec2(1.0, 0.3), up) * (0.30 * beach * ridged * smoothstep(0.3, 1.1, raw));
            }
            float grain = 1.0 - smoothstep(0.004, 0.02, dot_);
            if (grain > 0.0) col *= 1.0 + beach * grain * (0.5 * (noise(p * 60.0) - 0.5) + 0.3 * (noise(p * 23.0) - 0.5));
            float shells = 1.0 - smoothstep(0.01, 0.04, dot_);
            if (shells > 0.0) {
                vec2 s;
                float own, h = cobbles(q + 5.1, 0.16, 0.05 + 0.08 * smoothstep(0.5, 0.7, small), 9, s, own), there = beach * shells * smoothstep(0.35, 0.6, h);
                col = mix(col, mix(vec3(0.26, 0.21, 0.16), vec3(0.78, 0.72, 0.64), own) * (0.7 + 0.4 * h), there);
                pebbles += unplanar(s, up) * there * 0.5;
            }
        }
        // what the surf has just left is dark and shines; above it lies what the highest waves brought
        float washed = 0.0;
        if (raw < 3.0 && inland < 1.0) {
            float reach = (0.46 * frame.v[WAVES].z + 0.06) * (0.75 + 0.5 * mid);
            washed = smoothstep(1.15, 0.45, raw / reach) * (1.0 - inland);
            float line_ = smoothstep(0.035, 0.0, abs(raw - reach * 1.35 - 0.22 * (small - 0.5))) * smoothstep(0.56, 0.70, noise(p * 2.3) * 0.35 + noise(p * 13.0) * 0.35 + noise(p * 37.0) * 0.30) * (1.0 - smoothstep(0.02, 0.12, dot_));
            col = mix(col, vec3(0.10, 0.08, 0.05), 0.7 * line_ * (1.0 - inland));
            col *= 1.0 - 0.48 * washed;
        }
        // broken rock: ridges that run down, then ledges, then cracks. `relief`: what stands out is above 0, what lies back in it below; that says too where snow and grass hold
        float relief = 0.0, steepish = smoothstep(0.96, 0.82, lean) * (1.0 - 0.45 * dry);
        vec3 broken = vec3(0.0);
        if (steepish > 0.0) {
            float len = 42.0, warp = noise(p * 0.035);
            for (int i = 0; i < 8; i++) {
                float keep = 1.0 - smoothstep(0.10, 0.45, dot_ / len);
                if (keep <= 0.0) break;
                float lie = i < 2 ? -0.55 : 0.9; // (the large ones stand, the others lie)
                vec3 q = p / len + up * ((h * lie) / len + 2.2 * warp) + noised(p * (0.8 / len) + float(i) * 7.0).xyz * 0.20;
                vec4 s = noised(q + float(i) * 19.0);
                float v = s.w - 0.5, stands = i < 4 ? 1.0 : -1.0;
                broken += (s.xyz + up * (dot(s.xyz, up) * lie)) * (clamp(v / (0.03 + dot_ / len), -1.0, 1.0) * keep * stands * 0.30);
                // (the small ones are thin dark cracks between blocks, each block of its own shade; here the stone is split, there it is whole)
                float split = smoothstep(0.50, 0.72, noise(p * (0.31 / len) + float(i) * 5.0) * 0.7 + 0.3 * noise(p * (1.9 / len)));
                relief += i < 3 ? keep * (0.12 - abs(v)) * 1.9 : keep * (0.04 - 0.26 * split * (1.0 - smoothstep(0.0, 0.03 + 0.6 * dot_ / len, abs(v))) + (i == 4 || i == 6 ? 0.028 * sign(v) * smoothstep(0.0, 0.03, abs(v)) : 0.0));
                len *= 0.46;
            }
        }
        // steep ground is rock: grey in the hills, layered red and yellow in the desert
        float layer = h * 0.115 + noise(p * 0.012) * 2.2;
        vec3 red = mix(vec3(0.42, 0.20, 0.10), vec3(0.60, 0.38, 0.21), smoothstep(0.2, 0.8, noise(vec3(layer, 3.0, 9.0))));
        red *= 0.82 + 0.36 * noise(vec3(layer * 4.7, 1.0, 2.0));
        vec3 rock = mix(stone, red, clamp(dry + 0.15 * smoothstep(0.1, 0.5, dry), 0.0, 1.0));
        rock = mix(rock, ash * 0.9, bare);
        rock *= clamp(1.0 + mix(1.5, 0.45, dry) * relief, 0.40, 1.45);
        // (on what stands out the stone is bare, in what lies back something grows)
        float held = lean + ragged * 0.07 - 0.16 * relief + 0.03 * hollow;
        float cliff = smoothstep(0.865, 0.800, held);
        cliff = mix(cliff, smoothstep(0.95, 0.85, lean + ragged * 0.08), dry * 0.8);
        // what has broken off lies below: scree, in the hollows of steep slopes and at their feet
        float scree = smoothstep(0.02, 0.45, hollow + 0.5 * ragged) * smoothstep(0.93, 0.87, held) * smoothstep(0.66, 0.74, lean) * (1.0 - dry);
        vec3 lumps = vec3(0.0);
        if (scree > 0.0) {
            vec3 g = mix(vec3(0.5), gravel(p, up, dot_, 0.7, lumps) * 3.2, 0.55) * mix(vec3(0.27, 0.265, 0.26), vec3(0.36, 0.34, 0.31), mid);
            float run = noise(p * 0.42 - up * (dot(p, up) * 0.35)) * 0.6 + noise(p * 1.9) * 0.4; // (it has come down in streaks)
            col = mix(col, g * (0.45 + 0.4 * small + 0.75 * run), scree);
            pebbles += lumps * scree;
        }
        cliff *= 1.0 - 0.85 * scree;
        col = mix(col, rock, cliff);
        col = mix(col, vec3(0.50, 0.47, 0.43) * (0.8 + 0.4 * small), fresh * 0.72);
        // snow: on ledges, in gullies and on all that is not too steep, with an edge
        float lies = lean - 0.22 * relief + 0.07 * hollow + 0.05 * ragged + 0.05 * (small - 0.5);
        float soft = 0.012 + 0.10 * smoothstep(0.3, 4.0, dot_);
        float snow = smoothstep(0.215, 0.185, warmth + ragged * 0.05) * smoothstep(0.735 - soft, 0.735 + soft, lies);
        // (at the water's edge it has melted: wet stones first, then thin and torn)
        snow *= smoothstep(0.08, 0.50, raw + 0.55 * (noise(p * 0.9) - 0.5) + 0.35 * (noise(p * 3.1) - 0.5) * (1.0 - smoothstep(0.1, 0.5, dot_)));
        col = mix(col, vec3(0.80, 0.84, 0.90), snow);

        // what the weather has left there: dark wet earth, or new snow
        float rained = wet_at(p, up) * (1.0 - snow);
        col *= 1.0 - 0.42 * rained;
        float before = col.g;
        col = snowed(col, p, up, n, 1.0);
        snow = max(snow, white_at(p, up) * step(before + 0.05, col.g));

        // bumps finer than the corners
        vec3 b = vec3(0.0);
        float rough = mix(0.5, 1.5, max(max(cliff, bare * 0.7), fresh * 0.6)) * (1.0 - 0.75 * snow);
        float len = 9.0;
        for (int i = 0; i < 5; i++) {
            float keep = 1.0 - smoothstep(0.15, 0.55, dot_ / len);
            if (keep > 0.0) b += keep * noised(p * (2.0 / len) + float(i) * 17.0).xyz * 0.16;
            len *= 0.36;
        }
        b = b * rough * (1.0 - 0.6 * stony) + pebbles;
        // the faces of the rock, sharp where they meet; snow fills them
        n = normalize(n - broken * max(cliff, 0.35 * steepish) * (1.0 - 0.4 * dry) * (1.0 - 0.85 * snow) * (1.0 - 0.7 * scree));
        float seams = cliff * (1.0 - snow);
        if (seams > 0.0) {
            float close_ = 1.0 - smoothstep(0.008, 0.05, dot_);
            if (close_ > 0.0) {
                vec4 s3 = noised(p * 1.35), s4 = noised(p * 5.7 + s3.xyz * 0.5), s5 = noised(p * 19.0);
                n = normalize(n - seams * close_ * (s4.xyz * 0.20 + s5.xyz * 0.12));
                col *= 1.0 + seams * close_ * (0.45 * (s4.w - 0.5) + 0.40 * (s5.w - 0.5));
            }
            // dark where water runs down it, green where it is never dry
            float stain = smoothstep(0.50, 0.75, noise(p * 0.33 - up * (dot(p, up) * 0.30)) + 0.15 * hollow);
            col = mix(col, col * vec3(0.55, 0.58, 0.50), seams * 0.6 * stain * (1.0 - dry));
        }
        // less of the sky reaches into a gully
        col *= 1.0 - 0.30 * max(hollow, 0.0) * smoothstep(0.97, 0.80, lean) * (1.0 - 0.5 * snow) + 0.10 * max(-hollow, 0.0);
        col *= light(p, up, n, 1.0);
        if (washed > 0.0) { // wet sand mirrors the sky
            float glance = 0.02 + 0.98 * pow(1.0 - max(dot(up, -d), 0.0), 5.0);
            col = mix(col, sky_in(p, up, normalize(reflect(d, up) + up * 0.02), 0.0), 0.80 * washed * glance);
        }
        if (rained > 0.0) { // puddles and wet stone mirror the sky a little
            float glance = pow(1.0 - max(dot(n, -d), 0.0), 4.0) * (0.25 + 0.75 * smoothstep(0.55, 0.75, mid * 0.5 + small * 0.5));
            col = mix(col, vec3(0.36, 0.41, 0.47) * smoothstep(-0.1, 0.4, dot(up, pc.sun.xyz)) * overhead(weather(up)), rained * glance * smoothstep(0.85, 0.97, lean) * 0.6);
        }
    }
    col = through(pc.eye.xyz, d, far, col);
    out_color = vec4(shown(level_color(col)), 1.0);
}
