// Copyright (c) 2026 Victoria B. Sagady
// SPDX-License-Identifier: AGPL-3.0-only

//! This crate provides i18n abstraction to handle localization using an underlying
//! localization engine such as Fluent.

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use misrule_core::localize::{self, Localizable, Localize};
use std::path::{Path, PathBuf};
use std::{fs, io};
use thiserror::Error;
use unic_langid::LanguageIdentifier;

/// Default base locale
pub const BASE_LOCALE: &str = "en-US";

/// Subtags for parsing and validation of locales
const SUBTAGS: &str = include_str!("../data/language-subtags.txt");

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
    warnings: Vec<CatalogueWarning>,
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
    /// Returns an array of [`CatalogueWarning`]'s that were raised while building the [`Catalogue`]
    pub fn warnings(&self) -> &[CatalogueWarning] {
        &self.warnings
    }

    /// Loads a [`Catalogue`] with the requested locale string eg `fr-CA`
    ///
    /// An empty `source` list returns a blank catalogue which results in all messaegs
    /// falling back on defaults from their [`std::fmt::Display`] or using [`Catalogue::text`] the
    /// `id` [`str`].
    ///
    /// The order of sources indicates priority so that sources with the same ids in them are
    /// overridden by the sources loaded after allowing apps to override shared for example.
    ///
    /// # Errors
    ///
    /// This function will return errors in the following situations:
    ///
    /// - [`CatalogueError::InvalidSourcePath`] - when there is an unreadable path, or file which
    ///   can't be read.
    /// - [`CatalogueError::MissingBaseLocale`] - When the base locale files for `en-US` does not exist in the sources folder.
    pub fn load(locale: &str, locale_directories: &[PathBuf]) -> Result<Self, CatalogueError> {
        let requested = parse_locale(locale)?;
        let base = parse_locale(BASE_LOCALE)?;
        let read = |dir: &Path, locale: &LanguageIdentifier| {
            read_sources(dir, locale).map_err(|source| CatalogueError::InvalidSourcePath {
                path: dir.to_string_lossy().to_string(),
                source,
            })
        };

        for dir in locale_directories {
            if read(dir, &base)?.is_empty() {
                return Err(CatalogueError::MissingBaseLocale {
                    directory: dir.clone(),
                });
            }
        }
        let mut warnings = Vec::new();
        let available = available_locales(locale_directories, &mut warnings)?;
        let requested = [requested];
        let chain = negotiate_languages(
            &requested,
            &available,
            Some(&base),
            NegotiationStrategy::Filtering,
        );

        let mut bundles = Vec::new();

        for locale in chain {
            let mut sources = Vec::new();
            for dir in locale_directories {
                sources.extend(read(dir, locale)?);
            }
            bundles.push(build_bundle(locale.clone(), sources));
        }

        Ok(Self { bundles, warnings })
    }

    /// Returns the localized [`String`] for the message which implements the [`Localize`] trait.
    ///
    /// When the locale is something other than the base `en-US` locale, missing entries
    /// due to the locale being invalid or missing, or the locale missing an entry will fallback
    /// to the base locale.
    ///
    /// If a message does not exist in any locales it will fallback to the [`std::fmt::Display`]
    /// of the message.
    pub fn localize(&self, message: &dyn Localize) -> String {
        let localizable = message.message();

        self.translate(&localizable)
            .unwrap_or_else(|| message.to_string())
    }

    /// Returns the localized [`String`] for the given message id with no arguments.
    ///
    /// This simpler localization function is good for simple strings like buttons or labels
    /// which do not require arguments.
    ///
    /// Follows the fallback path of `reuested locale`->`base locale`->`message id`
    pub fn text(&self, message_id: &'static str) -> String {
        self.localize(&Label(message_id))
    }

    fn translate(&self, localizable: &Localizable) -> Option<String> {
        self.bundles
            .iter()
            .find_map(|bundle| translate_with(bundle, localizable))
    }
}

