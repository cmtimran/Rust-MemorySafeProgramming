//! Comprehensive Integration Test Suite for Assignment 2.
//!
//! Validates all core Rust syllabus techniques:
//! 1. Custom Error Handling
//! 2. Declarative Macros
//! 3. TryFrom / TryInto Safe Type Conversions
//! 4. Custom Traits & Polymorphism
//! 5. Higher-Order Functions & Closures
//! 6. Pattern Matching (while let & if let)
//! 7. Generics with Trait Bounds
//! 8. Memory-Safe File I/O Persistence
//! 9. Natural Ordering and Operator Comparison

use std::convert::TryInto;
use student_grade_gui::analytics::{
    calculate_average, calculate_median, calculate_std_deviation, calculate_z_score,
    filter_students, find_lowest_performer, find_top_performer, format_class_summary,
    grade_distribution,
};
use student_grade_gui::app::{FilterMode, SortMode, StudentTrackerApp};
use student_grade_gui::errors::GradeError;
use student_grade_gui::models::StudentRecord;
use student_grade_gui::storage::{load_from_csv, save_to_csv};
use student_grade_gui::traits::{Exportable, GradeReport};
use student_grade_gui::{roster, student};

// ============================================================================
// TECHNIQUE 1: Custom Error Handling
// ============================================================================
#[test]
fn test_custom_error_handling() {
    let err_format = GradeError::InvalidFormat("bad_input".to_string());
    assert_eq!(
        err_format.to_string(),
        "Invalid format: 'bad_input'. Expected 'Name, Score'"
    );

    let err_score = GradeError::InvalidScore(105);
    assert_eq!(
        err_score.to_string(),
        "Invalid score: 105. Score must be between 0 and 100."
    );

    let err_empty = GradeError::EmptyList;
    assert_eq!(
        err_empty.to_string(),
        "Student list is empty! No statistics available."
    );

    // Verify std::error::Error trait implementation
    let boxed_err: Box<dyn std::error::Error> = Box::new(err_format);
    assert!(boxed_err.to_string().contains("bad_input"));
}

// ============================================================================
// TECHNIQUE 2: Declarative Macros (student! and roster!)
// ============================================================================
#[test]
fn test_declarative_macros() {
    let s = student!("Ada Lovelace", 99);
    assert_eq!(s.name, "Ada Lovelace");
    assert_eq!(s.score, 99);

    let class = roster![
        ("Grace Hopper", 98),
        ("Margaret Hamilton", 95),
        ("Katherine Johnson", 92)
    ];
    assert_eq!(class.len(), 3);
    assert_eq!(class[0].name, "Grace Hopper");
    assert_eq!(class[1].score, 95);
}

// ============================================================================
// TECHNIQUE 3: Safe Type Conversions (TryFrom & TryInto)
// ============================================================================
#[test]
fn test_try_from_and_try_into() {
    // Valid conversion via TryFrom<&str>
    let valid = StudentRecord::try_from("Richard Feynman, 91").expect("Should parse valid record");
    assert_eq!(valid.name, "Richard Feynman");
    assert_eq!(valid.score, 91);

    // Blanket TryInto conversion
    let converted: Result<StudentRecord, GradeError> = "Niels Bohr, 88".try_into();
    assert!(converted.is_ok());
    assert_eq!(converted.unwrap().score, 88);

    // Invalid format (missing score)
    let bad_format = StudentRecord::try_from("InvalidRowWithoutComma");
    assert_eq!(
        bad_format,
        Err(GradeError::InvalidFormat("InvalidRowWithoutComma".to_string()))
    );

    // Invalid empty name
    let empty_name = StudentRecord::try_from(", 80");
    assert_eq!(
        empty_name,
        Err(GradeError::InvalidFormat("Student name cannot be empty".to_string()))
    );

    // Invalid score exceeding 100
    let out_of_bounds = StudentRecord::try_from("Cheater, 150");
    assert_eq!(out_of_bounds, Err(GradeError::InvalidScore(150)));
}

