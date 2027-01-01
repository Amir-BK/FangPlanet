#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// Grass and wheat (fields.rs): from binding 0 a patch of blades, of which a corner knows its blade's root, how far up it is and how far to the side; from binding 1
// a record for each patch. The blade itself is made here: a curve that keeps its length whichever way it is bent, by its own weight, by the gusts that run over the
// field, and away from the ship that stands or hangs over it. In pc.at stands the wind as in tree.vert, and in w the blades of the shape * 64 + the corners of each.
layout(location = 0) in vec3 in_pos;    // the root (x and z, metres), y: the blade's height, of the patch's
layout(location = 1) in vec4 in_normal; // x: 0 grass, 0.5 a leaf of wheat, 1 its stalk and ear; y: how much it bends; z: how wide it is
layout(location = 2) in vec4 in_color;  // which way it falls; how far to the side (0.5 the middle); how far up; its own number
layout(location = 3) in vec4 in_foot;   // from the eye, and the height
layout(location = 4) in vec4 in_form;   // the turn and the first stretch of a trail, the second (trail.rs; packed in woods.rs), how much wider the blades are, the share of them that stand
layout(location = 5) in vec4 in_leaf;   // colour; from which dots
layout(location = 6) in vec4 in_bark;   // how the ground rises along x and z; how flat the first stretch is; up to which dots
layout(location = 0) out vec3 v_rel;
layout(location = 1) out vec3 v_normal;
layout(location = 2) out vec4 v_color;
layout(location = 3) flat out vec2 v_dots;

