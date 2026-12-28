//! Serializes a work-breakdown hierarchy as Mermaid Markdown.

use crate::model::WorkBreakdownStructure;
use crate::model::WorkPackageData;
use tree_struct::Node;

/// Serializes the complete hierarchy as a top-down Mermaid flowchart.
pub(crate) fn serialize(wbs: &WorkBreakdownStructure) -> String {
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    collect_nodes(
        wbs.root(),
        None,
        &mut 0,
        &mut nodes,
        &mut edges,
        crate::view::org_chart::first_visible_definition(wbs),
    );

    let mut markdown = String::from("```mermaid\nflowchart TD\n");
    for (id, code, value) in &nodes {
        let label = if value.is_empty() {
            escape_label(code)
        } else {
            format!("{}<br/>{}", escape_label(code), escape_label(value))
        };
        markdown.push_str(&format!("    {id}[\"{label}\"]\n"));
    }
    for (parent, child) in &edges {
        markdown.push_str(&format!("    {parent} --> {child}\n"));
    }
    markdown.push_str("    classDef wbsNode fill:#ffffff,stroke:#000000,color:#000000;\n");
    markdown.push_str("    class ");
    for (index, (id, _, _)) in nodes.iter().enumerate() {
        if index > 0 {
            markdown.push(',');
        }
        markdown.push_str(id);
    }
    markdown.push_str(" wbsNode;\n");
    markdown.push_str("    linkStyle default stroke:#000000,stroke-width:1px;\n");
    markdown.push_str("```\n");
    markdown
}

fn collect_nodes(
    node: &Node<WorkPackageData>,
    parent: Option<&str>,
    next_id: &mut usize,
    nodes: &mut Vec<(String, String, String)>,
    edges: &mut Vec<(String, String)>,
    first_visible: Option<&crate::model::AttributeDefinition>,
) {
    let id = format!("n{next_id}");
    *next_id += 1;
    let code = node.content.hierarchy_code.to_string();
    let value = crate::view::org_chart::format_package_value(&node.content, first_visible);
    nodes.push((id.clone(), code, value));
    if let Some(parent) = parent {
        edges.push((parent.to_owned(), id.clone()));
    }
    for child in node.children() {
        collect_nodes(child, Some(&id), next_id, nodes, edges, first_visible);
    }
}

