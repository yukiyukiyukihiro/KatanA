## ADDED Requirements

### Requirement: Right preview rail geometry

The workspace SHALL keep every displayed preview rail control and its interaction bounds within the allocated rail, outside the document.

#### Scenario: Toggle native fullscreen

- **WHEN** a user enters or exits fullscreen with a preview open
- **THEN** the sidebar remains fully visible against the right edge and its controls can be activated within their painted bounds

### Requirement: Workspace row selection cursor

The workspace SHALL differentiate selecting a file or folder from dragging it on Windows. The cursor SHALL retain the existing grab affordance on macOS and Linux.

#### Scenario: Select a file or toggle a folder on Windows

- **WHEN** the pointer hovers over a row and the user clicks without dragging
- **THEN** the arrow remains visible through press and release and the file opens or the folder toggles

#### Scenario: Drag a workspace row on Windows

- **WHEN** the pointer moves far enough to begin a drag
- **THEN** the move cursor appears with the path of the pressed row and the arrow returns on release over the row
