//! Domain models for the Student Grade Tracker application.
//!
//! Demonstrates:
//! - **Technique 3: Safe Type Conversions (`TryFrom` & `TryInto`)**
//! - **Technique 4: Custom Trait Implementation (`GradeReport` & `Exportable`)**
//! - **Technique: Operator Overloading & Natural Ordering (`Ord`, `PartialOrd`)**

use crate::errors::GradeError;
use crate::traits::{Exportable, GradeReport};
use eframe::egui::Color32;
use std::cmp::Ordering;
use std::convert::TryFrom;

/// Represents a single student record with an exam score.
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct StudentRecord {
    pub name: String,
    pub score: u32,
}

impl StudentRecord {
    /// Creates a new `StudentRecord` directly from primitive components.
    pub fn new(name: impl Into<String>, score: u32) -> Result<Self, GradeError> {
        let name_str = name.into();
        let trimmed = name_str.trim();
        if trimmed.is_empty() {
            return Err(GradeError::InvalidFormat("Student name cannot be empty".to_string()));
        }
        if score > 100 {
            return Err(GradeError::InvalidScore(score));
        }
        Ok(Self {
            name: trimmed.to_string(),
            score,
        })
    }
}

// ============================================================================
// TECHNIQUE: Natural Ordering and Operator Comparison
// Ordering by score descending first, then by name alphabetically ascending
// ============================================================================
impl Ord for StudentRecord {
    fn cmp(&self, other: &Self) -> Ordering {
        // High scores take precedence (descending)
        other.score.cmp(&self.score).then_with(|| self.name.cmp(&other.name))
    }
}

impl PartialOrd for StudentRecord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// ============================================================================
// TECHNIQUE 3: Safe Type Conversions (TryFrom & TryInto Traits)
// Safely parses raw strings (e.g. "Alice, 85") with bounds checks and validation
// ============================================================================
impl TryFrom<&str> for StudentRecord {
    type Error = GradeError;

    /// Safely parses a "Name, Score" string into a validated `StudentRecord`.
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<&str> = value.split(',').map(|s| s.trim()).collect();
        if parts.len() != 2 {
            return Err(GradeError::InvalidFormat(value.to_string()));
        }

        let name = parts[0].to_string();
        if name.is_empty() {
            return Err(GradeError::InvalidFormat(
                "Student name cannot be empty".to_string(),
            ));
        }

        let score: u32 = parts[1]
            .parse()
            .map_err(|_| GradeError::InvalidFormat(value.to_string()))?;

        if score > 100 {
            return Err(GradeError::InvalidScore(score));
        }

        Ok(StudentRecord { name, score })
    }
}

// Blanket TryFrom<String> delegating to TryFrom<&str>
impl TryFrom<String> for StudentRecord {
    type Error = GradeError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::try_from(value.as_str())
    }
}

// ============================================================================
// TECHNIQUE 4: Custom Trait Implementation (GradeReport)
// ============================================================================
impl GradeReport for StudentRecord {
    /// Maps score ranges to letter grades using inclusive range patterns (`..=`)
    fn letter_grade(&self) -> &'static str {
        match self.score {
            90..=100 => "A",
            80..=89 => "B",
            70..=79 => "C",
            60..=69 => "D",
            50..=59 => "E",
            _ => "F",
        }
    }

    /// Color mapping for visual grade badges in the GUI table
    fn grade_color(&self) -> Color32 {
        match self.score {
            90..=100 => Color32::from_rgb(46, 204, 113),  // Emerald Green (A)
            80..=89 => Color32::from_rgb(52, 152, 219),   // Peter River Blue (B)
            70..=79 => Color32::from_rgb(155, 89, 182),  // Amethyst Purple (C)
            60..=69 => Color32::from_rgb(241, 196, 15),  // Sunflower Yellow (D)
            50..=59 => Color32::from_rgb(230, 126, 34),  // Carrot Orange (E)
            _ => Color32::from_rgb(231, 76, 60),         // Alizarin Red (F)
        }
    }

    /// Pass threshold evaluation (>= 50 points)
    fn is_passed(&self) -> bool {
        self.score >= 50
    }

    /// Formats student summary with aligned columns
    fn summary(&self) -> String {
        format!("{:<15} | Score: {:>3} | Grade: {:<2} | Status: {}",
            self.name,
            self.score,
            self.letter_grade(),
            if self.is_passed() { "PASS" } else { "FAIL" }
        )
    }
}

// ============================================================================
// Exportable Trait Implementation for CSV serialization
// ============================================================================
impl Exportable for StudentRecord {
    fn to_csv_record(&self) -> String {
        format!("{},{}", self.name, self.score)
    }
}

// ============================================================================
// TECHNIQUE: Phantom Type Parameters (std::marker::PhantomData)
// Enforces compile-time Typestate validation without any runtime memory cost.
// ============================================================================
use std::marker::PhantomData;

/// Compile-time marker representing an unverified student record
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unverified;

/// Compile-time marker representing a validated student record
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verified;

/// Student record wrapper demonstrating Phantom Type Parameters.
/// Tracks validation state at compile time; `size_of::<PhantomData<T>>()` is always 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedStudent<State = Verified> {
    pub name: String,
    pub score: u32,
    _state: PhantomData<State>,
}

impl ValidatedStudent<Unverified> {
    /// Constructs an unverified student record candidate
    pub fn new_unverified(name: impl Into<String>, score: u32) -> Self {
        Self {
            name: name.into(),
            score,
            _state: PhantomData,
        }
    }

    /// Validates domain constraints and transitions state from `Unverified` to `Verified`
    pub fn verify(self) -> Result<ValidatedStudent<Verified>, GradeError> {
        let record = StudentRecord::new(&self.name, self.score)?;
        Ok(ValidatedStudent {
            name: record.name,
            score: record.score,
            _state: PhantomData,
        })
    }
}

impl ValidatedStudent<Verified> {
    /// Converts verified record into a standard `StudentRecord`
    pub fn into_record(self) -> StudentRecord {
        StudentRecord {
            name: self.name,
            score: self.score,
        }
    }
}
