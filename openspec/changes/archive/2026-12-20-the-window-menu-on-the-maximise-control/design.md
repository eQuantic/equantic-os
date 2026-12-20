# Design

## Prior art

Read on 2026-12-20, from Apple's Human Interface Guidelines and Mac User Guide first, then
`docs/PRIOR-ART.md`'s compositor and shell area.

- **Apple.**
  - The Mac User Guide's pages on tiling (`mchl9674d0b0`, `mchlef287e5d`, `mchl118087b0`):
    - Holding the pointer over the green button shows the menu that the menu bar's Window › Move &
      Resize also holds.
    - *Move & Resize* has the four halves and the four corners.
    - *Fill & Arrange* has Fill, then arrangements with the next windows: pairs (Left & Right, Top &
      Bottom and their mirrors), three (a half and two quarters) and Quarters.
    - *Full Screen* has the entire screen, its left or its right.
    - Option shows Center, and Option-clicking the button returns a filled window to its previous
      size.
  - The keys are Fn or Globe with Control: F fills, C centres, the arrows give the halves, R returns
    to the previous size, and Shift with the arrows gives the pairs. The corners and the quarters
    have no key.
  - How long the pointer must rest is not documented.
  - The HIG's Menus page:
    - submenus go one level deep, at about five items;
    - icons go on all the items of a group or on none;
    - an item shows its keyboard command;
    - an item revealed by Option must never be the only way to do something.
  - The HIG's Windows page has nothing on tiling.
- **Windows 11.**
  - Its snap layouts flyout opens when the pointer hovers the maximise button, or with Win+Z.
  - Its layouts are fitted to the screen. Once one zone is picked, Snap Assist offers the other
    windows for the rest.
  - The keys are Win+←/→ for the halves, Win+Alt+↑/↓ for the top and bottom halves, Win+↑ to
    maximise and Win+Shift+↓ to restore. The hover delay is not documented.
- **Upstream: Smithay 0.7.**
  - It has no menu helper. `XdgShellHandler::show_window_menu` has an empty default.
  - Anvil keeps the maximise button's hover only to recolour it.
  - A window that draws its own frame draws its own button. The compositor never sees the pointer
    rest on it: the window can only ask for the menu through `xdg_toplevel.show_window_menu`,
    usually on a right-click.
- **Fedora (GNOME).**
  - gnome-shell's `windowMenu.js` (Alt+Space) has Hide, Maximize, Move, Resize, Always on Top,
    Always on Visible Workspace, the workspaces, Move to Monitor (with more than one), and Close.
  - Mutter binds Super+←/→ to tile, Super+↑ to maximise and Super+↓ to restore.
  - There are no quarters, no layout picker and no hover menu. Ubuntu's Tiling Assistant adds a
    picker, but only while a window is dragged near the top.
- **KDE Plasma (KWin).**
  - `useractions.cpp`'s menu (Alt+F3) has Maximize, Minimize, Keep Above Others, More Actions,
    Move to Screen and Close.
  - Meta with the arrows quick-tiles, and two arrows in turn make a quarter.
  - Meta+T opens the tile editor. The maximise button shows only a tooltip.
- **COSMIC.** `cosmic-comp`'s menu (a right-click on the header, or `show_window_menu`) has no
  tiling item.

Only Apple and Windows offer layouts from the maximise control. Apple places the next windows itself,
while Windows asks for them through Snap Assist.

**What eQuanticOS does, and why:**

- **Apple's menu, from the same control, on a rest.**
  - Neither Apple nor Microsoft documents the delay. Board 20 rests 400 ms, which is long enough that
    a pointer passing over the control does not open the menu, and lingers 300 ms after it leaves.
  - A press ends the rest, so a click still maximises, as it does on both.
- **The halves without the corners, and four arrangements.**
  - Board 20 keeps the menu to two rows of four tiles: Left, Right, Top and Bottom, then Fill, Side
    by side, Three and Four. Apple's mirrors and corners would double it, against the HIG's "about
    five" items a group.
  - An arrangement places the window and the windows right behind it, in their stacking order, as
    Apple does with its "next windows". Windows' Snap Assist, which asks, stays for an edge drag
    (8i).
  - A tile is dimmed while there are not enough windows to place.
- **Centre in the menu, not behind Option.** The HIG says an item revealed by Option must never be
  the only way to do something, and eQuanticOS has no Option key to teach. Return to previous size
  is the first row whenever the window is snapped or maximised, where Apple puts it behind Option.
- **See before you choose.**
  - Over a choice, every window it places is outlined where it will land: its own in accent, the
    others dashed and named.
  - Apple does not document a preview. Windows lights the zone in the flyout only.
  - The foot names the choice and its keys, so the keys are learnt from the menu, as the HIG asks of
    a menu item.
- **Super for the keys.** Apple uses Fn or Globe with Control. On the keyboards eQuanticOS meets,
  Super is the system's key:
  - Super ←/→ and Super ↑/↓ are what Windows and GNOME users already know;
  - Super Alt ↑/↓ for the top and bottom halves is Windows';
  - Super C is Apple's C, and Super Z is Windows' Win+Z;
  - Super Alt 2, 3 and 4 give the arrangements their number of windows.
- **Thick glass, its ink fixed.** The menu is a larger element, as Apple keeps larger elements more
  opaque: its own colour at 82 % keeps its light ink at about 7.8 : 1 even over white. It does not
  follow the backdrop as the bars do (8k).
- **Left for #105:**
  - Full screen, Keep above other windows, and moving through the menu with the keyboard;
  - the long press for touch;
  - `show_window_menu` for windows that draw their own frame, where the compositor never sees the
    rest.

## Decisions

- **The picture is eqos-chrome's.**
  - `menu::draw` lays out board 20's menu: 308 px wide, a corner of 16, rows of 30 and tiles of 64 × 46
    holding a screen of 40 × 28. It returns the picture and every choice's rectangle.
  - `menu::preview` draws an outline.
  - The compositor uploads both as memory buffers, and the menu's glass is a pane like the bars',
    Thick and not adaptive.
- **The hit test puts the menu first** under the top bar, so a choice is hit before the window under
  it. A press there starts a grab that acts on release over the same choice, like the snap assist's
  pills. A press anywhere else closes the menu and goes where it would.
- **Two timers.**
  - The rest timer starts when the pointer reaches a free window's maximise control, and is removed
    when the pointer leaves it or a button goes down.
  - The linger timer starts when the pointer leaves both the menu and that control.
- **The keys are filtered before the window sees them**, as Escape already was for the snap assist:
  Super with an arrow, a digit, C or Z acts on the window with the keyboard and is intercepted.
- **Top and bottom are snap targets** (`snap::Target::Top` and `Bottom`), laid out and restored as
  the other halves are. No edge drag offers them: the top edge maximises.
- **The report** names the menu's app on `shown` and the choice on `hover=<name>`, once a frame shows
  it, so a test waits on what is on the screen.

## Risks

- The 82 % fill keeps the main ink legible over anything. The section titles (`#8F98B0`) fall to
  about 3 : 1 over a white backdrop, as on the board, and are labels, not actions.
- A window that draws its own frame gets no menu until #105.