fn build_bundle(
    locale: LanguageIdentifier,
    sources: impl IntoIterator<Item = impl Into<String>>,
) -> FluentBundle<FluentResource> {
    let mut bundle = FluentBundle::new_concurrent(vec![locale]);

    for src in sources {
        let resource = match FluentResource::try_new(src.into()) {
            Ok(resource) => resource,
            Err((partial, _errors)) => partial,
        };
        bundle.add_resource_overriding(resource)
    }

    bundle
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
/// Helper function wrapping [`LanguageIdentifier`] locale code parsing.
fn parse_locale(locale: &str) -> Result<LanguageIdentifier, CatalogueError> {
    locale
        .parse()
        .map_err(|e| CatalogueError::InvalidLanguageId {
            locale: locale.to_owned(),
            source: Box::new(e),
        })
}
fn is_registered(locale: &LanguageIdentifier) -> bool {
    let has = |subtag: &str| SUBTAGS.lines().any(|line| line == subtag);
    has(locale.language.as_str())
        && locale.script.is_none_or(|script| has(script.as_str()))
        && locale.region.is_none_or(|region| has(region.as_str()))
}

fn locales_in(
    dir: &Path,
    warnings: &mut Vec<CatalogueWarning>,
) -> io::Result<Vec<LanguageIdentifier>> {
    let mut locales: Vec<LanguageIdentifier> = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;

        if !entry.file_type()?.is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().into_owned();
        let locale = name.parse::<LanguageIdentifier>().ok();

        let recognized = locale
            .as_ref()
            .is_some_and(|locale| locale.to_string() == name && is_registered(locale));
        if !recognized {
            warnings.push(CatalogueWarning::UnrecognizedLocale {
                directory: dir.to_path_buf(),
                name,
            });
        }

        locales.extend(locale);
    }

    Ok(locales)
}

fn available_locales(
    directories: &[PathBuf],
    warnings: &mut Vec<CatalogueWarning>,
) -> Result<Vec<LanguageIdentifier>, CatalogueError> {
    let mut locales: Vec<LanguageIdentifier> = Vec::new();

    for path in directories {
        locales.extend(locales_in(path, warnings).map_err(|source| {
            CatalogueError::InvalidSourcePath {
                path: path.to_string_lossy().into(),
                source,
            }
        })?);
    }

    locales.sort();
    locales.dedup();
    Ok(locales)
}

/// Grab and load all sources requested.
fn read_sources(dir: &Path, locale: &LanguageIdentifier) -> io::Result<Vec<String>> {
    let entries = match fs::read_dir(dir.join(locale.to_string())) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };

    let mut paths = entries
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<io::Result<Vec<PathBuf>>>()?;

    paths.retain(|path| path.extension().is_some_and(|extension| extension == "ftl"));
    paths.sort();

    paths.iter().map(fs::read_to_string).collect()
}

/// Collection of errors for [`Catalogue`]
#[derive(Debug, Error)]
pub enum CatalogueError {
    /// Indicates a failed parse of the locale to [`LanguageIdentifier`]
    #[error("Invalid language id '{locale}'")]
    InvalidLanguageId {
        /// Desired locale string
        locale: String,
        /// Boxed `LanguageIdentifierError`
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    /// Unable to find the base locale files
    #[error("Missing base locale {directory}")]
    MissingBaseLocale {
        /// path with missing base locale
        directory: PathBuf,
    },
    /// Invalid path or locale files.
    #[error("Could not read locale files in {path}")]
    InvalidSourcePath {
        /// Searched path
        path: String,
        /// Returned [`io::Error`]
        source: io::Error,
    },
}

impl Localize for CatalogueError {
    fn message(&self) -> Localizable {
        match self {
            Self::InvalidLanguageId { locale, .. } => {
                Localizable::new("catalogue-invalid-language-id").with("locale", locale.as_str())
            }
            Self::MissingBaseLocale { directory, .. } => {
                Localizable::new("catalogue-missing-base-locale")
                    .with("directory", directory.to_string_lossy().to_string())
            }
            Self::InvalidSourcePath { path, .. } => {
                Localizable::new("catalogue-invalid-source-path").with("path", path.as_str())
            }
        }
    }
}

/// Problems found while loading the catalogue which were not severe enough to prevent
/// load but should be available to the consuming application.
#[derive(Debug, Error)]
pub enum CatalogueWarning {
    /// The folder name is not a locale, or is not in the standard form.
    #[error("'{name}' in {directory} is not a recognized locale")]
    UnrecognizedLocale {
        ///Path to the directory where the name was found.
        directory: PathBuf,
        /// name of the unrecognized folder.
        name: String,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};
    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    #[derive(Debug, Error)]
    #[error("english fallback")]
    struct FakeMessage;

