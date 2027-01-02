// The planet's clouds and what falls out of them, for every shader that looks through the air. Where there is what comes from a map of the whole ball (clouds.rs); the
// heaps and towers themselves are carved out of a block of noise, step by step along the ray. So a storm is a thing that stands somewhere: one sees it from orbit,
// flies round it, into it and under it, and nothing has to change over on the way.
#ifndef FRAME_IS
#define FRAME_IS
layout(std430, set = 0, binding = 0) readonly buffer Frame { vec4 v[]; } frame;
#endif
layout(std430, set = 0, binding = 1) readonly buffer Noise { uvec4 cell[]; } volume;
layout(std430, set = 0, binding = 2) readonly buffer Cover { uint at[]; } cover_map;
layout(std430, set = 0, binding = 3) readonly buffer Giant { uint at[]; } giant_map;
// frame.v: 0 the clouds' turn (cosine, sine), how far the heaps have drifted
//          1 the middle of a weather that is held, and how much of it there is; 2 what it is (much, tall, storm, rain)
//          3 z: whether what falls is snow everywhere; w: how long ago the rain that wetted the ground is looked for, radians
//          4 to 7 lightning: where (from the planet's middle) and how bright

const float FEET = R + 430.0;    // clouds.rs BASE
const float CROWN = FEET + 1130.0; // and HIGHEST

// Noise out of the block, which repeats every 64: smooth (x) and in round heaps (y).
vec2 block(vec3 p) {
    vec3 c = floor(p), f = p - c;
    ivec3 i = ivec3(c) & 63;
    uvec4 w = volume.cell[i.x + 64 * (i.y + 64 * i.z)];
    vec3 u = f * f * (3.0 - 2.0 * f);
    vec4 a = mix(unpackUnorm4x8(w.x), unpackUnorm4x8(w.y), u.z), b = mix(unpackUnorm4x8(w.z), unpackUnorm4x8(w.w), f.z);
    vec4 k = vec4(mix(a.xy, a.zw, u.y), mix(b.xy, b.zw, f.y));
    return vec2(mix(k.x, k.y, u.x), mix(k.z, k.w, f.x));
}
float heaps(vec3 p) {
    vec3 c = floor(p), f = p - c;
    ivec3 i = ivec3(c) & 63;
    uvec2 w = volume.cell[i.x + 64 * (i.y + 64 * i.z)].zw;
    vec4 b = mix(unpackUnorm4x8(w.x), unpackUnorm4x8(w.y), f.z);
    vec2 k = mix(b.xy, b.zw, f.y);
    return mix(k.x, k.y, f.x);
}
float plain(vec3 p) {
    vec3 c = floor(p), f = p - c;
    ivec3 i = ivec3(c) & 63;
    uvec2 w = volume.cell[i.x + 64 * (i.y + 64 * i.z)].xy;
    f = f * f * (3.0 - 2.0 * f);
    vec4 b = mix(unpackUnorm4x8(w.x), unpackUnorm4x8(w.y), f.z);
    vec2 k = mix(b.xy, b.zw, f.y);
    return mix(k.x, k.y, f.x);
}

// Where a direction lies on the cube: x and y 0 to `n`, z the face. (clouds.rs `on_cube`)
vec3 on_cube(vec3 d, float n) {
    vec3 a = abs(d);
    vec3 q = a.x >= a.y && a.x >= a.z ? vec3(d.zy / a.x, d.x > 0.0 ? 0.0 : 1.0) : a.y >= a.z ? vec3(d.xz / a.y, d.y > 0.0 ? 2.0 : 3.0) : vec3(d.xy / a.z, d.z > 0.0 ? 4.0 : 5.0);
    return vec3(clamp((q.xy + 1.0) * 0.5 * n, vec2(0.0), vec2(n - 0.001)), q.z);
}

