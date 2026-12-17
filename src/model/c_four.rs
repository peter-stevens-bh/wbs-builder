//! Defines the C4 architectural element interface and its associated types.

use uuid::Uuid;

/// Describes an identifiable C4 architecture element and its presentation.
pub trait CFour {
    /// Returns the element's stable identifier.
    fn id(&self) -> C4Id;
    /// Returns the C4 abstraction level of the element.
    fn level(&self) -> &CFourLevel;
    /// Returns the picture category used to represent the element.
    fn picture(&self) -> &CFourPicture;
    /// Returns the element's name.
    fn name(&self) -> &str;
    /// Returns the element's description.
    fn description(&self) -> &str;
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct C4Id(pub Uuid);

pub enum CFourLevel {
    Component,
    Container,
    Context,
    Code,
}

pub enum CFourPicture {
    Persona,
    System,
    External,
    Relationship,
    Deployment,
    Component,
    Container,
}
