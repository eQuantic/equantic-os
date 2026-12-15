// What every shader of a window's shape starts with: the precision, and how much of a pixel a
// rounded rectangle covers. Pixels are measured at their centres, as eqos-chrome's pictures are.

#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

// The signed distance from p to a rectangle (x, y, width, height) with corners of radius r, no
// more than half its width or height: negative inside.
float rounded_distance(vec2 p, vec4 rect, float r) {
    vec2 half_size = rect.zw * 0.5;
    r = min(r, min(half_size.x, half_size.y));
    vec2 q = abs(p - rect.xy - half_size) - half_size + r;
    return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

// How much of the pixel centred on p the rounded rectangle covers, from 0 to 1.
float rounded_coverage(vec2 p, vec4 rect, float r) {
    return clamp(0.5 - rounded_distance(p, rect, r), 0.0, 1.0);
}
