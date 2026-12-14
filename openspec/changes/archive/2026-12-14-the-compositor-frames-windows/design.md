# Design

## 1. Who draws the frame: xdg-decoration

Wayland leaves window decorations to the client unless the two negotiate otherwise. The
xdg-decoration protocol is that negotiation: the client creates a decoration object for its toplevel
and says which mode it prefers, and the compositor decides, in the toplevel's configure. Smithay
implements the protocol (`XdgDecorationState`); the compositor answers server-side when a client
creates the object or unsets its preference, and honours a client that asks for client-side.

A client that never creates the object gets no frame. The protocol says such clients "continue to
self-decorate as they see fit", and toolkits that draw their own titlebars (GTK's, for one) would
otherwise get two. The probes ask for server-side, as a client that wants the system's frame does.

What decides is the decoration mode the client has acked and committed, so a window is never framed
on a configure it has not seen yet.

## 2. The bar is a picture drawn on the CPU

The bar is drawn the way the desktop's label is: into a memory buffer, uploaded once, and drawn by the
renderer like any other picture. Its parts are drawn by coverage, each pixel taking the fraction of
it that a shape covers:

- the rounded rectangles of the bar and the controls;
- the glyphs' strokes, 1.3 px with round caps.

The title comes through the text module, which now also cuts a string to a width with an ellipsis.
A picture is redrawn only when what it shows changes: the title, the width, active or not, the
pointer over the cluster, a pressed control, maximised or not. That keeps the cost at a few
thousand pixels when something changes and nothing when nothing does.

A shader would draw the same shapes on the GPU. It earns its place with the next slice, where the
shadow and the clipped bottom corners need one anyway, and the bar can move to it then.

## 3. The frame's geometry

The window's geometry stays the client's: its position and size are the content's. The frame sits
around it:

- the bar, 32 px tall, directly above the content and 1 px wider on each side;
- a 1 px edge down both sides and along the bottom, white at 16 %, as the design's window has.

A new window is placed so that the framed window, not the content, is centred on the screen. When
maximised, the content fills the screen below the bar: the bar spans the full width, its corners are
square and its side edges fall off the screen.

Colours and sizes are the design's (boards 02 and 03):

- the bar is `rgba(20,24,38,.80)` on the active window and `.70` on the others, with an edge at 16 %
  white (10 % on the others);
- the title is `#EEF1F8`, at 50 % on an inactive window;
- the controls are `#FF5A52`, `#F5B83D` and `#2FBF5B`, or white at 36 % on an inactive window. Their
  glyphs take each fill's hue at 20 % lightness and 78 % opacity;
- a pressed control is dimmed to 82 %;
- the first control sits 12 px inside the edge and 9 px from the top.

## 4. What the pointer meets

A frame is drawn and hit in the same order: windows front to back, and for each window its surfaces,
then its frame. A position on a bar is the bar's, never a window's below it. On the bar, the controls'
24 × 24 targets come first. A client gets pointer focus only on its content, so it sees the pointer
leave when the pointer crosses onto its bar.

## 5. Grabs: moving and pressing

Both use Smithay's pointer grabs, so motion and the release reach the compositor wherever the pointer
goes until the button is up.

- **Move.** The window follows the pointer by the distance the pointer moved from the press. The bar
  stays reachable: its top never goes above the screen's top. A client that draws its own frame asks
  for the same grab through `xdg_toplevel.move`, which is honoured when the press it names is the one
  the seat holds.
- **Press.** A control dims while the button is down over it, and fires on release over the same
  control. A release anywhere else cancels it.
- **Double-click.** A second press on the bar within 400 ms and 4 px of the first toggles maximise
  instead of starting a move. The window does not move while it is maximised; restoring it, by the
  control or by a double-click, brings back its size and place.

## 6. Maximise and restore

The compositor sends the toplevel a configure with the `maximized` state and the work area's size
below the bar, and remembers where the window was. It moves the window only on the commit where the
client takes the state on. So the screen never shows the window in the new place at its old size, or
with the state taken in the old place. Restore sends the previous size without the state and moves
the window back on the matching commit.

A client's own `set_maximized` and `unset_maximized` go through the same path.

## 7. Minimise waits for the dock

A minimised window must have a way back. Here that is the dock (board 07) or the app switcher (board
25), and neither exists yet. The control is drawn as the design draws a control a window cannot use:
an outline, never hidden, so the cluster keeps its shape. It does nothing when pressed.

## 8. Focus and activation

The active window is the one holding the keyboard. A press on a window, its bar included, raises it
and gives it the keyboard. The compositor tells clients through xdg-shell's `activated` state, so a
client can dim its own content as the frame dims. When the focused window goes away, the window on
top takes the keyboard. Without that, the desktop would be left with no active window though one is
in front.

## 9. What the test reads

The compositor reports a window when the frame that shows it is on the screen, as it already reports
`EQUANTICOS_WINDOW_MAPPED`:

- `EQUANTICOS_WINDOW_MOVED`, when its place changed, once the drag has ended (one line per move, not
  one per frame);
- `EQUANTICOS_WINDOW_MAXIMISED` and `_RESTORED`, with the geometry the client committed in that state;
- `EQUANTICOS_WINDOW_UNMAPPED`, once a frame without it is on the screen.

Each window is compared with what was last reported for it, so a line means the screen changed.

The test reads the bars against two reference pictures, an inactive bar over the desktop and the
active one, so the title, the controls, the colours and the corners are all held. It reads the
pixels around each action:

- the GL window at its new place after the drag;
- the window under the closed one after the close;
- the screen filled after the maximise;
- the desktop back after the restore.

`boot-check` reports the client's side: `close=received` once the dma-buf client has exited on its
close, and `maximise=restored` once the software client has drawn at the maximised size and back at
its own, and the compositor has shown it restored. The boot passes only with both. `boot-check`
cannot read the console, so in a test boot the compositor also writes its facts to `marks` in its
runtime directory. Without that wait, `boot-check` saw the client's line, ended the client and
reported the boot before the screen had shown the window back, and the restore step never came.

## 10. forge: dragging and double-clicking

A display step already moves the pointer and clicks. It gains two things:

- `drag_to`: after the move, press the left button, move to this point in ten steps, and release;
- `clicks`: how many times to click (1 by default).

QEMU's absolute pointer makes each position exact, and the guest's libinput turns the events into
motion and button events as it would for a tablet.

## 11. A virtual tablet's buttons are not debounced

libinput debounces mouse buttons: a release followed by a press within 25 ms is taken for a worn
switch bouncing, and both are dropped. It does not debounce virtual devices, which cannot bounce, and
it ships a quirk marking spice's tablet as one. QEMU's virtio tablet, the pointer of every test boot,
is just as virtual but has no quirk, so its buttons were debounced.

In QEMU, drawing a frame with llvmpipe on emulated CPUs can keep the compositor from reading input
for a few hundred milliseconds. libinput then reads a double-click's events at once, after its
timer should have fired, and drops the release and the second press as a bounce. The compositor saw
one press, though the kernel had stamped the events 50, 150 and 50 ms apart.

The `libinput` recipe installs `30-vendor-qemu-virtio.quirks`, marking `QEMU Virtio Tablet` with
`AttrIsVirtual=1`, as upstream's `30-vendor-qemu.quirks` does for spice. It is a fact about the
device, so it ships with libinput rather than in a test's overlay. forge also holds each click 50 ms
and spaces the two clicks of a double-click 150 ms, as a hand would.
