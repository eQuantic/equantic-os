// One pass of the glass's Gaussian blur, along `direction`, over the backdrop reduced to an eighth
// of its size: the weighted sum of the 33 pixels centred on this one, the weights e^(-x²/2σ²)
// normalised.
// Reads past the backdrop's edges take its outermost pixels, as CLAMP_TO_EDGE would: the textures
// are Smithay's offscreen ones, which keep GL's default wrap.
//
// The texture shader's variants (EXTERNAL, NO_ALPHA, DEBUG_FLAGS) are Smithay's, defined where the
// line below is.

#version 100

//_DEFINES_

#if defined(EXTERNAL)
#extension GL_OES_EGL_image_external : require
#endif

//_SHAPE_

#if defined(EXTERNAL)
uniform samplerExternalOES tex;
#else
uniform sampler2D tex;
#endif

uniform float alpha;
varying vec2 v_coords;

#if defined(DEBUG_FLAGS)
uniform float tint;
#endif

// One pixel along the pass, in texture coordinates; the deviation, in pixels; and the centres of the
// texture's first and last pixels (x0, y0, x1, y1), which reads are clamped to.
uniform vec2 direction;
uniform float sigma;
uniform vec4 bounds;

void main() {
    vec4 sum = vec4(0.0);
    float total = 0.0;
    for (int i = -16; i <= 16; i++) {
        float x = float(i);
        float weight = exp(-0.5 * x * x / (sigma * sigma));
        sum += texture2D(tex, clamp(v_coords + direction * x, bounds.xy, bounds.zw)) * weight;
        total += weight;
    }
    vec4 color = sum / total;
#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0);
#endif
    gl_FragColor = color * alpha;
}
