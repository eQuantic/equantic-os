# Design

## Prior art

Read on 2026-12-20, from Apple's Human Interface Guidelines first, then `docs/PRIOR-ART.md`'s
compositor and shell area, through each project's source. GNOME's and KDE's files were read through
GitLab's API.

- **Apple.** The HIG's [Materials](https://developer.apple.com/design/human-interface-guidelines/materials)
  page has two families. Liquid Glass is the functional layer, for controls and navigation (tab bars,
  sidebars, toolbars), and never the content layer. The standard materials (ultra-thin, thin, regular,
  thick) sit under content, a thicker one more opaque for contrast, a thinner one keeping more of the
  context. Glass "has no inherent color": it takes it from what is behind. Text on a material uses
  vibrant label colours. Under Reduce Transparency, backgrounds are to be opaque (SwiftUI's
  `accessibilityReduceTransparency`, AppKit's `accessibilityDisplayShouldReduceTransparency`). Apple
  gives no blur radius, saturation or tint for any material.
- **Upstream (Smithay 0.7).** It has no backdrop. An element is drawn back to front over what the
  damage tracker repainted, and nothing tells it what is behind it, nor that what is behind changed.
  Smithay's git master, after 0.7.1, adds `Element::is_framebuffer_effect` and
  `RenderElement::capture_framebuffer`: the tracker then repaints the whole area behind such an
  element when anything under it changes, and lets it copy the framebuffer just before it draws.
- **Fedora** ships GNOME as GNOME makes it. GNOME Shell's top bar is opaque
  (`$panel_bg_color`), translucent only on the overview, lock and login screens.
  `ShellBlurEffect` ([`shell-blur-effect.c`](https://gitlab.gnome.org/GNOME/gnome-shell/-/blob/main/src/shell-blur-effect.c))
  blurs the lock screen's background with Mutter's `ClutterBlur`: a Gaussian in two passes, its
  texture halved while the deviation is over 6, read clamped to the edge. Its background mode copies
  the stage's framebuffer on every paint. Fedora and Debian both package the Blur my Shell extension,
  which blurs the panel with dual Kawase over a still picture of the wallpaper by default, not over
  live windows.
- **KWin** ([`blur.cpp`](https://invent.kde.org/plasma/kwin/-/blob/master/src/plugins/blur/blur.cpp)):
  - **The blur.** Dual Kawase, halving and then doubling back, at a strength from a table. Plasma's
    default is the strongest: four halvings, offset 8, reaching 150 px.
  - **The backdrop.** Each frame, the parts of the framebuffer that changed are copied into a texture
    kept the size of the blurred shape, read clamped to the edge.
  - **What changes.** When anything repainted under a blurred item overlaps it, the whole item is
    repainted, and the region around it, grown by the blur's reach, is drawn as if translucent, so
    that windows above do not hide what the blur reads.
  - **The finish.** Saturation 150 % (contrast became part of blur in 2025), noise of 5/255, and
    rounded corners by a signed distance.
- **Hyprland** ([`src/render`](https://github.com/hyprwm/Hyprland/tree/main/src/render)): dual Kawase
  (size 8, one pass by default), with vibrancy, contrast, brightness and noise. By default it blurs a
  cached picture of what is drawn before the windows, and a live copy of the framebuffer otherwise.
  It grows the damage by the blur's reach, 2 x size x (2^passes - 1).
- **SwayFX** (scenefx): dual Kawase, off by default (radius 5, 3 passes), on a live copy with its
  reads clamped, or a cached one of the bottom layers.
- **COSMIC** ([`blur_effect.rs`](https://github.com/pop-os/cosmic-comp/blob/master/src/backend/render/wayland/blur_effect.rs))
  pins Smithay from git (`rev = "f978275"`) to blur through `capture_framebuffer`, with KWin's table
  of offsets and reaches (up to 150 px) and noise of 0.03.
  **niri** ([Window effects](https://github.com/niri-wm/niri/blob/main/docs/wiki/Window-Effects.md))
  blurs only the wallpaper by default ("xray"): blurring everything below a window is marked
  experimental, recomputed whenever what is under it changes.
- **Windows**' Acrylic blurs, tints, adds a luminosity layer and noise. Mica reads the wallpaper once.
  Both turn to a solid colour when transparency is off, in Battery Saver and on low-end hardware.

**What eQuanticOS does, and why:**

- **Glass on the controls, as Apple puts it.** The top bar, the dock, its label and the snap assist's
  card are the shell's controls and navigation, Liquid Glass's layer. Windows' content stays solid,
  as the design's first principle says ("Content is solid. Controls float on glass.").
- **What is really behind, live.** Apple's glass takes its colour from what is behind it, and
  content scrolls and peeks through it. A still picture of the wallpaper (Blur my Shell's default,
  niri's xray, Mica) would be cheaper, but eQuanticOS has no wallpaper yet, and the bar and the dock
  would show nothing of the windows under them.
- **Drawn again offscreen, not copied from the frame.** On Smithay 0.7 a copy of the framebuffer
  would read pixels the damage tracker did not repaint, the glass's own output among them, and the
  tint would build up frame after frame. KWin and Smithay's master both repaint everything behind the
  glass first, which 0.7 cannot be told to do. So each surface's backdrop is drawn by a damage
  tracker of its own into a texture of its region, which says when anything there changed. Moving
  to Smithay's git master for `capture_framebuffer`, as COSMIC did, is left for when 0.8 is
  released.
- **A Gaussian, not dual Kawase.** The design gives each material a CSS `blur()`, which is a
  Gaussian's deviation. GNOME's `ClutterBlur` shows the cheap way to the same curve: halve, then blur
  at the reduced size. eQuanticOS halves three times (each halving a 2x2 average), blurs at an eighth
  of the size in two passes of 33 taps, and gives the Gaussian only the variance the halvings and the
  drawing back at full size do not already add, so the whole is the material's deviation.
- **Saturation as CSS does it,** the Filter Effects specification's matrix, on the colour as it is
  stored, as `backdrop-filter: saturate()` is in the canvas.
- **The design's materials, Thin and Regular.** Apple gives no numbers, so the design system's own
  are taken: Thin (blur 20, saturation 160 %, white at 8 %, rim 28 %) for the dock and its label,
  Regular (blur 28, saturation 180 %, white at 12 %, rim 32 % and ink 18 % below) for the top bar.
  The snap assist's card keeps board 10's own drawing: the design's glass class (Regular's blur,
  saturation and rim) under the card's colour at 85 %.
- **No noise yet.** KWin, Hyprland, COSMIC and Acrylic add noise against banding. The blur here works
  on 8 bits a channel, and banding is a question for a real display; it is left until one shows it.
- **The solid fallback where the blur cannot run**, as Windows falls back and as the design's
  fallback is drawn: `#232838` with the same edge and rim. It is taken when the shaders do not
  compile. The Reduce transparency setting itself comes with Settings.

## Risks

- Each surface's backdrop is drawn twice when what is behind it changes: once into the frame and
  once offscreen. Its region is small (the top bar's, 88 px past it on every side, is 1456 x 208),
  and nothing is drawn again while nothing behind it changes.
- A Gaussian of 33 taps per pass at an eighth of the size costs more than dual Kawase's few. The
  passes run on textures of a few thousand pixels.
