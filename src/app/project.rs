use crate::model::{AttributeDefinitions, AttributeId, EditHistory, WorkBreakdownStructure};

#[derive(Default)]
pub(crate) struct ProjectState {
    pub(crate) wbs: Option<WorkBreakdownStructure>,
    pub(crate) definitions: AttributeDefinitions,
    pub(crate) undo_history: EditHistory,
}

pub(super) trait Project {
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String>;

    fn import(&mut self, wbs: WorkBreakdownStructure) -> Result<(), String>;
}

impl Project for ProjectState {
    fn apply_definitions(
        &mut self,
        definitions: AttributeDefinitions,
        removed: &[AttributeId],
    ) -> Result<(), String> {
        if let Some(mut wbs) = self.wbs.clone() {
            wbs.apply_definitions_with_removals(definitions.clone(), removed)
                .map_err(|error| error.to_string())?;
            self.undo_history.retain_definitions(&definitions);
            self.wbs = Some(wbs);
        }

        self.definitions = definitions;
        Ok(())
    }

    fn import(&mut self, mut wbs: WorkBreakdownStructure) -> Result<(), String> {
        let mut definitions = self.definitions.clone();
        definitions
            .reconcile_workbook(&wbs.attribute_names())
            .map_err(|error| error.to_string())?;
        wbs.reconcile_definitions(definitions.clone())
            .map_err(|error| error.to_string())?;
        self.undo_history.clear();
        self.definitions = definitions;
        self.wbs = Some(wbs);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{HierarchyCode, WorkPackageSeed};
    use tree_struct::NodeBuilder;

    #[test]
    fn rejected_definition_update_preserves_project() {
        let code = HierarchyCode::parse("1").unwrap();
        let tree = NodeBuilder::new(WorkPackageSeed::new(code, vec!["long".into()])).build();
        let wbs = WorkBreakdownStructure::new(tree, vec!["Name".into()]).unwrap();
        let mut project = ProjectState::default();
        project.import(wbs).unwrap();
        let old_wbs = project.wbs.clone();
        let old_definitions = project.definitions.clone();
        let mut changed = old_definitions.clone();
        changed
            .set_text_settings(0, None, Some(2), "".into())
            .unwrap();
        assert!(project.apply_definitions(changed, &[]).is_err());
        assert_eq!(project.wbs, old_wbs);
        assert_eq!(project.definitions, old_definitions);
    }
}
