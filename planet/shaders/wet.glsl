// Rain on the ship: beads that come and dry, and runs of water that find their way down the glass, or back along it in flight.

// How wet the ship is, 0 to 1. Over the clouds it is dry.
float rained(vec3 p, vec3 up) { return length(p) < FEET + 40.0 ? wet_at(p, up) * smoothstep(0.02, 0.25, weather(up).w + 0.4 * wet_at(p, up)) : 0.0; }

// The water at a place `q` of a surface (metres; y the way it runs): how it leans (xy) and how much of it there is (z).
vec3 beads(vec2 q, float much, float px) {
    vec3 sum = vec3(0.0);
    float t = pc.eye.w;
    for (int k = 0; k < 3; k++) {
        float size = k == 0 ? 0.046 : k == 1 ? 0.021 : 0.0105;
        float seen = smoothstep(0.45, 0.12, px / size);
        if (seen <= 0.0) break;
        vec2 g = q / size + float(k) * 17.3;
        g.y += 7.0 * dice(ivec3(int(floor(g.x)), k, 5)); // (no rows)
        vec2 c = floor(g);
        uvec3 h = mash(uvec3(ivec3(ivec2(c), 40 + k)));
        float life = t * (0.10 + 0.10 * float(h.z & 255u) / 255.0) + float(h.z >> 24) / 255.0;
        uvec3 w = mash(h + uint(int(floor(life)))); // each time another one
        if (float(w.z & 1023u) / 1023.0 > much * (k == 0 ? 0.35 : 0.75)) continue;
        float r = (0.16 + 0.20 * float(w.z >> 24) / 255.0) * smoothstep(1.0, 0.75, fract(life)) * smoothstep(0.0, 0.03, fract(life));
        vec2 o = g - c - (0.38 + 0.24 * vec2(w.xy & 255u) / 255.0);
        float d = length(o * vec2(1.0, 0.85)) / max(r, 0.01);
        float in_ = smoothstep(1.0, 0.82, d) * seen;
        sum = mix(sum, vec3(o / max(r, 0.01), 1.0), in_);
    }
    // the runs
    float lane = 0.075, x = q.x / lane, c = floor(x);
    uvec3 h = mash(uvec3(ivec3(int(c), 9, 77)));
    if (float(h.x & 255u) / 255.0 < 0.75 * much) {
        float y = q.y * 1.3 - t * (0.16 + 0.25 * float(h.y & 255u) / 255.0) + float(h.z & 255u);
        float turn = 0.5 + 0.22 * sin(q.y * 21.0 + float(h.y >> 24)) + 0.10 * sin(q.y * 57.0 + float(h.x >> 24));
        float f = fract(y), o = (x - c - turn) * lane; // the head of a run is at f = 1, what it leaves behind it grows thinner
        float half_ = 0.0042 * smoothstep(0.30, 1.0, f) + 0.0022 * smoothstep(0.93, 0.985, f);
        float in_ = half_ > 0.0005 ? smoothstep(half_, half_ * 0.6, abs(o)) * smoothstep(0.999, 0.985, f) * smoothstep(0.012, 0.003, px) : 0.0;
        sum = mix(sum, vec3(o / max(half_, 0.0005), 0.15, 1.0), in_);
    }
    return sum;
}

// Where on the ship a place is, for that: along the face, and the way the water runs.
vec2 on_face(vec3 s, vec3 n) {
    vec3 a = abs(n);
    float back = smoothstep(4.0, 40.0, frame.v[SHIP + 2 + 2 * 96].x); // (its speed: DIALS)
    if (a.y > 0.75) return vec2(s.x, s.z * mix(0.4, 1.0, back));
    vec2 q = a.x > a.z ? vec2(s.z, -s.y) : vec2(s.x, -s.y);
    return a.x > a.z ? vec2(mix(q.x, -q.y, back), mix(q.y, q.x, back)) : q;
}
