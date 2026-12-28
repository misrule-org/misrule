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
                .with("min", *got),
        }
    }
}

/// Show
#[derive(Debug)]
pub struct Show {
    name: ShowName,
}

impl Show {
    /// Returns Result with [`Show`] or [`Error`] if name is invalid.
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

    // #[test]
    // fn show_name_respects_max_bytes() {
    //     let valid_names = ["Merchant of Venice", "Hamlet", "123456-78900_"];
    //
    //     for name in valid_names {
    //         assert!()
    //     }
    // }
}
