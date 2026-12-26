// Copyright (c) 2026 Victoria B. Sagady
// SPDX-License-Identifier: AGPL-3.0-only

//! This crate provides i18n abstraction to handle localization using an underlying
//! localization engine such as Fluent.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use misrule_core::localize::{self, Localizable, Localize};
use thiserror::Error;
use unic_langid::LanguageIdentifier;

/// Fixed text that has no values and no English of its own.
struct Label(&'static str);

impl std::fmt::Display for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl Localize for Label {
    fn message(&self) -> Localizable {
        Localizable::new(self.0)
    }
}

/// Catalogue of localizations which may be pulled into a given app/library.
pub struct Catalogue {
    bundles: Vec<FluentBundle<FluentResource>>,
}

impl std::fmt::Debug for Catalogue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let locales: Vec<String> = self
            .bundles
            .iter()
            .flat_map(|bundle| &bundle.locales)
            .map(ToString::to_string)
            .collect();

        f.debug_struct("Catalogue")
            .field("locales", &locales)
            .finish_non_exhaustive()
    }
}

impl Catalogue {
    /// Returns [`Catalogue`] for given language id or [`CatalogueError`]
    pub fn new(locale: &str) -> Result<Self, CatalogueError> {
        // Validate locale and get LanguageIdentifier
        let _locale_id: LanguageIdentifier =
            locale
                .parse()
                .map_err(|e| CatalogueError::InvalidLanguageId {
                    locale: locale.to_owned(),
                    source: Box::new(e),
                })?;

        // Load the correct locales .ftl if they exist.
        Ok(Self {
            bundles: Vec::new(),
        })
    }

    /// Returns the localized text for given `message` which implements the [`Localize`] trait.
    ///
    /// This will fall back to the english `Display` text when there is no translation.
    pub fn localize(&self, message: &dyn Localize) -> String {
        let localizable = message.message();

        self.translate(&localizable)
            .unwrap_or_else(|| message.to_string())
    }

    /// Returns a localized string with no arguments or the `message_id` if no match
    /// is found in the [`Catalogue`]
    pub fn text(&self, message_id: &'static str) -> String {
        self.localize(&Label(message_id))
    }

    fn translate(&self, localizable: &Localizable) -> Option<String> {
        self.bundles
            .iter()
            .find_map(|bundle| translate_with(bundle, localizable))
    }
}

fn build_bundle(locale: LanguageIdentifier, source: &str) -> FluentBundle<FluentResource> {
    todo!()
}

/// Translation using the [`Catalogue`]'s [`FluentBundle`].
fn translate_with(
    bundle: &FluentBundle<FluentResource>,
    localizable: &Localizable,
) -> Option<String> {
    let pattern = bundle.get_message(localizable.id())?.value()?;

    let mut arguments = FluentArgs::new();

    for (name, arg) in localizable.arguments() {
        match arg {
            localize::Argument::Text(text) => arguments.set(*name, text.as_str()),
            localize::Argument::Integer(number) => arguments.set(*name, *number),
            localize::Argument::Float(number) => arguments.set(*name, *number),
        };
    }

    let mut errors = Vec::new();
    let text = bundle.format_pattern(pattern, Some(&arguments), &mut errors);

    errors.is_empty().then(|| text.into_owned())
}

#[derive(Debug, Error)]
#[allow(missing_docs)]
pub enum CatalogueError {
    #[error("Invalid language id '{locale}'")]
    InvalidLanguageId {
        locale: String,
        source: Box<dyn std::error::Error + Send + Sync>,
    },
}

impl Localize for CatalogueError {
    fn message(&self) -> Localizable {
        match self {
            Self::InvalidLanguageId { locale, .. } => {
                Localizable::new("catalogue-invalid-language-id").with("locale", locale.as_str())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Error)]
    #[error("english fallback")]
    struct FakeMessage;

    impl Localize for FakeMessage {
        fn message(&self) -> Localizable {
            Localizable::new("fake-message").with("count", 3_i64)
        }
    }

    #[test]
    fn catalogue_inits_with_valid_lang_id() {
        assert!(Catalogue::new("en-US").is_ok());
    }

    #[test]
    fn localize_returns_display_on_missing_entry() {
        let catalogue = Catalogue::new("en-US").unwrap();

        assert_eq!(catalogue.localize(&FakeMessage), "english fallback");
    }

    #[test]
    fn text_returns_message_id_on_missing_entry() {
        let catalogue = Catalogue::new("en-US").unwrap();

        assert_eq!(catalogue.text("fake-message"), "fake-message");
    }

    #[test]
    fn localize_returns_proper_translation() {
        todo!()
    }
}
