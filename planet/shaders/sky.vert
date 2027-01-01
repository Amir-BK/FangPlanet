#version 450
#extension GL_GOOGLE_include_directive : require
#define VERT
#include "air.glsl"
// One triangle over the whole picture, behind everything. The ray of a corner is found from the view's matrix.
layout(location = 0) in vec3 in_pos;
layout(location = 0) out vec3 v_ray;

void main() {
    // for a direction v the matrix gives x, y and w: turn that round
    v_ray = inverse(mat3(pc.vp[0].xyw, pc.vp[1].xyw, pc.vp[2].xyw)) * vec3(in_pos.x, -in_pos.y, 1.0);
    gl_Position = vec4(in_pos.xy, in_pos.z, 1.0);
}
