use uuid::Uuid;

pub trait CFour {
    fn id(&self) -> C4Id;
    fn level(&self) -> &CFourLevel;
    fn picture(&self) -> &CFourPicture;
    fn name(&self) -> &str;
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
