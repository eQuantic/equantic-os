# Proposal

Closes #81, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

eQuantic Glass is named for its material, and the shell has not had it: the top bar, the dock, its
label and the snap assist's card are drawn in the design's solid fallback, `#232838`, "until the
glass comes". The design system defines the material (Foundations, "Glass materials · thickness
scale", and board 07's effects): what is behind a control is blurred and saturated, a translucent
fill goes over it, and a 1 px rim gives it thickness. This slice brings that core of it.

## What Changes

- **Blur and saturation behind the shell's surfaces.** Before each frame, the compositor draws what
  is behind each surface into a texture of its own, blurs it (a Gaussian, at an eighth of its size
  after three halvings) and draws it back under the surface, saturated and cut to its rounded shape:
  - **Thin**, the dock and its label: blur 20, saturation 160 %, white at 8 %, rim 28 %;
  - **Regular**, the top bar: blur 28, saturation 180 %, white at 12 %, rim 32 % on top and ink 18 %
    below;
  - **the snap assist's card**, as board 10 draws it: Regular's blur and rim under the card's own
    colour at 85 %.
- **Fresh, and only when needed.** Each backdrop has its own damage tracker: it is blurred again, and
  the surface's glass redrawn, only when something behind it changed.
- **The solid fallback stays.** Where the glass's shaders do not compile, the surfaces are drawn
  solid, `#232838`, with the same edge and rim, and `EQUANTICOS_COMPOSITOR_READY` ends with
  `glass=blur` or `glass=solid`.

Parts reached:

- eqos-chrome (`desktop/chrome`): the materials, the fill and the rim, and their colour model
  (`glass.rs`); the top bar, the dock, its label and the card painted on them;
- the compositor (`desktop/compositor`): the backdrops, their blur and the glass element (`glass.rs`,
  `shaders/blur.frag`, `shaders/glass.frag`);
- the desktop image's test and its reference pictures.

Adaptive tint (board 07: ink and tint follow the luminance under the bar), the light that follows the
pointer, edge refraction, the Reduce transparency setting itself, and glass under menus and popovers
(Thick) come with later slices.

## Capabilities

- `glass` (new): the shell's surfaces on glass, and the solid fallback.
- `top-bar` (modified): the bar is Regular glass.
- `dock` (modified): the dock is Thin glass.
