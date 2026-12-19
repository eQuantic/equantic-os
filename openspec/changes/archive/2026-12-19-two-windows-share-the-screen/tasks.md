# Tasks

## 1. eqos-chrome

- [x] 1.1 The card's layout and picture: the title, one pill per window with its colour and name, and "Not now", on board 10's glass, names cut past 320 px and only the pills that fit in the half. Verify: unit tests for the layout, the card's colour and edge, a card with no windows, and the most a 672 px half holds

## 2. The dma-buf probe

- [x] 2.1 A new buffer at each configure's size, and `EQUANTICOS_DMABUF_RESIZED`. Verify: the desktop test reads the probe at 640x640 in the left half and at 740x640 after the shared edge moves

## 3. forge

- [x] 3.1 `keys_down` and `keys_up` in place of `keys`, refusing a key that is not down or already down. Verify: a unit test parses both; the desktop test's Alt drag waits for the compositor to report Alt down (with the 600 ms lead, Alt reached the compositor after the drag and the test stalled)

## 4. The compositor

- [x] 4.1 `EQUANTICOS_MODIFIERS` when the keyboard's modifiers change. Verify: the desktop test waits for `alt=down`
- [x] 4.2 The snap assist after a half snap: the dim, the card, `EQUANTICOS_SNAP_ASSIST`, and a pill's window snapped to the free half. Verify: the card held to `snap-assist.ppm`, and the software window snapped right after a click on its pill
- [x] 4.3 Escape, a press outside, a new drag or resize, and the snapped window leaving close the card, and `EQUANTICOS_SNAP_ASSIST closed` reports it. Verify: the desktop test closes the card with Escape and reads the desktop undimmed
- [x] 4.4 No card when the other half or one of its quarters holds a snapped window. Verify: the software window snapped right again with the dma-buf window on the left, and the left half read undimmed
- [x] 4.5 The shared edge: both windows resized along one line, limited by both minimum sizes. Verify: the dma-buf window read past x=640 after the software window's left side moves 100 px; with the pairing off, the test stops there

## 5. Documentation and the rest

- [x] 5.1 Every image this change reaches passes `./eqos test`: desktop, minimal, base, disk
- [x] 5.2 README, and the wiki in all five languages (Graphics, Testing, Images, Changelog, Roadmap), on the wiki branch `feat/two-windows-share-the-screen`