void main() {
    v_dots = vec2(in_leaf.a, in_bark.a) * 255.0;
    float blades = floor(pc.at.w / 64.0), corners = pc.at.w - 64.0 * blades;
    float id = floor((float(gl_VertexIndex) + 0.5) / corners), kept = in_form.w * blades;
    float there = clamp((kept - id) / max(0.25 * kept, 0.5), 0.0, 1.0);
    if (there <= 0.0) {
        gl_Position = vec4(0.0, 0.0, -1.0, 1.0);
        v_rel = v_normal = vec3(0.0);
        v_color = vec4(0.0);
        return;
    }
    bool wheat = in_normal.x > 0.25, stalk = in_normal.x > 0.75;
    float t = in_color.b * 1.3, side = (in_color.g * 255.0 - 128.0) / 63.0, own = in_color.a;
    vec3 up = normalize(in_foot.xyz + pc.eye.xyz);
    vec3 e = normalize(cross(abs(up.y) > 0.999 ? vec3(1.0, 0.0, 0.0) : vec3(0.0, 1.0, 0.0), up)), n = cross(up, e);
    float turned = mod(in_form.x, 256.0) * (6.2831853 / 256.0);
    vec3 a = e * cos(turned) + n * sin(turned), b = n * cos(turned) - e * sin(turned);
    vec2 rise = (in_bark.xy * 255.0 - 128.0) / 127.0 * 1.6;
    vec3 root = in_foot.xyz + a * in_pos.x + b * in_pos.z + up * (dot(rise, in_pos.xz) - 0.03);
    float high = in_foot.w * in_pos.y * there;

    // what bends it: the direction is where to, the length how far, radians at the tip
    float way = in_color.r * 6.2831853;
    vec3 fall = a * cos(way) + b * sin(way);
    vec3 bend = fall * (stalk ? in_normal.y * (0.14 + 0.95 * t * t * t * t * t) : in_normal.y * 1.5 * t);
    float blow = length(pc.at.xyz), time = pc.eye.w, lit = 0.0;
    if (blow > 0.001) {
        vec3 to = pc.at.xyz / blow, across = cross(up, to), at = root + pc.eye.xyz;
        float x = dot(at, to), y = dot(at, across);
        // gusts of two sizes that run with the wind, their fronts uneven
        float g = 0.5 + 0.5 * sin(x * 0.17 - time * 2.1 + 1.9 * sin(y * 0.061 + 0.7 * sin(x * 0.023)));
        g = 0.65 * g * g + 0.35 * (0.5 + 0.5 * sin(x * 0.47 - time * 3.4 + 1.6 * sin(y * 0.21 + time * 0.3)));
        float shiver = sin(time * (4.0 + 3.0 * own) + own * 40.0) * (0.03 + 0.10 * blow);
        float lean = min(blow * (0.30 + (0.9 + 0.5 * blow) * g) + shiver, 1.35);
        bend += (to * lean + across * (0.5 * shiver)) * (stalk ? 0.20 + 0.25 * t : 0.6 + 0.4 * t);
        lit = (g - 0.4) * min(blow * 1.6, 1.0);
    }
    if (ship_size() > 0.0) {
        // under the ship it lies flat; where the ship hangs low over it the air it throws down parts the field
        vec3 o = root - pc.ship.xyz;
        float over = -dot(o, up);
        o += up * over;
        float far = length(o);
        float under = (1.0 - smoothstep(8.0, 11.0, far)) * smoothstep(7.0, 3.0, over);
        float gone = (1.0 - smoothstep(6.0, 26.0, far)) * smoothstep(24.0, 5.0, over) * smoothstep(2.3, 3.5, over);
        high *= 1.0 - 0.80 * under;
        bend += o / max(far, 0.5) * (1.1 * max(under, gone * (0.8 + 0.2 * sin(time * 13.0 - far * 1.3 + own * 3.0))));
    }
    // where somebody went it lies down along the way, and a little to either side
    float trod = 0.0;
    for (int k = 0; k < 2; k++) {
        float flat_here = k == 0 ? in_bark.z : floor(in_form.y / 65536.0) / 255.0;
        if (flat_here <= 0.0) continue;
        float packed_way = k == 0 ? floor(in_form.x / 256.0) : in_form.y;
        float angle = mod(packed_way, 256.0) * (6.2831853 / 256.0);
        float beside = (mod(floor(packed_way / 256.0), 256.0) - 128.0) / 100.0;
        vec3 along = e * cos(angle) + n * sin(angle), side_ = n * cos(angle) - e * sin(angle);
        float off = dot(root - in_foot.xyz, side_) - beside;
        float press = flat_here * (1.0 - smoothstep(0.16, 0.52, abs(off) + 0.12 * (own - 0.5)));
        bend = mix(bend, along * (1.35 + 0.3 * own) + side_ * (1.1 * clamp(off * 3.0, -1.0, 1.0)), press);
        trod = max(trod, press);
    }
    high *= 1.0 - 0.35 * trod;
    float turn = length(bend);
    vec3 to = turn > 0.001 ? bend / turn : fall;
    turn = min(turn, 1.9);
    // half the bend at its middle: the chord of an even curve
    float half_ = turn * (stalk ? 0.60 : 0.55);
    vec3 spine = to * sin(half_) + up * cos(half_);
    vec3 rel = root + spine * (high * t);
    vec3 grows = to * sin(turn) + up * cos(turn);

    // how wide: a blade seen from its edge turns a little towards the eye, an ear is round
    vec3 look = normalize(rel);
    vec3 flat_ = cross(up, fall), faced = normalize(cross(grows, look) + flat_ * 0.001);
    if (dot(faced, flat_) < 0.0) faced = -faced;
    vec3 wide = stalk ? faced : normalize(mix(flat_, faced, 0.35 + 0.35 * abs(dot(look, flat_))));
    float dist = length(rel);
    float w = max((wheat ? 0.0088 : 0.0115) * in_normal.z * in_form.z, dist * 0.00035);
    rel += wide * (side * w);

    vec3 face = cross(wide, grows);
    if (dot(face, up) < 0.0) face = -face;
    v_normal = normalize(face + wide * (clamp(side, -1.0, 1.0) * 0.7) + up * (wheat ? 0.6 : 0.25));

    // dark between the stalks, light at the tips; and no two alike
    vec3 tint = in_leaf.rgb;
    float shade;
    if (stalk) {
        // (the grains of the ear: a light and a dark one by turns, a corner each)
        shade = mix(0.30, 0.74, smoothstep(0.10, 0.84, t)) + 0.34 * smoothstep(0.845, 0.865, t) + (abs(side) > 0.8 ? 0.10 : -0.08) * step(0.86, t) * step(t, 0.98) + 0.16 * smoothstep(0.98, 1.08, t);
        tint *= mix(vec3(0.90, 0.96, 0.80), vec3(1.05, 1.0, 0.92), smoothstep(0.6, 0.9, t));
    } else {
        shade = mix(0.40, 1.16, pow(min(t, 1.0) * in_pos.y, 0.75));
        if (wheat) tint *= vec3(0.80, 0.92, 0.72);
        else tint *= mix(vec3(0.94, 0.98, 1.0), vec3(1.14, 1.06, 0.82), min(t, 1.0) * (own > 0.86 ? 1.6 : 0.6));
    }
    // (from further off the few that are left stand for all of them, whose feet nobody sees)
    shade = mix(shade, wheat ? 0.98 : 0.92, 0.75 * smoothstep(1.5, 9.0, in_form.z));
    shade *= (0.88 + 0.24 * own) * (1.0 + 0.16 * lit * t) * (1.0 - 0.30 * trod);
    v_color = vec4(tint * shade, 0.5);
    v_rel = rel;
    vec4 c = pc.vp * vec4(rel, 1.0);
    gl_Position = vec4(c.x, -c.y, c.z, c.w);
}