// What is over a direction: how much of the sky is covered, how high it towers, how stormy it is, how much falls. `late`: where the clouds were, or will be (radians).
vec4 over(vec3 dir, float late) {
    vec2 t = frame.v[0].xy;
    if (late != 0.0) t = vec2(t.x - late * t.y, t.y + late * t.x);
    vec3 q = on_cube(vec3(dir.x * t.x - dir.z * t.y, dir.y, dir.x * t.y + dir.z * t.x), 512.0);
    ivec2 i = ivec2(q.xy);
    vec2 f = q.xy - vec2(i);
    int k = (int(q.z) * 513 + i.y) * 513 + i.x;
    vec4 w = mix(mix(unpackUnorm4x8(cover_map.at[k]), unpackUnorm4x8(cover_map.at[k + 1]), f.x), mix(unpackUnorm4x8(cover_map.at[k + 513]), unpackUnorm4x8(cover_map.at[k + 514]), f.x), f.y);
    vec4 h = frame.v[1];
    if (h.w > 0.0) {
        float off = length(dir - h.xyz) * R;
        if (off < 4000.0) {
            float n = plain(dir * 17.0);
            vec4 there = vec4(frame.v[2].x, clamp(frame.v[2].y * (0.45 + 0.95 * n), 0.0, 1.0), frame.v[2].zw);
            w = mix(w, there, h.w * smoothstep(3300.0, 1700.0, off + 900.0 * (n - 0.5)));
        }
    }
    return w;
}
vec4 over(vec3 dir) { return over(dir, 0.0); }

float from_afar = 0.0; // 1 where a dot of the picture covers as much as a small heap does: then only its mean is asked for

// How thick the cloud is at p, 0 to 1; h: metres over its feet; w: `over` there. `fine`: 0 only the large heaps, 1 and 2 more and more of the small.
float heap(vec3 p, float h, vec4 w, int fine) {
    if (h <= 0.0 || w.x <= 0.01) return 0.0;
    vec3 q = p + vec3(0.0, frame.v[0].z, 0.0);
    // the towers of a storm boil up to different heights, and high up it spreads out into an anvil
    float tower = smoothstep(0.25, 0.6, w.y), big = 0.5;
    if (tower > 0.0) big = mix(0.5, block(q * (1.0 / 74.0)).y, tower);
    float tall = 120.0 + 1010.0 * w.y * (1.0 + 0.9 * tower * (big - 0.62));
    float x = h / tall;
    // (it flares: high up it reaches out to where the storm is weak, lower down it is no wider than the tower; its rim is torn, and thins out on one side)
    float anvil = 0.0;
    if (w.z > 0.05 && h > 240.0 && h < 1000.0) {
        float torn = plain(q * (1.0 / 190.0)), out_ = mix(0.85, 0.16, smoothstep(380.0, 830.0, h)) + 0.34 * (torn - 0.5);
        anvil = smoothstep(out_, out_ + 0.42, w.z) * smoothstep(240.0, 500.0, h) * smoothstep(1000.0, 700.0 + 130.0 * torn, h) * 0.74;
    }
    if (x >= 1.0 && anvil <= 0.02) return 0.0;
    float shape = 0.0;
    if (x < 1.0) {
        // round above and flat below
        float crown = mix(1.0 - x * x, 1.0 - 0.55 * x, tower);
        shape = w.x * smoothstep(0.0, 0.10 + 12.0 / tall, x) * crown * smoothstep(1.0, mix(0.86, 0.70, tower), x);
        shape *= mix(1.0, 0.62 + 0.70 * big, tower * smoothstep(0.10, 0.35, x));
    }
    shape = max(shape, anvil);
    if (shape <= 0.02) return 0.0;
    float n = block(q * (1.0 / 27.0)).y * 0.66;
    n += from_afar < 1.0 ? mix(heaps(TURN * q * (1.0 / 9.3)), 0.5, from_afar) * 0.34 : 0.17;
    n = mix(n, 0.52, 0.45 * from_afar);
    float d = shape - (1.0 - n) * mix(0.86, 0.94, tower * smoothstep(0.06, 0.25, x));
    if (d <= 0.0 || fine == 0) return clamp(d * mix(3.2, 2.0, from_afar), 0.0, 1.0);
    // the edge frays: billows above, wisps at the feet
    float e = heaps(q.zxy * (1.0 / 3.1));
    if (fine > 1) e = e * 0.68 + 0.32 * heaps(TURN * q * (1.0 / 1.05));
    e = mix(1.0 - e, e, smoothstep(0.25, 0.0, x));
    return clamp((d - 0.17 * e * (1.0 - smoothstep(0.1, 0.5, d))) * 3.4, 0.0, 1.0);
}

