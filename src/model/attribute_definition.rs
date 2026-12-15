use std::collections::HashSet;
use std::fmt;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AttributeId(Uuid);

impl AttributeId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for AttributeId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for AttributeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeDefinition {
    pub id: AttributeId,
    pub name: String,
    pub kind: AttributeType,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AttributeDefinitions {
    definitions: Vec<AttributeDefinition>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DefinitionError {
    InvalidIndex(usize),
    EmptyName,
    DuplicateName(String),
    NameCount { expected: usize, actual: usize },
}

impl fmt::Display for DefinitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidIndex(index) => write!(formatter, "Invalid attribute index {index}."),
            Self::EmptyName => write!(formatter, "Attribute name cannot be empty."),
            Self::DuplicateName(name) => {
                write!(formatter, "Attribute name '{name}' appears more than once.")
            }
            Self::NameCount { expected, actual } => write!(
                formatter,
                "Expected {expected} attribute names, received {actual}."
            ),
        }
    }
}

impl std::error::Error for DefinitionError {}

impl AttributeDefinitions {
    pub fn as_slice(&self) -> &[AttributeDefinition] {
        &self.definitions
    }

    pub fn insert_text(
        &mut self,
        index: usize,
        name: &str,
    ) -> Result<AttributeId, DefinitionError> {
        if index > self.definitions.len() {
            return Err(DefinitionError::InvalidIndex(index));
        }
        let name = name.trim();
        if name.is_empty() {
            return Err(DefinitionError::EmptyName);
        }
        if self
            .definitions
            .iter()
            .any(|definition| definition.name == name)
        {
            return Err(DefinitionError::DuplicateName(name.to_owned()));
        }
        let definition = AttributeDefinition::text(name.to_owned());
        let id = definition.id;
        self.definitions.insert(index, definition);
        Ok(id)
    }

    pub fn remove(&mut self, index: usize) -> Result<AttributeDefinition, DefinitionError> {
        if index >= self.definitions.len() {
            return Err(DefinitionError::InvalidIndex(index));
        }
        Ok(self.definitions.remove(index))
    }

    pub fn rename_all(&mut self, names: &[String]) -> Result<(), DefinitionError> {
        if names.len() != self.definitions.len() {
            return Err(DefinitionError::NameCount {
                expected: self.definitions.len(),
                actual: names.len(),
            });
        }
        let mut seen = HashSet::new();
        for name in names {
            let name = name.trim();
            if name.is_empty() {
                return Err(DefinitionError::EmptyName);
            }
            if !seen.insert(name) {
                return Err(DefinitionError::DuplicateName(name.to_owned()));
            }
        }
        for (definition, name) in self.definitions.iter_mut().zip(names) {
            definition.name = name.trim().to_owned();
        }
        Ok(())
    }

    pub fn reconcile_workbook(
        &mut self,
        names: &[String],
    ) -> Result<Vec<AttributeId>, DefinitionError> {
        let mut seen = HashSet::new();
        for name in names {
            let name = name.trim();
            if name.is_empty() {
                return Err(DefinitionError::EmptyName);
            }
            if !seen.insert(name) {
                return Err(DefinitionError::DuplicateName(name.to_owned()));
            }
        }

        let mut ids = Vec::with_capacity(names.len());
        for name in names {
            let name = name.trim();
            let id = match self
                .definitions
                .iter()
                .find(|definition| definition.name == name)
            {
                Some(definition) => definition.id,
                None => self.insert_text(self.definitions.len(), name)?,
            };
            ids.push(id);
        }
        Ok(ids)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeType {
    Text,
}

impl AttributeDefinition {
    pub fn text(name: String) -> Self {
        Self {
            id: AttributeId::new(),
            name,
            kind: AttributeType::Text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{AttributeDefinitions, DefinitionError};

    #[test]
    fn insertion_preserves_existing_ids_and_order() {
        let mut definitions = AttributeDefinitions::default();
        let first = definitions.insert_text(0, " First ").unwrap();
        let last = definitions.insert_text(1, "Last").unwrap();
        let middle = definitions.insert_text(1, "Middle").unwrap();
        assert_eq!(
            definitions
                .as_slice()
                .iter()
                .map(|d| (&*d.name, d.id))
                .collect::<Vec<_>>(),
            [("First", first), ("Middle", middle), ("Last", last)]
        );
        assert_ne!(first, middle);
        assert_ne!(middle, last);
        assert_ne!(first, last);
    }

    #[test]
    fn workbook_reconciliation_retains_definitions_and_maps_import_order() {
        let mut definitions = AttributeDefinitions::default();
        let owner = definitions.insert_text(0, "Owner").unwrap();
        let extra = definitions.insert_text(1, "Extra").unwrap();
        let ids = definitions
            .reconcile_workbook(&["Budget".into(), "Owner".into()])
            .unwrap();
        let budget = definitions.as_slice()[2].id;
        assert_eq!(ids, [budget, owner]);
        assert_eq!(
            definitions
                .as_slice()
                .iter()
                .map(|d| d.id)
                .collect::<Vec<_>>(),
            [owner, extra, budget]
        );
        assert_eq!(
            definitions.reconcile_workbook(&["Budget".into()]).unwrap(),
            [budget]
        );
    }

    #[test]
    fn invalid_changes_leave_definitions_unchanged() {
        let mut definitions = AttributeDefinitions::default();
        definitions.insert_text(0, "Owner").unwrap();
        let before = definitions.clone();
        assert_eq!(
            definitions.insert_text(1, "  "),
            Err(DefinitionError::EmptyName)
        );
        assert_eq!(
            definitions.insert_text(1, " Owner "),
            Err(DefinitionError::DuplicateName("Owner".into()))
        );
        assert_eq!(
            definitions.insert_text(3, "Cost"),
            Err(DefinitionError::InvalidIndex(3))
        );
        assert_eq!(
            definitions.reconcile_workbook(&["New".into(), "New".into()]),
            Err(DefinitionError::DuplicateName("New".into()))
        );
        assert_eq!(definitions, before);
    }
}
