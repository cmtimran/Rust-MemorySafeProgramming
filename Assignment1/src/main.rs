use std::convert::TryFrom;
use std::fmt;

// ============================================================================
// TECHNIQUE 1: Error handling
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
                write!(f, "Invalid format: '{raw}'. Expected: 'Name, Score'")
            }
            Self::InvalidScore(score) => {
                write!(
                    f,
                    "Invalid score: {score}. Score must be between 0 and 100."
                )
            }
            Self::EmptyList => write!(f, "Student list is empty!"),
        }
    }
}

impl std::error::Error for GradeError {}

// ============================================================================
// DOMAIN STRUCT & MACRO
// ============================================================================
#[derive(Debug, Clone, PartialEq)]
pub struct StudentRecord {
    pub name: String,
    pub score: u32,
}

// TECHNIQUE (Bonus): macro_rules!
// A simple declarative macro to quickly create a StudentRecord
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
// TECHNIQUE 2: TryFrom and TryInto
// Converting a raw text string (e.g., "Alice, 85") into a StudentRecord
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
// TECHNIQUE 3 & 4: Higher Order Functions (HOF) & Closures
// Higher order function accepting a closure predicate `F: Fn(&StudentRecord) -> bool`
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
    println!("====================================================");
    println!("     SIMPLE STUDENT GRADE TRACKER (ASSIGNMENT 1)    ");
    println!("====================================================\n");

    // 1. Using `TryFrom` and `TryInto` to parse raw student strings
    println!("--- [1] Demonstrating TryFrom & TryInto ---");
    let raw_inputs = vec![
        "Alice, 85",
        "Bob, 42",
        "Charlie, 95",
        "David, 58",
        "InvalidFormatNoComma",
        "Eva, 150", // Invalid score (> 100)
    ];

    let mut student_list: Vec<StudentRecord> = Vec::new();

    for raw in &raw_inputs {
        // Technique: TryFrom conversion with Error handling
        match StudentRecord::try_from(*raw) {
            Ok(student) => {
                println!(
                    "  [SUCCESS] Parsed: {} with score {}",
                    student.name, student.score
                );
                student_list.push(student);
            }
            Err(err) => {
                // Technique: Custom Error display
                println!("  [REJECTED] '{}' -> {}", raw, err);
            }
        }
    }

    // Also demonstrate TryInto blanket implementation from standard library:
    let extra_raw = "Frank, 74";
    let extra_student: Result<StudentRecord, GradeError> = extra_raw.try_into();
    if let Ok(st) = extra_student {
        println!("  [TryInto] Successfully converted: {:?}", st);
        student_list.push(st);
    }

    // Adding one using our simple macro
    student_list.push(student!("Grace", 88));
    println!("  [macro_rules!] Added Grace with score 88 using student! macro\n");

    // 2. Demonstrating Higher Order Functions & Closures
    println!("--- [2] Demonstrating Closures & Higher Order Functions ---");

    // Closure: `|s| s.score >= 50` passed to our HOF `filter_students`
    let passed = filter_students(&student_list, |s| s.score >= 50);
    println!("Passed Students (Score >= 50):");
    for s in &passed {
        println!("  - {} (Score: {})", s.name, s.score);
    }

    // Closure: `|s| s.score < 50`
    let failed = filter_students(&student_list, |s| s.score < 50);
    println!("\nFailed Students (Score < 50):");
    for s in &failed {
        println!("  - {} (Score: {})", s.name, s.score);
    }

    // Closure inside fold for average calculation
    match calculate_average(&student_list) {
        Ok(avg) => println!("\nClass Average Score: {:.2}", avg),
        Err(err) => println!("Error calculating average: {err}"),
    }

    // 3. Demonstrating `while let`
    println!("\n--- [3] Demonstrating while let ---");
    println!("Processing student review queue one by one:");

    // Using a clone of student_list as a review queue
    let mut review_queue = student_list.clone();

    // Technique: `while let` pattern
    // Keeps popping until the queue is empty (returns None)
    while let Some(student) = review_queue.pop() {
        let status = if student.score >= 50 { "PASS" } else { "FAIL" };
        println!(
            "  Reviewing: {:<8} | Score: {:>3} | Result: {}",
            student.name, student.score, status
        );
    }

    println!("\nReview queue is now empty. All records processed with memory safety!");
}

// ============================================================================
// TESTS
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_try_from_valid() {
        let result = StudentRecord::try_from("Alice, 85");
        assert!(result.is_ok());
        let student = result.unwrap();
        assert_eq!(student.name, "Alice");
        assert_eq!(student.score, 85);
    }

    #[test]
    fn test_try_from_invalid_score() {
        let result = StudentRecord::try_from("Bob, 150");
        assert_eq!(result, Err(GradeError::InvalidScore(150)));
    }

    #[test]
    fn test_try_from_invalid_format() {
        let result = StudentRecord::try_from("InvalidLine");
        assert!(matches!(result, Err(GradeError::InvalidFormat(_))));
    }

    #[test]
    fn test_closures_and_hof() {
        let list = vec![
            StudentRecord {
                name: "A".to_string(),
                score: 80,
            },
            StudentRecord {
                name: "B".to_string(),
                score: 40,
            },
        ];
        let passed = filter_students(&list, |s| s.score >= 50);
        assert_eq!(passed.len(), 1);
        assert_eq!(passed[0].name, "A");

        let avg = calculate_average(&list).unwrap();
        assert_eq!(avg, 60.0);
    }

    #[test]
    fn test_while_let_queue() {
        let mut queue = vec![1, 2, 3];
        let mut sum = 0;
        while let Some(num) = queue.pop() {
            sum += num;
        }
        assert_eq!(sum, 6);
        assert!(queue.is_empty());
    }
}
