//! Student Grade Tracker Library (Assignment 2)
//!
//! Modular architecture demonstrating syllabus techniques for Memory-Safe Rust:
//! 1. Custom Error Handling (`errors`)
//! 2. Declarative Macros (`macros`)
//! 3. Safe Type Conversions (`TryFrom` & `TryInto`) (`models`)
//! 4. Custom Traits & Polymorphism (`traits`)
//! 5. Higher-Order Functions & Closures (`analytics`)
//! 6. Pattern Matching (`app`)
//! 7. Generics with Trait Bounds (`analytics`)
//! 8. Safe File I/O Persistence (`storage`)
//! 9. Operator Overloading & Natural Ordering (`models`)
//! 10. Reactive Hardware-Accelerated GUI (`ui`, `app`)

pub mod analytics;
pub mod app;
pub mod errors;
pub mod macros;
pub mod models;
pub mod storage;
pub mod traits;
pub mod ui;

// Re-exports for ergonomic usage
pub use analytics::{
    calculate_average, calculate_median, calculate_std_deviation, calculate_z_score,
    filter_students, grade_distribution, ThreadSafeRoster,
};
pub use app::StudentTrackerApp;
pub use errors::GradeError;
pub use models::{StudentRecord, Unverified, ValidatedStudent, Verified};
pub use traits::{Exportable, GradeReport};
