---
name: componentize
description: user asks to componentize an iced widget.
---

<!-- Tip: Use /create-skill in chat to generate content with agent assistance -->
Isolate component functionality within an iced widget. 
Follow port/adapte patterns for reusable components within the iced framework.
Consider all calls to the component and how it interacts with other parts of the application.
Calls like styling, layout, and event handling should be considered when componentizing to ensure the component remains reusable and maintainable.
The adapter pattern can be used to wrap existing widgets and provide a consistent interface for the component, ensuring it can be easily integrated and reused across different parts of the application.

The component should encapsulate its own state and behavior, exposing only the necessary interface for interaction with other parts of the application. This ensures that the component remains modular, reusable, and easy to maintain within the iced framework. 
Provide extension points or hooks for customization, allowing other parts of the application to modify or extend the component's behavior without altering its internal implementation. This promotes flexibility and adaptability while maintaining the integrity and reusability of the component.
The component should also handle its own lifecycle, including initialization and cleanup, to ensure that it manages resources effectively and does not introduce memory leaks or other issues within the application.
Additionally, the component should be designed with testability in mind, allowing for unit tests and integration tests to verify its behavior independently of the rest of the application. This ensures that the component remains reliable and maintainable over time.
The component should be placed in ui/components
and follow the module structure conventions of the project to ensure consistency and discoverability.
The name of the new widget should be the concatenation of "stdwidget_" and the components name without _iced. So iced_table would become stdwidget_table.
  