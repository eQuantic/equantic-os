// The edge along a framed window's sides and bottom, below its bar: a ring between the window's
// shape and the same shape inset by the edge's width, so that it follows the rounded corners.

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

// The area drawn, in pixels, and where in it this pixel is, from 0 to 1.
uniform vec2 size;
varying vec2 v_coords;
uniform float alpha;

// The window's shape in the area (x, y, width, height; it starts above the area, where the bar
// is), its corners' radius, the edge's width and its colour, premultiplied.
uniform vec4 window;
uniform float radius;
uniform float width;
uniform vec4 colour;

void main() {
    vec2 p = v_coords * size;
    vec4 inner = window + vec4(width, width, -2.0 * width, -2.0 * width);
    float ring = rounded_coverage(p, window, radius) - rounded_coverage(p, inner, max(radius - width, 0.0));
    vec4 color = colour * (max(ring, 0.0) * alpha);
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}