#ifndef STEPS
#define STEPS 150
#endif
// Rain as one sees it fall from far off: long thin streaks on a few upright cylinders round the eye, each as coarse as its distance asks for, so that no dot falls between two.
// `p` on the one `s` metres away, at the distance r from the planet's middle. They lean as the drops round the eye do (skies.rs `falls`).
// (only across the look `d`: along it one would see them end on, as dots)
float falling(vec3 p, vec3 d, float r, float s, float cold) {
    vec3 wind = frame.v[204].xyz;
    vec3 up = normalize(p + (wind - d * dot(wind, d)) * ((r - R) * mix(0.95, 2.0, cold))); // (waves.glsl: WAVES + 1, the wind)
    float wide = s * 0.0065, t = pc.eye.w;
    float drop = (r + t * mix(13.0, 2.5, cold)) / (wide * mix(46.0, 12.0, cold));
    vec3 q = up * (R / wide);
    // (the whole shower waves a little, and the streaks lean with it)
    float n = plain(q + vec3(0.9, 1.0, 0.7) * drop) * 0.65 + plain(q * 0.43 + vec3(0.8, 1.0, 0.5) * drop * 0.6 + 17.0) * 0.35;
    return smoothstep(0.50, 0.80, n);
}

vec4 frame_rain; // what hangs under the floor of the clouds that the ray goes down through

const float THICK = 0.030; // what a metre of the thickest cloud takes away

// How much of the sun's light comes through the clouds to a place on the ground or under them, 0 to 1.
float cloud_shade(vec3 p) {
    if (length(p) > FEET + 60.0) return 1.0;
    vec2 t = ball(p, pc.sun.xyz, FEET + 70.0);
    if (t.y <= 0.0) return 1.0;
    vec3 q = p + pc.sun.xyz * t.y;
    vec4 w = over(normalize(q));
    float d = heap(q, 70.0, w, 0);
    return mix(1.0, 0.10 + 0.14 * (1.0 - w.z), smoothstep(0.0, 0.55, d + 0.25 * w.z * w.x)) ;
}

// The sky's light under the clouds over `up`.
float overhead(vec4 w) { return 1.0 - 0.28 * smoothstep(0.35, 1.0, w.x) - 0.54 * w.z * smoothstep(0.3, 0.9, w.x); }

// Light that goes through a haze of drops: most of it on ahead, a little back.
float forward(float mu, float g) { return 0.0796 * (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * mu, 1.5); }

