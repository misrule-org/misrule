//! The show is the core of the server, the central point of
//! truth and connection.

use misrule_core::localize::{Localizable, Localize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowName(Box<str>);

impl ShowName {
    /// Maximum bytes for use in filename output from the show name.
    pub const MAX_BYTES: usize = 128;

    /// Returns a showname if valid,
    pub fn new(name: &str) -> Result<Self, ShowNameError> {
        if name.is_empty() {
            return Err(ShowNameError::Empty);
        }

        if name.len() > Self::MAX_BYTES {
            return Err(ShowNameError::TooLong {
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
            if str.to_uppercase().contains(res) {
                return true;
            }
        }

        false
    }
}

#[derive(Debug, Error)]
pub enum ShowNameError {
    #[error("Show name cannot be empty")]
    Empty,
    #[error("Name exceeds maximum bytes: Max: {max} Got: {got}")]
    TooLong { max: usize, got: usize },
}

impl Localize for ShowNameError {
    fn message(&self) -> Localizable {
        match self {
            Self::Empty => Localizable::new("showname-empty"),
            Self::TooLong { max, got } => Localizable::new("showname-too-long")
                .with("max", *max)
                .with("got", *got),
        }
    }
}

/// Show
#[derive(Debug)]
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
}

#[cfg(test)]
mod test {
    use super::*;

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
            ShowNameError::TooLong {
                max: ShowName::MAX_BYTES,
                got: 129
            }
        ));
    }

    #[test]
    fn show_name_to_file_name_returns_compatible_names() {
        let names = [
            ("???", "untitled"),
            ("../../etc", "etc"),
            ("con", "con_"),
            ("Midsummer Night's Dream", "Midsummer_Nights_Dream"),
            ("Les Misérables", "Les_Misérables"),
            ("a / b", "a_b"),
        ];

        for (name, output) in names {
            assert_eq!(ShowName::new(name).unwrap().file_name(), output)
        }
    }
}
