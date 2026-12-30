//! Organizes and re-exports the work-breakdown domain model.

mod attribute_definition;
mod c_four;
mod edit_history;
mod hierarchy_code;
mod work_breakdown_structure;
mod work_package;

pub use attribute_definition::{
    AttributeDefinition, AttributeDefinitionType, AttributeDefinitions, AttributeId, AttributeType,
    BooleanSettings, BooleanSettingsDraft, BooleanType, ChoiceSettings, ChoiceSettingsDraft,
    ChoiceType, CurrencyFormat, CurrencySettings, CurrencySettingsDraft, DateFormat,
    DatePresentation, DateSettings, DateSettingsDraft, DateType, DefinitionError, EMOTICON_PALETTE,
    EmoticonOption, EmoticonOptionId, EmoticonSettings, EmoticonType, HyperlinkType,
    HyperlinkValue, IntegerSettings, IntegerSettingsDraft, IntegerType, NumberSettings,
    NumberSettingsDraft, NumberType, TextSettings, TextSettingsDraft, TextType,
    validate_hyperlink_url,
};
pub use c_four::{C4Id, CFour, CFourLevel, CFourPicture};
pub use edit_history::{CellEdit, EditHistory, UndoError};
pub use hierarchy_code::{HierarchyCode, HierarchyCodeParseError};
pub use work_breakdown_structure::{
    AttributeValidationError, InsertionError, InsertionResult, ReparentError, ReparentResult,
    SiblingPosition, WorkBreakdownStructure,
};
pub use work_package::{WorkPackage, WorkPackageData, WorkPackageId, WorkPackageSeed};
