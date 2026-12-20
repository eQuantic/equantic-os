## MODIFIED Requirements

### Requirement: The compositor draws a top bar

The compositor SHALL draw a bar 28 px tall across the top of the screen, above every window: the
eQuantic symbol on the left, the active app's name in Inter 13/600, and the clock on the right. The
bar SHALL be Regular glass, its ink and symbol following its tint: light ink (`#EEF1F8`) with the
white and lime symbol, or dark ink (`#0E1324`) with the colour symbol.

#### Scenario: The bar is read back from the screen

- **WHEN** the desktop image boots in a test boot and the GL window is active
- **THEN** the bar's left part, the symbol and the name `GL Probe`, matches its committed reference
  picture
- **AND** the bar reads `#1f416c` where nothing is drawn, its glass over the desktop

#### Scenario: The symbol drifts from the design

- **WHEN** either symbol eqos-chrome draws differs from the design canvas's SVG, or uses path data
  the filler does not read
- **THEN** eqos-chrome's tests fail
