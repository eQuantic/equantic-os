## ADDED Requirements

### Requirement: A framed window has rounded corners

A framed window SHALL have the compact bar's 12 px radius at all four corners of its shape (its bar,
its edge and its content together), measured outside the 1 px edge. The client's surfaces SHALL be
cut to the same shape inside the edge, with an 11 px radius, so that the content, the edge and the
outside share their corners' centres; the edge SHALL follow the curve. A maximised window SHALL have
square corners and SHALL not be cut. A window's popups SHALL never be cut.

#### Scenario: The corners of the software window

- **WHEN** the software window, restored at `320,230,640x400`, is the only window
- **THEN** the pixels at the corners of its shape's rectangle, and the content's own bottom corners,
  show the desktop under the window's shadow
- **AND** the content's pixels just inside the curve, and its top corners under the bar, show the
  client's colour

#### Scenario: A maximised window's corners

- **WHEN** the software window is maximised
- **THEN** the screen's bottom corners show the client's colour

### Requirement: A framed window casts a shadow

A framed window SHALL cast a black shadow straight down, as a CSS box-shadow with the design's
elevation tokens: e2 (offset 40, blur 90, opacity 0.55) when it is active and e1 (offset 18, blur 40,
opacity 0.35) when it is not. The shadow SHALL be the window's rounded shape blurred by a Gaussian
of half the blur as its standard deviation, drawn over three standard deviations, and seen only
outside the window's shape. A maximised window SHALL cast none. The shader SHALL compute the
shadow as eqos-chrome's elevation model does, and the desktop test SHALL read it at that model's
values.

#### Scenario: The shadow beside an inactive and an active window

- **WHEN** the software window is not active and nothing else's shadow reaches 10 px left of it
- **THEN** the pixel there is the desktop dimmed by e1, as the model gives it
- **AND** once it is the only window, and active, the same pixel is dimmed by e2, and the pixel
  29 px below it by e2's shadow there

#### Scenario: No shadow under the bar

- **WHEN** the active window's translucent bar is drawn over the desktop
- **THEN** the bar's pixels show the desktop through the bar, not the shadow

#### Scenario: The shadow changes

- **WHEN** the compositor draws the shadow with another offset, blur, opacity or shape
- **THEN** the desktop test's pixels or its reference picture of a corner fail

### Requirement: A framed window is hit on its shape

The pointer SHALL reach a framed window only on its shape: a position in a corner cut away SHALL be
the window's below, or the desktop's. A window's popups SHALL be hit before its bar and its content.

#### Scenario: A press in a cut corner

- **WHEN** the software window is the only window, active, and the test clicks its bar's top-left
  corner, outside the curve
- **THEN** the desktop takes the press: no window is active, and the compositor reports
  `EQUANTICOS_TOPBAR app=""`
- **AND** the window's shadow beside it is e1's again