// ============================================================================
// TECHNIQUE 4: Custom Traits (GradeReport & Exportable)
// ============================================================================
#[test]
fn test_grade_report_and_exportable_traits() {
    let s_a = student!("Alice", 95);
    let s_b = student!("Bob", 85);
    let s_c = student!("Charlie", 75);
    let s_d = student!("David", 65);
    let s_e = student!("Eva", 55);
    let s_f = student!("Frank", 45);

    assert_eq!(s_a.letter_grade(), "A");
    assert_eq!(s_b.letter_grade(), "B");
    assert_eq!(s_c.letter_grade(), "C");
    assert_eq!(s_d.letter_grade(), "D");
    assert_eq!(s_e.letter_grade(), "E");
    assert_eq!(s_f.letter_grade(), "F");

    assert!(s_a.is_passed());
    assert!(s_e.is_passed());
    assert!(!s_f.is_passed());

    // Exportable trait test
    assert_eq!(s_a.to_csv_record(), "Alice,95");
}

// ============================================================================
// TECHNIQUE 5: Higher-Order Functions & Closures
// ============================================================================
#[test]
fn test_hof_and_closures() {
    let students = roster![
        ("A", 90),
        ("B", 80),
        ("C", 70),
        ("D", 40),
        ("E", 30)
    ];

    // Filtering using closure predicate
    let passed = filter_students(&students, |s| s.is_passed());
    assert_eq!(passed.len(), 3);

    let honor_roll = filter_students(&students, |s| s.score >= 85);
    assert_eq!(honor_roll.len(), 1);
    assert_eq!(honor_roll[0].name, "A");

    // Average using fold HOF
    let avg = calculate_average(&students).expect("Average calculation");
    assert_eq!(avg, (90 + 80 + 70 + 40 + 30) as f64 / 5.0);

    // Median
    let median = calculate_median(&students).expect("Median calculation");
    assert_eq!(median, 70.0);

    // Grade distribution
    let dist = grade_distribution(&students);
    assert_eq!(dist, [1, 1, 1, 0, 0, 2]); // 1 A, 1 B, 1 C, 0 D, 0 E, 2 F

    // Min and Max by key
    assert_eq!(find_top_performer(&students).unwrap().name, "A");
    assert_eq!(find_lowest_performer(&students).unwrap().name, "E");

    // Empty list handling
    let empty: Vec<StudentRecord> = Vec::new();
    assert_eq!(calculate_average(&empty), Err(GradeError::EmptyList));
    assert_eq!(calculate_median(&empty), Err(GradeError::EmptyList));
}

// ============================================================================
// TECHNIQUE 6: Pattern Matching (while let & if let) & Bidirectional Navigation
// ============================================================================
#[test]
fn test_pattern_matching_review_queue() {
    let mut app = StudentTrackerApp::default();
    app.review_queue = roster![("Alice", 90), ("Bob", 40)];

    // Test `if let` single step forward (pops Bob)
    app.step_review_queue();
    assert_eq!(app.review_queue.len(), 1);
    assert_eq!(app.review_history.len(), 1);
    assert_eq!(app.review_history.last().unwrap().name, "Bob");
    assert!(app.review_log.last().unwrap().contains("Bob"));

    // Test `if let` previous / undo step (restores Bob back to queue)
    app.previous_review_student();
    assert_eq!(app.review_queue.len(), 2);
    assert_eq!(app.review_history.len(), 0);
    assert!(app.review_log.last().unwrap().contains("Restored student 'Bob'"));

    // Re-step Bob forward
    app.step_review_queue();
    assert_eq!(app.review_queue.len(), 1);

    // Test `while let` drain batch
    app.drain_review_queue();
    assert!(app.review_queue.is_empty());
    assert_eq!(app.review_history.len(), 2);
    assert!(app.review_log.last().unwrap().contains("Finished draining"));

    // Test targeted failing queue loading (filter only < 50 pts)
    app.students = roster![("Pass1", 90), ("Fail1", 40), ("Pass2", 70), ("Fail2", 30)];
    app.populate_review_queue(true);
    assert_eq!(app.review_queue.len(), 2);
    assert_eq!(app.review_queue[0].name, "Fail1");
    assert_eq!(app.review_queue[1].name, "Fail2");
}

