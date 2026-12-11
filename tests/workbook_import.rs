use std::rc::Rc;
use wbs_builder::import::{ImportError, parse_xls};

#[test]
fn imports_workbook_fields_and_relationships() {
    let workbook = parse_xls(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test_resources/import_valid.xlsx"
    )))
    .expect("the integration workbook should import");
    assert_eq!(workbook.worksheet_count, 1);
    assert_eq!(workbook.rows.len(), 2);
    let root = workbook.rows[0].borrow();
    let child = workbook.rows[1].borrow();
    assert_eq!(root.hierarchy_code.to_string(), "1.2");
    assert_eq!(root.abstract_text, "Project");
    assert_eq!(root.description, "Project description");
    assert_eq!(root.parent_id, None);
    assert_eq!(child.hierarchy_code.to_string(), "1.2.1");
    assert_eq!(child.abstract_text, "Analysis");
    assert_eq!(child.parent_id, Some(root.id));
    assert_eq!(root.child_ids, [child.id]);
    assert!(root.parent.is_none());
    assert!(Rc::ptr_eq(&root.children[0], &workbook.rows[1]));
    assert!(Rc::ptr_eq(
        &child.parent.as_ref().unwrap().upgrade().unwrap(),
        &workbook.rows[0]
    ));
}

#[test]
fn rejects_unreadable_workbook_bytes() {
    assert!(matches!(
        parse_xls(b"not an Excel workbook"),
        Err(ImportError::UnreadableWorkbook(_))
    ));
}
