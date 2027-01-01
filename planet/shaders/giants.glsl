// The gas giant and the second moon, for sky.frag. pc.at.xyz: the direction of the giant from the planet's middle; the moon stands beside it (heavens.rs has the
// same numbers). The giant is only clouds, and there is one way to look at them, from any distance: a ray goes into a sea of gas whose colour and height come from a
// map of the whole ball (giant.rs). The nearer one is the finer the threads that its winds have drawn. Under the first deck there are more, with room between them.
const float GIANT = 62000.0;
const float GIANT_FAR = 235000.0;
const float MOON = 3000.0;
const float MOON_FAR = 70000.0;

vec3 giant_at() { return normalize(pc.at.xyz) * GIANT_FAR; }
vec3 moon_at() {
    vec3 g = normalize(pc.at.xyz);
    vec3 e = normalize(cross(abs(g.y) > 0.999 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0), g)), n = cross(g, e);
    return normalize(g * 0.80 + e * 0.52 + n * 0.20) * MOON_FAR;
}

// Its axis leans.
const vec3 AXIS = vec3(0.3015, 0.9045, 0.3015);

// The map at a place q of the unit ball (told along the axis): colour, and height 0 to 1. `dot_`: metres that a dot of the picture covers there.
vec4 map_at(vec3 n, int first, int size) {
    vec3 q = on_cube(n, float(size));
    ivec2 i = ivec2(q.xy);
    vec2 f = q.xy - vec2(i);
    int w = size + 1, k = first + (int(q.z) * w + i.y) * w + i.x;
    return mix(mix(unpackUnorm4x8(giant_map.at[k]), unpackUnorm4x8(giant_map.at[k + 1]), f.x), mix(unpackUnorm4x8(giant_map.at[k + w]), unpackUnorm4x8(giant_map.at[k + w + 1]), f.x), f.y);
}
// The winds of the bands run one way and the other: where what is over n now was at the start.
vec3 blown(vec3 n) {
    float lat = dot(n, AXIS);
    float a = pc.eye.w * 0.0016 * (sin(lat * 19.0) * 0.5 + 0.35 * sin(lat * 41.0 + 1.0));
    vec3 side = n - AXIS * lat;
    return AXIS * lat + side * cos(a) - cross(AXIS, side) * sin(a);
}
vec4 bands(vec3 n, float dot_) {
    n = blown(n);
    float k = smoothstep(90.0, 320.0, dot_);
    vec4 b = vec4(0.0);
    if (k < 1.0) b = map_at(n, 0, 1024);
    if (k > 0.0) b = mix(b, map_at(n, 6 * 1025 * 1025, 256), k);
    return vec4(b.rgb * b.rgb, b.a);
}

// The marbling between the places of the map, in three sizes (2 km, 400 m, 90 m), each -0.5 to 0.5; what is smaller than two dots is left out. Each is pushed about by
// the one before it and by the height of the large clouds, so that all belong to the same swirls and curl as they do.
vec3 threads(vec3 n, float h, vec4 b, float dot_) {
    vec3 f = vec3(0.0);
    float k = smoothstep(800.0, 250.0, dot_);
    if (k <= 0.0) return f;
    n = blown(n);
    float lat = dot(n, AXIS);
    vec3 e = normalize(cross(AXIS, vec3(1.0, 0.0, 0.0))), s = cross(AXIS, e);
    float lon = atan(dot(n, s), dot(n, e)) * (64.0 / 6.2831853);
    vec3 q = vec3(lon * 3.0 + 7.0 * b.a, lat * 62.0 + 5.0 * b.a, h * 0.0004 + 3.0 * b.r);
    f.x = k * (plain(q) - 0.5);
    vec2 w = vec2(plain(q * 2.0 + 11.0), plain(q * 2.0 + 37.0)) - 0.5;
    k = smoothstep(170.0, 45.0, dot_);
    if (k <= 0.0) return f;
    q = vec3(lon * 14.0, lat * 240.0, h * 0.0016) + vec3(5.5 * w, 3.0 * f.x);
    f.y = k * (plain(q) - 0.5);
    k = smoothstep(40.0, 9.0, dot_);
    if (k <= 0.0) return f;
    w = vec2(plain(q * 2.0 + 5.0), plain(q * 2.0 + 23.0)) - 0.5;
    f.z = k * (plain(vec3(lon * 65.0, lat * 1000.0, h * 0.007) + vec3(6.0 * w, 2.0 * f.y)) - 0.5);
    return f;
}
// How much of a pale vein there is: thin lines where the noise passes its middle.
float veins(vec3 f, float dot_) {
    vec3 v = 1.0 - smoothstep(vec3(0.0), vec3(0.20, 0.17, 0.17), abs(f));
    return dot(v, vec3(0.45 * smoothstep(800.0, 250.0, dot_), 0.35 * smoothstep(170.0, 45.0, dot_), 0.20 * smoothstep(40.0, 9.0, dot_)));
}