// ============================================================================
// TECHNIQUE 7: Generics with Trait Bounds
// ============================================================================
#[test]
fn test_generics_with_trait_bounds() {
    let students = roster![("Alpha", 100), ("Beta", 60)];
    let summary = format_class_summary(&students);

    assert!(summary.contains("[# 1]"));
    assert!(summary.contains("Alpha"));
    assert!(summary.contains("Grade: A"));
    assert!(summary.contains("[# 2]"));
    assert!(summary.contains("Beta"));
}

// ============================================================================
// TECHNIQUE 8: Safe File I/O Persistence
// ============================================================================
#[test]
fn test_file_io_persistence() {
    let temp_dir = std::env::temp_dir();
    let file_path = temp_dir.join("test_student_grades.csv");

    let original = roster![
        ("Isaac Newton", 88),
        ("James Maxwell", 94),
        ("Carl Friedrich Gauss", 99)
    ];

    // Save to CSV
    let save_res = save_to_csv(&file_path, &original);
    assert!(save_res.is_ok());

    // Load from CSV
    let loaded_res = load_from_csv(&file_path);
    assert!(loaded_res.is_ok());
    let loaded = loaded_res.unwrap();

    assert_eq!(loaded.len(), 3);
    assert_eq!(loaded[0].name, "Isaac Newton");
    assert_eq!(loaded[0].score, 88);
    assert_eq!(loaded[2].name, "Carl Friedrich Gauss");
    assert_eq!(loaded[2].score, 99);

    // Clean up temporary test file
    let _ = std::fs::remove_file(file_path);
}

// ============================================================================
// TECHNIQUE 9: Natural Ordering and Operator Comparison
// ============================================================================
#[test]
fn test_operator_comparison_and_ordering() {
    let mut list = roster![
        ("Charlie", 70),
        ("Alice", 90),
        ("Bob", 90),
        ("David", 50)
    ];

    // Sort using Ord trait (score descending, then name ascending)
    list.sort();

    assert_eq!(list[0].name, "Alice"); // score 90, name Alice
    assert_eq!(list[1].name, "Bob");   // score 90, name Bob
    assert_eq!(list[2].name, "Charlie"); // score 70
    assert_eq!(list[3].name, "David"); // score 50
}

// ============================================================================
// TECHNIQUE 10: Phantom Type Parameters (std::marker::PhantomData)
// Compile-time typestate validation pattern
// ============================================================================
#[test]
fn test_phantom_type_parameters_typestate() {
    use student_grade_gui::{GradeError, ValidatedStudent};

    // Valid candidate transitions from Unverified to Verified state
    let candidate = ValidatedStudent::new_unverified("Albert Einstein", 99);
    let verified = candidate.verify().expect("Valid student verification");
    assert_eq!(verified.name, "Albert Einstein");
    assert_eq!(verified.score, 99);
    assert_eq!(verified.into_record().score, 99);

    // Invalid score (> 100) fails verification
    let invalid_score = ValidatedStudent::new_unverified("Cheater", 105);
    assert_eq!(invalid_score.verify(), Err(GradeError::InvalidScore(105)));

    // Empty name fails verification
    let empty_name = ValidatedStudent::new_unverified("", 75);
    assert!(empty_name.verify().is_err());
}

