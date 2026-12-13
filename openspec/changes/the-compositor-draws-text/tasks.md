# Tasks

## 1. The font

- [x] 1.1 `font-inter` recipe: Inter 4.1's static TrueType Regular, Medium, SemiBold and Bold under `/usr/share/fonts/inter`, with its licence; the zip's sha256 matches Homebrew's cask. Verify: the recipe fails unless each file is a TrueType font

## 2. The compositor draws text

- [x] 2.1 cosmic-text 0.17.0 in `desktop/compositor`, the fonts read from `/usr/share/fonts`
- [x] 2.2 The label "eQuanticOS", Inter SemiBold 20 px, white, 24 px from the left and bottom edges, behind the windows; in a test boot `EQUANTICOS_TEXT label="eQuanticOS" font=<family> box=<x>,<y>,<w>x<h>`

## 3. The test reads it

- [x] 3.1 forge: a `golden` region in `[[test.display]]`, compared within the tolerance, written with `FORGE_UPDATE_GOLDENS=1`. Verify: a golden of another region fails, naming how many pixels differ
- [x] 3.2 The desktop test requires `font=Inter` and the label's region to match `images/desktop/golden/label.ppm`, written once, looked at, and committed
- [x] 3.3 Verify both ways: with the label drawn Bold instead of SemiBold, the marker still says `font=Inter` and the golden fails (748 of 8448 pixels differ); with the image shipping no Inter, the compositor reports `font=none` and the test fails naming the screen step it waited for
- [x] 3.4 With no font at all the compositor no longer panics (cosmic-text expects a default font): it draws nothing where the label would be, warns, and reports `font=none`

## 4. Proof and documentation

- [ ] 4.1 `./eqos test` passes for minimal, base, desktop and disk
- [ ] 4.2 README and the wiki (Graphics, Packages, Testing, Changelog, Roadmap) in all five languages, on the wiki branch `feat/the-compositor-draws-text`
