# Tasks

## 1. eqos-chrome

- [x] 1.1 The pull: the lines each side takes, across then down, the nearer side winning, the 40 px level band, nothing beyond 8 px. Verify: unit tests for the work area's sides, a level window and one 41 px below it, and two sides near lines
- [x] 1.2 The guide's picture: the line and its glow. Verify: a unit test reads the line opaque and the glow fading evenly on both sides

## 2. forge

- [x] 2.1 `keys` held through a step's drag or click, 600 ms ahead and after, refusing keys with neither, on a held drag, and names outside QEMU's. Verify: a unit test parses `keys`; the desktop test's Alt reaches the compositor before the drag (seen with temporary markers: without the lead, Alt arrived after the drag)

## 3. The compositor

- [x] 3.1 The pull during a drag, with no snap target and no Alt, against the work area and the level windows that are not maximised. Verify: the desktop test's window at `1,180` after a drag to 5 px from the side; with the pull at 3 px, no guide and the test stops after step 25
- [x] 3.2 The guides above every window and `EQUANTICOS_GUIDES`. Verify: the guide's line read below the window and below the top bar
- [x] 3.3 Alt drags freely. Verify: the window left at `5,180` by a drag with Alt held

## 4. Documentation and the rest

- [x] 4.1 Every image this change reaches passes `./eqos test`: desktop, minimal, base, disk
- [x] 4.2 README, and the wiki in all five languages (Graphics, Testing, Images, Changelog, Roadmap), on the wiki branch `feat/windows-pull-to-the-edges-near-them`
