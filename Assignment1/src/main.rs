use std::convert::TryFrom;
use std::fmt;

// ============================================================================
// TECHNIQUE 1: Custom Error Handling
// Custom error enum implementing std::fmt::Display and std::error::Error
// ============================================================================

/// Represents errors that can occur during student record parsing or statistics calculation.
#[derive(Debug, PartialEq)]
pub enum GradeError {
    /// Input string did not follow "Name, Score" format or name was empty.
    InvalidFormat(String),
    /// Score is outside the valid range [0, 100].
    InvalidScore(u32),
    /// Operation cannot be performed on an empty student collection.
    EmptyList,
}

// Implement Display for user-friendly error formatting
impl fmt::Display for GradeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFormat(raw) => {
                write!(f, "Invalid format: '{raw}'. Expected format: 'Name, Score'")
            }
            Self::InvalidScore(score) => {
                write!(
                    f,
                    "Invalid score: {score}. Score must be between 0 and 100."
                )
            }
            Self::EmptyList => write!(f, "Student list is empty! Cannot compute statistics."),
        }
    }
}

// Implement standard Error trait to integrate with Rust's error handling ecosystem
impl std::error::Error for GradeError {}

// ============================================================================
// DOMAIN MODEL: StudentRecord
// ============================================================================

/// Represents a student with their validated name and exam score.
#[derive(Debug, Clone, PartialEq)]
pub struct StudentRecord {
    pub name: String,
    pub score: u32,
}

// ============================================================================
// TECHNIQUE 2: Declarative Macros (macro_rules!)
// Provides ergonomic and boilerplate-free instantiation of StudentRecord
// ============================================================================

/// Macro to conveniently create a `StudentRecord` from expressions.
/// Example: `student!("Grace", 88)` expands to `StudentRecord { name: "Grace".to_string(), score: 88 }`
#[macro_export]
macro_rules! student {
    ($name:expr, $score:expr) => {
        $crate::StudentRecord {
            name: $name.to_string(),
            score: $score,
        }
    };
}

// ============================================================================
// TECHNIQUE 3: Safe Type Conversions (TryFrom & TryInto Traits)
// Safely parses raw strings (e.g., "Alice, 85") with validation and bounds checks
// ============================================================================

impl TryFrom<&str> for StudentRecord {
    type Error = GradeError;

    /// Parses a "Name, Score" string into a validated `StudentRecord`.
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        // Split on comma and trim whitespace around tokens
        let parts: Vec<&str> = value.split(',').map(|s| s.trim()).collect();
        if parts.len() != 2 {
            return Err(GradeError::InvalidFormat(value.to_string()));
        }

        // Validate non-empty student name
        let name = parts[0].to_string();
        if name.is_empty() {
            return Err(GradeError::InvalidFormat(
                "Name cannot be empty".to_string(),
            ));
        }

        // Parse score to u32, mapping standard ParseIntError into GradeError::InvalidFormat
        let score: u32 = parts[1]
            .parse()
            .map_err(|_| GradeError::InvalidFormat(value.to_string()))?;

        // Domain validation: score must not exceed 100
        if score > 100 {
            return Err(GradeError::InvalidScore(score));
        }

        Ok(StudentRecord { name, score })
    }
}

// ============================================================================
// TECHNIQUE 4: Custom Trait Implementation (GradeReport)
// Demonstrates traits, polymorphism, and range-based pattern matching
// ============================================================================

/// Trait defining academic reporting capabilities for student records.
pub trait GradeReport {
    /// Returns the letter grade ("A", "B", "C", "D", "E (Pass)", "F (Fail)")
    fn letter_grade(&self) -> &'static str;

    /// Formats a clean summary line for tabular console output
    fn summary(&self) -> String;
}

impl GradeReport for StudentRecord {
    /// Maps numeric score to letter grade using pattern matching on inclusive ranges (`..=`)
    fn letter_grade(&self) -> &'static str {
        match self.score {
            90..=100 => "A",
            80..=89 => "B",
            70..=79 => "C",
            60..=69 => "D",
            50..=59 => "E (Pass)",
            _ => "F (Fail)",
        }
    }

    /// Formats student summary with aligned columns
    fn summary(&self) -> String {
        format!("{:<10} | Score: {:>3} | Grade: {}", self.name, self.score, self.letter_grade())
    }
}

// ============================================================================
// TECHNIQUE 5: Higher-Order Functions (HOF) & Closures
// Generic functions accepting closure predicates and iterator combinators
// ============================================================================

/// Higher-order function that filters students using a caller-provided closure predicate `F`.
pub fn filter_students<F>(students: &[StudentRecord], predicate: F) -> Vec<&StudentRecord>
where
    F: Fn(&StudentRecord) -> bool,
{
    // Uses iterator combinator .filter() with the closure predicate
    students.iter().filter(|s| predicate(s)).collect()
}

