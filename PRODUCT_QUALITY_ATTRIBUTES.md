# Product Quality Attributes

This document is an editable draft of product-wide quality goals. Targets marked
TBD require a product decision; they are not claims about the current product.

## Supported platforms

- **Windows 11:** Native desktop application.
- **Cloud:** Cloud-hosted browser application using WebAssembly.
- Other native operating systems are not supported.
- The minimum supported screen size is 17 inches diagonally. Both platforms
  support application viewports of 1280 x 720 logical pixels and larger.
- Touchscreen support: TBD.

## Usability

- Users can understand the purpose of dialogs, controls, and validation
  messages.
- Save and cancel actions have clear outcomes and do not silently discard
  staged changes.
- Detailed usability targets: TBD.

## Accessibility

- Dialogs support keyboard navigation and visible focus.
- Validation feedback does not depend on color alone.
- Screen-reader support and conformance target: TBD.

## Reliability and correctness

- Changes are saved or discarded according to the user's chosen action.
- Invalid input receives clear feedback without corrupting existing data.
- Recovery and availability targets: TBD.

## Performance

- The application remains responsive during normal use.
- Startup time, interaction latency, and supported project size targets: TBD.

## Security and privacy

- The product protects user data and avoids unnecessary exposure of sensitive
  information.
- Authentication, data retention, and other deployment-specific requirements:
  TBD.

## Maintainability

- Changes are reviewable, tested, and documented.
- Native Windows and browser behavior are verified for applicable changes.
- Quantitative maintainability targets: TBD.
