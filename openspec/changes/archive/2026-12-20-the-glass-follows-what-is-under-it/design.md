# Design

## Prior art

Read on 2026-12-20, from Apple's Human Interface Guidelines first, then `docs/PRIOR-ART.md`'s
compositor and shell area.

- **Apple.** The HIG's [Color](https://developer.apple.com/design/human-interface-guidelines/color)
  page, on Liquid Glass: "For smaller elements like toolbars and tab bars, the system can adapt Liquid
  Glass between a light and dark appearance in response to the underlying content. By default,
  symbols and text on these elements follow a monochromatic color scheme, becoming darker when the
  underlying content is light, and lighter when it's dark." Larger elements such as sidebars are
  more opaque instead. [Materials](https://developer.apple.com/design/human-interface-guidelines/materials)
  says the regular variant "blurs and adjusts the luminosity of background content to maintain
  legibility", and visionOS's glass "automatically adapts to the luminance of the objects and colors
  behind it". Apple gives no thresholds, rates or opacities.
- **Fedora** ships GNOME as GNOME makes it: its top bar is opaque and does not follow what is behind
  it, so there is nothing to adapt. **KWin**'s background contrast, now part of its blur, applies a
  fixed contrast, intensity and saturation to what is behind a panel; the panel's text follows the
  colour scheme, not the backdrop.
- **Windows**' Acrylic keeps its text legible with a luminosity layer under its tint, at a fixed
  opacity; the taskbar's ink follows the system's light or dark theme, not what is behind it.
- **The design canvas** (board 07, "Adaptive tint") is the most precise: the compositor samples what
  sits under each bar four times a second, the ink flips with a 0.1 hysteresis so that it never
  flickers, and the glass adds just enough tint to keep 4.5 : 1. Its examples: a light wallpaper
  (luminance 0.78) gives dark ink on white at 45 %; a dark one (0.06) light ink on white at 10 %. The
  Foundations board's principle P4: contrast is measured on the worst background.

**What eQuanticOS does, and why:**

- **The ink follows the backdrop, as Apple's small glass elements do,** for the bars only: the top
  bar, the dock and its label. The snap assist's card is larger and nearly opaque (its own colour at
  85 %), as Apple keeps larger elements: its light ink keeps 8.7 : 1 even over white.
- **Read from the blur the glass already has.** The backdrop is blurred and reduced to an eighth for
  the glass, so the reading is a few dozen pixels read back from the GPU, saturated on the CPU as the
  glass shows them. It happens only after the backdrop changed, and at most four times a second, as
  the board says; a timer makes the last reading of a burst happen even when nothing else moves.
- **The crossover, not a fixed grey.** The ink turns dark where dark ink contrasts with the
  backdrop at least as well as light ink does: at a relative luminance of 0.178 for `#EEF1F8` and
  `#0E1324`, by WCAG's contrast. The board's hysteresis of 0.1 sits around it.
- **Just enough tint, on the worst pixel.** Under dark ink, white rises from the board's light bar
  (45 % on the top bar, 40 % on the dock) until the darkest pixel keeps 4.5 : 1; under light ink, the
  material's own white stays unless the lightest pixel would fall under 4.5 : 1, and the glass then
  darkens with ink-950 instead. In steps of 1 %, at most 90 %, so that the glass stays glass.
- **Under dark ink, board 07's light bar**: its edge white at 70 % and its shade ink at 6 %.
- **The symbol in colour under dark ink.** Apple's symbols go monochrome; the eQuantic symbol is
  the brand's mark, which the canvas keeps in two versions, white and lime for dark backgrounds and
  blue and green for light ones. A third, monochrome dark version would be a mark the brand does not
  have.

## Two defects found on the way

- **The glass lost framed windows.** A framed window's content is cut to its rounded corners by a
  shader that reads where a pixel is in the frame. The glass draws what is behind a surface again
  offscreen, moved by its region's origin, and there the cut fell elsewhere: a window under the dock
  was missing from the dock's glass, and the one behind the snap assist's card was cut in the wrong
  place. The cut now moves with where the surface is drawn (`dst` against its place on the screen).
- **A resize forgot its anchor.** Pressing a snapped window's side sends a configure that takes its
  tiled states away. When the client acked that configure only after the release, the compositor
  took the resize for finished and let go of the sides it keeps in place, and the shared edge's
  window stayed where its old side was. It now lets go only once the client has acked every
  configure sent (`pending_configures` empty).
