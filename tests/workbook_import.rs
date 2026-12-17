use wbs_builder_core::import::{ImportError, parse_xls};

#[test]
fn imports_workbook_fields_and_relationships() {
    let workbook = parse_xls(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    )))
    .expect("the integration workbook should import");
    assert_eq!(workbook.worksheet_count, 1);
    let wbs = &workbook.wbs;
    assert_eq!(wbs.iter().count(), 2);
    let root = wbs.root();
    let children = root.children();
    let child = children[0];
    assert_eq!(root.content.hierarchy_code.to_string(), "1.2");
    assert_eq!(wbs.attribute_names(), ["Abstract", "Description"]);
    assert_eq!(
        wbs.ordered_values(&root.content),
        ["Project", "Project description"]
    );
    assert_eq!(
        wbs.attribute(&root.content.hierarchy_code, "Abstract"),
        Some("Project")
    );
    assert_eq!(
        wbs.attribute(&root.content.hierarchy_code, "Description"),
        Some("Project description")
    );
    assert!(root.parent().is_none());
    assert_eq!(child.content.hierarchy_code.to_string(), "1.2.1");
    assert_eq!(
        wbs.attribute(&child.content.hierarchy_code, "Abstract"),
        Some("Analysis")
    );
    assert_eq!(
        wbs.parent_code(&child.content.hierarchy_code),
        Some(&root.content.hierarchy_code)
    );
    assert_eq!(
        wbs.child_codes(&root.content.hierarchy_code),
        Some(vec![&child.content.hierarchy_code])
    );
    assert!(std::ptr::eq(child.parent().unwrap(), root));
    assert_eq!(
        workbook.hierarchy_codes,
        wbs.iter()
            .map(|node| node.content.hierarchy_code.clone())
            .collect::<Vec<_>>()
    );
}

#[test]
fn rejects_unreadable_workbook_bytes() {
    assert!(matches!(
        parse_xls(b"not an Excel workbook"),
        Err(ImportError::UnreadableWorkbook(_))
    ));
}
