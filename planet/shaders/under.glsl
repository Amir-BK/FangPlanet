// What water does to what is seen through it: the bed (ground.frag), and whoever stands or swims in it, and the ship (things.frag, ship.frag).
#include "waves.glsl"

// The colour of water so deep that there is no bed: clear and blue where it is warm, grey green where it is cold, darker and greener in a lake.
vec3 body_of(float warm, bool lake) {
    vec3 sea = mix(vec3(0.0045, 0.0240, 0.0300), vec3(0.0025, 0.0270, 0.0480), smoothstep(0.25, 0.75, warm));
    return lake ? mix(vec3(0.0050, 0.0330, 0.0400), vec3(0.0080, 0.0330, 0.0270), smoothstep(0.2, 0.6, warm)) : sea;
}
// And what a metre of it takes away of red, green and blue.
vec3 takes(float warm, bool lake) {
    vec3 sea = mix(vec3(0.42, 0.125, 0.130), vec3(0.34, 0.062, 0.048), smoothstep(0.25, 0.75, warm));
    return lake ? mix(vec3(0.38, 0.105, 0.105), vec3(0.38, 0.135, 0.185), smoothstep(0.2, 0.6, warm)) : sea;
}

// What is seen of a bed of the colour `bed` after so many metres of water on the way to the eye, where it is `deep`; all under a light of 1.
vec3 through_water(vec3 bed, float warm, bool lake, float path, float deep) {
    return bed * exp(-takes(warm, lake) * (path + deep)) + body_of(warm, lake) * (1.0 - exp(-vec3(0.30, 0.26, 0.24) * (path + 0.5 * deep)));
}

// The water round the person, and round the ship: how high over the sea it stands, and what water it is: how warm, and 2 more in a lake (waves.rs `frame`).
vec2 round_person() { return vec2(frame.v[WAVES].w, frame.v[FIRST + 1].w); }
vec2 round_ship() { return vec2(frame.v[FIRST + 3].w, frame.v[FIRST + 5].w); }

// The colour `col` of a part of them at p, as the water over it leaves it.
vec3 in_water(vec2 water, vec3 col, vec3 p, vec3 up, vec3 d) {
    float deep = water.x + R - length(p);
    if (deep <= 0.0) return col;
    float down = max(-dot(d, up), 0.0), path = deep / sqrt(1.0 - (1.0 - down * down) * 0.5625), what = water.y;
    bool lake = what > 1.5;
    float warm = lake ? what - 2.0 : what;
    // (clearer than it is one could not tell where the water begins: so a body is seen through more of it than there is, and has a wet edge)
    float more = path * 1.6 + 1.1 * smoothstep(0.0, 0.22, deep);
    vec3 l = light(p, up, up, 1.0), none = through_water(vec3(0.0), warm, lake, more, deep);
    col = through_water(col, warm, lake, more, deep) + none * (l - 1.0);
    return mix(col, vec3(0.55, 0.62, 0.64) * l, 0.55 * smoothstep(0.045, 0.012, deep));
}
