use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("Invalid Show Name, cannot be blank or longer than 64 characters.")]
    InvalidName,
}
