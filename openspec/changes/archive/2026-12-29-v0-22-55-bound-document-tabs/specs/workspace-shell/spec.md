## MODIFIED Requirements

### Requirement: Right preview rail geometry

The workspace SHALL keep every displayed preview rail control and its interaction bounds within the allocated rail, outside the document. The tab strip and its navigation controls SHALL fit inside the window without pushing the preview rail beyond the viewport.

#### Scenario: Toggle native fullscreen

- **WHEN** a user enters or exits fullscreen with a preview open
- **THEN** the sidebar remains fully visible against the right edge and its controls can be activated within their painted bounds

#### Scenario: Restore more tabs than the window can display

- **WHEN** the user restores multiple workspaces with enough document tabs to require horizontal scrolling and an HTML preview selected
- **THEN** the complete 32-point rail stays inside the window with all seven icons and their input regions visible
- **AND** the previous and next tab buttons remain inside the viewport and can change the selected tab

#### Scenario: Narrow a window with many open tabs

- **WHEN** the user resizes the window while tabs overflow
- **THEN** only the document strip scrolls horizontally and both navigation buttons and the rail remain within the viewport
