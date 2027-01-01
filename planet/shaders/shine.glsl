// How a surface of waves finer than a dot mirrors the sky and the sun.
//
// Adapted from Swash (https://github.com/Zicore/swash), src/shaders/ocean.wgsl at commit 0a0121b, modified: written in GLSL, for waves that spread alike in all
// directions. Copyright (c) 2026 Zicore, MIT licence; the text is in THIRD-PARTY-NOTICES.md.
//
// Here y is up, `slope` the mean slope (x and z) and `spread` the variance of the slopes of what the dot does not show, along one axis.

float fresnel(float c) {
    c = clamp(c, 0.0, 1.0);
    float g = sqrt(0.7769 + c * c), a = (g - c) / (g + c), b = (c * (g + c) - 1.0) / (c * (g - c) + 1.0); // (n = 1.333)
    return 0.5 * a * a * (1.0 + b * b);
}

// The lower one looks along the water, the more of it are the sides that lean towards the eye. x: how much of them one sees for a square metre of sea, y: how far
// they lean towards the eye on average, z: how much that varies, w: how much the slopes vary all in all.
vec4 facing(vec3 view, vec2 slope, float spread) {
    float across = max(length(view.xz), 1.0e-4), sigma = sqrt(max(spread, 1.0e-8));
    float to = view.y - dot(view.xz, slope), raw = to / (across * sigma), t = clamp(raw, -2.0, 12.0);
    float density = 0.39894228 * exp(-0.5 * t * t);
    float below = 1.0 / (1.0 + exp(-t * (1.5976 + 0.070566 * t * t))); // (the normal distribution)
    float area = t * below + density, mean = below / area;
    float varies = sqrt(max((t * below + 2.0 * density) / area - mean * mean, 0.0));
    return vec4(max(across * sigma * area, to), sigma * (mean + max(t - raw, 0.0) * step(raw, -2.0)), sigma * varies, sigma);
}

// One direction that the water mirrors, and how much of what comes from there.
vec4 mirror_to(vec3 view, vec2 slope) {
    vec3 n = normalize(vec3(-slope.x, 1.0, -slope.y)), r = reflect(-view, n);
    float f = fresnel(dot(view, n));
    f *= mix(1.0, 0.62, smoothstep(0.0, 0.12, -r.y)); // (it meets the next wave)
    r.y = sqrt(r.y * r.y + 0.0009);
    return vec4(normalize(r), f);
}

// The sun's light that the waves send into the eye, for a light of strength 1 on what faces it.
float sparkle(vec3 view, vec3 sun, vec2 slope, float spread) {
    vec3 h = view + sun;
    if (h.y < 0.004 || sun.y < -0.02) return 0.0;
    vec2 off = -h.xz / h.y - slope;
    float v = spread + 5.4e-6 / (h.y * h.y) + 1.0e-5;
    float density = exp(-0.5 * dot(off, off) / v) / (6.2832 * v), l = length(h), up = h.y / l;
    float lit = clamp((sun.y - dot(sun.xz, slope)) / facing(normalize(vec3(sun.x, max(sun.y, 1.0e-3), sun.z)), slope, v).x, 0.0, 1.0);
    return smoothstep(-0.02, 0.01, sun.y) * fresnel(dot(view, h) / l) * density * lit / (4.0 * up * up * up * up * max(facing(view, slope, v).x, 0.01));
}
