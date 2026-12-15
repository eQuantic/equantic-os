# Tasks

## 1. eqos-chrome

- [x] 1.1 Fill SVG path data (absolute `M`, `L`, `C`, `Z`) with the nonzero rule, 4 × 4 samples a pixel. Verify: unit tests fill a square, a curve and a hole, and refuse a command it does not read
- [x] 1.2 The symbol from the canvas's SVG, copied into `desktop/chrome/assets/`. Verify: a test holds the copy equal to `design/canvas/assets/logo-white-symbol.svg`, and the symbol fills at 22 px
- [x] 1.3 The top bar's picture: background, symbol, the app's name, the clock in tabular numerals. Verify: unit tests read the background and the symbol's pixels

## 2. The compositor

- [x] 2.1 The bar drawn above every window; the active app's name from its desktop entry or title. Verify: the desktop test's reference picture of the bar's left part, with `GL Probe`
- [x] 2.2 The clock: local time, a realtime timerfd armed for the next minute that also fires when the clock is set. Verify: `boot-check` reports `clock=system`; with the clock an hour off, the boot fails with `clock`
- [x] 2.3 The work area: placement, maximise and drags below the bar. Verify: the desktop test's window steps at their new geometries, maximise at `0,60,1280x740`

## 3. Documentation and the rest

- [x] 3.1 Every image's `./eqos test` passes: minimal, base, desktop, disk
- [x] 3.2 README and the wiki in all five languages (Graphics, Testing, Images, Home, Changelog, Roadmap), on the wiki branch `feat/the-top-bar`
