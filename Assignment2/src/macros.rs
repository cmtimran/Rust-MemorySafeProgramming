//! Declarative Macros for Student Grade Tracker.
//!
//! Demonstrates **Technique 2: Declarative Macros (`macro_rules!`)**
//! for ergonomic and boilerplate-free entity and collection instantiation.

/// Declarative macro for zero-boilerplate `StudentRecord` construction.
///
/// # Examples
/// ```
/// use student_grade_gui::student;
/// let record = student!("Alice", 95);
/// assert_eq!(record.name, "Alice");
/// assert_eq!(record.score, 95);
/// ```
#[macro_export]
macro_rules! student {
    ($name:expr, $score:expr) => {
        $crate::models::StudentRecord {
            name: $name.to_string(),
            score: $score,
        }
    };
}

/// Declarative macro for instantiating a collection of `StudentRecord`s cleanly.
///
/// # Examples
/// ```
/// use student_grade_gui::roster;
/// let class = roster![
///     ("Alice", 95),
///     ("Bob", 82),
///     ("Charlie", 64)
/// ];
/// assert_eq!(class.len(), 3);
/// ```
#[macro_export]
macro_rules! roster {
    ($(($name:expr, $score:expr)),* $(,)?) => {
        vec![
            $(
                $crate::student!($name, $score),
            )*
        ]
    };
}
