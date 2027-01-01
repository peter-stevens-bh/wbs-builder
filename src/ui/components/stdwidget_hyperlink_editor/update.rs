//! Handles hyperlink draft events and validation.

use super::{Event, Field, Outcome, State};
use crate::model::{HyperlinkValue, validate_hyperlink_url};

const HTTPS_PREFIX: &str = "https://";

impl State {
    pub(crate) fn update(&mut self, event: Event) -> Outcome {
        match event {
            Event::Description(value) => self.description = value,
            Event::Url(value) => {
                if self.url != value {
                    self.clipboard_error = None;
                    self.url = value;
                }
            }
            Event::Blur { session, field } => {
                if session != self.session {
                    return Outcome::None;
                }
                if field == Field::Url {
                    self.normalize_url();
                }
                self.touched[field.index()] = true;
                if field == Field::Url && !self.url.is_empty() && self.description.trim().is_empty()
                {
                    self.touched[Field::Description.index()] = true;
                }
            }
            Event::Save => {
                self.normalize_url();
                self.touched.fill(true);
                self.refresh_errors();
                if let Some(field) = [Field::Description, Field::Url]
                    .into_iter()
                    .find(|field| self.errors[field.index()].is_some())
                {
                    return Outcome::Focus(field);
                }
                return match HyperlinkValue::new(self.description.clone(), self.url.clone()) {
                    Ok(value) => Outcome::Save(value),
                    Err(error) => {
                        self.notice = Some(error);
                        Outcome::None
                    }
                };
            }
            Event::Cancel => return Outcome::Cancel,
            Event::ClipboardRead { session, value } => {
                if session != self.session {
                    return Outcome::None;
                }
                match value {
                    None => {
                        self.clipboard_error =
                            Some("Clipboard text is unavailable or could not be read.".into());
                    }
                    Some(value) if value.is_empty() => {
                        self.clipboard_error = Some("The clipboard is empty.".into());
                    }
                    Some(value) => match validate_hyperlink_url(&value) {
                        Ok(()) => {
                            self.url = value;
                            self.clipboard_error = None;
                        }
                        Err(error) => self.clipboard_error = Some(error),
                    },
                }
                self.refresh_errors();
                return Outcome::None;
            }
            Event::Open => {
                self.normalize_url();
                self.notice = None;
                self.refresh_errors();
                return Outcome::Open(self.url.clone());
            }
        }
        self.notice = None;
        self.refresh_errors();
        Outcome::None
    }

    fn normalize_url(&mut self) {
        if !self.url.is_empty()
            && !self.url.starts_with(HTTPS_PREFIX)
            && !has_explicit_scheme(&self.url)
        {
            self.url.insert_str(0, HTTPS_PREFIX);
        }
    }

    fn refresh_errors(&mut self) {
        let description_error = HyperlinkValue::new(self.description.clone(), String::new())
            .err()
            .or_else(|| {
                (!self.url.is_empty() && self.description.trim().is_empty())
                    .then(|| "Enter a description for the hyperlink.".to_owned())
            });
        let url_error = validate_hyperlink_url(&self.url).err();
        for (index, error) in [description_error, url_error].into_iter().enumerate() {
            self.errors[index] = if self.touched[index] { error } else { None };
        }
    }
}

fn has_explicit_scheme(url: &str) -> bool {
    let Some((scheme, remainder)) = url.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    if !chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    {
        return false;
    }

    // A dotted host or localhost followed by a numeric port is not a scheme.
    let port = remainder.split(['/', '?', '#']).next().unwrap_or_default();
    let host_with_port = (scheme.contains('.') || scheme.eq_ignore_ascii_case("localhost"))
        && !port.is_empty()
        && port.bytes().all(|byte| byte.is_ascii_digit());
    !host_with_port
}
