#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// A corner of a river's water (rivers.rs `wet`).
layout(location = 0) in vec3 in_pos;
layout(location = 1) in vec2 in_normal;
layout(location = 2) in vec4 in_color;
layout(location = 0) out vec3 v_rel; // from the eye
layout(location = 1) out vec2 v_uv;  // along and across, metres
layout(location = 2) out vec4 v_how; // half the width, how white, how fast, how much of it is there
layout(location = 3) flat out float v_kind; // 0 water, 1 a curtain, 2 spray

void main() {
    v_rel = in_pos + pc.at.xyz;
    v_uv = in_normal * vec2(1024.0, 32.0);
    float last = in_color.w * 255.0;
    v_kind = last > 250.0 ? 2.0 : last > 100.5 ? 1.0 : 0.0;
    v_how = vec4(in_color.x * 16.0, in_color.y, in_color.z * 10.0, clamp((last - 101.0 * v_kind) / 100.0, 0.0, 1.0));
    if (v_kind > 1.5) {
        // a picture of spray: it rises, grows and is gone, and begins again
        float age = fract(pc.eye.w * 0.22 + in_color.y * 7.0);
        vec3 up = normalize(v_rel + pc.eye.xyz);
        vec2 q = vec2(sign(in_normal.x), sign(in_normal.y));
        vec3 x = normalize(vec3(pc.vp[0][0], pc.vp[1][0], pc.vp[2][0])), y = normalize(vec3(pc.vp[0][1], pc.vp[1][1], pc.vp[2][1]));
        float size = v_how.x * (0.55 + 0.9 * age);
        v_rel += up * (size * 0.9 * age) + (x * q.x + y * q.y) * size;
        v_uv = q;
        v_how = vec4(size, in_color.y, age, 1.0);
    }
    // the corners of the coarse squares do not know the bed well: there the water is drawn as if it were a little nearer
    float apart = 9424.8 / 32.0 / exp2(floor(pc.at.w / 65536.0));
    float far = length(v_rel);
    vec3 at = v_rel * (1.0 - min(apart < 3.0 ? 0.02 : apart * (apart < 10.0 ? 0.22 : 0.7), 0.2 * far) / far);
    vec4 c = pc.vp * vec4(at, 1.0);
    gl_Position = vec4(c.x, -c.y, c.z, c.w);
}
