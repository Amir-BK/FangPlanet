// How high the water of the sea and the lakes stands, for whatever raises it (sea.vert), shades it (sea.frag) or lies under it (ground.frag). waves.rs has the same
// sum of waves and says what is in the numbers.
#ifndef WAVES_IS
#define WAVES_IS
#ifndef FRAME_IS
#define FRAME_IS
layout(std430, set = 0, binding = 0) readonly buffer Frame { vec4 v[]; } frame;
#endif
const int WAVES = 8 + 2 + 2 * 96 + 1; // in frame.v, after the sky's and the ship's: how many, how high the sea goes, the surf; the wind; the giant; then two for each
const int FIRST = WAVES + 3;
const float EVERY = 7.5; // seconds from one wave that comes ashore to the next
const float CLIMBS = 1.3; // sea.rs

// How much of a wave is left in water of a depth; `k`: radians a metre. Lakes have only the short ones.
float felt(float k, float deep, bool lake) {
    return smoothstep(0.0, 1.0, deep * k * 0.9) * (lake ? 0.55 * smoothstep(0.35, 1.1, k) : 1.0);
}

// The height of the m-th wave at a place before it breaks: each has its own, and along the shore it comes and goes.
float wave_of(float m, vec3 p, float open) {
    float r = dice(ivec3(int(m), 17, 5));
    return frame.v[WAVES].z * (0.45 + 0.85 * r) * mix(0.25, 1.0, smoothstep(0.25, 0.60, noise(p * 0.011 + vec3(3.1, 7.7, 1.3) * m))) * smoothstep(0.10, 0.55, open);
}

// How far up the beach the last wave reaches, over its time: quickly up, slowly back.
float washes(float f) {
    return f < 0.2 ? sin(f * 7.854) : f < 0.82 ? cos((f - 0.2) * 2.5335) : -0.2 * sin((f - 0.82) * 17.45);
}

struct Surf {
    float lift;  // over the still water
    float fresh; // foam that is being made, 0 to 1
    float old;   // and what is left of it
    float since; // seconds since the wave went by
};

// What comes ashore at a place where the still water is `deep` (below 0: on the beach) and a wave takes `time` seconds to the shore.
Surf surf(vec3 p, float deep, float time, float open) {
    Surf s = Surf(0.0, 0.0, 0.0, EVERY);
    if (deep > 9.0 || deep < -2.0) return s;
    float at = (pc.eye.w + time) / EVERY + 0.55 * (noise(p * 0.016) - 0.5) + 0.10 * (noise(p * 0.08) - 0.5);
    float m = floor(at), f = at - m;
    float a = wave_of(m, p, open), b = wave_of(m + 1.0, p, open);
    // it grows as it comes in, and breaks where the water is hardly deeper than it is high
    float grown = smoothstep(9.0, 2.5, deep), most = 0.74 * max(deep, 0.0) + 0.05;
    float ba = smoothstep(0.70, 1.15, a * grown / most), bb = smoothstep(0.70, 1.15, b * grown / most);
    float t = f * EVERY, g = (1.0 - f) * EVERY;
    float back = mix(exp(-t * t / 1.4), exp(-t / 1.5), ba) * (1.0 - f * f * f * f), front = exp(-g * g / (mix(1.15, 0.24, bb) * mix(1.15, 0.24, bb)));
    s.lift = min(a * grown, most) * back + min(b * grown, most) * front;
    s.fresh = max(ba * exp(-t / 0.55), bb * front);
    s.old = ba * exp(-t / 3.6);
    s.since = t;
    float shore = smoothstep(0.75, 0.10, deep);
    s.lift = mix(s.lift, (0.46 * a + 0.03) * washes(f), shore);
    return s;
}
#endif
