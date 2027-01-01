#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
#define GIANT_SEEN 205
#include "water.glsl"
#include "waves.glsl"
#include "shine.glsl"
// The surface of the sea and the lakes: what it mirrors, the sun on it, the foam, and where it is deep its own colour. What lies under shallow water ground.frag has
// already drawn, as dim and as blue as the water makes it. The colour goes out multiplied by how much it covers.
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_flat;
layout(location = 2) in vec2 v_deep;
layout(location = 3) in vec4 v_told;
layout(location = 4) in float v_lift;
layout(location = 0) out vec4 out_color;

// Foam draws together into threads with holes between them, on two scales. 0 to 1.
float lace(vec3 p, float px) {
    vec4 w = noised(p * 0.8);
    float a = 1.0 - abs(2.0 * noise(p * 1.35 + w.xyz * 0.35) - 1.0);
    float k = 1.0 - smoothstep(0.05, 0.22, px);
    float b = k > 0.0 ? 1.0 - abs(2.0 * noise(p * 4.6 + w.zxy * 0.9) - 1.0) : 0.5;
    float j = 1.0 - smoothstep(0.012, 0.06, px);
    float c = j > 0.0 ? noise(p * 17.0) : 0.5;
    return a * 0.50 + mix(0.5, b, k) * 0.36 + mix(0.5, c, j) * 0.14;
}

