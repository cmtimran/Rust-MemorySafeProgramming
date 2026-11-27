//! Statistical calculations and higher-order functional utilities.
//!
//! Demonstrates:
//! - **Technique 5: Higher-Order Functions (HOF) & Closures**
//! - **Technique: Generics with Trait Bounds (`T: GradeReport`)**

use crate::errors::GradeError;
use crate::models::StudentRecord;
use crate::traits::GradeReport;

/// Higher-order function that filters student records based on a closure predicate `F`.
pub fn filter_students<F>(students: &[StudentRecord], predicate: F) -> Vec<&StudentRecord>
where
    F: Fn(&StudentRecord) -> bool,
{
    students.iter().filter(|s| predicate(s)).collect()
}

/// Computes class average score using closure accumulator inside `.fold()` HOF.
pub fn calculate_average(students: &[StudentRecord]) -> Result<f64, GradeError> {
    if students.is_empty() {
        return Err(GradeError::EmptyList);
    }
    // Closure `|acc, s| acc + s.score` used inside fold
    let total: u32 = students.iter().fold(0, |acc, s| acc + s.score);
    Ok(total as f64 / students.len() as f64)
}

/// Computes class median score using sorting and iterator indexing.
pub fn calculate_median(students: &[StudentRecord]) -> Result<f64, GradeError> {
    if students.is_empty() {
        return Err(GradeError::EmptyList);
    }
    let mut scores: Vec<u32> = students.iter().map(|s| s.score).collect();
    scores.sort_unstable();

    let mid = scores.len() / 2;
    if scores.len() % 2 == 0 {
        Ok((scores[mid - 1] + scores[mid]) as f64 / 2.0)
    } else {
        Ok(scores[mid] as f64)
    }
}

/// Computes class population standard deviation using mean and closure accumulator in `.fold()`.
pub fn calculate_std_deviation(students: &[StudentRecord]) -> Result<f64, GradeError> {
    if students.is_empty() {
        return Err(GradeError::EmptyList);
    }
    let mean = calculate_average(students)?;
    let variance: f64 = students
        .iter()
        .fold(0.0, |acc, s| {
            let diff = s.score as f64 - mean;
            acc + (diff * diff)
        })
        / students.len() as f64;
    Ok(variance.sqrt())
}

/// Calculates Z-score (standard score) for an individual student relative to class distribution.
pub fn calculate_z_score(score: u32, mean: f64, std_dev: f64) -> f64 {
    if std_dev < 1e-6 {
        0.0
    } else {
        (score as f64 - mean) / std_dev
    }
}

/// Computes frequency count for each letter grade: [A, B, C, D, E, F].
pub fn grade_distribution(students: &[StudentRecord]) -> [usize; 6] {
    let mut distribution = [0usize; 6];
    for s in students {
        match s.letter_grade() {
            "A" => distribution[0] += 1,
            "B" => distribution[1] += 1,
            "C" => distribution[2] += 1,
            "D" => distribution[3] += 1,
            "E" => distribution[4] += 1,
            _ => distribution[5] += 1,
        }
    }
    distribution
}

/// Finds top performing student using iterator combinator `.max_by_key()`.
pub fn find_top_performer(students: &[StudentRecord]) -> Option<&StudentRecord> {
    students.iter().max_by_key(|s| s.score)
}

/// Finds lowest performing student using iterator combinator `.min_by_key()`.
pub fn find_lowest_performer(students: &[StudentRecord]) -> Option<&StudentRecord> {
    students.iter().min_by_key(|s| s.score)
}

// ============================================================================
// TECHNIQUE: Generics with Trait Bounds
// Generic formatter functioning over any collection implementing GradeReport
// ============================================================================
pub fn format_class_summary<T: GradeReport>(records: &[T]) -> String {
    if records.is_empty() {
        return "No records available.".to_string();
    }
    let mut output = String::new();
    for (i, item) in records.iter().enumerate() {
        output.push_str(&format!("[#{:>2}] {}\n", i + 1, item.summary()));
    }
    output
}

// ============================================================================
// TECHNIQUE: Arc (Atomically Reference Counted Pointer)
// Enables zero-copy, thread-safe concurrent sharing of class records.
// ============================================================================
use std::sync::Arc;

/// Thread-safe class summary snapshot demonstrating Arc.
/// Allows concurrent worker threads or UI views to read student rosters safely.
#[derive(Debug, Clone)]
pub struct ThreadSafeRoster {
    pub roster: Arc<Vec<StudentRecord>>,
    pub average: f64,
}

impl ThreadSafeRoster {
    /// Creates a new thread-safe roster snapshot wrapped in an Arc pointer
    pub fn new(students: &[StudentRecord]) -> Result<Self, GradeError> {
        let average = calculate_average(students)?;
        Ok(Self {
            roster: Arc::new(students.to_vec()),
            average,
        })
    }

    /// Clones the internal Arc pointer cheaply (O(1) atomic ref-count increment)
    pub fn clone_roster_ref(&self) -> Arc<Vec<StudentRecord>> {
        Arc::clone(&self.roster)
    }

    /// Returns the active strong reference count of the Arc
    pub fn ref_count(&self) -> usize {
        Arc::strong_count(&self.roster)
    }
}