float day_on(float c) { return smoothstep(-0.10, 0.55, c) * 0.75 + 0.25 * smoothstep(-0.04, 0.12, c); }

// How high the tops stand, metres over the mean: low hills, never steeper than a cloud sea is.
// From afar they lie flat, which one could not see but at the ball's edge; the light on them stays.
float flat_;
float tops(vec4 b, vec3 f) { return ((b.a - 0.5) * 1700.0 + f.x * 520.0 + f.y * 130.0 + f.z * 30.0) * flat_; }

// Close by the tops are heaps and folds, as those of clouds are: metres, out of the block, in three sizes (400, 140 and 50 m).
float puffed(vec3 p, float dot_) {
    float k = smoothstep(24.0, 7.0, dot_);
    if (k <= 0.0) return 0.0;
    float a = heaps(p * (1.0 / 400.0)) - 0.5, b = heaps(TURN * p * (1.0 / 140.0)) - 0.5;
    float j = smoothstep(7.0, 2.0, dot_), c = j > 0.0 ? heaps(p.zxy * (1.0 / 50.0)) - 0.5 : 0.0;
    float i = smoothstep(1.6, 0.5, dot_), e = i > 0.0 ? heaps(TURN * p.yzx * (1.0 / 15.0)) - 0.5 : 0.0;
    return k * (430.0 * a + 190.0 * b + 75.0 * j * c + 30.0 * i * e);
}

// The decks under the first one: where in its deck or in the room between two a place is, -0.5 to 0.5; the middle of a deck is 0, its upper side over that.
float storey(float h, vec4 b, vec3 f) { return fract((h + 500.0 * (b.a - 0.5) + 620.0 * f.x + 170.0 * f.y) / 2100.0 + 0.5) - 0.5; }

// How thick the gas is, a metre, at `h` where the tops are at `top`.
float gas(float h, float top, float floor_, vec3 f, float dot_) {
    float under = top - h;
    if (under <= 0.0) return 0.0;
    float deck = smoothstep(0.0, mix(36.0, 170.0, smoothstep(0.3, 5.0, dot_)), under) * smoothstep(1100.0, 750.0, under);
    float more = smoothstep(0.19, 0.12, abs(floor_) + 0.20 * f.x + 0.12 * f.y + 0.07 * f.z) * smoothstep(1400.0, 2000.0, under);
    return deck * (0.0170 + 0.0120 * f.y) * mix(4.0, 1.0, smoothstep(0.3, 6.0, dot_)) + more * 0.0120 + 0.000075 * smoothstep(0.0, 1200.0, under) + 0.0035 * smoothstep(9000.0, 12500.0, -h);
}

