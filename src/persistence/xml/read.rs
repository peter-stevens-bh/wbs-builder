use std::io::Cursor;

use quick_xml::Reader;
use quick_xml::de::DeError;
use quick_xml::events::{BytesDecl, BytesStart, Event};
use quick_xml::se::SeError;
use serde::de::DeserializeOwned;

use crate::persistence::NativeFileError;

use super::invalid_structure;

const ROOT_ELEMENT_NAME: &str = "NativeDocument";

pub(super) fn deserialize_syntax<T>(bytes: &[u8]) -> Result<T, NativeFileError>
where
    T: DeserializeOwned,
{
    quick_xml::de::from_reader(Cursor::new(bytes)).map_err(classify_format_decode_error)
}

pub(super) fn validate(bytes: &[u8]) -> Result<(), NativeFileError> {
    validate_input_characters(bytes)?;

    let mut reader = Reader::from_reader(bytes);
    let mut buffer = Vec::new();
    let mut depth = 0usize;
    let mut root_count = 0usize;
    let mut declaration_seen = false;
    let mut prior_top_level_event = false;

    loop {
        match reader
            .read_event_into(&mut buffer)
            .map_err(classify_reader_error)?
        {
            Event::Decl(declaration) => {
                if declaration_seen {
                    return Err(format_error("XML declaration appears more than once"));
                }
                if root_count > 0 || depth > 0 || prior_top_level_event {
                    return Err(format_error(
                        "XML declaration is not at the start of the document",
                    ));
                }
                validate_declaration(&declaration)?;
                declaration_seen = true;
                prior_top_level_event = true;
            }
            Event::DocType(_) => {
                return Err(format_error(
                    "DOCTYPE declarations are not supported by native XML documents",
                ));
            }
            Event::Start(element) => {
                reject_attributes(&element)?;
                if depth == 0 {
                    validate_root_start(&element, &mut root_count)?;
                }
                depth += 1;
                prior_top_level_event = true;
            }
            Event::Empty(element) => {
                reject_attributes(&element)?;
                if depth == 0 {
                    validate_root_start(&element, &mut root_count)?;
                }
                prior_top_level_event = true;
            }
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Text(text) => {
                if depth == 0 {
                    if !text.trim().is_empty() {
                        return Err(format_error(
                            "XML document contains text outside its root element",
                        ));
                    }
                    prior_top_level_event = true;
                }
                let unescaped = quick_xml::escape::unescape(&text)
                    .map_err(|error| format_error(format!("invalid XML text: {error}")))?;
                validate_string_characters(&unescaped, "XML text")?;
            }
            Event::CData(text) => {
                if depth == 0 {
                    return Err(format_error(
                        "XML document contains CDATA outside its root element",
                    ));
                }
                validate_string_characters(&text, "XML CDATA")?;
            }
            Event::GeneralRef(reference) => {
                if depth == 0 {
                    return Err(format_error(
                        "XML document contains a character reference outside its root element",
                    ));
                }
                if let Some(character) = reference
                    .resolve_char_ref()
                    .map_err(classify_reader_error)?
                {
                    validate_string_characters(&character.to_string(), "XML character reference")?;
                }
            }
            Event::PI(instruction) if instruction.target().eq_ignore_ascii_case("xml") => {
                return Err(format_error(
                    "the XML processing-instruction target is reserved",
                ));
            }
            Event::Comment(_) | Event::PI(_) => prior_top_level_event |= depth == 0,
            Event::Eof => break,
        }
        buffer.clear();
    }

    if root_count == 0 {
        return Err(format_error("XML document is missing a root element"));
    }
    Ok(())
}

pub(super) fn classify_schema_decode_error(error: DeError) -> NativeFileError {
    match error {
        DeError::InvalidXml(quick_xml::Error::Io(io_error)) => {
            NativeFileError::Io(io_error.to_string())
        }
        DeError::InvalidXml(xml_error) => NativeFileError::Format(xml_error.to_string()),
        DeError::Custom(_) | DeError::MixedContent(_) => {
            NativeFileError::from_schema_deserialization_error(error)
        }
        other => NativeFileError::Format(other.to_string()),
    }
}

pub(super) fn classify_encode_error(error: SeError) -> NativeFileError {
    match error {
        SeError::Io(io_error) => NativeFileError::Io(io_error.to_string()),
        other => NativeFileError::Format(other.to_string()),
    }
}

