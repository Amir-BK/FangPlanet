// The ship as all shaders see it: where it is and how its parts stand (vessel.rs `frame`), how far a place is from its solid parts, and how much of the sky is seen
// from there (vela/src/solid.rs). "s" is a place in the ship's frame: x right, y up from the ground it stands on, z to the stern.
#ifndef FRAME_IS
#define FRAME_IS
layout(std430, set = 0, binding = 0) readonly buffer Frame { vec4 v[]; } frame;
#endif
layout(std430, set = 0, binding = 4) readonly buffer Hold { uint at[]; } hold;
const int SHIP = 8; // in frame.v: its turn, its middle from the eye and how strong its lamps are, then for each part its turn and its place
const int DIALS = SHIP + 2 + 2 * 96; // speed, height, thrust, legs (vessel.rs PARTS)
const vec3 HOLD_FROM = vec3(-8.0, 0.2, -10.4);
const ivec3 HOLD = ivec3(161, 52, 196);
const ivec3 ROOM = ivec3(81, 27, 99); // the same block, for the light

vec3 turned(vec4 q, vec3 v) { return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
vec3 to_ship(vec3 v) { return turned(vec4(-frame.v[SHIP].xyz, frame.v[SHIP].w), v); }
vec3 from_ship(vec3 v) { return turned(frame.v[SHIP], v); }

float solid_at(vec3 s) {
    vec3 g = (s - HOLD_FROM) * 10.0;
    if (any(lessThan(g, vec3(0.0))) || any(greaterThanEqual(g, vec3(HOLD) - 1.001))) return 1.6;
    ivec3 i = ivec3(g);
    vec3 f = g - vec3(i);
    int k = (i.z * HOLD.y + i.y) * HOLD.x + i.x;
    vec4 a = mix(unpackUnorm4x8(hold.at[k]), unpackUnorm4x8(hold.at[k + HOLD.x * HOLD.y]), f.z);
    return mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y) * 1.6;
}

// How much of a light from the direction l (in the ship's frame) gets to s past the ship, in about N steps from `t` on.
float past_ship(vec3 s, vec3 l, float t, int N) {
    vec3 inv = 1.0 / mix(l, vec3(1.0e-5), lessThan(abs(l), vec3(1.0e-5)));
    vec3 a = (HOLD_FROM - s) * inv, b = (HOLD_FROM + vec3(HOLD - 1) * 0.1 - s) * inv;
    vec3 lo = min(a, b), hi = max(a, b);
    t = max(t, max(lo.x, max(lo.y, lo.z)));
    float end = min(hi.x, min(hi.y, hi.z));
    float open = 1.0;
    for (int i = 0; i < N && t < end; i++) {
        float d = solid_at(s + l * t);
        open = min(open, smoothstep(0.034, 0.085 + 0.035 * t, d + 0.006 * t));
        if (open <= 0.0) break;
        t += max(d * 0.85, 0.06);
    }
    return open;
}

// How much of the sky is open from s, seen along n: 0 to 1.
float open_at(vec3 s, vec3 n) {
    vec3 g = clamp((s - HOLD_FROM) * 5.0, vec3(0.0), vec3(ROOM) - 1.001);
    ivec3 i = ivec3(g);
    vec3 f = g - vec3(i), w = n * n;
    ivec3 side = ivec3(lessThan(n, vec3(0.0))); // +x -x +y -y +z -z
    float sum = 0.0;
    for (int k = 0; k < 8; k++) {
        ivec3 o = ivec3(k & 1, (k >> 1) & 1, k >> 2);
        ivec3 c = i + o;
        int at = HOLD.x * HOLD.y * HOLD.z + 2 * ((c.z * ROOM.y + c.y) * ROOM.x + c.x);
        vec4 p = unpackUnorm4x8(hold.at[at]);
        vec4 q = unpackUnorm4x8(hold.at[at + 1]);
        vec3 m = mix(vec3(1.0) - f, f, vec3(o));
        sum += m.x * m.y * m.z * (w.x * (side.x == 0 ? p.x : p.y) + w.y * (side.y == 0 ? p.z : p.w) + w.z * (side.z == 0 ? q.x : q.y));
    }
    return sum;
}
