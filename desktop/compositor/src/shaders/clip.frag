// A client's surfaces drawn as the default texture shader draws them, then cut to the window's
// rounded shape. The shape is given in the frame's own pixels, and gl_FragCoord is where this pixel
// is in the frame: Smithay flips its projection so that the frame's first row is the screen's top
// one, and the compositor draws its one output untransformed.
//
// The texture shader's variants (EXTERNAL, NO_ALPHA, DEBUG_FLAGS) are Smithay's, defined where
// the line below is.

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

// The rounded rectangle the content is cut to, in the frame's pixels (x, y, width, height), and
// its corners' radius.
uniform vec4 clip;
uniform float radius;

void main() {
    vec4 color = texture2D(tex, v_coords);
#if defined(NO_ALPHA)
    color = vec4(color.rgb, 1.0) * alpha;
#else
    color = color * alpha;
#endif
    color = color * rounded_coverage(gl_FragCoord.xy, clip, radius);
#if defined(DEBUG_FLAGS)
    if (tint == 1.0)
        color = vec4(0.0, 0.2, 0.0, 0.2) + color * 0.8;
#endif
    gl_FragColor = color;
}
