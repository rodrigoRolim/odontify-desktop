use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum RepositoryError {
    NotFound,
    AlreadyExists,
    Database(String),
    Validation(String),
}

impl fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RepositoryError::NotFound => {
                write!(f, "Patient not found")
            }

            RepositoryError::AlreadyExists => {
                write!(f, "Patient already exist!")
            }

            RepositoryError::Database(message) => {
                write!(f, "Database error: {}", message)
            }

            RepositoryError::Validation(message) => {
                write!(f, "Validation: {}", message)
            }
        }
    }
}
