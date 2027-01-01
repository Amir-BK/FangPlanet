// What all shaders of the planet share: the constants of a frame, noise, the air and the clouds in it. Lengths are metres.
layout(push_constant) uniform P {
    mat4 vp;
    vec4 at;   // xyz: the mesh from the eye; w: the dots it covers and its level (stream.rs Draw, packed in main.rs)
    vec4 eye;  // xyz: the eye from the planet's middle; w: seconds
    vec4 sun;  // xyz: towards the sun; w: whether the levels are shown as colours
    vec4 ship; // xyz: the ship from the eye; w: its size, for the shade under it
} pc;

#ifdef BARE
// By the second moon and between the bodies there is no air and no weather, and pc.eye is told from the moon's middle. pc.sun.w is then the direction of the
// giant, whose light is all that reaches a shadow (main.rs `bare`).
const float R = 3000.0;
#else
const float R = 6000.0;       // the sea; ground.rs RADIUS
#endif
const float TOP = 7000.0;     // where the air ends
const float THIN = 190.0;     // so many metres up there is a third of the air left
const float HAZE = 70.0;      // and of the haze
const vec3 BLUE = vec3(1.25e-4, 2.9e-4, 6.9e-4); // what the air scatters of red, green and blue, a metre
const float DUST = 1.3e-4;    // and the haze
const vec3 SUN = vec3(1.0, 0.95, 0.88) * 17.0;

float ship_size() { return mod(pc.ship.w, 16.0); }

uvec3 mash(uvec3 v) {
    v = v * 1664525u + 1013904223u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    v ^= v >> 16u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    return v;
}

float dice(ivec3 c) { return float(mash(uvec3(c)).x) * (1.0 / 4294967295.0); }

// Value noise, 0 to 1, and with it its slope.
vec4 noised(vec3 p) {
    vec3 c = floor(p), f = p - c;
    ivec3 i = ivec3(c);
    vec3 u = f * f * (3.0 - 2.0 * f), du = 6.0 * f * (1.0 - f);
    float a = dice(i), b = dice(i + ivec3(1, 0, 0)), d = dice(i + ivec3(0, 1, 0)), e = dice(i + ivec3(1, 1, 0));
    float g = dice(i + ivec3(0, 0, 1)), h = dice(i + ivec3(1, 0, 1)), k = dice(i + ivec3(0, 1, 1)), l = dice(i + ivec3(1, 1, 1));
    float k1 = b - a, k2 = d - a, k3 = g - a, k4 = a - b - d + e, k5 = a - d - g + k, k6 = a - b - g + h, k7 = -a + b + d - e + g - h - k + l;
    return vec4(du * vec3(k1 + k4 * u.y + k6 * u.z + k7 * u.y * u.z, k2 + k5 * u.z + k4 * u.x + k7 * u.z * u.x, k3 + k6 * u.x + k5 * u.y + k7 * u.x * u.y),
                a + k1 * u.x + k2 * u.y + k3 * u.z + k4 * u.x * u.y + k5 * u.y * u.z + k6 * u.z * u.x + k7 * u.x * u.y * u.z);
}
float noise(vec3 p) { return noised(p).w; }

#ifndef VERT
#include "hold.glsl"
const mat3 TURN = mat3(0.00, 0.80, 0.60, -0.80, 0.36, -0.48, -0.60, -0.48, 0.64);
float fbm(vec3 p, int n) {
    float s = 0.0, a = 0.5;
    for (int i = 0; i < n; i++) { s += a * noise(p); p = TURN * p * 2.03; a *= 0.5; }
    return s / (1.0 - a * 2.0);
}

// Where a ray meets a ball round the planet's middle: the two distances, or 1, -1.
vec2 ball(vec3 o, vec3 d, float r) {
    float b = dot(o, d);
    vec3 q = o - b * d; // the ray's nearest point: more exact than b * b - c
    float h = r * r - dot(q, q);
    if (h < 0.0) return vec2(1.0, -1.0);
    h = sqrt(h);
    return vec2(-b - h, -b + h);
}