    impl Localize for FakeMessage {
        fn message(&self) -> Localizable {
            Localizable::new("fake-message").with("count", 3_i64)
        }
    }

    #[test]
    fn catalogue_loads_with_valid_lang_id() {
        let catalogue = Catalogue::load("en-US", &[fixture("shared")]).unwrap();
        assert_eq!(catalogue.localize(&FakeMessage), "Shared English")
    }

    #[test]
    fn localize_returns_display_on_missing_entry() {
        let catalogue = Catalogue {
            bundles: vec![build_bundle(
                "en-US".parse().unwrap(),
                vec!["not-it = Nope"],
            )],
            warnings: Vec::new(),
        };

        assert_eq!(catalogue.localize(&FakeMessage), "english fallback");
    }

    #[test]
    fn text_returns_message_id_on_missing_entry() {
        let catalogue = Catalogue {
            bundles: vec![build_bundle(
                "en-US".parse().unwrap(),
                vec!["not-it = Nope"],
            )],
            warnings: Vec::new(),
        };

        assert_eq!(catalogue.text("fake-message"), "fake-message");
    }

    #[test]
    fn localize_returns_proper_translation() {
        let catalogue = Catalogue {
            bundles: vec![build_bundle(
                "fr".parse().unwrap(),
                vec!["fake-message = Bonjour"],
            )],
            warnings: Vec::new(),
        };

        assert_eq!(catalogue.localize(&FakeMessage), "Bonjour")
    }

    #[test]
    fn build_bundle_overrides_sources() {
        let bundles = vec![build_bundle(
            "en-US".parse().unwrap(),
            vec!["fake-message = Shared", "fake-message = App"],
        )];

        let catalogue = Catalogue {
            bundles,
            warnings: Vec::new(),
        };

        assert_eq!(catalogue.localize(&FakeMessage), "App");
    }

    #[test]
    fn localize_returns_correct_language() {
        let catalogue = Catalogue::load("fr", &[fixture("shared")]).unwrap();

        assert_eq!(catalogue.localize(&FakeMessage), "Shared French")
    }

    #[test]
    fn load_errors_when_a_directory_has_no_base_locale() {
        let result = Catalogue::load("fr", &[fixture("shared"), fixture("missing-base")]);

        assert!(
            matches!(result, Err(CatalogueError::MissingBaseLocale { directory })
            if directory == fixture("missing-base")
            )
        );
    }

    #[test]
    fn loading_multiple_sources_has_correct_override() {
        let catalogue = Catalogue::load("en-US", &[fixture("shared"), fixture("app")]).unwrap();

        assert_eq!(catalogue.localize(&FakeMessage), "App English")
    }

    #[test]
    fn localize_missing_item_returns_base() {
        let catalogue = Catalogue::load("fr", &[fixture("shared"), fixture("app")]).unwrap();

        assert_eq!(catalogue.text("only-english"), "English Only")
    }

    #[test]
    fn load_with_bad_paths_returns_invalid_source_path() {
        let error = Catalogue::load("en-US", &[fixture("bad_path")]).unwrap_err();

        assert!(matches!(error, CatalogueError::InvalidSourcePath { .. }));
    }

    #[test]
    fn catalogue_locales_build_correct_chain() {
        let catalogue = Catalogue::load("fr-CA", &[fixture("shared")]).unwrap();

        assert_eq!(catalogue.text("fake-message-2"), "French CA");
        assert_eq!(catalogue.text("fake-message"), "Shared French");
    }

    #[test]
    fn is_registered_only_accepts_real_subtags() {
        for name in ["en-US", "fr", "fr-CA", "es-419", "xh-Hant-TW", "en-XA"] {
            assert!(is_registered(&name.parse().unwrap()), "{name}");
        }
        for name in ["en-UD", "en-UK", "gr", "jp", "shared", "misrule-core"] {
            assert!(!is_registered(&name.parse().unwrap()), "{name}");
        }
    }

    #[test]
    fn unregistered_locale_returns_warning() {
        let catalogue = Catalogue::load("en-US", &[fixture("registered")]).unwrap();

        assert!(matches!(
                catalogue.warnings(),
            [CatalogueWarning::UnrecognizedLocale { name, ..}] if name == "en-UD"
        ));
    }
}
