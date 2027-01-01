#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
#include "waves.glsl"
// A corner of the sea or of a lake (sea.rs): the level of the still water, raised by the waves.
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec2 in_deep;
layout(location = 2) in vec4 in_told;
layout(location = 0) out vec3 v_rel;  // from the eye
layout(location = 1) out vec3 v_flat; // the same before the waves
layout(location = 2) out vec2 v_deep; // how deep it is there, and seconds to the shore
layout(location = 3) out vec4 v_told;
layout(location = 4) out float v_lift;

void main() {
    v_flat = in_pos + pc.at.xyz;
    v_told = in_told;
    vec3 p = v_flat + pc.eye.xyz, up = normalize(p);
    bool lake = in_told.x < 0.5;
    float open = lake ? in_told.x / 0.45 : (in_told.x - 0.55) / 0.45;
    float level = floor(pc.at.w / 65536.0), apart = 9424.8 / 32.0 / exp2(level) * (level > 6.5 ? 0.5 : 1.0);
    v_deep = in_deep * vec2(level > 5.5 ? 64.0 : 400.0, 256.0);
    float deep = v_deep.x, lift = 0.0;
    vec3 side = vec3(0.0);
    int many = apart < 20.0 && deep > 0.0 ? int(frame.v[WAVES].x) : 0;
    for (int i = 0; i < many; i++) {
        vec4 w = frame.v[FIRST + 2 * i], q = frame.v[FIRST + 1 + 2 * i];
        float keep = smoothstep(3.5, 7.0, 6.2832 / (q.z * apart));
        if (keep <= 0.0) continue;
        float a = w.w * keep * felt(q.z, deep, lake), t = dot(w.xyz, v_flat) + q.x;
        lift += a * cos(t);
        side -= (w.xyz - up * dot(w.xyz, up)) * (a * q.y * sin(t) / q.z);
    }
    if (!lake && apart < 9.0) lift += surf(p, deep, v_deep.y, open).lift * smoothstep(9.0, 4.0, apart);
    // what runs up the beach lies on it
    lift = lake ? max(lift, min(0.02 + 0.004 * apart - deep, 0.03)) : clamp(lift, 0.02 + 0.004 * apart - deep, max(lift, CLIMBS));
    v_lift = lift;
    v_rel = v_flat + up * lift + side * smoothstep(1.0, 6.0, deep);
    vec4 c = pc.vp * vec4(v_rel, 1.0);
    gl_Position = vec4(c.x, -c.y, c.z, c.w);
}
