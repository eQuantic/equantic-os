# window-menu Specification

## Purpose
The window menu on a framed window's maximise control, as the design canvas's board 20 draws it: the
places it offers the window and the windows behind it, the outlines that show them before a choice,
and the keys that do the same without it.

## Requirements

### Requirement: The window menu opens on a rest on the maximise control

When the pointer rests 400 ms on a framed window's maximise control, with no button held and no
window dragged or resized, the compositor SHALL open the window menu under that control, 26 px left
of it and 6 px under it, kept 8 px inside the screen. A press SHALL end the rest, so that a click
still maximises. The menu SHALL stay while the pointer is on it or on that control, and close 300 ms
after the pointer left both. Super Z SHALL open it on the window with the keyboard. Escape, a press
outside the menu, a choice, or its window dragged, resized, minimised or closed SHALL close it. The
compositor SHALL report `EQUANTICOS_WINDOW_MENU app_id=<id> shown` when a frame shows it, and
`EQUANTICOS_WINDOW_MENU closed` when a frame no longer does.

#### Scenario: Resting on the software window's control

- **WHEN** the test rests the pointer on the software window's maximise control, at (387, 164)
- **THEN** the compositor reports `EQUANTICOS_WINDOW_MENU app_id=eqos-probe-client shown`, and the
  menu at (354, 177) matches its committed reference picture

### Requirement: The window menu offers the window's places

The window menu SHALL be Thick glass 308 px wide, with corners of 16 and its shadow, and offer in
order: Return to previous size, first, when its window is snapped or maximised; "Move & resize", the
left, right, top and bottom halves; "Fill & arrange", fill the screen, side by side, three and four,
which place its window and then the windows right behind it in their stacking order, a tile dimmed
while there are fewer windows behind than it places; Move to display, dimmed, which does nothing;
and Centre, which puts the window in the middle of the work area at its size, or at the size it
returns to. A foot SHALL name the choice under the pointer, the windows it places, and its keys.
Choosing SHALL act on release over the same choice and give its window the keyboard.

#### Scenario: The left half from the menu, and back

- **WHEN** the test clicks the left half's tile, then rests on the snapped window's maximise control
  and clicks Return to previous size
- **THEN** the compositor reports the window snapped to `target=left geometry=0,60,640x640`, then
  unsnapped at `320,180,640x400`

### Requirement: A choice under the pointer outlines where windows will land

While a choice is under the pointer, the compositor SHALL outline, 4 px inside where it puts each
window, the menu's window in accent (`#1F6FD1` at 24 % inside 2 px of `#66A9EA`) and each window
behind it dashed and named, and SHALL report `EQUANTICOS_WINDOW_MENU app_id=<id> hover=<choice>`
when a frame shows another choice lit.

#### Scenario: Over the left half

- **WHEN** the pointer is on the left half's tile
- **THEN** the compositor reports `hover=left` and the screen reads `#66A9EA` 4 px inside the work
  area's left half on both its sides

### Requirement: The window menu's keys work without it

With Super held, the compositor SHALL act on the window with the keyboard, and the window SHALL not
see those keys: ← and → the left and right halves, Alt ↑ and Alt ↓ the top and bottom halves, ↑
fill the screen, ↓ return to the previous size, Alt 2, 3 and 4 the arrangements, C centre, and Z the
menu.

#### Scenario: Super ← and Super ↓

- **WHEN** the test holds Super and presses ←, then ↓
- **THEN** the compositor reports the software window snapped to the left half, then back at
  `320,180,640x400`
