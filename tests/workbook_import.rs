use wbs_builder::import::{ImportError, parse_xls};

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
    assert_eq!(root.content.abstract_text, "Project");
    assert_eq!(root.content.description, "Project description");
    assert!(root.parent().is_none());
    assert_eq!(child.content.hierarchy_code.to_string(), "1.2.1");
    assert_eq!(child.content.abstract_text, "Analysis");
    assert_eq!(wbs.parent_id(child.content.id), Some(root.content.id));
    assert_eq!(wbs.child_ids(root.content.id), Some(vec![child.content.id]));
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