// How much air there is from a point upwards along a ray, in heights of the air: the Chapman function in Schueler's form. x: the distance from the
// middle in such heights, c: the cosine from straight up.
float slant(float x, float c) {
    float s = sqrt(1.5708 * x);
    if (c >= 0.0) return s / ((s - 1.0) * c + 1.0);
    float n = sqrt(max(1.0 - c * c, 0.0));
    return max(2.0 * exp(min(x - x * n, 30.0)) * sqrt(1.5708 * x * n) - s / ((s - 1.0) * -c + 1.0), 0.0);
}

#ifndef BARE
vec3 sunlight(vec3 p);
#include "clouds.glsl"

// The weather over what is being shaded, looked up once.
vec3 told_up = vec3(0.0);
vec4 told_over = vec4(0.0);
vec4 weather(vec3 up) {
    if (dot(up, told_up) < 0.9999999) { told_up = up; told_over = over(up); }
    return told_over;
}
// How wet the ground is, and how much snow has fallen, 0 to 1 each: where it rains, and where it did a while ago.
float fallen(vec3 up) { return clamp(max(weather(up).w * 1.5, over(up, -frame.v[3].w).w * 1.1), 0.0, 1.0); }
// (clouds.rs `frozen` is the same)
float frozen(vec3 up, float h) { return max(smoothstep(0.34, 0.26, 1.12 - 1.25 * up.y * up.y - h / 900.0), frame.v[3].z); }
float wet_at(vec3 p, vec3 up) {
    float thawed = 1.0 - frozen(up, length(p) - R);
    return thawed > 0.0 ? fallen(up) * thawed : 0.0;
}
float white_at(vec3 p, vec3 up) {
    float cold = frozen(up, length(p) - R);
    return cold > 0.0 ? fallen(up) * cold : 0.0;
}
#endif

// What is left of the sun's light at p.
vec3 sunlight(vec3 p) {
    float r = length(p), c = dot(p, pc.sun.xyz) / r;
#ifdef BARE
    float down = -sqrt(max(1.0 - R * R / (r * r), 0.0));
    return vec3(smoothstep(down - 0.012, down + 0.012, c));
#endif
    float h = max(r - R, 0.0);
    vec3 t = BLUE * (THIN * exp(-h / THIN) * slant(r / THIN, c)) + DUST * 1.1 * (HAZE * exp(-h / HAZE) * slant(r / HAZE, c));
    // the planet itself, with a soft edge
    float dip = -sqrt(max(1.0 - R * R / (r * r), 0.0));
    return exp(-t) * smoothstep(dip - 0.035, dip + 0.035, c);
}

#ifndef NEAR_STEPS
#define NEAR_STEPS 7
#endif
// The light that the air sends into the eye along a ray up to `far`, in N steps, and what it lets through.
vec3 air(vec3 o, vec3 d, float far, int N, out vec3 left) {
    left = vec3(1.0);
    vec2 t = ball(o, d, TOP);
    float a = max(t.x, 0.0), b = min(t.y, far);
    if (b <= a) return vec3(0.0);
    float mu = dot(d, pc.sun.xyz);
    float even = 0.0597 * (1.0 + mu * mu);
    const float g = 0.76;
    float ahead = 0.0796 * (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * mu, 1.5);
    vec3 sum = vec3(0.0), deep = vec3(0.0);
    vec4 w = vec4(0.0);
    float last = a;
    for (int i = 0; i < N; i++) {
        // steps that grow: near the eye the air of a landscape needs them, far off it does not
        float k = float(i + 1) / float(N);
        float next = a + (b - a) * mix(k, k * k, 0.6);
        float dt = next - last;
        vec3 p = o + d * (last + 0.5 * dt);
        last = next;
        float h = max(length(p) - R, 0.0);
        vec3 ray = BLUE * exp(-h / THIN) * dt;
        float mie = DUST * exp(-h / HAZE) * dt;
        vec3 step_ = ray + mie * 1.1;
        vec3 lit = sunlight(p);
#ifndef BARE
        // under a storm the air is dark too
        // (leaves and blades take three steps, and know already what is over them: without this they would stand blue before a dark land)
        if ((N > 6 || N == NEAR_STEPS) && h < 900.0) {
            if (b > 400.0 || i == 0) w = N == 3 ? weather(p / (h + R)) : over(p / (h + R));
            lit *= 1.0 - smoothstep(900.0, 350.0, h) * w.x * (0.25 * smoothstep(0.5, 1.0, w.x) + 0.70 * w.z);
        }
#endif
        vec3 seen = exp(-deep - 0.5 * step_);
        // light that has been scattered before comes from everywhere: without it shaded air would be black
        sum += seen * (lit * (ray * even + mie * ahead) + (lit * 0.7 + 0.3 * vec3(lit.r + lit.g + lit.b) / 3.0) * ray * 0.020);
        // and light that has gone round the planet's edge in the air above: a planet's shadow is blue, not black
        float round_ = smoothstep(-0.95, 0.12, dot(p, pc.sun.xyz) / (h + R));
        sum += seen * ray * (1.0 - lit) * (vec3(0.62, 0.66, 0.90) * (0.13 * round_ * round_));
        deep += step_;
    }
    left = exp(-deep);
    return sum * SUN;
}

