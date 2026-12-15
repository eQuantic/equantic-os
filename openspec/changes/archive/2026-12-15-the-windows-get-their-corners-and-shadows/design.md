# Design

## Prior art

Read on 2026-12-15, from `docs/PRIOR-ART.md`'s compositor and shell area, in each project's source.

- **Upstream (Smithay)** draws neither shadows nor rounded corners: its example compositor, anvil,
  frames a window with three flat solid buffers (`anvil/src/shell/ssd.rs`). It offers what a
  compositor needs to draw them itself: `PixelShaderElement` and `compile_custom_pixel_shader`
  (`src/backend/renderer/gles/element.rs`, `gles/mod.rs`), an element drawn only by a fragment
  shader, kept from frame to frame so that only what changed is drawn again; and
  `compile_custom_texture_shader` with `GlesFrame::override_default_tex_program`, a texture shader
  put in place of the default one for the draws that follow. We use all three.
- **Fedora** ships GNOME as GNOME makes it, and in GNOME the client draws both. libadwaita gives a
  client-decorated window its 15 px radius and its box-shadow in CSS
  (`src/stylesheet/widgets/_window.scss`), and keeps a transparent shadow on an inactive window so
  that it does not jump. **Mutter** never cuts a window to rounded corners
  (`src/compositor/meta-shaped-texture.c` clips to rectangles), and its own shadows
  (`src/x11/meta-shadow-factory.c`, `make_shadow`) are for X11 windows only: the shape filled into
  an 8-bit mask, blurred by three box blurs that approximate a Gaussian, stretched as a nine-slice
  texture and cached by shape, focused windows deeper than unfocused ones. `meta-window-actor-x11.c`
  (`has_shadow`) gives none to a maximised, tiled or fullscreen window.
- **KDE**: Breeze makes the shadow of a server-side decoration once, on the CPU, as an image
  (`libbreezecommon/breezeboxshadowrenderer.cpp`: three box blurs on one quadrant, mirrored; two
  layers in `kdecoration/breezedecoration.cpp`), and KWin draws it as a nine-patch texture shared
  between windows (`src/scene/shadowitem.cpp`). An inactive window gets the same shadow at half its
  opacity. Since Plasma 6.5 (KWin merge request 6952, "Allow server side decoration to round surface
  corners") KWin cuts a window's surface to the decoration's radius in its main shader
  (`src/opengl/base.frag`, a rounded box's signed distance), and Breeze asks for the bottom corners
  only, below its titlebar.
- **COSMIC** (cosmic-comp, on Smithay as we are) draws each window's shadow with a
  `PixelShaderElement` kept per window and rebuilt only when its parameters change
  (`src/backend/render/shadow.rs`), the inactive one weaker, and cuts a window's surfaces with a
  texture shader put in place of the default one, removing the corner squares from their opaque
  regions and keeping them off direct scanout (`src/wayland/clipped_surface.rs`).
- **niri** does the same two things (`src/layout/shadow.rs`, `src/render_helpers/clipped_surface.rs`),
  maps each fragment back to the window's geometry through the buffer's transform, the viewport
  crop and the y-inversion (and notes a hack it does not understand in that mapping), and draws a
  window's popups on top, uncut.
- **Sway** draws neither. **SwayFX**, its fork (MIT), adds both through scenefx: a shadow node larger
  than the window with the window clipped out of it, and corner shaders that work in the
  framebuffer's own coordinates (`gl_FragCoord`), with the corners removed from the opaque region.
- **Debian** and **Ubuntu** ship GNOME's and KDE's as they are.
- **The shadow's shape.** Evan Wallace's "Fast Rounded Rectangle Shadows" (CC0) is what the shaders
  of COSMIC, niri and SwayFX compute: a Gaussian blurs a rectangle into a product of error
  functions, and a rounded one is sampled at four rows across three standard deviations. Mutter and
  Breeze blur on the CPU with box blurs, once per shape.
- **macOS**, the quality bar, rounds every window, keeps the shadow outside it, and makes the
  active window's shadow deeper and wider than the others'.

**What eQuanticOS does, and why:**

- **The compositor draws both, on the GPU, through Smithay's own shader elements**, as COSMIC and
  niri do. Our frames are server-side, so the corners are ours to draw, and a shader follows a
  window's size and its focus with nothing to rebuild or cache: Mutter's and Breeze's CPU blurs are
  the cost of having no shader pipeline, and their nine-slice stretches one blur across sizes it was
  not made for.
- **The cut works in the frame's own pixels (`gl_FragCoord`), as SwayFX's does**, not by mapping
  texture coordinates back to the window as niri's does. One rectangle in screen pixels cuts every
  surface of the window, a subsurface's too, whatever its buffer's transform, crop or y-inversion,
  with no mapping to get wrong. What it needs is that the frame is drawn untransformed, which our one
  output is; where it is not, the surface is drawn uncut rather than cut in the wrong place.
- **The shadow is exact along the edges.** The shader takes the square-cornered rectangle's blur in
  closed form and subtracts what the corners cut away, sampled at a four-point Gauss-Legendre rule by
  the angle around each corner. Wallace's method samples the whole height at four rows, which leaves
  a small error everywhere, the edges included; ours has none along the edges, and under a
  ten-thousandth near a corner.
- **The same model runs on the CPU, in eqos-chrome**, where it is unit-tested against the
  mathematics (the error function's table, a sharp rectangle's exact blur, a slow sum of rows), and
  the desktop test reads the shader's pixels at the model's values: the shadow is held to numbers,
  not only to a reference picture.
- **The design's own tokens, not a theme's**: e1 and e2 are the canvas's CSS box-shadows, read as
  CSS reads them (a Gaussian of half the blur), and seen only outside the shape, as a box-shadow is,
  so the translucent bar shows the desktop through it.
- **Square and shadowless when maximised**, as Mutter and the Maximise board both say: the window
  meets the screen.

## The shape

A framed window's shape is the rectangle of its bar, its content and its 1 px edge, with 12 px
corners: the compact bar's radius (the Titlebar board's "Compact 32"; the 52 px unified bar, which
has 18, is not drawn yet). The bar already drew its top corners. Below it:

- **the edge** is a ring between the shape and the shape inset by the edge's width, drawn by a
  pixel shader over the window's height below the bar, so it follows the bottom corners;
- **the content** is cut to the inset shape, radius 11, concentric with the outside (the canvas's
  rule: inner radius plus inset equals outer radius). The cut rectangle starts the radius above
  the content, under the bar, so only its bottom corners cut;
- **the shadow** is drawn behind the window, over the shape moved down by the offset and widened by
  three standard deviations, and multiplied by how much of each pixel lies outside the shape.

The pixel shader elements are kept with the frame, so that the damage tracker sees the same
element from frame to frame and draws one again only where it moved or its uniforms changed. A cut
surface reports no opaque region in its corners, or the renderer would draw those pixels unblended
and the damage tracker would skip what lies under them; and it offers no buffer for direct
scanout, which would skip the cut.

## The hit test

The pointer reaches a framed window only on its shape. Popups come first (they stand above the
window's bar and reach outside it), then the shape: outside it, in a corner, the window is passed
over for the one below. A maximised window's shape is its rectangle.

## Risks

- **A GPU without high fragment precision** draws the shape in half floats, which lose the
  fractions of a pixel past 1024: the corners there would be a little ragged. The reference
  hardware's GPUs and llvmpipe have it.
- **A transformed output** (rotated, flipped) would draw windows uncut. There is one output, drawn
  untransformed, until displays can be configured.
