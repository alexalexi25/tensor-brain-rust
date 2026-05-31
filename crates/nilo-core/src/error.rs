/// Centralized Error Handling Module
/// Provides consistent error types across the workspace
use std::fmt;

#[derive(Debug)]
pub enum NiloError {
    ConfigError(String),
    RuntimeError(String),
    MemoryError(String),
    ComputeError(String),
    IOError(String),
    SerializationError(String),
    TimeoutError,
    InvalidState(String),
    External(String),
}

impl fmt::Display for NiloError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NiloError::ConfigError(msg) => write!(f, "Configuration Error: {}", msg),
            NiloError::RuntimeError(msg) => write!(f, "Runtime Error: {}", msg),
            NiloError::MemoryError(msg) => write!(f, "Memory Error: {}", msg),
            NiloError::ComputeError(msg) => write!(f, "Computation Error: {}", msg),
            NiloError::IOError(msg) => write!(f, "IO Error: {}", msg),
            NiloError::SerializationError(msg) => write!(f, "Serialization Error: {}", msg),
            NiloError::TimeoutError => write!(f, "Operation Timeout"),
            NiloError::InvalidState(msg) => write!(f, "Invalid State: {}", msg),
            NiloError::External(msg) => write!(f, "External Error: {}", msg),
        }
    }
}

impl std::error::Error for NiloError {}

pub type NiloResult<T> = Result<T, NiloError>;

pub trait ErrorContext<T> {
    fn context(self, msg: &str) -> NiloResult<T>;
}

impl<T, E> ErrorContext<T> for Result<T, E>
where
    E: std::error::Error,
{
    fn context(self, msg: &str) -> NiloResult<T> {
        self.map_err(|e| NiloError::External(format!("{}: {}", msg, e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = NiloError::ConfigError("invalid config".to_string());
        assert_eq!(err.to_string(), "Configuration Error: invalid config");
    }

    #[test]
    fn test_error_types() {
        let _ = NiloError::MemoryError("OOM".to_string());
        let _ = NiloError::TimeoutError;
        let _ = NiloError::InvalidState("bad state".to_string());
    }
}
