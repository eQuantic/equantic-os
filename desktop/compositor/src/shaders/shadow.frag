// A window's shadow: its shape cast down and blurred by a Gaussian, seen only outside the window.
// It is the model in eqos-chrome's elevation module, computed the same way, and the boot test reads
// it at values that model gives: change one, change the other.

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

// The area drawn, in pixels, and where in it this pixel is, from 0 to 1.
uniform vec2 size;
varying vec2 v_coords;
uniform float alpha;

// The window's shape in the area (x, y, width, height), its corners' radius, how far down the
// shadow falls, the blur's standard deviation and the shadow's opacity where it is whole.
uniform vec4 window;
uniform float radius;
uniform float offset;
uniform float sigma;
uniform float opacity;

// The error function, to 1.5e-7 (Abramowitz and Stegun, 7.1.26): OpenGL ES 2 has none.
float error_function(float x) {
    float t = 1.0 / (1.0 + 0.3275911 * abs(x));
    float poly = t * (0.2548296 + t * (-0.2844967 + t * (1.4214138 + t * (-1.453152 + t * 1.0614054))));
    return sign(x) * (1.0 - poly * exp(-x * x));
}

// The normal distribution's cumulative function at z standard deviations.
float cdf(float z) {
    return 0.5 + 0.5 * error_function(z * 0.70710678);
}

// How much of a row from -half_width to half_width the blur carries onto x.
float row(float x, float half_width) {
    return cdf((x + half_width) / sigma) - cdf((x - half_width) / sigma);
}

float gaussian(float d) {
    return exp(-0.5 * (d / sigma) * (d / sigma)) / (sigma * 2.5066283);
}

// What one sampled row of the corners cuts away: the row at a Gauss-Legendre node, by the angle
// around the corner, above and below.
float corner_cut(vec2 p, vec2 half_size, float r, float across, float node, float weight) {
    float angle = 0.78539816 * (1.0 + node);
    float dy = half_size.y - r + r * sin(angle);
    float half_width = half_size.x - r + r * cos(angle);
    float height = r * cos(angle) * 0.78539816 * weight;
    return (across - row(p.x, half_width)) * (gaussian(p.y - dy) + gaussian(p.y + dy)) * height;
}

// The rounded rectangle at rect blurred, at p: the square-cornered rectangle exactly, less what
// the corners cut away, sampled at four rows in each band of corners.
float blurred(vec2 p, vec4 rect, float r) {
    vec2 half_size = rect.zw * 0.5;
    r = min(r, min(half_size.x, half_size.y));
    p = p - rect.xy - half_size;
    float across = row(p.x, half_size.x);
    float value = across * row(p.y, half_size.y);
    value -= corner_cut(p, half_size, r, across, -0.8611363, 0.3478548);
    value -= corner_cut(p, half_size, r, across, -0.3399810, 0.6521452);
    value -= corner_cut(p, half_size, r, across, 0.3399810, 0.6521452);
    value -= corner_cut(p, half_size, r, across, 0.8611363, 0.3478548);
    return max(value, 0.0);
}

void main() {
    vec2 p = v_coords * size;
    float outside = 1.0 - rounded_coverage(p, window, radius);
    vec4 fallen = vec4(window.x, window.y + offset, window.zw);
    float shadow = outside > 0.0 ? opacity * blurred(p, fallen, radius) * outside : 0.0;
    vec4 color = vec4(0.0, 0.0, 0.0, shadow * alpha);
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}
