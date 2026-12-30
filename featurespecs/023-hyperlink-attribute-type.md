# 023 hyperlink attribute

Status: Complete.

# User story
As a user I want to be able to add a hyperlink attribute to a workpackage, so that I can quickly go to documents

On desktop: When CTRL-clicking the attribute in the table, it will open the default browser with the hyperlink. 

In browser: When CTRL-clicking the attribute in the table, it will open a new window with the hyperlink

When clicking the attribute in table tree, I can add / change the description and link. CTRL-K will paste a hyperlink into the hyperlink part

The attribute has two parts: a short description, no more than 20 characters, and a hyperlink section, which should hold a hyperlink of any length

The description is defined with the attribute: it can't be changed in the table or tree: the idea is that it is just for instance to refer to specifications.

# Architectural guidance
Use standard patterns for the attribute definitions.

## Completion evidence

- Implementation, integration, and persistence verification completed.
- Manual native/browser verification completed on 2026-12-30; the user
  confirmed the feature works.
- Final automated tests, WASM check, rustdoc, formatting, and diff checks passed.
- The approved strict-Clippy exception remains documented in the detailed
  feature scope.
