// The glass under a shell surface: its blurred backdrop drawn back at full size, saturated as CSS's
// saturate() does (the Filter Effects colour matrix, on the colour as it is stored), and cut to the
// surface's rounded shape. The shape is given in the frame's own pixels, as clip.frag's is.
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

// 1 leaves the colour as it is; the surface's shape (x, y, width, height) and its corners' radius.
uniform float saturation;
uniform vec4 clip;
uniform float radius;

void main() {
    vec3 c = texture2D(tex, v_coords).rgb;
    float s = saturation;
    vec3 saturated = vec3(
        dot(c, vec3(0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s)),
        dot(c, vec3(0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s)),
        dot(c, vec3(0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s)));
    vec4 color = vec4(clamp(saturated, 0.0, 1.0), 1.0) * alpha;
    color = color * rounded_coverage(gl_FragCoord.xy, clip, radius);
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}
