#version 450
#extension GL_GOOGLE_include_directive : require
#include "air.glsl"
layout(location = 0) in vec3 v_rel;
layout(location = 1) in float v_dark;
layout(location = 0) out vec4 out_color;

void main() {
    dots();
    // in the ship's own shadow there is no other
    float dark = v_dark;
    vec3 o = v_rel - pc.ship.xyz;
    float along = dot(o, pc.sun.xyz);
    if (along < 12.0 && along > -160.0 && ship_size() > 0.0 && dot(o, o) - along * along < 196.0) dark *= past_ship(to_ship(v_rel - frame.v[SHIP + 1].xyz), to_ship(pc.sun.xyz), 0.0, 40);
#ifdef BARE
    // no air to fill them: shadows are dark
    out_color = vec4(0.0, 0.0, 0.0, 0.70 * smoothstep(0.0, 0.50, dark));
#else
    out_color = vec4(0.0, 0.0, 0.0, 0.44 * smoothstep(0.0, 0.55, dark));
#endif
}