void main() {
    dots();
    float deep = v_deep.x;
    if (deep < -CLIMBS) discard;
    float far = length(v_rel);
    vec3 d = v_rel / far, p = v_rel + pc.eye.xyz, at = v_flat + pc.eye.xyz, up = normalize(at);
    vec3 px = dFdx(v_flat), py = dFdy(v_flat);
    float dot_ = length(abs(px) + abs(py)) * 0.7;
    bool lake = v_told.x < 0.5;
    float open = clamp(lake ? v_told.x / 0.45 : (v_told.x - 0.55) / 0.45, 0.0, 1.0);
    vec3 wind = frame.v[WAVES + 1].xyz;
    float blows = frame.v[WAVES + 1].w;
    vec3 e = normalize(cross(abs(up.y) > 0.999 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0), up)), s = cross(up, e);

    // the waves, each only as far as the dots can show it; the rest makes the water rough
    vec3 slope = vec3(0.0);
    float fold = 0.0, rough = 0.0;
    int many = int(frame.v[WAVES].x);
    if (dot_ > 60.0 || deep < 0.0) many = 0;
    for (int i = 0; i < many; i++) {
        vec4 w = frame.v[FIRST + 2 * i], q = frame.v[FIRST + 1 + 2 * i];
        float a = w.w * felt(q.z, deep, lake);
        if (a * q.z < 0.0005) continue;
        vec3 k = w.xyz - up * dot(w.xyz, up);
        float fp = abs(dot(k, px)) + abs(dot(k, py)), keep = exp(-0.30 * fp * fp), t = dot(w.xyz, v_flat) + q.x;
        slope -= k * (a * sin(t) * keep);
        fold += a * q.z * cos(t) * keep * q.y;
        rough += 0.5 * a * a * q.z * q.z * (1.0 - keep * keep);
    }
    slope /= max(1.0 - fold, 0.45);

    // what comes ashore
    Surf z = Surf(0.0, 0.0, 0.0, EVERY);
    if (!lake && deep < 9.0) {
        z = surf(at, deep, v_deep.y, open);
        float pace = sqrt(9.81 * max(deep, 0.30)), dt = clamp(dot_ / pace, 0.12, 1.0);
        Surf y = surf(at, deep + 0.0, v_deep.y + dt, open);
        vec3 away = e * (v_told.y * 2.0 - 1.0) + s * (v_told.z * 2.0 - 1.0);
        slope += away * clamp((y.lift - z.lift) / (pace * dt), -0.9, 0.9) * (1.0 - smoothstep(1.0, 5.0, dot_));
    } else if (lake) {
        z.lift = 0.018 * sin(pc.eye.w * 1.3 + 9.0 * noise(at * 0.35));
    }
    float thick = deep + z.lift;
    float edge = smoothstep(0.0, 0.012 + 0.10 * min(dot_, 0.5), thick);
    if (edge <= 0.004) discard;

    // ripples, in patches where the wind comes down
    float gust = noise((at - wind * (pc.eye.w * 5.0)) * 0.013) * 0.65 + noise((at - wind * (pc.eye.w * 4.0)) * 0.05) * 0.35;
    float live = (0.30 + 0.9 * blows) * mix(0.55, 1.45, smoothstep(0.30, 0.70, gust)) * (lake ? mix(0.45, 0.9, open) : 1.0) * smoothstep(0.0, 0.25, thick);
    vec2 more;
    slope += ripples(at, wind, dot_, more) * live;
    rough += (more.x * live * live + 0.0011 * live);

    slope -= up * dot(slope, up);
    vec2 sl = vec2(dot(slope, e), dot(slope, s));
    vec3 view = vec3(-dot(d, e), max(-dot(d, up), 0.004), -dot(d, s));
    view = normalize(view);
    vec3 n = normalize(up - slope);

    // what it mirrors, by two directions in the middle of those that the finer waves give
    vec4 seen = facing(view, sl, rough);
    vec2 shift = -view.xz / max(length(view.xz), 1.0e-4);
    vec2 middle = sl + shift * seen.y;
    vec4 a = mirror_to(view, middle + shift * seen.z), b = mirror_to(view, middle - shift * seen.z);
    float banks = lake ? 0.75 * (1.0 - 0.7 * open) : 0.0;
    vec3 ra = e * a.x + up * a.y + s * a.z, rb = e * b.x + up * b.y + s * b.z;
    float f = 0.5 * (a.w + b.w);
    vec3 mirror = sky_in(p, up, normalize(ra * a.w + rb * b.w), banks);
    if (dot_ < 30.0 && f > 0.04) mirror = 0.5 * (sky_in(p, up, ra, banks) + sky_in(p, up, rb, banks));
    mirror += giant_in(up, normalize(ra + rb), rough);

    vec3 l = light(p, up, up, 1.0);
    l = mix(l, vec3(0.90, 1.02, 1.14) * dot(l, vec3(0.3, 0.5, 0.2)), smoothstep(0.3, 0.9, weather(up).x)); // (under a closed sky all light is the sky's)
    vec3 sun = vec3(dot(pc.sun.xyz, e), dot(pc.sun.xyz, up), dot(pc.sun.xyz, s));
    vec3 glint = SUN * sunlight(p) * (0.195 * cloud_shade(p) * min(sparkle(view, sun, sl, rough), 40.0));

    // foam: where a wave breaks, what it leaves behind, the edge of what runs up the beach, and in a storm the crests
    float fresh = z.fresh, old = z.old * 0.72;
    float rises = smoothstep(0.9, 2.4, frame.v[WAVES].y) * (lake ? 0.0 : 1.0);
    if (rises > 0.0) {
        // streaks along the wind, and crests that fall over
        vec3 w = normalize(wind + 1.0e-4), q = at - w * (dot(at, w) * 0.82);
        fresh = max(fresh, rises * smoothstep(0.26, 0.52, fold + 0.35 * (gust - 0.5) + 0.25 * (noise(at * 0.21 - wind * (pc.eye.w * 0.3)) - 0.5)));
        old = max(old, rises * (0.24 + 0.36 * smoothstep(0.45, 0.72, noise(q * 0.16)) + 0.25 * smoothstep(0.10, 0.50, fold)));
    }
    float rim = lake ? 0.0 : smoothstep(0.075, 0.0, thick) * smoothstep(0.0, 0.35, open) * (z.since < 1.9 ? 1.0 : 0.45);
    float much = clamp(max(max(fresh, old), rim * 0.85), 0.0, 1.0), foam = 0.0;
    vec3 frothy = vec3(0.84, 0.88, 0.90);
    if (much > 0.01) {
        vec3 away = e * (v_told.y * 2.0 - 1.0) + s * (v_told.z * 2.0 - 1.0);
        float lc = lace(at + away * (min(z.since, 2.0) * 0.5), dot_);
        foam = mix(smoothstep(0.0, 0.42, much * 1.25 - (1.0 - lc)), much * 0.72, smoothstep(0.25, 1.5, dot_));
        // bubbles: thick where it is fresh, a thin veil where it is not
        float j = 1.0 - smoothstep(0.008, 0.05, dot_);
        float grain = j > 0.0 ? mix(0.5, noise(at * 26.0) * 0.5 + noise(at * 9.0) * 0.5, j) : 0.5;
        frothy *= 0.80 + 0.40 * grain;
        foam *= 0.72 + 0.28 * fresh + 0.5 * (grain - 0.5);
        foam *= mix(0.72 + 0.5 * lc, 1.0, fresh) * smoothstep(0.0, 0.02, thick);
        foam = clamp(foam, 0.0, 0.97);
    }

    // where it is deep nothing is seen of what lies below: there it has its own colour. And far off, where one looks flatly into it: on so small a planet such a look goes
    // over the bed and out again behind the horizon, so there the bed is added here as it is on average. Light comes through the crests.
    float solid = max(smoothstep(3.5, 9.0, deep), smoothstep(2.0, 1.2, -dot(d, up) / sqrt((max(deep, 0.01) + 30.0 * smoothstep(1.0, 4.0, deep)) / (0.5 * R))));
    // (and where one looks so flatly out over the shallows that the look meets the bed only far out, where that lies deep)
    solid = max(solid, smoothstep(0.24, 0.10, -dot(d, up)) * smoothstep(0.12, 0.70, thick));
    float storm = smoothstep(0.9, 2.4, frame.v[WAVES].y) * (lake ? 0.0 : 1.0);
    vec3 own = through_water(vec3(0.0), v_told.w, lake, deep * 1.35, deep) * l;
    if (deep < 14.0) own = through_water(lake ? vec3(0.11, 0.10, 0.06) : mix(vec3(0.48, 0.41, 0.29), vec3(0.11, 0.11, 0.06), 0.62 * smoothstep(1.4, 3.2, deep) * smoothstep(0.35, 0.65, noise(at * 0.03))), v_told.w, lake, deep * 1.35, deep) * l;
    float thin = clamp(v_lift * 0.6, 0.0, 1.0) * smoothstep(0.02, 0.30, length(slope));
    own += vec3(0.040, 0.105, 0.110) * l * storm; // (full of air)
    vec3 glow = vec3(0.012, 0.075, 0.062) * l * thin * (0.35 + 0.65 * pow(max(dot(d, pc.sun.xyz), 0.0), 3.0)) * (lake ? 0.0 : 1.0);
    // the steep front of a wave that is about to fall is green glass
    float front = lake ? 0.0 : smoothstep(0.10, 0.55, z.lift) * smoothstep(0.06, 0.35, length(slope));
    glow += vec3(0.035, 0.170, 0.150) * l * front;
    solid = max(solid, 0.75 * front);

    float spark = 1.0 - exp(-dot(glint, vec3(0.5)));
    float through_ = (1.0 - f) * (1.0 - solid) * (1.0 - foam) * (1.0 - spark) * (1.0 - 0.5 * thin);
    float alpha = max(1.0 - through_, 0.004);
    vec3 col = ((mirror * f + glint + (1.0 - f) * solid * own + glow) * (1.0 - foam) + foam * frothy * l * (0.86 + 0.28 * clamp(dot(normalize(up - slope * 0.5), pc.sun.xyz), 0.0, 1.0))) / alpha;
    col = through(pc.eye.xyz, d, far, col);
    alpha *= edge;
    out_color = vec4(shown(level_color(col)) * alpha, alpha);
}