// What a ray meets before `far`, over `behind`: the air, the clouds and the rain.
vec3 through(vec3 o, vec3 d, float far, vec3 behind) {
#ifdef BARE
    return behind;
#else
    vec3 left, glow = far < 400.0 ? air(o, d, far, NEAR_STEPS, left) : air(o, d, far, 12, left);
    behind = behind * left + glow;
    // (near things under the clouds, where no rain falls: nothing more)
    if (far < 25.0 || far < 400.0 && length(o) < FEET && length(o + d * far) < FEET && weather(normalize(o + d * far)).w < 0.01) return behind;
    float at;
    vec4 c = clouds(o, d, far, at);
    if (c.a > 0.995) return behind;
    // (the air here is thick, for so small a planet to have a blue sky; what is dark under a storm would drown in it)
    // (but what stands far off at the planet's edge is seen through all of it, or the far clouds' dark undersides would be holes in the sky)
    glow = air(o, d, max(at * mix(0.42, 1.0, smoothstep(3500.0, 9000.0, at)), 1.0), 5, left);
    return behind * c.a + c.rgb * left + glow * (1.0 - c.a);
#endif
}

// From light to the screen.
vec3 shown(vec3 c) {
    c = max(c, 0.0) * 1.05;
    c = (c * (2.51 * c + 0.03)) / (c * (2.43 * c + 0.59) + 0.14);
    c = pow(clamp(c, 0.0, 1.0), vec3(1.0 / 2.2));
    // half a step of dither: skies have no bands
    return c + (float(mash(uvec3(gl_FragCoord.xy, 7u)).x) / 4294967295.0 - 0.5) / 255.0;
}

// Keeps the dots of the pattern from `from` to `to` (0 to 255).
void cover(float from, float to) {
    if (from <= 0.0 && to >= 255.0) return;
    float k = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715)))) * 255.0;
    if (k < from || k >= to) discard;
}
// A mesh that is being replaced covers only some of the dots.
void dots() {
    float w = pc.at.w;
    float level = floor(w / 65536.0);
    w -= level * 65536.0;
    float to = floor(w / 256.0), from = w - to * 256.0;
    cover(from, to);
}
vec3 level_color(vec3 c) {
#ifdef BARE
    if (mod(floor(pc.ship.w / 16.0), 2.0) < 1.0) return c;
#else
    if (pc.sun.w < 0.5) return c;
#endif
    float level = floor(pc.at.w / 65536.0);
    vec3 t = 0.5 + 0.5 * cos(6.2832 * (level * 0.37 + vec3(0.0, 0.33, 0.67)));
    return mix(c, t * (0.25 + dot(c, vec3(0.4))), 0.62);
}

// Snow that has fallen on a surface that faces up; `takes`: how much of it lies there (1 ground, less on leaves).
vec3 snowed(vec3 col, vec3 p, vec3 up, vec3 n, float takes) {
#ifdef BARE
    return col;
#else
    float w = white_at(p, up) * takes;
    if (w <= 0.0) return col;
    float lies = smoothstep(0.25, 0.75, dot(n, up)) * smoothstep(0.85 - 0.95 * w, 1.15 - 0.95 * w, 0.35 + 0.65 * noise(p * 0.55));
    return mix(col, vec3(0.80, 0.84, 0.90), lies);
#endif
}

bool of_ship = false; // things.frag: the ship's own parts are not under it

