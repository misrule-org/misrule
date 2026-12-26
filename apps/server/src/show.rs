//! The show is the core of the server, the central point of
//! truth and connection.

use crate::error::Error;

/// Show
#[derive(Debug)]
pub struct Show {
    name: Box<str>,
}

impl Show {
    /// Returns Result with [`Show`] or [`Error`] if name is invalid.
    pub fn new(name: &str) -> Result<Self, Error> {
        if name.is_empty() || name.contains(' ') {
            return Err(Error::InvalidName);
        }

        Ok(Show { name: name.into() })
    }

    /// Returns the show's name.
    pub fn get_name(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn create_new_show_rejects_invalid_names() {
        let valid_name = "ValidShowName";
        assert!(Show::new(valid_name).is_ok());
        assert!(Show::new("Not Valid").is_err());
        assert!(Show::new("").is_err());
    }
}
