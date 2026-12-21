use super::HelpSpec;

pub trait HelpProvider {
    fn help_spec(&self) -> HelpSpec;
}