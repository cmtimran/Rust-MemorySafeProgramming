use std::convert::TryFrom;
use std::fmt;

// ============================================================================
// TECHNIQUE 1: Error Handling
// Custom Error enum implementing std::fmt::Display and std::error::Error
// ============================================================================
#[derive(Debug, PartialEq)]
pub enum GradeError {
    InvalidFormat(String),
    InvalidScore(u32),
    EmptyList,
}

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

impl std::error::Error for GradeError {}

// ============================================================================
// DOMAIN STRUCT
// ============================================================================
#[derive(Debug, Clone, PartialEq)]
pub struct StudentRecord {
    pub name: String,
    pub score: u32,
}

// ============================================================================
// TECHNIQUE 2: Declarative Macros (macro_rules!)
// A macro to conveniently construct a StudentRecord
// ============================================================================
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
// TECHNIQUE 3: Safe Type Conversions (TryFrom and TryInto traits)
// Converting raw string slices (e.g. "Alice, 85") safely into StudentRecord
// ============================================================================
impl TryFrom<&str> for StudentRecord {
    type Error = GradeError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<&str> = value.split(',').map(|s| s.trim()).collect();
        if parts.len() != 2 {
            return Err(GradeError::InvalidFormat(value.to_string()));
        }

        let name = parts[0].to_string();
        if name.is_empty() {
            return Err(GradeError::InvalidFormat(
                "Name cannot be empty".to_string(),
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

// ============================================================================
// TECHNIQUE 4: Custom Trait Implementation
// Demonstrating traits and polymorphism with method implementation
// ============================================================================
pub trait GradeReport {
    fn letter_grade(&self) -> &'static str;
    fn summary(&self) -> String;
}

impl GradeReport for StudentRecord {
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

    fn summary(&self) -> String {
        format!("{:<10} | Score: {:>3} | Grade: {}", self.name, self.score, self.letter_grade())
    }
}

// ============================================================================
// TECHNIQUE 5: Higher Order Functions (HOF) & Closures
// Functions accepting closures as arguments, and iterator combinators
// ============================================================================
pub fn filter_students<F>(students: &[StudentRecord], predicate: F) -> Vec<&StudentRecord>
where
    F: Fn(&StudentRecord) -> bool,
{
    students.iter().filter(|s| predicate(s)).collect()
}

/// Calculates class average score using closure and fold HOF
pub fn calculate_average(students: &[StudentRecord]) -> Result<f64, GradeError> {
    if students.is_empty() {
        return Err(GradeError::EmptyList);
    }
    // Using closure `|acc, s| acc + s.score` in fold (Higher Order Function)
    let total: u32 = students.iter().fold(0, |acc, s| acc + s.score);
    Ok(total as f64 / students.len() as f64)
}

// ============================================================================
// MAIN APPLICATION
// ============================================================================
fn main() {
    println!("=================================================================");
    println!("          STUDENT GRADE TRACKER - ASSIGNMENT 1 DEMO              ");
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

    for raw in &test_inputs {
        match StudentRecord::try_from(*raw) {
            Ok(s) => println!("  [OK] Valid input parsed -> {} ({})", s.name, s.score),
            Err(e) => println!("  [HANDLED ERROR] For '{}' -> {}", raw, e),
        }
    }

    // Demonstrating EmptyList error variant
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

    for raw in &valid_records {
        let student = StudentRecord::try_from(*raw).expect("Expected valid student");
        println!("  [TryFrom] Successfully converted: '{}' -> {:?}", raw, student);
        student_list.push(student);
    }

    // Demonstrating standard library blanket `TryInto` implementation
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

    // Passing predicate closure |s| s.score >= 50
    let passed = filter_students(&student_list, |s| s.score >= 50);
    println!("Passed Students (Score >= 50, filtered via closure):");
    for s in &passed {
        println!("  - {:<10} (Score: {})", s.name, s.score);
    }

    // Passing predicate closure |s| s.score < 50
    let failed = filter_students(&student_list, |s| s.score < 50);
    println!("\nFailed Students (Score < 50, filtered via closure):");
    for s in &failed {
        println!("  - {:<10} (Score: {})", s.name, s.score);
    }

    // Fold HOF with accumulator closure for average
    match calculate_average(&student_list) {
        Ok(avg) => println!("\nClass Average (calculated with fold HOF & closure): {:.2}", avg),
        Err(err) => println!("Error calculating average: {err}"),
    }

    // Top student found using max_by_key HOF and closure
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

    while let Some(student) = review_queue.pop() {
        // Pattern matching with `if let`
        if let "A" = student.letter_grade() {
            println!("  [HONOR ROLL] {} scored an A ({} points)!", student.name, student.score);
        } else {
            println!("  [REVIEWED]   {} - {}", student.name, student.letter_grade());
        }
    }
    println!("Review queue is now completely drained: review_queue.is_empty() = {}\n", review_queue.is_empty());

    println!("=================================================================");
    println!("              ALL ASSIGNMENT 1 TECHNIQUES DEMONSTRATED           ");
    println!("=================================================================");
}

// ============================================================================
// COMPREHENSIVE UNIT TESTS
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_handling_invalid_format() {
        let result = StudentRecord::try_from("NoCommaHere");
        assert!(matches!(result, Err(GradeError::InvalidFormat(_))));
    }

    #[test]
    fn test_error_handling_invalid_score() {
        let result = StudentRecord::try_from("Bob, 120");
        assert_eq!(result, Err(GradeError::InvalidScore(120)));
    }

    #[test]
    fn test_error_handling_empty_list() {
        let empty: Vec<StudentRecord> = Vec::new();
        assert_eq!(calculate_average(&empty), Err(GradeError::EmptyList));
    }

    #[test]
    fn test_try_from_valid() {
        let result = StudentRecord::try_from("Alice, 85");
        assert!(result.is_ok());
        let student = result.unwrap();
        assert_eq!(student.name, "Alice");
        assert_eq!(student.score, 85);
    }

    #[test]
    fn test_try_into_valid() {
        let raw = "Frank, 74";
        let student: Result<StudentRecord, GradeError> = raw.try_into();
        assert!(student.is_ok());
        assert_eq!(student.unwrap().score, 74);
    }

    #[test]
    fn test_macro_student() {
        let st = student!("Grace", 88);
        assert_eq!(st.name, "Grace");
        assert_eq!(st.score, 88);
    }

    #[test]
    fn test_closures_and_hof() {
        let list = vec![student!("A", 80), student!("B", 40)];
        let passed = filter_students(&list, |s| s.score >= 50);
        assert_eq!(passed.len(), 1);
        assert_eq!(passed[0].name, "A");

        let avg = calculate_average(&list).unwrap();
        assert_eq!(avg, 60.0);
    }

    #[test]
    fn test_custom_trait_letter_grade() {
        let s_a = student!("Top", 95);
        let s_f = student!("Low", 30);
        assert_eq!(s_a.letter_grade(), "A");
        assert_eq!(s_f.letter_grade(), "F (Fail)");
    }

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
