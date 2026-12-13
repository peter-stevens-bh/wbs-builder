use crate::model::{WorkBreakdownStructure, WorkPackageData};
use tree_struct::Node;

const HIERARCHY_COLUMN_WIDTH: f32 = 320.0;
pub(crate) const ATTRIBUTE_COLUMN_WIDTH: f32 = 240.0;

pub(crate) fn default_column_widths(wbs: &WorkBreakdownStructure) -> Vec<f32> {
    let hierarchy_width = HIERARCHY_COLUMN_WIDTH
        + wbs
            .iter()
            .map(|node| hierarchy_indentation(hierarchy_depth(node)))
            .fold(0.0, f32::max);
    std::iter::once(hierarchy_width)
        .chain(std::iter::repeat_n(
            ATTRIBUTE_COLUMN_WIDTH,
            wbs.attribute_names().len(),
        ))
        .collect()
}

pub(crate) fn hierarchy_indentation(depth: usize) -> f32 {
    (depth as f32 * 24.0).min(480.0)
}

pub(crate) fn hierarchy_depth(node: &Node<WorkPackageData>) -> usize {
    let mut depth = 0;
    let mut parent = node.parent();
    while let Some(node) = parent {
        depth += 1;
        parent = node.parent();
    }
    depth
}
