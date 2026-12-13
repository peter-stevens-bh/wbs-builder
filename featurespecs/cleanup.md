Impact plan
1. Resolve governance conflicts first. The constitution describes a WebAssembly-only app and a model.rs file, but the project also supports native Windows and uses a model directory. Decide whether to amend those older rules before changing behavior.

2. app.rs: Split App::update by responsibility—editing, import, window actions and keyboard events. Review reduce and subscription similarly; reduce direct dependencies on view and platform details.

3. view.rs: Extract cohesive pieces from shell, attribute_editor_panel and hierarchy_content; shorten their loops where doing so improves readability.

4. import/mod.rs: Separate header parsing, row parsing and hierarchy construction in parse_worksheet and build_work_packages. Consider moving reusable hierarchy validation closer to the domain.

5. org_chart.rs: Review place and content; extract connector and node rendering from long loops.

6. work_breakdown_structure.rs, hierarchy_code.rs, startup.rs: Review new, parse and browser install for cohesive extractions and variables declared closer to first use.

7. Validate each batch: preserve behavior with existing tests, native and WebAssembly builds, and menu/import smoke checks. Treat the 24-line and 10-line limits as guidance, not automatic refactoring targets.

This is a prioritized initial plan, not an exhaustive method inventory. No application code was changed.

