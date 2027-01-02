//! This module handles file storage and serialization

use std::sync::LazyLock;
use std::{fs, io, path::Path};

use jsonschema::Validator;
use misrule_core::localize::{Localizable, Localize};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;

/// Show format version with associated JSON schema validation per file type.
#[derive(Debug)]
pub struct ShowFormat {
    /// Show Format Version (increment on any underlying schema change)
    pub version: u32,
    /// Schema validator for `show.json`
    pub show: LazyLock<Validator>,
}

/// Compile schema file into [`Validator`]
pub static SHOW_FORMAT: ShowFormat = ShowFormat {
    version: 1,
    show: LazyLock::new(|| compile(include_str!("../schemas/show.v1.json"))),
};

fn compile(schema: &str) -> Validator {
    let schema: Value = serde_json::from_str(schema).expect("embedded schema should be valid JSON");
    jsonschema::validator_for(&schema).expect("embedded schema should be a valid JSON schema")
}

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

fn read_value(path: &Path) -> Result<Value, StorageError> {
    let bytes = fs::read(path).map_err(|source| StorageError::Read {
        path: path.to_string_lossy().to_string(),
        source,
    })?;

    serde_json::from_slice(&bytes).map_err(|source| StorageError::Serialization {
        file_type: path.to_string_lossy().to_string(),
        source,
    })
}

fn from_valid_value<T: DeserializeOwned>(
    path: &Path,
    value: Value,
    validator: &Validator,
) -> Result<T, StorageError> {
    validate(path, &value, validator)?;

    serde_json::from_value(value).map_err(|source| StorageError::Serialization {
        file_type: std::any::type_name::<T>().to_string(),
        source,
    })
}

fn validate(path: &Path, value: &Value, validator: &Validator) -> Result<(), StorageError> {
    let violations: Vec<SchemaViolation> = validator
        .iter_errors(value)
        .map(|source| SchemaViolation {
            location: source.instance_path().to_string(),
            reason: source.to_string(),
        })
        .collect();

    if violations.is_empty() {
        Ok(())
    } else {
        Err(StorageError::Schema {
            path: path.to_string_lossy().to_string(),
            violations,
        })
    }
}
/// Read JSON file from [`Path`] returning `T:Deserialize` struct.
pub fn read_json<T: DeserializeOwned>(
    path: &Path,
    validator: &Validator,
) -> Result<T, StorageError> {
    from_valid_value(path, read_value(path)?, validator)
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
    /// JSON Schema validation error.
    #[error("{path} does not match its schema, problems found: {}", .violations.len())]
    Schema {
        /// Path to the file.
        path: String,
        /// All problems detected.
        violations: Vec<SchemaViolation>,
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
            Self::Schema { path, violations } => Localizable::new("storage-error-schema")
                .with("path", path.as_str())
                .with("count", violations.len())
                .with(
                    "violations",
                    violations
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join("\n"),
                ),
        }
    }
}

/// Violation reported during schema validation with location and reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaViolation {
    /// Where in the file the problem is.
    pub location: String,
    /// What is wrong, in English, as worded by `jsonschema`.
    pub reason: String,
}

impl std::fmt::Display for SchemaViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let location = if self.location.is_empty() {
            "/"
        } else {
            &self.location
        };
        write!(f, "{location}: {}", self.reason)
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    use super::*;

    fn test_validator() -> Validator {
        compile(
            r#"{
                "type": "object",
                "properties": { "name": { "type": "string"}},
                "required": ["name"],
                "additionalProperties": false
            }"#,
        )
    }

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
        let error = read_json::<TestFile>(&path, &test_validator()).unwrap_err();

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
        let read = read_json::<TestFile>(&path, &test_validator()).unwrap();
        assert_eq!(read.name, "Test File".to_string());
    }

    #[test]
    fn read_reports_every_schema_violation() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("test.json");
        fs::write(&path, r#"{ "name": 5, "nmae": "test"}"#).unwrap();

        let error = read_json::<TestFile>(&path, &test_validator()).unwrap_err();

        let StorageError::Schema { violations, .. } = error else {
            panic!("got {error:?}");
        };

        assert_eq!(violations.len(), 2, "got {violations:?}");
        assert!(violations.iter().any(|v| v.location == "/name"));
    }
}
