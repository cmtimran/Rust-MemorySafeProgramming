//! Trait definitions for academic reporting and data export.
//!
//! Demonstrates **Technique 4: Custom Trait Implementation** and polymorphism.

use eframe::egui::Color32;

/// Trait defining academic reporting, visual color mapping, and pass criteria.
pub trait GradeReport {
    /// Returns the letter grade ("A", "B", "C", "D", "E", "F")
    fn letter_grade(&self) -> &'static str;

    /// Returns the corresponding accent Color32 for GUI badges
    fn grade_color(&self) -> Color32;

    /// Returns true if score satisfies passing criteria (score >= 50)
    fn is_passed(&self) -> bool;

    /// Returns a formatted summary string of the record
    fn summary(&self) -> String;
}

/// Trait for converting domain entities into serialized CSV records.
pub trait Exportable {
    /// Serializes entity into a single CSV row format: "Name,Score"
    fn to_csv_record(&self) -> String;
}
