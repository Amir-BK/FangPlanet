#version 450
// Drops and flakes (skies.rs).
layout(location = 0) in vec3 v_rel;
layout(location = 1) in vec3 v_normal;
layout(location = 2) in vec4 v_color;
layout(location = 0) out vec4 out_color;

void main() {
    out_color = vec4(v_color.rgb * v_color.a, v_color.a);
}
