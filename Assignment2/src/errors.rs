//! Custom Error Handling module for Student Grade Tracker.
//!
//! Demonstrates **Technique 1: Custom Error Handling** with custom error enum,
//! Display implementation, std::error::Error trait integration, and From trait conversions.

use std::fmt;
use std::io;

/// Custom error type representing domain errors in student grade tracking and persistence.
#[derive(Debug, Clone, PartialEq)]
pub enum GradeError {
    /// String input does not match the expected "Name, Score" format or name is empty.
    InvalidFormat(String),
    /// Score is not within the valid range [0, 100].
    InvalidScore(u32),
    /// Statistical calculation requested on an empty student collection.
    EmptyList,
    /// File input/output or persistence failure.
    IoError(String),
}

// User-friendly error message formatting for GUI banners, logs, and CLI output
impl fmt::Display for GradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat(raw) => {
                write!(f, "Invalid format: '{raw}'. Expected 'Name, Score'")
            }
            Self::InvalidScore(score) => {
                write!(
                    f,
                    "Invalid score: {score}. Score must be between 0 and 100."
                )
            }
            Self::EmptyList => write!(f, "Student list is empty! No statistics available."),
            Self::IoError(details) => write!(f, "I/O Storage Error: {details}"),
        }
    }
}

// Integrates GradeError with Rust's standard error reporting ecosystem
impl std::error::Error for GradeError {}

// Automatically converts std::io::Error into GradeError::IoError (Technique: Trait conversion via From)
impl From<io::Error> for GradeError {
    fn from(err: io::Error) -> Self {
        GradeError::IoError(err.to_string())
    }
}
