---
name: attribute-definition-type
description: Defines and manages types of attribute definitions for work breakdown structures.
tags: [attribute, definition, type]
---

# When creating an attribute definition type

Define the type of attribute you want to create for your work breakdown structure. This ensures that all attributes of this type follow a consistent format and behavior. Types are for instance: integer, number, string, boolean, date, single choice, multiple choice

1. Choose the type of attribute you want to create from the available options (integer, number, string, boolean, date, single choice, multiple choice).
2. Configure any additional settings specific to the chosen attribute type, such as default values, allowed ranges, or choice options.
3. Save the attribute definition type to make it available for use in your work breakdown structure.
4. Use the newly created attribute definition type when adding attributes to your work breakdown structure items.

# Constraints

- Attribute definition types must have a unique name within the work breakdown structure.
- The chosen type must be compatible with the intended use of the attribute (e.g., numerical types for calculations, date types for scheduling).
- Single choice and multiple choice types must have predefined options.
- Changes to an attribute definition type may affect existing attributes of that type in the work breakdown structure.
- Certain types may have additional constraints, such as allowed ranges for numerical types or specific formats for date types.
- Attribute definition types cannot be deleted if they are in use by existing attributes in the work breakdown structure.
- Attribute definition types should be reviewed and updated carefully to avoid unintended consequences on existing attributes.
- Attribute definition types should have clear and descriptive names to facilitate understanding and usage within the work breakdown structure.
- Attribute definition types should be documented to provide context and guidance for their intended use.
- Attribute definition types have their own traits and behaviors that are independent of individual attributes, allowing for consistent handling and validation across the work breakdown structure.
- An attribute definition type is stored in one file, which helps in organizing and maintaining the attribute definitions consistently within the work breakdown structure.
- All attribute definition types are stored in a single folder.
- The folder containing attribute definition types should be organized and named clearly to facilitate easy navigation and management.
- When creating or editing an attribute definition, provide a clearly visible, keyboard-accessible control for its type-specific settings. Activating that control or a displayed parameter opens a child settings dialog from the parent attribute definitions dialog.
- The child dialog edits settings for the selected definition, such as its default value, allowed range, or choice options. Arrange settings vertically with labels on the left and inputs on the right. Applying the child dialog stages changes in the parent; canceling it discards those changes. The parent Save commits the staged definitions, and the parent Cancel discards them.
- In the child dialog, clearly indicate the attribute type being configured, along with its associated parameters and settings.
- Provide validation and feedback within the attribute definition dialog to ensure that users enter valid values and adhere to any constraints associated with the attribute definition type. This helps prevent configuration errors and maintains the integrity of the work breakdown structure.
- Ensure that any changes made to an attribute definition type are propagated correctly to existing attributes that use that type, maintaining consistency and preventing discrepancies within the work breakdown structure.
- The user should be able to easily access and modify attribute definition types through the dialog, with clear options for saving changes, canceling edits, and understanding the impact of their modifications on existing attributes within the work breakdown structure.
- The dialog should provide contextual help or tooltips for each parameter and setting, guiding users in making informed decisions while configuring attribute definition types.
- Consider providing a preview or summary of how the attribute definition type will affect existing attributes, helping users understand the implications of their changes before applying them.