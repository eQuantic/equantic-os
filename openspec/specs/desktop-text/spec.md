# desktop-text Specification

## Purpose
What the desktop draws as text, in which typeface, and how a test proves on the screen that the text
is the one meant.

## Requirements

### Requirement: The desktop draws text in the system's typeface

The compositor SHALL draw text with the fonts under `/usr/share/fonts`, and the desktop image SHALL
ship Inter, the typeface the design system names for the interface. Its first text SHALL be a label
on the desktop, "eQuanticOS" in Inter SemiBold, drawn behind every window.

#### Scenario: The label is drawn in Inter

- **WHEN** the desktop image boots in a test boot
- **THEN** the compositor reports the label with `font=Inter` and its box
- **AND** the region of the screen around the label matches the committed reference picture

#### Scenario: The font is missing

- **WHEN** the image ships no Inter
- **THEN** the compositor reports the family it fell back to, and the test fails waiting for
  `font=Inter`

### Requirement: A screen region can be held to a reference picture

A `[[test.display]]` step SHALL accept a `golden`: a region of the screen and a PPM file. The step
SHALL fail when any pixel of the region differs from the file by more than the tolerance in any
channel, naming how many differ, and when the file does not exist. With `FORGE_UPDATE_GOLDENS=1` the
step SHALL write the region to the file instead.

#### Scenario: The text changes

- **WHEN** the compositor draws another string, size or font where the label was
- **THEN** the step fails, saying how many pixels of the region differ from the reference
