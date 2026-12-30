//! This module handles file storage and serialization

use std::io::BufReader;
use std::{fs, io, path::Path};

use misrule_core::localize::{Localizable, Localize};
use serde::Serialize;
use serde::de::DeserializeOwned;
use thiserror::Error;

/// Writes struct with [`Serialize`] `value` to file at the [`Path`].
///
/// # Errors
///
/// Errors on io or serialization errors.
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), StorageError> {
    let kind = std::any::type_name::<T>();
    let json = serde_json::to_string_pretty(value).map_err(|e| StorageError::Serialization {
        file_type: kind.to_string(),
        source: e,
    })?;

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| StorageError::Path {
            path: parent.to_string_lossy().to_string(),
            source: e,
        })?;
    }

    fs::write(path, json).map_err(|e| StorageError::Write {
        path: path.to_string_lossy().to_string(),
        source: e,
    })?;

    Ok(())
}

/// Read JSON file from [`Path`] returning `T:Deserialize` struct.
pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T, StorageError> {
    let kind = std::any::type_name::<T>();

    let file = fs::File::open(path).map_err(|e| StorageError::Read {
        path: path.to_string_lossy().to_string(),
        source: e,
    })?;

    let reader = BufReader::new(file);

    serde_json::from_reader(reader).map_err(|e| StorageError::Serialization {
        file_type: kind.to_string(),
        source: e,
    })
}

/// Storage related errors
#[derive(Debug, Error)]
pub enum StorageError {
    /// IO errors during path operation.
    #[error("Could not create '{path}': {source} ")]
    Path {
        /// The path provided for the operation
        path: String,
        /// Original [`std::io::Error`]
        #[source]
        source: io::Error,
    },
    /// IO Write error
    #[error("Error writing {path}: {source} ")]
    Write {
        /// The path to the file.
        path: String,
        /// Original [`std::io::Error`]
        #[source]
        source: io::Error,
    },
    /// IO Read error
    #[error("Error reading {path}: {source} ")]
    Read {
        /// The path to the file
        path: String,
        /// Original [`std::io::Error`]
        #[source]
        source: io::Error,
    },
    #[error("Serialization error occurred for {file_type}: {source}")]
    /// `serde_json` errors
    Serialization {
        /// The type of file being serialized or deserialized
        file_type: String,
        /// Original [`serde_json::Error`]
        #[source]
        source: serde_json::Error,
    },
}

impl Localize for StorageError {
    fn message(&self) -> Localizable {
        match self {
            Self::Path { path, source } => Localizable::new("storage-error-path")
                .with("path", path.as_str())
                .with("source", source.to_string()),
            Self::Write { path, source } => Localizable::new("storage-error-write")
                .with("path", path.as_str())
                .with("source", source.to_string()),
            Self::Read { path, source } => Localizable::new("storage-error-read")
                .with("path", path.as_str())
                .with("source", source.to_string()),
            Self::Serialization { file_type, source } => {
                Localizable::new("storage-error-serialization")
                    .with("file_type", file_type.as_str())
                    .with("source", source.to_string())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    #[derive(Debug, Serialize, Deserialize)]
    struct TestFile {
        pub name: String,
    }

    #[test]
    fn write_rejects_empty_path() {
        let file = TestFile {
            name: "Test".to_string(),
        };

        let error = write_json(Path::new(""), &file).unwrap_err();

        assert!(
            matches!(&error, StorageError::Write { path, ..} if path.is_empty()),
            "got {error:?}"
        );
    }

    #[test]
    fn write_reports_uncreatable_path() {
        let root = tempfile::tempdir().unwrap();
        let blocker = root.path().join("blocker");
        fs::write(&blocker, "").unwrap();

        let file = TestFile {
            name: "Test".to_string(),
        };
        let error = write_json(&blocker.join("file.json"), &file).unwrap_err();

        assert!(matches!(error, StorageError::Path { .. }), "got {error:?}");
    }

    #[test]
    fn read_fails_on_missing_file() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("test.json");
        let error = read_json::<TestFile>(&path).unwrap_err();

        assert!(matches!(error, StorageError::Read { .. }), "got {error:?})");
    }

    #[test]
    fn read_write_round_trip() {
        let root = tempfile::tempdir().unwrap();
        let file = TestFile {
            name: "Test File".to_string(),
        };

        let path = root.path().join("filedir").join("file.json");

        write_json(&path, &file).unwrap();
        let read = read_json::<TestFile>(&path).unwrap();
        assert_eq!(read.name, "Test File".to_string());
    }
}