// The clouds and the rain that a ray meets up to `far`: the light they send, already weakened by what stands before it, and in w how much of what is behind is left.
// `at`: how far off most of it is.
vec4 clouds(vec3 o, vec3 d, float far, out float at) {
    at = 0.0;
    vec3 sum = vec3(0.0);
    float left = 1.0, weight = 0.0;
    vec3 sun = pc.sun.xyz;
    float r0 = length(o);
    float jump = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    vec2 outer = ball(o, d, CROWN);
    if (outer.y <= 0.0 || outer.y <= outer.x) return vec4(0.0, 0.0, 0.0, 1.0);
    vec2 inner = ball(o, d, FEET);
    bool hole = inner.y > inner.x && inner.y > 0.0;
    frame_rain = vec4(0.0, 0.0, 0.0, 1.0); // (a ray that only grazes the floor of the clouds meets no rain below it)
    float mu = dot(d, sun);
    // rain: what hangs down from a storm's feet, from wherever one looks
    float from = max(max(outer.x, 0.0), 0.0), to = min(outer.y, far);
    if (hole) {
        float a = max(inner.x, 0.0) + 6.0, b = min(min(inner.y, far), max(inner.x, 0.0) + 9000.0);
        if (b > a + 20.0) {
            int n = clamp(int((b - a) / 200.0) + 2, 2, 10);
            float dt = (b - a) / float(n), s = a + dt * jump;
            vec3 rained = vec3(0.0);
            float through_ = 1.0;
            for (int i = 0; i < n; i++) {
                vec3 p = o + d * s;
                float r = length(p);
                vec3 up = p / r;
                vec4 w = over(up);
                if (w.w > 0.01) {
                    float streaks = mix(1.0, 0.45 + 1.1 * plain(up * (R / 120.0)), smoothstep(200.0, 900.0, s));
                    float much = w.w * 0.0036 * streaks * smoothstep(FEET + 20.0, FEET - 60.0, r);
                    float gone = exp(-much * dt);
                    float high = dot(up, sun);
                    vec3 c = (vec3(0.34, 0.35, 0.36) * 0.40 * smoothstep(-0.16, 0.35, high) + vec3(0.004, 0.005, 0.008)) * overhead(w);
                    // (at its rim the day shines into it)
                    c *= 1.0 + 1.1 * smoothstep(0.55, 0.05, w.w);
                    for (int k = 4; k < 8; k++) { vec3 f = frame.v[k].xyz - p; c += vec3(0.55, 0.62, 0.85) * frame.v[k].w * 0.8 / (1.0 + dot(f, f) * 1.5e-6); }
                    rained += through_ * (1.0 - gone) * c;
                    weight += through_ * (1.0 - gone); at += through_ * (1.0 - gone) * s;
                    through_ *= gone;
                }
                s += dt;
            }
            // and the streaks in it
            // (who stands in the rain has the drops themselves about them: there the near ones would be ghosts)
            float flat_ = sqrt(max(1.0 - pow(dot(d, o) / r0, 2.0), 0.0)), steep = smoothstep(0.35, 0.75, flat_);
            flat_ = max(flat_, 0.2);
            float in_it = smoothstep(0.02, 0.25, r0 < FEET ? over(o / r0).w : 0.0);
            for (int i = 0; i < 4; i++) {
                float s = (i == 0 ? 75.0 : i == 1 ? 260.0 : i == 2 ? 900.0 : 2600.0) / flat_;
                if (s < a || s > b) continue;
                vec3 p = o + d * s;
                float r = length(p);
                if (r > FEET) continue;
                vec3 up = p / r;
                vec4 w = over(up);
                if (w.w < 0.02) continue;
                float cold = max(smoothstep(0.34, 0.26, 1.12 - 1.25 * up.y * up.y - (r - R) / 900.0), frame.v[3].z);
                float k = falling(p, d, r, flat_ * s, cold) * smoothstep(0.02, 0.45, w.w) * (i == 0 ? 0.20 * (1.0 - in_it) : i == 1 ? 0.28 * (1.0 - 0.75 * in_it) : i == 2 ? 0.34 * (1.0 - 0.4 * in_it) : 0.50) * steep * mix(1.0, 0.7, cold) * smoothstep(FEET, FEET - 50.0, r);
                vec3 c = vec3(0.34, 0.36, 0.38) * (0.80 * smoothstep(-0.16, 0.35, dot(up, sun)) + 0.02) * overhead(w);
                rained = mix(rained, c, k);
                weight += through_ * k; at += through_ * k * s;
                through_ *= 1.0 - k;
            }
            // (what hangs behind the nearer wall of cloud is added after it, below)
            if (inner.x <= 0.0) { sum = rained; left = through_; }
            else if (inner.x < far) { frame_rain = vec4(rained, through_); }
        }
    }
    bool rain_behind = hole && inner.x > 0.0 && inner.x < far;
    // the clouds: in steps that grow with the way, long ones through clear air and short ones inside
    float s = from, end = to;
    if (hole && inner.x <= 0.0) s = max(s, inner.y); // one is under them
    float dusk = 0.0;
    vec3 warm = vec3(0.0), sky = vec3(0.0);
    bool told = false, was_in = false;
    float last = s, in_by = 0.0; // steps since the ray came into this heap: the first ones are short, for a thin edge would be met by one long step or by none, and show the pattern of `jump`
    s += jump * (14.0 + 0.004 * s);
    for (int i = 0; i < STEPS; i++) {
        if (rain_behind && s > inner.x) {
            // through the floor of the clouds: first what rains there, and then, if the ray comes up again, the clouds on the far side
            sum += left * frame_rain.rgb; left *= frame_rain.w;
            rain_behind = false;
            s = max(s, inner.y + jump * 30.0);
            last = s;
        }
        if (s >= end || left < 0.015) break;
        vec3 p = o + d * s;
        float r = length(p), h = r - FEET;
        vec3 up = p / r;
        vec4 w = over(up);
        float tall = max(120.0 + 1330.0 * w.y, 900.0 * step(0.03, w.z));
        from_afar = smoothstep(5000.0, 17000.0, s);
        // from afar the steps go by how high the clouds are there, or the low ones would fall between two
        float small = min(15.0 + 0.0080 * s + 9.0 * w.z, max(15.0 + 0.0016 * s, tall * 0.13 / (max(-dot(d, up), 0.0) + 0.16)));
        if (w.x < 0.02 || h > tall) {
            // nothing here: on to where there may be something
            last = s;
            s += max(small * mix(2.0, 1.0, from_afar), min((h - tall) * 0.5, 240.0));
            was_in = false;
            continue;
        }
        // through the clear air between heaps; longer when many steps are gone, or a ray along a layer would end before it is through
        float stride = mix(0.8, 1.15, smoothstep(1200.0, 5000.0, s)) * (1.0 + 1.6 * smoothstep(60.0, 140.0, float(i)));
        int fine = s < 900.0 ? 2 : s < 12000.0 ? 1 : 0;
        float den = heap(p, h, w, fine);
        if (den <= 0.0) { last = s; s += small * (was_in ? 0.5 : stride); was_in = false; continue; }
        if (!was_in) {
            // back to where it began: without this one would see the steps
            was_in = true;
            float a = last, b = s;
            for (int k = 0; k < 3; k++) {
                float m = 0.5 * (a + b);
                vec3 q = o + d * m;
                float rq = length(q);
                if (heap(q, rq - FEET, over(q / rq), fine) > 0.0) b = m; else a = m;
            }
            last = b;
            in_by = 0.0;
            s = b + small * 0.22 * jump;
            continue;
        }
        if (!told) {
            warm = sunlight(p);
            float high = dot(up, sun);
            sky = vec3(0.34, 0.47, 0.72) * (0.30 * smoothstep(-0.16, 0.35, high)) + vec3(0.30, 0.22, 0.20) * (0.07 * smoothstep(-0.12, 0.05, high)) + vec3(0.004, 0.006, 0.012);
            told = true;
        }
        // what stands between here and the sun
        float deep = 0.0, a = 0.0;
        for (int k = 0; k < 4; k++) {
            float len = k == 0 ? 22.0 : k == 1 ? 46.0 : k == 2 ? 95.0 : 220.0;
            vec3 q = p + sun * (a + 0.5 * len);
            float hq = length(q) - FEET;
            deep += heap(q, hq, k < 2 ? w : over(normalize(q)), k < 1 && s < 2500.0 ? 1 : 0) * len;
            a += len;
            if (deep > 260.0) break;
        }
        deep *= THICK * (1.0 + 0.6 * w.z);
        // light that has been turned aside a few times gets deeper in, and has forgotten where it came from
        float lit = 0.0, b = 1.0, e = 1.0;
        for (int k = 0; k < 3; k++) {
            lit += b * exp(-deep * e) * mix(forward(mu, 0.72 * e), forward(mu, -0.22 * e), 0.42);
            b *= 0.58; e *= 0.38;
        }
        float x = clamp(h / tall, 0.0, 1.0);
        float powder = 1.0 - 0.55 * exp(-den * 5.0) * (0.5 - 0.5 * mu);
        vec3 c = SUN * warm * (lit * 0.43 * powder);
        // the sky's light comes from above: what hangs low in a storm is dark, slate grey and not blue
        float low = w.z * smoothstep(0.55, 0.05, x);
        c += mix(sky, vec3(dot(sky, vec3(0.34))) * vec3(0.86, 0.97, 1.08), 0.35 + 0.65 * low) * (0.26 + 0.95 * x) * (1.0 - 0.70 * low) * (1.0 - 0.45 * den * (1.0 - x));
        for (int k = 4; k < 8; k++) {
            vec4 f = frame.v[k];
            if (f.w > 0.0) { vec3 q = f.xyz - p; c += vec3(0.70, 0.76, 1.0) * f.w * 3.2 * exp(-dot(q, q) * 9.0e-6); }
        }
        small *= min(0.22 + 0.13 * in_by, 1.0);
        in_by += 1.0;
        float gone = exp(-den * THICK * (1.0 + 0.5 * w.z) * small);
        float part_ = left * (1.0 - gone);
        sum += part_ * c;
        weight += part_; at += part_ * s;
        left *= gone;
        last = s;
        s += small;
    }
    if (rain_behind && left > 0.0) { sum += left * frame_rain.rgb; left *= frame_rain.w; }
    at = weight > 0.0 ? at / weight : 0.0;
    return vec4(sum, left < 0.02 ? 0.0 : left);
}