/// Computes class average score using closure accumulator inside `.fold()` HOF.
pub fn calculate_average(students: &[StudentRecord]) -> Result<f64, GradeError> {
    // Return custom error if list is empty
    if students.is_empty() {
        return Err(GradeError::EmptyList);
    }

    // Fold Higher-Order Function with closure accumulator: `|acc, s| acc + s.score`
    let total: u32 = students.iter().fold(0, |acc, s| acc + s.score);
    Ok(total as f64 / students.len() as f64)
}

// ============================================================================
// MAIN APPLICATION (Console Demonstrations)
// ============================================================================
fn main() {
    println!("=================================================================");
    println!("          STUDENT GRADE TRACKER - ASSIGNMENT 1              ");
    println!("=================================================================\n");

    let mut student_list: Vec<StudentRecord> = Vec::new();

    // ------------------------------------------------------------------------
    // [DEMONSTRATION 1] Custom Error Handling
    // ------------------------------------------------------------------------
    println!("[1] Demonstrating Custom Error Handling (GradeError enum & Display)");
    println!("-----------------------------------------------------------------");
    let test_inputs = vec![
        "ValidStudent, 82",
        "MissingCommaScore",
        "InvalidScoreStudent, 145",
        "NotANumber, abc",
    ];

    // Safe error handling via pattern matching on Result
    for raw in &test_inputs {
        match StudentRecord::try_from(*raw) {
            Ok(s) => println!("  [OK] Valid input parsed -> {} ({})", s.name, s.score),
            Err(e) => println!("  [HANDLED ERROR] For '{}' -> {}", raw, e),
        }
    }

    // Demonstrating EmptyList error variant on calculate_average
    let empty_vec: Vec<StudentRecord> = Vec::new();
    if let Err(e) = calculate_average(&empty_vec) {
        println!("  [HANDLED ERROR] Average on empty list -> {}\n", e);
    }

    // ------------------------------------------------------------------------
    // [DEMONSTRATION 2] TryFrom & TryInto Trait Conversions
    // ------------------------------------------------------------------------
    println!("[2] Demonstrating Type Conversions (TryFrom & TryInto Traits)");
    println!("-----------------------------------------------------------------");
    let valid_records = vec![
        "Alice, 85",
        "Bob, 42",
        "Charlie, 95",
        "David, 58",
    ];

    // Explicit TryFrom conversion
    for raw in &valid_records {
        let student = StudentRecord::try_from(*raw).expect("Expected valid student");
        println!("  [TryFrom] Successfully converted: '{}' -> {:?}", raw, student);
        student_list.push(student);
    }

    // Blanket standard library `TryInto` implementation (automatically available from TryFrom)
    let extra_str = "Frank, 74";
    let extra_student: Result<StudentRecord, GradeError> = extra_str.try_into();
    match extra_student {
        Ok(student) => {
            println!("  [TryInto] Successfully converted: '{}' -> {:?}", extra_str, student);
            student_list.push(student);
        }
        Err(e) => eprintln!("  [Error] Failed to convert: {}", e),
    }
    println!();

    // ------------------------------------------------------------------------
    // [DEMONSTRATION 3] Declarative Macros (macro_rules!)
    // ------------------------------------------------------------------------
    println!("[3] Demonstrating Declarative Macros (macro_rules!)");
    println!("-----------------------------------------------------------------");
    // Convenient struct creation via student! macro
    let macro_student_1 = student!("Grace", 88);
    let macro_student_2 = student!("Hannah", 91);
    println!("  Created record using student!(\"Grace\", 88): {:?}", macro_student_1);
    println!("  Created record using student!(\"Hannah\", 91): {:?}", macro_student_2);
    student_list.push(macro_student_1);
    student_list.push(macro_student_2);
    println!();

    // ------------------------------------------------------------------------
    // [DEMONSTRATION 4] Closures & Higher-Order Functions (HOF)
    // ------------------------------------------------------------------------
    println!("[4] Demonstrating Closures & Higher Order Functions (HOF)");
    println!("-----------------------------------------------------------------");

    // Passing predicate closure |s| s.score >= 50 to filter passed students
    let passed = filter_students(&student_list, |s| s.score >= 50);
    println!("Passed Students (Score >= 50, filtered via closure):");
    for s in &passed {
        println!("  - {:<10} (Score: {})", s.name, s.score);
    }

    // Passing predicate closure |s| s.score < 50 to filter failed students
    let failed = filter_students(&student_list, |s| s.score < 50);
    println!("\nFailed Students (Score < 50, filtered via closure):");
    for s in &failed {
        println!("  - {:<10} (Score: {})", s.name, s.score);
    }

    // Fold HOF with accumulator closure for average calculation
    match calculate_average(&student_list) {
        Ok(avg) => println!("\nClass Average (calculated with fold HOF & closure): {:.2}", avg),
        Err(err) => println!("Error calculating average: {err}"),
    }

    // Find top student using max_by_key HOF and key-extractor closure
    if let Some(top_student) = student_list.iter().max_by_key(|s| s.score) {
        println!("Top Performer (found via max_by_key closure): {} with score {}", top_student.name, top_student.score);
    }
    println!();

    // ------------------------------------------------------------------------
    // [DEMONSTRATION 5] Custom Trait Implementation (GradeReport)
    // ------------------------------------------------------------------------
    println!("[5] Demonstrating Custom Trait Implementation (GradeReport)");
    println!("-----------------------------------------------------------------");
    println!("Student Academic Report (using .summary() & .letter_grade() trait methods):");
    for s in &student_list {
        // Polymorphic call using GradeReport trait method
        println!("  {}", s.summary());
    }
    println!();

    // ------------------------------------------------------------------------
    // [DEMONSTRATION 6] Pattern Matching & Control Flow (while let & if let)
    // ------------------------------------------------------------------------
    println!("[6] Demonstrating Pattern Matching & Control Flow (while let & if let)");
    println!("-----------------------------------------------------------------");
    let mut review_queue = student_list.clone();
    println!("Processing student review queue sequentially using `while let Some(...)`:");

    // Sequential queue draining with while-let until None
    while let Some(student) = review_queue.pop() {
        // Refutable pattern matching using if-let
        if let "A" = student.letter_grade() {
            println!("  [HONOR ROLL] {} scored an A ({} points)!", student.name, student.score);
        } else {
            println!("  [REVIEWED]   {} - {}", student.name, student.letter_grade());
        }
    }
    println!("Review queue is now empty: review_queue.is_empty() = {}\n", review_queue.is_empty());
}

