// The craters of the second moon, as moon.rs has them: the same lattices, hash and shape, so what one sees from space is what one lands in.
const float ROCK = 3000.0;
const float ROCK_CELL[8] = float[8](2400.0, 900.0, 330.0, 120.0, 44.0, 16.0, 6.0, 2.2);
const float ROCK_MANY[8] = float[8](0.90, 0.90, 0.85, 0.70, 0.50, 0.40, 0.35, 0.35);

uint cell_dice(ivec3 c, uint s) {
    uint h = s ^ uint(c.x) * 0x8da6b343u ^ uint(c.y) * 0xd8163841u ^ uint(c.z) * 0xcb1ab31fu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return h ^ (h >> 15u);
}
uint next_dice(uint h) {
    h = (h ^ (h >> 16u)) * 0x45d9f3bu + 0x9e3779b9u;
    return (h ^ (h >> 15u)) * 0x2c1b3c6du;
}
float part_of(uint h) { return float(h >> 8u) / 16777216.0; }

float crater(float x, float r) {
    float depth = min(0.40 * r, 26.0 + 0.15 * r), rim = 0.22 * depth;
    float out_ = rim / max(x * x * x, 0.1) * (1.0 - smoothstep(1.3, 2.2, x));
    if (x > 1.4) return out_;
    float bowl = max((x * x - 1.0) * (depth + rim) * 1.15 + rim, -depth + 0.10 * depth * x);
    float k = 0.7 * rim, t = clamp(0.5 + 0.5 * (out_ - bowl) / k, 0.0, 1.0);
    float b = mix(out_, bowl, t) - k * t * (1.0 - t);
    return r > 200.0 ? b + 0.42 * depth * (1.0 - smoothstep(0.0, 0.24, x)) : b;
}

// The slope that the craters of size i give the ground at n (a unit vector), metres a metre; added to `fresh`: bright stone and its rays.
vec3 crater_slope(vec3 n, int i, inout float fresh) {
    float cell = ROCK_CELL[i], often = ROCK / cell;
    vec3 p = n * often, sum = vec3(0.0);
    ivec3 c = ivec3(floor(p));
    for (int k = 0; k < 27; k++) {
        ivec3 q = c + ivec3(k % 3, (k / 3) % 3, k / 9) - 1;
        if (abs(length(vec3(q) + 0.5) - often) > 1.12) continue;
        uint h1 = cell_dice(q, 700u + uint(i)), h2 = next_dice(h1), h3 = next_dice(h2);
        vec3 at = vec3(q) + vec3(part_of(h1), part_of(h2), part_of(h3));
        float l = length(at);
        if (abs(l - often) > 0.25) continue;
        uint h4 = next_dice(h3);
        if (part_of(h4) >= ROCK_MANY[i]) continue;
        uint h5 = next_dice(h4);
        float t = part_of(h5), r = mix(0.15, 0.34, t * t);   // in cells
        vec3 to = p - at * (often / l);
        float off = length(to), x = off / r;
        if (x >= 2.2) continue;
        float age = part_of(next_dice(h5));
        sum += to / max(off, 1e-4) * ((crater(x + 0.02, r * cell) - crater(max(x - 0.02, 0.0), r * cell)) / (min(x, 0.02) + 0.02) / (r * cell) * mix(0.30, 1.0, age));
        if (age > 0.86) {
            vec3 b = to / max(off, 1e-4);
            float ray = noise(b * 7.0 + t * 40.0) * 0.7 + noise(b * 19.0 + x * 0.6 + t * 90.0) * 0.6;
            fresh = max(fresh, mix(0.55, 0.75 * smoothstep(0.35, 0.95, ray + 0.25 * (1.4 - x)), smoothstep(0.85, 1.15, x)) * (1.0 - smoothstep(1.0, 2.2, x)));
        }
    }
    return sum;
}

// Its dust: dark plains and brighter highlands.
vec3 dust(vec3 n, float fresh) {
    vec3 c = mix(vec3(0.115, 0.110, 0.108), vec3(0.275, 0.258, 0.238), smoothstep(0.30, 0.68, fbm(n * 2.6 + 3.0, 4)));
    return mix(c, vec3(0.46, 0.445, 0.42), fresh * 0.75);
}
