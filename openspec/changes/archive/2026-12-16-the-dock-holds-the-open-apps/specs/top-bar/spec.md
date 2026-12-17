## MODIFIED Requirements

### Requirement: The bar reserves its height

The work area SHALL be the screen less the bar at the top and the dock's reserve at the bottom. New
windows SHALL be centred in it, maximise SHALL fill it, and a window's own bar SHALL NOT be dragged
above it.

#### Scenario: Windows stay below the bar

- **WHEN** the desktop test places, drags, maximises and restores its windows
- **THEN** every reported geometry keeps the window's bar at or below 28 px from the top
