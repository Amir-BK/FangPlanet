#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// FangWorld's branching trees (worldlib's eztree.rs) and, with PLANT, its ground cover (groundcover.rs), instanced (woods.rs): from binding 0 a shape of height 1
// with its foot at the origin, from binding 1 a record for each. What fangvk's grove.vert and plant.vert do, for a ball: up is away from its middle.
// In pc.at stands the wind along the ground in xyz (its strength is its length; a storm's is about 1) and in w how many blades of leaves the shape has.
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec4 in_normal; // w: the material
layout(location = 2) in vec4 in_color;  // bark: a factor on each channel (200 is one), and the radius; leaves: the corner's way from the blade's root, and a factor
layout(location = 3) in vec4 in_foot;   // from the eye, and the height
layout(location = 4) in vec4 in_form;   // cos and sin of the turn, the spread, the share of the leaves kept
layout(location = 5) in vec4 in_leaf;   // colour; from which dots
layout(location = 6) in vec4 in_bark;   // colour; up to which
layout(location = 0) out vec3 v_rel;
layout(location = 1) out vec3 v_normal;
layout(location = 2) out vec4 v_color; // a: 1 leaves, 0.5 grass, 0 bark
layout(location = 3) flat out vec2 v_dots;

const float LEAF_REACH = 0.06; // eztree.rs

void main() {
    int mat = int(in_normal.w * 127.0 + 0.5);
    vec3 p = in_pos, tint = in_bark.rgb, shade = in_color.rgb;
    v_dots = vec2(in_leaf.a, in_bark.a) * 255.0;
#ifdef PLANT
    tint = mat == 18 || mat == 19 ? in_leaf.rgb : vec3(1.0 / 1.275);
    v_color.a = 0.5;
#else
    v_color.a = 0.0;
    if (mat == 19) {
        float kept = in_form.w * pc.at.w;
        float there = clamp((kept - float(gl_VertexIndex / 4)) / max(0.25 * kept, 0.001), 0.0, 1.0);
        if (there <= 0.0) {
            gl_Position = vec4(0.0, 0.0, -1.0, 1.0);
            v_rel = v_normal = vec3(0.0);
            return;
        }
        p += (in_color.rgb * 2.0 - 1.0) * (LEAF_REACH * there * min(pow(min(in_form.w, 1.0), -0.40), 9.0));
        shade = vec3(in_color.a);
        tint = in_leaf.rgb;
        v_color.a = 1.0;
    }
#endif
    vec3 up = normalize(in_foot.xyz + pc.eye.xyz);
    vec3 e = normalize(cross(abs(up.y) > 0.999 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0), up)), n = cross(up, e);
    float c = in_form.x, s = in_form.y, tall = in_foot.w, bent = 0.0;
    vec3 aside = e;
#ifdef PLANT
    if (mat != 18 && mat != 19 && ship_size() > 0.0) {
#else
    if (ship_size() > 0.0) {
#endif
        // nothing grows through the ship: as it comes down between trees it bends them aside, away from itself, as large as they are. Only what it stands on is gone.
        vec3 o = in_foot.xyz - pc.ship.xyz;
        float over = -dot(o, up);
        vec3 off = o + up * over;
        float wide = length(off), near_ = smoothstep(tall + 1.5, 0.75 * tall, over);
        aside = off / max(wide, 0.01);
        bent = 1.35 * near_ * (1.0 - smoothstep(4.0, 9.5, wide));
        tall *= 1.0 - near_ * (1.0 - smoothstep(2.5, 4.0, wide));
    }
    vec3 a = e * c + n * s, b = n * c - e * s;
    vec3 q = (a * p.x + b * p.z + up * p.y) * tall;
    // the wind: the whole of it leans and swings back between the gusts, what is further out stirs more
    float blow = length(pc.at.xyz);
    if (blow > 0.001) {
        vec3 to = pc.at.xyz / blow, where_ = in_foot.xyz + pc.eye.xyz;
        float t = pc.eye.w, own = 6.2832 * fract(c * 3.7 + s * 5.3 + tall);
        float gust = 0.5 + 0.5 * sin(dot(where_, to) * 0.055 - t * 1.9 + 1.7 * sin(dot(where_, cross(up, to)) * 0.031));
        float high = max(p.y, 0.0), out_ = length(p.xz);
#ifdef PLANT
        float lean = min(blow * (0.15 + 0.85 * blow * gust) + (0.05 + 0.10 * blow) * sin(t * 2.5 + own), 1.1) * min(high, 1.3);
        q += to * (sin(lean) * high * tall) - up * ((1.0 - cos(lean)) * high * tall);
#else
        float along = high * high * (blow * (0.004 + blow * (0.012 + 0.042 * gust)) + (0.003 + 0.012 * blow * gust) * sin(t * 1.5 + own));
        along += out_ * (0.09 * blow * blow * gust + (0.006 + 0.035 * blow * gust) * sin(t * 2.7 + own + 8.0 * p.x + 6.0 * p.y));
        q += to * (tall * along) + up * (tall * out_ * (0.004 + 0.028 * blow * gust) * sin(t * 3.4 + own + 7.0 * p.x - 9.0 * p.z));
#endif
    }
    v_normal = a * in_normal.x + b * in_normal.z + up * in_normal.y;
    if (bent > 0.0) {
        // (a crown that lies is flatter than one that stands)
        float x = dot(q, aside), y = dot(q, up), nx = dot(v_normal, aside), ny = dot(v_normal, up), bc = cos(bent), bs = sin(bent);
        x *= 1.0 - 0.55 * bs;
        q += aside * (x * bc + y * bs - dot(q, aside)) + up * (y * bc - x * bs - y);
        v_normal += aside * (nx * bc + ny * bs - nx) + up * (ny * bc - nx * bs - ny);
    }
    v_rel = in_foot.xyz + q;
    v_color.rgb = tint * shade * 1.275;
    vec4 g = pc.vp * vec4(v_rel, 1.0);
    gl_Position = vec4(g.x, -g.y, g.z, g.w);
}
