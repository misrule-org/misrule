//! The show is the core of the server, the central point of
//! truth and connection.

use std::backtrace::Backtrace;
use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::{fs, io};

use misrule_core::localize::{Localizable, Localize};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowName(Box<str>);

impl ShowName {
    /// Maximum bytes for use in filename output from the show name.
    pub const MAX_BYTES: usize = 128;

    /// Returns a showname if valid,
    pub fn new(name: &str) -> Result<Self, ShowError> {
        if name.is_empty() {
            return Err(ShowError::EmptyShowName);
        }

        if name.len() > Self::MAX_BYTES {
            return Err(ShowError::ShowNameTooLong {
                got: name.len(),
                max: ShowName::MAX_BYTES,
            });
        }

        Ok(ShowName(name.into()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn file_name(&self) -> String {
        let mut stem = String::with_capacity(self.0.len());

        for c in self.0.chars() {
            if matches!(c, '\'' | '’') {
                continue; // Night's -> Nights, not Night_s
            }

            let keep = if c.is_ascii() {
                c.is_ascii_alphanumeric() || matches!(c, '-' | '_')
            } else {
                !c.is_whitespace() && !c.is_control()
            };

            if keep {
                stem.push(c);
            } else if !stem.ends_with('_') {
                stem.push('_'); // collapse runs
            }
        }

        match stem.trim_matches(['_', '-']) {
            "" => "untitled".to_owned(),
            s if Self::is_windows_reserved(s) => format!("{s}_"),
            s => s.to_owned(),
        }
    }

    fn is_windows_reserved(str: &str) -> bool {
        let reserved = vec![
            "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
            "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
        ];

        for res in reserved {
            if str.eq_ignore_ascii_case(res) {
                return true;
            }
        }

        false
    }
}

#[derive(Debug, Error)]
pub enum ShowError {
    #[error("Show name cannot be empty")]
    EmptyShowName,
    #[error("Name exceeds maximum bytes: Max: {max} Got: {got}")]
    ShowNameTooLong { max: usize, got: usize },
    #[error("Serialization error occurred: {source}")]
    SerializationError {
        #[from]
        source: serde_json::Error,
    },
    #[error("An Io error has occurred: {source}")]
    Io {
        #[from]
        source: io::Error,
    },
}

impl Localize for ShowError {
    fn message(&self) -> Localizable {
        match self {
            Self::EmptyShowName => Localizable::new("showname-empty"),
            Self::ShowNameTooLong { max, got } => Localizable::new("showname-too-long")
                .with("max", *max)
                .with("got", *got),
            Self::SerializationError { source } => {
                Localizable::new("show-error-serialization").with("source", source.to_string())
            }
            Self::Io { source } => {
                Localizable::new("show-error-io").with("source", source.to_string())
            }
        }
    }
}

/// Show
#[derive(Debug, PartialEq)]
pub struct Show {
    name: ShowName,
}

impl Show {
    /// Returns [`Show`].
    pub fn new(name: ShowName) -> Self {
        Show { name }
    }

    /// Returns the show's name.
    pub fn get_name(&self) -> &str {
        self.name.as_str()
    }

    /// Return path to the shows directory
    pub fn path(&self, root: &Path) -> PathBuf {
        root.join(self.name.file_name())
    }

    /// Save the show
    pub fn save(&self, root: &Path) -> Result<(), ShowError> {
        let file_path = self.path(root).join("show.json");

        let show_file = ShowFile::from(self);
        let json = serde_json::to_string_pretty(&show_file)
            .map_err(|e| ShowError::SerializationError { source: e })?;

        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file_path, json)?;
        Ok(())
    }

    /// Load show file from the given path.
    ///
    /// Path should point to the `show.json` root file.
    pub fn load(path: &Path) -> Result<Self, ShowError> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);

        let show: ShowFile = serde_json::from_reader(reader)?;

        Show::try_from(show)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ShowFile {
    name: String,
}

impl From<&Show> for ShowFile {
    fn from(show: &Show) -> Self {
        ShowFile {
            name: show.name.as_str().to_owned(),
        }
    }
}

impl TryFrom<ShowFile> for Show {
    type Error = ShowError;

    fn try_from(value: ShowFile) -> Result<Self, Self::Error> {
        let show_name = ShowName::new(value.name.as_str())?;
        Ok(Show::new(show_name))
    }
}

#[cfg(test)]
mod test {
    use std::path::Path;

    use super::*;

    fn name_fixture() -> Vec<(&'static str, &'static str)> {
        vec![
            ("???", "untitled"),
            ("../../etc", "etc"),
            ("con", "con_"),
            ("Midsummer Night's Dream", "Midsummer_Nights_Dream"),
            ("Les Misérables", "Les_Misérables"),
            ("a / b", "a_b"),
            ("falcon", "falcon"),
        ]
    }

    #[test]
    fn new_show_returns_valid_show_with_name() {
        let name = "Merchant of Venice";
        assert_eq!(Show::new(ShowName::new(name).unwrap()).get_name(), name)
    }

    #[test]
    fn show_name_rejects_too_many_bytes() {
        let name: String = "a".repeat(129);

        let result = ShowName::new(name.as_str()).unwrap_err();
        assert!(matches!(
            result,
            ShowError::ShowNameTooLong {
                max: ShowName::MAX_BYTES,
                got: 129
            }
        ));
    }

    #[test]
    fn show_name_to_file_name_returns_compatible_names() {
        for (name, output) in name_fixture() {
            assert_eq!(ShowName::new(name).unwrap().file_name(), output)
        }
    }

    #[test]
    fn show_path_returns_valid_path() {
        let root = Path::new("shows");
        for (name, output) in name_fixture() {
            let show = Show::new(ShowName::new(name).unwrap());
            assert_eq!(show.path(root), root.join(output), "input: {name:?}");
        }
    }

    #[test]
    fn save_writes_show_file() {
        let root = tempfile::tempdir().unwrap();
        let show = Show::new(ShowName::new("Merchant of Venice").unwrap());

        show.save(root.path()).unwrap();

        let file = show.path(root.path()).join("show.json");
        assert_eq!(
            std::fs::read_to_string(file).unwrap(),
            "{\n  \"name\": \"Merchant of Venice\"\n}"
        );
    }

    #[test]
    fn load_reads_show_file() {
        let root = tempfile::tempdir().unwrap();
        let show = Show::new(ShowName::new("Merchant of Venice").unwrap());

        show.save(root.path()).unwrap();
        let loaded =
            Show::load(&root.path().join(show.name.file_name()).join("show.json")).unwrap();
        assert_eq!(show, loaded);
        assert_eq!(show.get_name(), "Merchant of Venice");
    }
}