fn escape_label(label: &str) -> String {
    let mut escaped = String::with_capacity(label.len());
    let mut characters = label.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '\r' => {
                if characters.peek() == Some(&'\n') {
                    characters.next();
                }
                escaped.push_str("<br/>");
            }
            '\n' => escaped.push_str("<br/>"),
            '"' => escaped.push_str("#quot;"),
            '&' => escaped.push_str("#38;"),
            '[' => escaped.push_str("#91;"),
            ']' => escaped.push_str("#93;"),
            '#' => escaped.push_str("#35;"),
            '<' => escaped.push_str("#60;"),
            '>' => escaped.push_str("#62;"),
            '`' => escaped.push_str("#96;"),
            '\\' => escaped.push_str("#92;"),
            _ => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::serialize;
    use crate::model::{HierarchyCode, WorkBreakdownStructure, WorkPackageSeed};
    use tree_struct::NodeBuilder;

    fn seed(code: &str, values: &[&str]) -> NodeBuilder<WorkPackageSeed> {
        NodeBuilder::new(WorkPackageSeed::new(
            HierarchyCode::parse(code).unwrap(),
            values.iter().map(|value| (*value).to_owned()).collect(),
        ))
    }

    #[test]
    fn exports_all_nodes_and_edges_in_sibling_order() {
        let tree = seed("1", &["Project"])
            .child(
                seed("1.1", &["Plan"])
                    .child(seed("1.1.1", &["Research"]))
                    .child(seed("1.1.2", &["Design"])),
            )
            .child(seed("1.2", &["Build"]));
        let wbs = WorkBreakdownStructure::new(tree.build(), vec!["Title".to_owned()]).unwrap();

        let markdown = serialize(&wbs);
        let lines: Vec<_> = markdown.lines().collect();
        let node_lines: Vec<_> = lines
            .iter()
            .filter(|line| line.contains("[\""))
            .copied()
            .collect();
        let edge_lines: Vec<_> = lines
            .iter()
            .filter(|line| line.contains(" --> "))
            .copied()
            .collect();

        assert_eq!(
            node_lines,
            [
                "    n0[\"1<br/>Project\"]",
                "    n1[\"1.1<br/>Plan\"]",
                "    n2[\"1.1.1<br/>Research\"]",
                "    n3[\"1.1.2<br/>Design\"]",
                "    n4[\"1.2<br/>Build\"]",
            ]
        );
        assert_eq!(
            edge_lines,
            [
                "    n0 --> n1",
                "    n1 --> n2",
                "    n1 --> n3",
                "    n0 --> n4",
            ]
        );
    }

    #[test]
    fn formats_the_first_visible_value_and_safely_encodes_special_text() {
        let value = "Café 😀 \"A&B\" [x] #tag <script> ```mermaid\r\nNext";
        let mut wbs = WorkBreakdownStructure::new(
            seed("1", &["hidden", value]).build(),
            vec!["Hidden".to_owned(), "Title".to_owned()],
        )
        .unwrap();
        let mut definitions = wbs.definitions().clone();
        definitions.set_visible(0, false).unwrap();
        wbs.apply_definitions(definitions).unwrap();

        let markdown = serialize(&wbs);

        assert!(markdown.contains(
            "n0[\"1<br/>Café 😀 #quot;A#38;B#quot; #91;x#93; #35;tag #60;script#62; #96;#96;#96;mermaid<br/>Next\"]"
        ));
        assert_eq!(markdown.matches("```").count(), 2);
    }

    #[test]
    fn exports_the_code_when_no_visible_value_is_available() {
        let wbs = WorkBreakdownStructure::new(seed("1", &[""]).build(), vec!["Title".to_owned()])
            .unwrap();

        assert!(serialize(&wbs).contains("n0[\"1\"]"));

        let mut all_hidden =
            WorkBreakdownStructure::new(seed("2", &["Hidden"]).build(), vec!["Title".into()])
                .unwrap();
        let mut definitions = all_hidden.definitions().clone();
        definitions.set_visible(0, false).unwrap();
        all_hidden.apply_definitions(definitions).unwrap();

        assert!(serialize(&all_hidden).contains("n0[\"2\"]"));
    }

    #[test]
    fn exports_explicit_black_node_and_connector_styles() {
        let wbs = WorkBreakdownStructure::new(
            seed("1", &["Project"])
                .child(seed("1.1", &["Plan"]))
                .build(),
            vec!["Title".to_owned()],
        )
        .unwrap();

        let markdown = serialize(&wbs);

        assert!(markdown.contains("classDef wbsNode fill:#ffffff,stroke:#000000,color:#000000;"));
        assert!(markdown.contains("linkStyle default stroke:#000000,stroke-width:1px;"));
        assert!(markdown.contains("class n0,n1 wbsNode;"));
    }

    #[test]
    fn formats_numeric_values_with_the_same_locale_as_tree_labels() {
        use crate::model::AttributeType;

        let mut wbs =
            WorkBreakdownStructure::new(seed("1", &["1234.5"]).build(), vec!["Amount".to_owned()])
                .unwrap();
        let mut definitions = wbs.definitions().clone();
        let mut definition = definitions.as_slice()[0].clone();
        definition.kind = AttributeType::Number {
            precision: 2,
            min: None,
            max: None,
        };
        definitions.replace_all(vec![definition]).unwrap();
        wbs.apply_definitions(definitions).unwrap();
        let expected =
            crate::ui::number_locale::display(&wbs.definitions().as_slice()[0].kind, "1234.5")
                .unwrap();

        assert!(serialize(&wbs).contains(&format!("1<br/>{expected}")));
    }
}