// ============================================================================
// TECHNIQUE 11: Arc (Atomically Reference Counted Pointer)
// Thread-safe zero-copy data sharing across concurrent threads
// ============================================================================
#[test]
fn test_arc_thread_safe_roster_sharing() {
    use student_grade_gui::ThreadSafeRoster;
    use std::thread;

    let students = roster![("Ada Lovelace", 95), ("Charles Babbage", 85)];
    let shared = ThreadSafeRoster::new(&students).expect("ThreadSafeRoster creation");
    assert_eq!(shared.average, 90.0);
    assert_eq!(shared.ref_count(), 1);

    // Clone Arc pointer for cross-thread processing
    let thread_roster_ref = shared.clone_roster_ref();
    assert_eq!(shared.ref_count(), 2);

    let handle = thread::spawn(move || {
        assert_eq!(thread_roster_ref.len(), 2);
        assert_eq!(thread_roster_ref[0].name, "Ada Lovelace");
        thread_roster_ref.iter().map(|s| s.score).sum::<u32>()
    });

    let sum = handle.join().expect("Thread joined successfully");
    assert_eq!(sum, 180);
    // After worker thread terminates, ref count drops back to 1
    assert_eq!(shared.ref_count(), 1);
}

// ============================================================================
// TECHNIQUE 12: Advanced Statistical Analysis (Std Deviation & Z-Score)
// ============================================================================
#[test]
fn test_statistical_analysis_std_deviation_and_z_score() {
    let students = roster![
        ("Student 1", 70),
        ("Student 2", 80),
        ("Student 3", 90)
    ];

    let avg = calculate_average(&students).expect("Average");
    assert_eq!(avg, 80.0);

    let std_dev = calculate_std_deviation(&students).expect("Std Dev");
    // Variance: ((70-80)^2 + (80-80)^2 + (90-80)^2)/3 = (100 + 0 + 100)/3 = 200/3 ≈ 66.6667
    // Std Dev: sqrt(200/3) ≈ 8.1649658
    assert!((std_dev - 8.1649658).abs() < 1e-4);

    // Z-Score tests
    let z_mean = calculate_z_score(80, avg, std_dev);
    assert_eq!(z_mean, 0.0);

    let z_high = calculate_z_score(90, avg, std_dev);
    assert!(z_high > 1.2 && z_high < 1.3);

    let z_low = calculate_z_score(70, avg, std_dev);
    assert!(z_low < -1.2 && z_low > -1.3);

    // Empty list error handling
    let empty: Vec<StudentRecord> = Vec::new();
    assert_eq!(calculate_std_deviation(&empty), Err(GradeError::EmptyList));
}

// ============================================================================
// TECHNIQUE 13: Interactive Column Sorting & Sample Injection
// ============================================================================
#[test]
fn test_column_sorting_and_sample_injection() {
    let mut app = StudentTrackerApp::default();
    let initial_count = app.students.len();

    // Test adding sample student
    app.add_sample_student();
    assert_eq!(app.students.len(), initial_count + 1);

    // Test column sorting toggle
    assert_eq!(app.sort_mode, SortMode::Original);

    // Name sorting toggle
    app.toggle_sort_column("name");
    assert_eq!(app.sort_mode, SortMode::NameAsc);
    app.toggle_sort_column("name");
    assert_eq!(app.sort_mode, SortMode::NameDesc);
    app.toggle_sort_column("name");
    assert_eq!(app.sort_mode, SortMode::NameAsc);

    // Score sorting toggle
    app.toggle_sort_column("score");
    assert_eq!(app.sort_mode, SortMode::ScoreDesc);
    app.toggle_sort_column("score");
    assert_eq!(app.sort_mode, SortMode::ScoreAsc);

    // Grade sorting toggle
    app.toggle_sort_column("grade");
    assert_eq!(app.sort_mode, SortMode::GradeAsc);
    app.toggle_sort_column("grade");
    assert_eq!(app.sort_mode, SortMode::GradeDesc);

    // Rank / Reset toggle
    app.toggle_sort_column("rank");
    assert_eq!(app.sort_mode, SortMode::Original);

    // Faceted grade filtering test
    app.filter_mode = FilterMode::Grade('A');
    let a_students: Vec<_> = app.students.iter().filter(|s| s.letter_grade().starts_with('A')).collect();
    assert!(!a_students.is_empty());
}