// What the ray meets of the giant: colour, and how much it hides. `o`: the eye from the giant's middle.
vec4 giant(vec3 o, vec3 d) {
    vec3 sun = pc.sun.xyz;
    const float TOPS = GIANT + 1250.0, AIR = GIANT + 14000.0;
    vec2 t = ball(o, d, AIR);
    if (t.y <= t.x || t.y <= 0.0) return vec4(0.0);
    // the thin air over its clouds, as deep as the ray goes through it (measured at the ray's nearest point to the giant)
    float along = max(-dot(o, d), 0.0);
    float low_ = length(o + d * along) - GIANT;
    float over = max(length(o) - GIANT, 0.0), scale = mix(2800.0, 1000.0, smoothstep(10000.0, 60000.0, over));
    float airy = along > 0.0 ? exp(-max(low_, 0.0) / scale) * (1.0 - smoothstep(9000.0, 14000.0, low_)) : 0.0;
    float zenith = exp(-over / scale) * (1.0 - smoothstep(9000.0, 14000.0, over));
    airy = along > 0.0 ? airy : zenith * (0.22 + 0.78 * pow(1.0 - max(dot(o, d) / length(o), 0.0), 3.0));
    float air_day = day_on(dot(normalize(o + d * along), sun));
    // blue high up, gold at the clouds, rose between
    vec3 tint = mix(mix(vec3(0.16, 0.24, 0.50), vec3(0.62, 0.38, 0.36), smoothstep(0.05, 0.45, airy)), vec3(1.00, 0.74, 0.48), smoothstep(0.35, 0.95, airy));
    vec4 veil_ = vec4(tint * 0.58 * air_day, 1.0) * airy * 0.94;
    t = ball(o, d, TOPS);
    if (t.y <= t.x || t.y <= 0.0) return veil_;
    float in_ = max(t.x, 0.0), width = length(fwidth(d)) * 0.5;
    float jump = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    float mu = dot(d, sun);
    // lightning somewhere in the deep, now and then
    float when = pc.eye.w * 0.55, slot = floor(when);
    float strike = dice(ivec3(int(slot), 5, 9)) > 0.55 ? exp(-fract(when) * 14.0) + 0.7 * exp(-abs(fract(when) - 0.16) * 60.0) : 0.0;
    // a soft edge, about a tenth of a degree
    float off = length(o - d * dot(o, d)), soft = length(o) * 0.0007;
    vec3 sum = vec3(0.0);
    float left = 1.0, s = in_, last = in_, first = -1.0;
    bool within = length(o) < TOPS;
    for (int i = 0; i < 64; i++) {
        if (s >= t.y || left < 0.015) break;
        vec3 p = o + d * s;
        float r = length(p), h = r - GIANT;
        vec3 up = p / r;
        float dot_ = s * width;
        vec4 b = bands(up, dot_);
        vec3 f = threads(up, h, b, dot_);
        flat_ = mix(1.0, 0.12, smoothstep(25.0, 110.0, dot_));
        float puff = puffed(p, dot_);
        float top = tops(b, f) + puff, c = dot(up, sun);
        float down = max(-dot(d, up), 0.0);
        if (h > top) {
            // over the clouds: on as far as is safe
            last = s;
            s += max(0.45 * (h - top) / (down + 0.10 + 60.0 / (s + 400.0)), mix(10.0, 25.0, smoothstep(0.0, 2500.0, s)) + 0.006 * s);
            continue;
        }
        if (first < 0.0) {
            if (i > 0 && !within) {
                float a = last, e = s;
                for (int k = 0; k < 4; k++) {
                    float m = 0.5 * (a + e);
                    vec3 q = o + d * m, u = normalize(q);
                    float hq = length(q) - GIANT;
                    vec4 bq = bands(u, dot_);
                    if (hq < tops(bq, threads(u, hq, bq, dot_)) + puffed(q, dot_)) e = m; else a = m;
                }
                s = e;
            }
            first = s;
            s += jump * (18.0 + 0.0022 * s);
            within = true;
            continue;
        }
        float floor_ = storey(h, b, f);
        float thick = gas(h, top, floor_, f, dot_);
        float dt = mix(6.0, 34.0, smoothstep(100.0, 3000.0, first)) + 0.055 * (s - first) + 0.0026 * first;
        if (top - h > 1400.0) {
            // in the room between two decks as far as is safe, in a deck slowly
            float room = (abs(floor_) - 0.20) * 2100.0;
            dt = room > 0.0 ? clamp(0.6 * room / (abs(dot(d, up)) + 0.06), 24.0 + 0.006 * s, 1500.0) : 30.0 + 0.008 * s;
        }
        if (thick > 0.0) {
            float gone = exp(-thick * dt);
            float under = top - h;
            // the relief of the tops: what stands between here and the sun
            vec3 to = sun - up * c;
            float l1 = mix(260.0, 760.0, smoothstep(15.0, 110.0, dot_));
            vec3 u1 = normalize(p + to * l1);
            vec4 b1 = bands(u1, dot_);
            float t1 = tops(b1, threads(u1, h, b1, max(dot_, 30.0)));
            float rise = (top - t1) / (l1 * flat_), shade = clamp((t1 - h - l1 * c) / 1100.0, 0.0, 1.0);
            float edge = max(dot(up, -d), 0.0);
            float deep = exp(-max(under - 300.0, 0.0) / 4200.0);
            float lit = day_on(c) * (0.55 + 0.45 * pow(edge, 0.55)) * clamp(1.0 + mix(1.0, 0.36, smoothstep(20.0, 110.0, dot_)) * rise * smoothstep(0.95, 0.2, c), 0.50, 1.55) * (1.0 - 0.40 * shade * smoothstep(0.95, 0.4, c));
            // the folds close by: lit where nothing stands towards the sun
            if (puff != 0.0) lit *= clamp(1.0 + 0.6 * (puff - puffed(p + sun * 110.0, dot_)) / 130.0 + 0.6 * (puff - puffed(p + sun * 25.0, dot_)) / 40.0, 0.40, 1.5);
            // veins paler than what they run through; what lies lower is redder
            float pale = veins(f, dot_);
            vec3 col = b.rgb * (1.0 + 0.55 * f.x + 0.45 * f.y + 0.35 * f.z);
            col = mix(col, mix(b.rgb, vec3(0.95, 0.88, 0.77), 0.55), pale * 0.60);
            col *= mix(vec3(1.0), vec3(1.00, 0.74, 0.54), smoothstep(150.0, 2600.0, under));
            vec3 light_ = mix(vec3(1.0, 0.55, 0.32), vec3(1.0), smoothstep(0.0, 0.35, c)) * lit * 0.84 * (0.20 + 0.80 * deep);
            // below the first deck the light comes from above: each deck has a bright side and a dark one
            light_ *= mix(1.0, mix(0.50, 1.75, smoothstep(-0.14, 0.15, floor_)), smoothstep(1300.0, 1900.0, under));
            // (the sun through the gas before it)
            light_ += vec3(1.0, 0.76, 0.50) * (pow(max(mu, 0.0), 10.0) * 0.60 * day_on(c) * deep * exp(-thick * 240.0));
            col = col * light_ + b.rgb * vec3(0.004, 0.005, 0.008);
            if (strike > 0.02) col += vec3(0.62, 0.70, 1.0) * (strike * 0.9 * smoothstep(0.52, 0.80, block(p / 1500.0 + slot * 3.7).x) * smoothstep(300.0, 2500.0, under));
            sum += left * (1.0 - gone) * col;
            left *= gone;
        }
        last = s;
        s += dt;
    }
    // what the last steps have not reached is the deep's own glow
    vec3 end = o + d * min(s, t.y);
    if (length(end) < GIANT + 500.0 || first >= 0.0 && dot(normalize(end), d) < 0.0) {
        vec3 u = normalize(end);
        vec3 col = bands(u, 400.0).rgb * vec3(0.72, 0.55, 0.45) * 0.55 * day_on(dot(u, sun)) * exp(min(length(o) - GIANT, 0.0) / 6000.0);
        sum += left * col;
        left = 0.0;
    }
    vec4 col = vec4(sum, 1.0 - left);
    // far clouds grow pale
    if (first >= 0.0 || left < 1.0) {
        float veil = (1.0 - exp(-max(first, 0.0) / 52000.0)) * smoothstep(GIANT + 26000.0, GIANT + 3000.0, length(o));
        col.rgb = mix(col.rgb, mix(vec3(0.62, 0.60, 0.62), vec3(0.95, 0.80, 0.62), 0.5) * 0.72 * air_day * col.a, veil * 0.85);
    }
    if (!(length(o) < TOPS)) col *= smoothstep(soft, -soft, off - GIANT - mix(120.0, 1150.0, smoothstep(40000.0, 15000.0, length(o) - GIANT)));
    return col + veil_ * (1.0 - col.a);
}