// ============================================================================
// COMPREHENSIVE UNIT TESTS (9 Tests Covering All Course Techniques)
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    // Test 1: Verifies InvalidFormat error detection
    #[test]
    fn test_error_handling_invalid_format() {
        let result = StudentRecord::try_from("NoCommaHere");
        assert!(matches!(result, Err(GradeError::InvalidFormat(_))));
    }

    // Test 2: Verifies score bounds check (> 100)
    #[test]
    fn test_error_handling_invalid_score() {
        let result = StudentRecord::try_from("Bob, 120");
        assert_eq!(result, Err(GradeError::InvalidScore(120)));
    }

    // Test 3: Verifies EmptyList error handling
    #[test]
    fn test_error_handling_empty_list() {
        let empty: Vec<StudentRecord> = Vec::new();
        assert_eq!(calculate_average(&empty), Err(GradeError::EmptyList));
    }

    // Test 4: Verifies TryFrom trait parsing valid input
    #[test]
    fn test_try_from_valid() {
        let result = StudentRecord::try_from("Alice, 85");
        assert!(result.is_ok());
        let student = result.unwrap();
        assert_eq!(student.name, "Alice");
        assert_eq!(student.score, 85);
    }

    // Test 5: Verifies standard library blanket TryInto conversion
    #[test]
    fn test_try_into_valid() {
        let raw = "Frank, 74";
        let student: Result<StudentRecord, GradeError> = raw.try_into();
        assert!(student.is_ok());
        assert_eq!(student.unwrap().score, 74);
    }

    // Test 6: Verifies student! declarative macro expansion
    #[test]
    fn test_macro_student() {
        let st = student!("Grace", 88);
        assert_eq!(st.name, "Grace");
        assert_eq!(st.score, 88);
    }

    // Test 7: Verifies higher-order functions and closures (filtering & fold)
    #[test]
    fn test_closures_and_hof() {
        let list = vec![student!("A", 80), student!("B", 40)];
        let passed = filter_students(&list, |s| s.score >= 50);
        assert_eq!(passed.len(), 1);
        assert_eq!(passed[0].name, "A");

        let avg = calculate_average(&list).unwrap();
        assert_eq!(avg, 60.0);
    }

    // Test 8: Verifies GradeReport trait and letter grade ranges
    #[test]
    fn test_custom_trait_letter_grade() {
        let s_a = student!("Top", 95);
        let s_f = student!("Low", 30);
        assert_eq!(s_a.letter_grade(), "A");
        assert_eq!(s_f.letter_grade(), "F (Fail)");
    }

    // Test 9: Verifies while-let pattern matching queue draining
    #[test]
    fn test_while_let_queue() {
        let mut queue = vec![student!("A", 80), student!("B", 90)];
        let mut count = 0;
        while let Some(_) = queue.pop() {
            count += 1;
        }
        assert_eq!(count, 2);
        assert!(queue.is_empty());
    }
}
