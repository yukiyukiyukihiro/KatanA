## ADDED Requirements

### Requirement: Responsive vertical browser scrolling

The HTML preview SHALL forward vertical movement over the document once at the displayed scale, preserving ordinary wheel scrolling and modifier gestures.

#### Scenario: Trackpad gesture arrives between updates

- **WHEN** a vertical trackpad movement and its end arrive together during a browser update
- **THEN** the next browser input includes the actual movement and the host does not add it again on later frames

#### Scenario: Release Shift before lifting the fingers

- **WHEN** the user releases Shift during a horizontal trackpad gesture
- **THEN** horizontal input continues without vertical movement until the gesture ends
- **AND** the next unmodified gesture scrolls vertically again

#### Scenario: Input targets another surface

- **WHEN** the pointer is outside the HTML surface or the user requests zoom
- **THEN** the HTML preview does not scroll in response

### Requirement: Document-specific table of contents visibility

The preview SHALL use the active document's operation settings for both pinned and hover-triggered table of contents panels.

#### Scenario: Switch from Markdown to HTML

- **WHEN** the table of contents is open on a Markdown document and the user selects an HTML document
- **THEN** neither the pinned panel nor the hover overlay covers the HTML preview

#### Scenario: Hover over the disabled control

- **WHEN** the pointer rests on the disabled table of contents control in an HTML preview
- **THEN** the table of contents remains closed and the same control still works on a supported Markdown document