// The second moon from afar: a ball with the craters of moon.rs (rock.glsl), so that it has the same face when its ground takes over.
vec4 moon(vec3 o, vec3 d, float width) {
    vec2 t = ball(o, d, MOON);
    float off = length(o - d * dot(o, d));
    float soft = max(1.0, length(o) * 0.0007);
    float hide = dot(o, d) < 0.0 ? smoothstep(MOON + soft, MOON - soft, off) : 0.0;
    if (hide <= 0.0) return vec4(0.0);
    float s = t.y > t.x ? max(t.x, 0.0) : -dot(o, d);
    vec3 n = normalize(o + d * s), slope = vec3(0.0);
    float fresh = 0.0, dot_ = s * width;
    for (int i = 0; i < 5; i++) {
        float keep = 1.0 - smoothstep(0.03, 0.12, dot_ / ROCK_CELL[i]);
        if (keep <= 0.0) break;
        slope += keep * crater_slope(n, i, fresh);
    }
    slope -= n * dot(slope, n);
    float c = max(dot(normalize(n - slope), pc.sun.xyz), 0.0) * smoothstep(-0.012, 0.012, dot(n, pc.sun.xyz));
    vec3 g = normalize(giant_at() - moon_at());
    vec3 l = SUN * 0.062 * c + vec3(0.085, 0.066, 0.050) * (smoothstep(-0.30, 0.45, dot(n, g)) * (0.25 + 0.75 * (0.5 - 0.5 * dot(g, pc.sun.xyz)))) + vec3(0.006, 0.007, 0.010);
    return vec4(dust(n, fresh) * l * (0.86 + 0.34 * pow(max(dot(-d, pc.sun.xyz), 0.0), 6.0)), 1.0) * hide;
}

// Both, the nearer over the other; a premultiplied colour.
vec4 bodies(vec3 eye_, vec3 d, bool with_moon) {
    float width = length(fwidth(d)) * 0.45; // of a dot, a metre away
    vec3 a = eye_ - giant_at(), b = eye_ - moon_at();
    vec4 g = giant(a, d), m = with_moon ? moon(b, d, width) : vec4(0.0);
    bool first = length(a) - GIANT < length(b) - MOON;
    vec4 u = first ? g : m, v = first ? m : g;
    return u + v * (1.0 - u.a);
}