// The sun on what faces it at p, behind clouds and the ship.
vec3 sun_here(vec3 p, vec3 up) {
    vec3 sun = sunlight(p);
#ifdef BARE
    float under = 1.0;
#else
    float under = cloud_shade(p);
#endif
    // the shade of the ship on what lies about it: its own shape
    vec3 o = p - pc.eye.xyz - pc.ship.xyz;
    float along = dot(o, pc.sun.xyz);
    if (along < 12.0 && along > -160.0 && ship_size() > 0.0 && !of_ship && dot(o, o) - along * along < 196.0) {
        under *= 1.0 - 0.94 * (1.0 - past_ship(to_ship(p - pc.eye.xyz - frame.v[SHIP + 1].xyz), to_ship(pc.sun.xyz), 0.0, 40));
    }
    return SUN * sun * (0.062 * under);
}

#ifdef BARE
vec3 giant_way() {
    vec2 q = vec2(mod(pc.sun.w, 2048.0), floor(pc.sun.w / 2048.0)) / 2047.0 * 2.0 - 1.0;
    vec3 n = vec3(q, 1.0 - abs(q.x) - abs(q.y));
    if (n.z < 0.0) n.xy = (1.0 - abs(n.yx)) * vec2(n.x < 0.0 ? -1.0 : 1.0, n.y < 0.0 ? -1.0 : 1.0);
    return normalize(n);
}
#endif

// The light on a surface: the sun, and the sky.
vec3 light(vec3 p, vec3 up, vec3 n, float own_shade) {
#ifdef BARE
    // the giant is a wide lamp, as bright as the part of it that the sun is on
    vec3 g = giant_way();
    float full = 0.5 - 0.5 * dot(g, pc.sun.xyz);
    float seen = smoothstep(-0.30, 0.45, dot(g, up)) * (0.35 + 0.65 * max(dot(n, g) * 0.75 + 0.25, 0.0));
    return (own_shade > 0.0 ? sun_here(p, up) * (max(dot(n, pc.sun.xyz), 0.0) * own_shade) : vec3(0.0)) + vec3(0.085, 0.066, 0.050) * (seen * (0.25 + 0.75 * full)) + vec3(0.006, 0.007, 0.010);
#endif
    vec3 sun = sunlight(p);
    float high = dot(up, pc.sun.xyz);
    vec3 sky = vec3(0.40, 0.56, 0.86) * (0.125 * smoothstep(-0.16, 0.35, high)) + vec3(0.30, 0.22, 0.20) * (0.05 * smoothstep(-0.12, 0.05, high)) + vec3(0.30, 0.36, 0.55) * (0.022 * smoothstep(-0.40, 0.0, high)) + vec3(0.004, 0.006, 0.012);
#ifndef BARE
    vec4 w = weather(up);
    sky = mix(sky, vec3(dot(sky, vec3(0.33))) * vec3(0.95, 1.0, 1.08), 0.7 * w.x * smoothstep(0.2, 0.6, w.z)) * (length(p) < FEET ? overhead(w) : 1.0);
    for (int k = 4; k < 8; k++) if (frame.v[k].w > 0.0) { vec3 q = frame.v[k].xyz - p; sky += vec3(0.55, 0.62, 0.80) * frame.v[k].w * 0.6 / (1.0 + dot(q, q) * 2.0e-6); }
#endif
    return (own_shade > 0.0 ? sun_here(p, up) * (max(dot(n, pc.sun.xyz), 0.0) * own_shade) : vec3(0.0)) + sky * (0.62 + 0.38 * dot(n, up)) + SUN * sun * 0.0045 * (1.0 - dot(n, up) * 0.5);
}

// The sky as a smooth surface at p shows it, in the direction r.
vec3 mirrored(vec3 p, vec3 up, vec3 r) {
#ifdef BARE
    vec3 g = giant_way();
    return vec3(0.95, 0.72, 0.50) * (0.5 * smoothstep(0.86, 0.96, dot(r, g)) * max(0.25, 0.5 - 0.5 * dot(g, pc.sun.xyz)));
#else
    vec3 sky = mix(vec3(0.42, 0.52, 0.62), vec3(0.10, 0.22, 0.50), clamp(dot(r, up), 0.0, 1.0)) * smoothstep(-0.2, 0.4, dot(up, pc.sun.xyz));
    return sky * mix(0.25, 1.0, smoothstep(-0.25, 0.1, dot(r, up))) * exp(-max(length(p) - R, 0.0) / 500.0) * overhead(weather(up)) + 0.01;
#endif
}
#endif
