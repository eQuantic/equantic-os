# Proposal

Closes #104, a User Story under #6 (The shell: eQuantic Glass in the compositor), itself under #2
(The desktop).

## Why

A window could be snapped by dragging it to an edge, but nothing showed what layouts there are, the
top and bottom halves had no way in, arranging several windows meant dragging each one, and no key
moved a window. The design canvas's board 20 puts all of it where macOS puts it since Sequoia: a menu
that opens when the pointer rests on the window's maximise control, the green one, and keys that do
the same without it.

## What Changes

- **The window menu opens on a rest.**
  - Resting the pointer 400 ms on a framed window's maximise control opens it under the control. A
    quick click still maximises, and a pointer passing by never opens it.
  - It stays 300 ms after the pointer leaves it and the control.
  - Super Z opens it on the active window.
  - Escape, a press outside it, a choice, or its window dragged, resized, minimised or closed
    closes it.
- **What it offers**, in board 20's layout: 308 px of Thick glass, its own colour at 82 %, blurred 40
  and saturated 200 %, with its shadow. In order:
  - Return to previous size, first, once the window is snapped or maximised;
  - "Move & resize": the left, right, top and bottom halves;
  - "Fill & arrange": fill the screen, side by side, three and four. Each places the window and the
    windows right behind it in their stacking order, and a tile is dimmed until there are enough
    windows;
  - Move to display, dimmed, its reason in the foot;
  - Centre.

  A foot names the choice under the pointer, the windows it places and its keys.
- **See before you choose.** Over a choice, each window it places is outlined where it will land,
  4 px in: its own window in accent, the others dashed and named.
- **The keys**, on the active window, menu or not:
  - Super ← and Super →, and Super Alt ↑ and Super Alt ↓, for the halves;
  - Super ↑ fills the screen, Super ↓ returns to the previous size, Super Alt 2 to 4 arrange;
  - Super C centres, Super Z opens the menu.
- **The top and bottom halves** are new snap targets, which the menu and the keys offer and no edge
  does.
- **The compositor reports** `EQUANTICOS_WINDOW_MENU app_id=<id> shown`, `... hover=<choice>` and
  `EQUANTICOS_WINDOW_MENU closed`.

Parts reached:

- eqos-chrome (`desktop/chrome`):
  - the menu's layout and picture, its choices, labels, keys and hints, and the outlines (`menu.rs`);
  - the top and bottom halves (`snap.rs`);
  - the menu's shadow (`elevation.rs`);
  - a control's place on the bar, now public (`bar.rs`);
- the compositor (`desktop/compositor`): the rest and linger timers, the menu with its glass and
  shadow, its choices, the keys, and the report (`state.rs`, `input.rs`, `grabs.rs`);
- the desktop image's test and a new reference picture.

Full screen (the entire screen, or the left or right of it), Keep above other windows, moving
through the menu with the keyboard, the long press on touch, and the menu for windows that draw
their own frame (`xdg_toplevel.show_window_menu`) come with #105.

## Capabilities

- `window-menu` (new): the window menu on the maximise control, and its keys.
