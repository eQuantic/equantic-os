# Tasks

## 1. eqos-chrome

- [x] 1.1 The top and bottom halves as snap targets. Verify: unit tests for their rectangles and their sides
- [x] 1.2 The window menu's choices, labels, keys and hints, its picture in board 20's layout, and the outlines. Verify: unit tests for the layout, Return to previous size first, arrangements dimmed until there are windows, the tiles' spacing, the lit choice, the hints, the outline, and each arrangement's targets

## 2. The compositor

- [x] 2.1 The rest that opens the menu, the linger that closes it, and a press ending the rest. Verify: the desktop test rests on the software window's maximise control and reads `EQUANTICOS_WINDOW_MENU ... shown`
- [x] 2.2 The menu drawn on Thick glass with its shadow, its choices hit and acted on release, and the outlines of the choice under the pointer. Verify: the menu's reference picture; the left half's outline read on both sides; the click snaps the window left
- [x] 2.3 Return to previous size, Centre and the arrangements. Verify: the test returns the snapped window to `320,180,640x400` from the menu
- [x] 2.4 The keys with Super. Verify: the test snaps the window with Super ← and returns it with Super ↓

## 3. Documentation and the rest

- [x] 3.1 Every image this change reaches passes `./eqos test`: desktop (only the desktop image holds the compositor)
- [ ] 3.2 README, and the wiki in all five languages (Graphics, Testing, Images, Changelog, Roadmap), on the wiki branch `feat/the-window-menu-on-the-maximise-control`
