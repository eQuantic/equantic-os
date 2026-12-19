## ADDED Requirements

### Requirement: Snap assist offers the other windows for the free half

Once a window dragged to the left or right half shows there, the compositor SHALL dim the other half
with #0b1020 at 35 % and show a card centred on it: "Fill the other side", one pill per other window
in the space, front one first, as many as fit in the half, with its app's name, cut past 320 px, and
its colour, and "Not now". Releasing the left
button on a window's pill SHALL snap that window to the free half and give it the keyboard.
"Not now", a press outside the card, a new drag or resize, or the snapped window leaving its half or
closing SHALL close the card. With no other window, no card SHALL open. The compositor SHALL report
`EQUANTICOS_SNAP_ASSIST side=<left|right> apps="<name>, ..."` when a frame shows the card.

#### Scenario: The software window fills the right half

- **WHEN** the test snaps the dma-buf window to the left half while the software window is open
- **THEN** the compositor reports `EQUANTICOS_SNAP_ASSIST side=right apps="Software Probe"`, the
  right half reads dimmed, and the card matches its committed reference picture
- **AND** after a click on the software window's pill, the compositor reports it snapped with
  `target=right geometry=640,60,640x640` and the right half is no longer dimmed

### Requirement: A shared edge resizes both windows

When exactly one side of a window is dragged and another window's opposite side meets it, within
2 px with the frames' edges included and along more than 40 px, the compositor SHALL resize both:
the other window's side SHALL follow the dragged one, and the line SHALL move only as far as both
windows' smallest sizes allow. Both windows SHALL float at their new sizes.

#### Scenario: The edge between two halves

- **WHEN** the test drags the software window's left side, shared with the dma-buf window's right
  side at x=640, 100 px to the right and then back
- **THEN** the compositor reports the software window at `740,60,540x640` with the dma-buf window
  filling the room up to it, and then both back at their halves

## MODIFIED Requirements

### Requirement: Alt drags freely

With Alt held, a drag SHALL neither pull the window's sides nor aim at a snap target. The compositor
SHALL report `EQUANTICOS_MODIFIERS alt=<down|up> ctrl=<down|up> shift=<down|up> logo=<down|up>` each
time the keyboard's modifiers change, so that a test can wait for a key to be seen before it drags.

#### Scenario: Off the side with Alt held

- **WHEN** the test puts Alt down, waits for `EQUANTICOS_MODIFIERS alt=down`, and drags the software
  window from against the side 4 px to the right
- **THEN** the compositor reports it at `5,180`, where the pointer left it, not pulled back
