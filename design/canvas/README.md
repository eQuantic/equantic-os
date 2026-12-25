# eQuanticOS design canvas

This folder is a versioned replica of the Claude Design canvas where the
eQuanticOS desktop UI and its design system, eQuantic Glass, are designed:
[eQuanticOS design canvas](https://claude.ai/artifact/UVRknkyp1EtuaL89STAv8F)
(artifact `de9ed33e-f191-453d-8057-c2883f2fb640`). It moved there on
2026-12-15, whole and unchanged but for the asset URLs below; the first
canvas stays in the account where it was started.

The canvas is where the design is drawn and tried; this folder is where it is
kept, reviewed and diffed, and it is the source of truth. The design may be
drawn in either canvas, the one above or the first one (artifact
`3aa59d16-f5bc-4397-9a42-cd0aaca6b26f`), whichever the account in use can
reach: that canvas is first brought up to date from this folder, and what is
drawn on it comes back here in the same session. The first canvas keeps its
own asset URLs; every other file under `project/` is byte-for-byte the files of
the canvas and version named in `MANIFEST.sha256`.

## What is here

| Path | What it holds |
|---|---|
| `project/canvas.json` | The canvas index: pages, board positions and sizes, notes |
| `project/*.dc.html` | One file per board (artboard), 94 in all |
| `assets/` | The eQuantic symbols the boards use |
| `tests/` | Headless checks for every interactive board, and `run.js` to run them |
| `tools/` | `sync-docks.js`, which copies every app icon into the docks of the other icon boards |
| `MANIFEST.sha256` | The canvas version this replica was taken from, and a hash per file |

The boards use the symbols through the canvas's asset URLs:

| URL in the boards | File |
|---|---|
| `/_blob/62fef1ac718720f6ceec4b9fcd474b1a` | `assets/logo-white-symbol.svg` |
| `/_blob/529489f972cd89e33e9623086d0caa5d` | `assets/logo-symbol.svg` |

Every design here starts from Apple's Human Interface Guidelines, as `CLAUDE.md`'s Rules of the
design ask: what Apple does is followed unless a board says why not.

Boards are design-canvas artboards (`<x-dc>` markup with a small logic class),
not standalone pages: their runtime comes from the canvas. Open them in the
canvas to see and use them.

## Pages and boards

| Page | Board | File | Interactive |
|---|---|---|---|
| Design system | 00 · eQuantic Glass foundations | `project/Foundations.dc.html` |  |
| Design system | 08 · Light mode | `project/LightMode.dc.html` |  |
| Design system | 06 · Touch density | `project/Touch.dc.html` |  |
| Design system | 40 · Components · controls | `project/ComponentsControls.dc.html` | yes |
| Design system | 41 · Components · surfaces | `project/ComponentsSurfaces.dc.html` | yes |
| Design system | 42 · Components · inventory and research | `project/ComponentsInventory.dc.html` |  |
| Design system | 43 · Icons · apps | `project/IconsApps.dc.html` | yes |
| Design system | 44 · Icons · symbols and cursors | `project/IconsSymbols.dc.html` | yes |
| Design system | 45 · Icons · research | `project/IconsResearch.dc.html` |  |
| Icons · study | 56 · Icons · style | `project/IconsStyle.dc.html` | yes |
| Icons · study | 57 · Icons · style research | `project/IconsStyleResearch.dc.html` |  |
| Icons · study | 58 · Icons · Acervo | `project/IconAcervo.dc.html` | yes |
| Icons · study | 59 · Icons · Calculator | `project/IconCalculator.dc.html` | yes |
| Icons · study | 60 · Icons · Calendar | `project/IconCalendar.dc.html` | yes |
| Icons · study | 61 · Icons · Clock | `project/IconClock.dc.html` | yes |
| Icons · study | 62 · Icons · Settings | `project/IconSettings.dc.html` | yes |
| Icons · study | 63 · Icons · System Monitor | `project/IconMonitor.dc.html` | yes |
| Icons · study | 64 · Icons · Terminal | `project/IconTerminal.dc.html` | yes |
| Icons · study | 65 · Icons · Software | `project/IconSoftware.dc.html` | yes |
| Icons · study | 66 · Icons · Text Editor | `project/IconTextEditor.dc.html` | yes |
| Icons · study | 67 · Icons · Images | `project/IconImages.dc.html` | yes |
| Icons · study | 68 · Icons · Screenshot | `project/IconScreenshot.dc.html` | yes |
| Windows | 01 · Desktop scene | `project/Main.dc.html` |  |
| Windows | 02 · Titlebar anatomy | `project/Titlebar.dc.html` |  |
| Windows | 03 · Window controls | `project/Controls.dc.html` | yes |
| Windows | 09 · Maximise behaviour | `project/Maximise.dc.html` | yes |
| Windows | 10 · Window edges and snapping | `project/Snapping.dc.html` | yes |
| Windows | 20 · Window menu on the maximise control | `project/WindowMenu.dc.html` | yes |
| Shell | 07 · App bar: top bar, dock, effects | `project/Appbar.dc.html` | yes |
| Shell | 11 · Launcher and search | `project/ShellLauncher.dc.html` | yes |
| Shell | 12 · Notifications | `project/ShellNotifications.dc.html` | yes |
| Shell | 13 · Control centre | `project/ShellControl.dc.html` | yes |
| Shell | 14 · Shell surfaces · touch, light, keys, sizes | `project/ShellVariants.dc.html` |  |
| Shell | 15 · Shell research and decisions | `project/ShellResearch.dc.html` |  |
| Shell | 21 · Notifications · anatomy and the app contract | `project/NotifAnatomy.dc.html` |  |
| Shell | 22 · Notification centre, complete | `project/NotifCentre.dc.html` | yes |
| Shell | 23 · Settings › Notifications | `project/NotifSettings.dc.html` | yes |
| Shell | 24 · Notifications · states and research | `project/NotifStates.dc.html` |  |
| Shell | 25 · App switcher | `project/Switcher.dc.html` | yes |
| Shell | 26 · Overview and workspaces | `project/Overview.dc.html` | yes |
| Shell | 27 · Switching · variants and research | `project/SwitchResearch.dc.html` |  |
| Shell | 28 · Lock screen | `project/LockScreen.dc.html` | yes |
| Shell | 29 · Login and disk unlock | `project/Login.dc.html` | yes |
| Shell | 30 · Lock and login · variants and research | `project/LockResearch.dc.html` |  |
| Shell | 31 · On-screen keyboard | `project/Keyboard.dc.html` | yes |
| Shell | 32 · Volume, brightness and indicators | `project/Indicators.dc.html` | yes |
| Shell | 33 · Keyboard and indicators · variants and research | `project/KeyboardResearch.dc.html` |  |
| Shell | 34 · Key remapping | `project/KeyRemap.dc.html` | yes |
| Shell | 35 · Key events | `project/KeyEvents.dc.html` | yes |
| Shell | 36 · Key remapping · variants and research | `project/KeyRemapResearch.dc.html` |  |
| Shell | 37 · Administrator prompt | `project/AdminPrompt.dc.html` | yes |
| Shell | 38 · App permissions | `project/AppPermissions.dc.html` | yes |
| Shell | 39 · Permissions · variants and research | `project/PermsResearch.dc.html` |  |
| App · Acervo | Acervo · working app | `project/Acervo.dc.html` | yes |
| App · Acervo | Acervo · variants | `project/AcervoVariants.dc.html` |  |
| App · Acervo | Acervo · research | `project/AcervoResearch.dc.html` |  |
| App · Acervo | Acervo · a folder open | `project/AcervoFolder.dc.html` | yes |
| App · Acervo | Acervo · views and menus | `project/AcervoViews.dc.html` |  |
| App · Calculator | Calculator · working app | `project/Calculator.dc.html` | yes |
| App · Calculator | Calculator · variants | `project/CalculatorVariants.dc.html` |  |
| App · Calculator | Calculator · research | `project/CalculatorResearch.dc.html` |  |
| App · Calendar | Calendar · working app | `project/Calendar.dc.html` | yes |
| App · Calendar | Calendar · variants | `project/CalendarVariants.dc.html` |  |
| App · Calendar | Calendar · research | `project/CalendarResearch.dc.html` |  |
| App · Clock | Clock · working app | `project/Clock.dc.html` | yes |
| App · Clock | Clock · variants | `project/ClockVariants.dc.html` |  |
| App · Clock | Clock · research | `project/ClockResearch.dc.html` |  |
| App · Images | 51 · Images · library | `project/ImagesLibrary.dc.html` | yes |
| App · Images | 52 · Images · viewer and editor | `project/ImagesViewer.dc.html` | yes |
| App · Images | 53 · Images · memories, people and places | `project/ImagesMemories.dc.html` | yes |
| App · Images | 54 · Images · variants | `project/ImagesVariants.dc.html` |  |
| App · Images | 55 · Images · research | `project/ImagesResearch.dc.html` |  |
| App · Settings | Settings · working app | `project/Settings.dc.html` | yes |
| App · Settings | Settings · variants | `project/SettingsVariants.dc.html` |  |
| App · Settings | Settings · research | `project/SettingsResearch.dc.html` |  |
| App · Settings | 46 · Accessibility · overview | `project/A11yOverview.dc.html` | yes |
| App · Settings | 47 · Accessibility · vision | `project/A11yVision.dc.html` | yes |
| App · Settings | 48 · Accessibility · zoom and screen reader | `project/A11yZoomReader.dc.html` | yes |
| App · Settings | 49 · Accessibility · hearing, motor and speech | `project/A11yHearingMotor.dc.html` | yes |
| App · Settings | 50 · Accessibility · variants and research | `project/A11yResearch.dc.html` |  |
| App · System Monitor | System Monitor · Apps | `project/MonitorApps.dc.html` | yes |
| App · System Monitor | System Monitor · Performance | `project/MonitorPerformance.dc.html` | yes |
| App · System Monitor | System Monitor · History and startup | `project/MonitorHistory.dc.html` | yes |
| App · System Monitor | System Monitor · variants | `project/MonitorVariants.dc.html` |  |
| App · System Monitor | System Monitor · research | `project/MonitorResearch.dc.html` |  |
| App · Terminal | Terminal · working app | `project/Terminal.dc.html` | yes |
| App · Terminal | Terminal · variants | `project/TerminalVariants.dc.html` |  |
| App · Terminal | Terminal · research | `project/TerminalResearch.dc.html` |  |
| Install & developer | 16 · Installer · Everyday or Development | `project/Installer.dc.html` | yes |
| Install & developer | 17 · Developer panel | `project/DevCentre.dc.html` | yes |
| Install & developer | 18 · What Development adds | `project/DevProfile.dc.html` |  |
| Install & developer | 19 · Install and developer research | `project/InstallResearch.dc.html` |  |
| Research | 04 · Sampling: how other systems do it | `project/Sampling.dc.html` |  |
| Research | 05 · Theory and decisions | `project/Theory.dc.html` |  |

The decision log (D1 to D92) is on `project/Theory.dc.html`; each research
board carries the sources and the decisions of its area.

## Checking the replica

```bash
node design/canvas/tests/run.js
```

It first checks every file against `MANIFEST.sha256`, then that no board's markup
glues one attribute to the next (a stray quote the browser drops without a word),
then that every asset URL a board uses is one listed above,
then that every board's content fits the height it declares (`tests/layout.js`
renders each board in headless Chrome or Chromium, found on the usual paths or in
`CHROME`, and reports the check as SKIPPED when there is none: the canvas cuts what
does not fit, without a sign),
then runs the checks of each interactive board against the logic in `project/`.
The stub applies `setState` at once; the runtime batches it inside a handler,
as React does, so a check of a handler that sets and then reads state runs
under the batched stub too (`act` in `lock`, `login`, `switcher` and `keyboard`). It fails if a file
changed without the manifest, if a board file is not listed, or if any test
file ends without `ALL PASS`.

## Keeping it in sync

Every change published to the canvas is synced here, in the same session,
before the work is called done:

1. Download every file under `project/` from the canvas's live version.
2. Replace `project/` with them, unchanged.
3. Rebuild the manifest from `design/canvas`:
   `{ echo "# artifact de9ed33e-f191-453d-8057-c2883f2fb640 version <live version>"; shasum -a 256 project/* assets/*; } > MANIFEST.sha256`
4. Run `node design/canvas/tests/run.js`.
5. Commit with the canvas version in the message.

A design change starts on the canvas. A change made here first is published to
the canvas, then synced back, so the two never drift.
