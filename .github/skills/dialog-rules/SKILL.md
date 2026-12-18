---
name: dialog-rules
description: Apply the application's layout, modality, navigation, validation, and accessibility rules when adding or modifying Iced dialogs.
---

# rules for iced dialogs
apply these rules whenever adding or modifying an iced dialog

1. dialogs have fixed width and use only the height their content needs, up to a suitable maximum; overflow must remain scrollable without hiding actions
2. dialogs are modal within the application
3. dialogs with editable widgets have a cancel button on the bottom right; informational dialogs with nothing to edit only show a close button; confirmation dialogs have Yes and No buttons
4. dialogs have save  button on the left of the cancel button when changes can be saved
5. navigation between editable widgets and dialog action buttons is with enter, cursor up, cursor down, tab and shift tab; enter moves forward like tab, shift tab moves backward, and focus cycles within the active dialog. Space activates the focused action button. In an open choice list, up/down navigate choices and enter closes the list
   When a dialog opens, focus the first visible, enabled editable widget in top-to-bottom order. If there are no editable widgets, focus the first available action.
6. validation of values happens immediately when focus is lost. the box around the widget should turn red, and error message shold appear immediately below the widgets
7. vertical spacing between widgets is fixed in ui/style.rs
8. dialogs should have consistent padding around the content area
9. use string constants for names of widgets
10. avoid use of magic numbers for dimensions, spacing, and padding; use constants defined in central locations instead
11. dialogs should have a clear and consistent title indicating their purpose
12. centralize behavior where possible, such as navigation.
13. ensure dialogs are accessible, including keyboard navigation and screen reader support.
14. provide clear feedback for user actions, such as saving or cancelling changes.
15. ensure dialogs are responsive and handle different screen sizes gracefully.
16. maintain a consistent visual style with the rest of the application, including colors, fonts, and widget styles.
17. ensure dialogs handle error states gracefully, providing clear messages and guidance for resolution.
18. test dialogs thoroughly to ensure they behave correctly under various scenarios and edge cases.
19. ensure dialogs are easy to maintain and extend, with clear separation of concerns and modular design.
20. follow established design patterns and best practices for dialog implementation within the application.
21. ensure dialogs are performant and do not introduce unnecessary latency or resource usage.
22. document the behavior and usage of dialogs clearly for future developers.