pub(super) fn validate_string_characters(value: &str, field: &str) -> Result<(), NativeFileError> {
    if let Some(character) = value
        .chars()
        .find(|character| !is_xml_1_0_character(*character))
    {
        Err(format_error(format!(
            "{field} contains forbidden XML character U+{:04X}",
            character as u32
        )))
    } else {
        Ok(())
    }
}

fn validate_input_characters(bytes: &[u8]) -> Result<(), NativeFileError> {
    let input = std::str::from_utf8(bytes)
        .map_err(|error| format_error(format!("XML input is not valid UTF-8: {error}")))?;
    validate_string_characters(input, "XML input")
}

fn validate_root_start(
    element: &BytesStart<'_>,
    root_count: &mut usize,
) -> Result<(), NativeFileError> {
    *root_count += 1;
    if *root_count > 1 {
        return Err(format_error("XML document has multiple root elements"));
    }
    if element.name().as_ref() != ROOT_ELEMENT_NAME {
        return Err(invalid_structure("expected root element <NativeDocument>"));
    }
    Ok(())
}

fn validate_declaration(declaration: &BytesDecl<'_>) -> Result<(), NativeFileError> {
    let content = BytesStart::from_content(declaration.as_ref(), 3);
    let mut attributes = content.attributes();
    let version = attributes
        .next()
        .ok_or_else(|| format_error("XML declaration is missing the required version attribute"))?;
    let version =
        version.map_err(|error| format_error(format!("invalid XML declaration: {error}")))?;
    if version.key.as_ref() != "version" || version.value.as_ref() != "1.0" {
        return Err(format_error(
            "XML declaration must begin with version=\"1.0\"",
        ));
    }

    let mut encoding_seen = false;
    let mut standalone_seen = false;
    for attribute in attributes {
        let attribute =
            attribute.map_err(|error| format_error(format!("invalid XML declaration: {error}")))?;
        match attribute.key.as_ref() {
            "encoding" if !encoding_seen && !standalone_seen => {
                validate_encoding_name(attribute.value.as_ref())?;
                encoding_seen = true;
            }
            "standalone" if !standalone_seen => {
                if !matches!(attribute.value.as_ref(), "yes" | "no") {
                    return Err(format_error(
                        "XML declaration standalone must be \"yes\" or \"no\"",
                    ));
                }
                standalone_seen = true;
            }
            "encoding" | "standalone" => {
                return Err(format_error(
                    "XML declaration attributes are duplicated or out of order",
                ));
            }
            _ => {
                return Err(format_error(
                    "XML declaration contains an unknown attribute",
                ));
            }
        }
    }
    Ok(())
}

fn validate_encoding_name(value: &str) -> Result<(), NativeFileError> {
    let mut characters = value.bytes();
    if !characters
        .next()
        .is_some_and(|character| character.is_ascii_alphabetic())
        || !characters.all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, b'.' | b'_' | b'-')
        })
    {
        return Err(format_error(
            "XML declaration encoding is not a valid XML encoding name",
        ));
    }
    Ok(())
}

fn reject_attributes(element: &BytesStart<'_>) -> Result<(), NativeFileError> {
    if let Some(attribute) = element.attributes().next() {
        attribute.map_err(|error| format_error(format!("invalid XML attribute: {error}")))?;
        let name = element.name();
        return Err(invalid_structure(format!(
            "element <{}> uses attributes; the native XML representation is element-only",
            name.as_ref()
        )));
    }
    Ok(())
}

fn classify_reader_error(error: quick_xml::Error) -> NativeFileError {
    match error {
        quick_xml::Error::Io(io_error) => NativeFileError::Io(io_error.to_string()),
        other => NativeFileError::Format(other.to_string()),
    }
}

fn classify_format_decode_error(error: DeError) -> NativeFileError {
    match error {
        DeError::InvalidXml(quick_xml::Error::Io(io_error)) => {
            NativeFileError::Io(io_error.to_string())
        }
        other => NativeFileError::Format(other.to_string()),
    }
}

fn is_xml_1_0_character(character: char) -> bool {
    matches!(
        character,
        '\u{9}' | '\u{A}' | '\u{D}'
            | '\u{20}'..='\u{D7FF}'
            | '\u{E000}'..='\u{FFFD}'
            | '\u{10000}'..='\u{10FFFF}'
    )
}

fn format_error(message: impl Into<String>) -> NativeFileError {
    NativeFileError::Format(message.into())
}
