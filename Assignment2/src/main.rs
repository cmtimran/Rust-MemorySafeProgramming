// ============================================================================
// STUDENT GRADE TRACKER - ASSIGNMENT 2 (GUI APPLICATION)
// Course: Rust: Memory-Safe Programming (University of Debrecen)
//
// Core Rust Techniques Demonstrated:
// 1. Custom Error Handling (GradeError enum, Display & Error traits)
// 2. Declarative Macros (macro_rules! student)
// 3. Safe Type Conversions (TryFrom & TryInto traits for parsing)
// 4. Custom Traits (GradeReport trait for grades, colors & pass status)
// 5. Higher-Order Functions & Closures (iterators, fold, sort_by, filter)
// 6. Advanced Pattern Matching (while let queue drain & if let single-step)
// ============================================================================

use eframe::egui::{self, Color32, CornerRadius, RichText};
use std::convert::TryFrom;
use std::fmt;

// ============================================================================
// TECHNIQUE 1: Custom Error Handling
// Custom Error enum implementing std::fmt::Display and std::error::Error
// ============================================================================

/// Custom error type representing domain errors in student grade tracking.
#[derive(Debug, Clone, PartialEq)]
pub enum GradeError {
    /// String input does not match the expected "Name, Score" format or name is empty.
    InvalidFormat(String),
    /// Score is not within the valid range [0, 100].
    InvalidScore(u32),
    /// Statistical calculation requested on an empty student collection.
    EmptyList,
}

// User-friendly error message formatting for GUI banners and console logs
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
        }
    }
}

// Integrates GradeError with Rust's standard error reporting ecosystem
impl std::error::Error for GradeError {}

// ============================================================================
// DOMAIN MODEL & TECHNIQUE 2: Declarative Macros
// ============================================================================

/// Represents a single student with an exam score.
#[derive(Debug, Clone, PartialEq)]
pub struct StudentRecord {
    pub name: String,
    pub score: u32,
}

/// Declarative macro for zero-boilerplate StudentRecord construction.
/// Example: `student!("Alice", 95)` expands to `StudentRecord { name: "Alice".to_string(), score: 95 }`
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
// TECHNIQUE 3: Safe Type Conversions (TryFrom and TryInto Traits)
// Parsing raw strings with validation and descriptive error reporting
// ============================================================================

impl TryFrom<&str> for StudentRecord {
    type Error = GradeError;

    /// Safely parses a "Name, Score" string into a validated `StudentRecord`.
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        // Split input by comma and trim whitespace around tokens
        let parts: Vec<&str> = value.split(',').map(|s| s.trim()).collect();
        if parts.len() != 2 {
            return Err(GradeError::InvalidFormat(value.to_string()));
        }

        // Validate that student name is not empty
        let name = parts[0].to_string();
        if name.is_empty() {
            return Err(GradeError::InvalidFormat(
                "Student name cannot be empty".to_string(),
            ));
        }

        // Parse score to u32, mapping standard ParseIntError into GradeError
        let score: u32 = parts[1]
            .parse()
            .map_err(|_| GradeError::InvalidFormat(value.to_string()))?;

        // Domain validation: enforce score bounds [0, 100]
        if score > 100 {
            return Err(GradeError::InvalidScore(score));
        }

        Ok(StudentRecord { name, score })
    }
}

// ============================================================================
// TECHNIQUE 4: Custom Trait Implementation (GradeReport)
// Trait defining grade mapping, visual badge colors, and pass criteria
// ============================================================================

/// Trait defining academic reporting and UI visualization properties.
pub trait GradeReport {
    /// Returns the letter grade ("A", "B", "C", "D", "E", "F")
    fn letter_grade(&self) -> &'static str;

    /// Returns the corresponding accent Color32 for GUI badges
    fn grade_color(&self) -> Color32;

    /// Returns true if score satisfies passing criteria (score >= 50)
    fn is_passed(&self) -> bool;
}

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
}

// ============================================================================
// TECHNIQUE 5: Higher-Order Functions (HOF) & Closures
// Generic functions accepting closure predicates and iterator combinators
// ============================================================================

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

// ============================================================================
// GUI APPLICATION STATE
// Reactive state structure holding all data for the immediate-mode UI
// ============================================================================

/// Filtering options for the student table
#[derive(PartialEq, Clone, Copy)]
enum FilterMode {
    All,
    Passed,
    Failed,
}

/// Sorting options for the student table
#[derive(PartialEq, Clone, Copy)]
enum SortMode {
    Original,
    ScoreDesc,
    ScoreAsc,
    NameAsc,
}

/// Central application state managed across frames by egui
pub struct StudentTrackerApp {
    /// Active list of student records
    students: Vec<StudentRecord>,
    /// Controlled input for new student name
    new_name: String,
    /// Controlled input for new student score slider
    new_score: u32,
    /// Controlled input for raw TryFrom string import
    raw_import_input: String,
    /// Controlled input for real-time table search
    search_query: String,
    /// Currently selected filter mode
    filter_mode: FilterMode,
    /// Currently selected sort mode
    sort_mode: SortMode,
    /// Review queue demonstrating pattern matching
    review_queue: Vec<StudentRecord>,
    /// Activity audit log entries for review queue
    review_log: Vec<String>,
    /// Status message banner: (text, is_error)
    status_message: Option<(String, bool)>,
}

impl Default for StudentTrackerApp {
    /// Initializes application state with default student records using the `student!` macro
    fn default() -> Self {
        let default_students = vec![
            student!("Alice Johnson", 94),
            student!("Bob Smith", 45),
            student!("Charlie Brown", 82),
            student!("David Miller", 58),
            student!("Frank Castle", 73),
            student!("Grace Hopper", 98),
            student!("Hannah Abbott", 64),
        ];

        Self {
            students: default_students,
            new_name: String::new(),
            new_score: 75,
            raw_import_input: "Elon Musk, 89".to_string(),
            search_query: String::new(),
            filter_mode: FilterMode::All,
            sort_mode: SortMode::Original,
            review_queue: Vec::new(),
            review_log: vec!["Application initialized. Default records loaded.".to_string()],
            status_message: None,
        }
    }
}

// ============================================================================
// GUI STYLING HELPERS & THEME
// Modern dark mode aesthetic with card-based layout and rounded corners
// ============================================================================

/// Standard card frame container with subtle border and padding
fn card_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgb(18, 24, 38))
        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(34, 46, 70)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
}

/// Analytics stat card frame with customizable accent color border
fn stat_card_frame(accent_border: Color32) -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgb(22, 30, 48))
        .stroke(egui::Stroke::new(1.0, accent_border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::same(12))
}

/// Terminal console box frame for review queue activity logs
fn console_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgb(11, 15, 24))
        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(28, 38, 58)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
}

/// Configures global dark theme visuals, widget styles, and high-contrast accents
fn configure_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.dark_mode = true;
    visuals.panel_fill = Color32::from_rgb(11, 15, 25);
    visuals.window_fill = Color32::from_rgb(18, 24, 38);
    visuals.faint_bg_color = Color32::from_rgb(24, 32, 50);
    visuals.extreme_bg_color = Color32::from_rgb(11, 15, 24);
    visuals.code_bg_color = Color32::from_rgb(14, 18, 28);

    let radius = CornerRadius::same(8);
    visuals.widgets.noninteractive.corner_radius = radius;
    visuals.widgets.noninteractive.bg_fill = Color32::from_rgb(18, 24, 38);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(34, 46, 70));
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240));

    visuals.widgets.inactive.corner_radius = radius;
    visuals.widgets.inactive.bg_fill = Color32::from_rgb(26, 35, 56);
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(45, 60, 92));
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240));

    visuals.widgets.hovered.corner_radius = radius;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(79, 70, 229);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(129, 140, 248));
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, Color32::WHITE);

    visuals.widgets.active.corner_radius = radius;
    visuals.widgets.active.bg_fill = Color32::from_rgb(67, 56, 202);
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(165, 180, 252));
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, Color32::WHITE);

    visuals.widgets.open.corner_radius = radius;
    visuals.widgets.open.bg_fill = Color32::from_rgb(30, 41, 65);
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(51, 65, 95));

    visuals.selection.bg_fill = Color32::from_rgb(79, 70, 229);
    visuals.selection.stroke = egui::Stroke::new(1.0, Color32::from_rgb(165, 180, 252));

    ctx.set_visuals(visuals);
}

// ============================================================================
// GUI APPLICATION IMPLEMENTATION (eframe::App)
// Immediate-mode frame rendering callback executed each display tick
// ============================================================================
impl eframe::App for StudentTrackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        configure_theme(ui.ctx());
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        ui.spacing_mut().button_padding = egui::vec2(10.0, 5.0);

        // --------------------------------------------------------------------
        // TOP HEADER BANNER
        // Displays title, subtitle, techniques pill, and class management buttons
        // --------------------------------------------------------------------
        egui::Frame::NONE
            .fill(Color32::from_rgb(14, 19, 32))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(30, 42, 66)))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("🎓").size(28.0));
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            ui.heading(
                                RichText::new("Student Grade Tracker")
                                    .strong()
                                    .size(20.0)
                                    .color(Color32::from_rgb(248, 250, 252)),
                            );
                            egui::Frame::NONE
                                .fill(Color32::from_rgb(49, 46, 129))
                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(egui::Margin::symmetric(8, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new("Assignment 2 • GUI")
                                            .size(11.0)
                                            .strong()
                                            .color(Color32::from_rgb(199, 210, 254)),
                                    );
                                });
                        });
                        ui.label(
                            RichText::new("Memory safe Rust • TryFrom • Custom Traits • Closures & HOF • Pattern Matching")
                                .size(11.0)
                                .color(Color32::from_rgb(148, 163, 184)),
                        );
                    });

                    // Quick action buttons aligned to the right
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Clear All Button: Clears student vector
                        let clear_btn = egui::Button::new(
                            RichText::new("🗑 Clear All")
                                .size(11.0)
                                .color(Color32::from_rgb(248, 113, 113)),
                        )
                        .fill(Color32::from_rgb(34, 20, 28))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(80, 28, 40)));

                        if ui.add(clear_btn).clicked() {
                            self.students.clear();
                            self.status_message = Some(("Cleared all student records.".to_string(), false));
                        }

                        // Reset Defaults Button: Restores initial test data
                        let reset_btn = egui::Button::new(
                            RichText::new("🔄 Reset Defaults")
                                .size(11.0)
                                .color(Color32::from_rgb(226, 232, 240)),
                        )
                        .fill(Color32::from_rgb(26, 35, 56))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(45, 60, 92)));

                        if ui.add(reset_btn).clicked() {
                            *self = StudentTrackerApp::default();
                            self.status_message = Some(("Default dataset restored.".to_string(), false));
                        }
                    });
                });
            });

        ui.add_space(8.0);

        // --------------------------------------------------------------------
        // MAIN 2-COLUMN DASHBOARD LAYOUT
        // Left Column: Interactive Forms & Review Queue
        // Right Column: Live Analytics & Dynamic Records Table
        // --------------------------------------------------------------------
        ui.horizontal_top(|ui| {
            // ================================================================
            // LEFT COLUMN: Forms, Import, and Interactive Review Queue
            // ================================================================
            ui.allocate_ui_with_layout(
                egui::vec2(370.0, ui.available_height() - 36.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    // Card 1: Add New Student (Form with input validation)
                    card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("➕").size(15.0));
                            ui.heading(
                                RichText::new("Add New Student")
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                        });
                        ui.add_space(4.0);

                        // Student name text input
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Name:").size(12.0).color(Color32::from_rgb(203, 213, 225)));
                            ui.add_sized([220.0, 24.0], egui::TextEdit::singleline(&mut self.new_name).hint_text("e.g. Marie Curie"));
                        });

                        ui.add_space(4.0);

                        // Score slider (range 0..=100)
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Score:").size(12.0).color(Color32::from_rgb(203, 213, 225)));
                            ui.add(egui::Slider::new(&mut self.new_score, 0..=100).text("points"));
                        });

                        ui.add_space(6.0);

                        // Submit button with non-empty validation
                        let add_btn = egui::Button::new(
                            RichText::new("➕ Add Student Record")
                                .size(12.0)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(79, 70, 229))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)));

                        if ui.add_sized([ui.available_width(), 28.0], add_btn).clicked() {
                            let trimmed = self.new_name.trim();
                            if trimmed.is_empty() {
                                self.status_message = Some(("Student name cannot be empty!".to_string(), true));
                            } else {
                                self.students.push(StudentRecord {
                                    name: trimmed.to_string(),
                                    score: self.new_score,
                                });
                                self.status_message = Some((format!("Successfully added student '{}' ({})!", trimmed, self.new_score), false));
                                self.new_name.clear();
                            }
                        }
                    });

                    ui.add_space(8.0);

                    // Card 2: Quick Import via TryFrom Trait Conversion
                    card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📥").size(15.0));
                            ui.heading(
                                RichText::new("Quick Import (TryFrom)")
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                        });
                        ui.label(
                            RichText::new("Parses raw string using TryFrom<&str> trait:")
                                .size(11.0)
                                .color(Color32::from_rgb(148, 163, 184)),
                        );

                        ui.add_space(2.0);

                        // Safe type conversion via TryFrom trait
                        ui.horizontal(|ui| {
                            ui.add_sized([220.0, 24.0], egui::TextEdit::singleline(&mut self.raw_import_input).hint_text("Name, Score"));
                            let import_btn = egui::Button::new(
                                RichText::new("⚡ Import")
                                    .size(12.0)
                                    .strong()
                                    .color(Color32::from_rgb(224, 231, 255)),
                            )
                            .fill(Color32::from_rgb(49, 46, 129))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)));

                            if ui.add(import_btn).clicked() {
                                match StudentRecord::try_from(self.raw_import_input.as_str()) {
                                    Ok(student) => {
                                        let msg = format!("Imported: {} with score {}", student.name, student.score);
                                        self.students.push(student);
                                        self.status_message = Some((msg, false));
                                        self.raw_import_input.clear();
                                    }
                                    Err(err) => {
                                        // Error message displayed directly from Custom Error Display trait
                                        self.status_message = Some((format!("TryFrom Error: {err}"), true));
                                    }
                                }
                            }
                        });

                        ui.add_space(4.0);
                        // Clickable sample buttons for fast testing
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Samples:").size(11.0).color(Color32::from_rgb(100, 116, 139)));
                            for (label, sample) in &[("Marie Curie, 96", "Marie Curie, 96"), ("Turing, 92", "Alan Turing, 92"), ("Newton, 48", "Isaac Newton, 48")] {
                                if ui.small_button(RichText::new(*label).size(10.0).color(Color32::from_rgb(148, 163, 184))).clicked() {
                                    self.raw_import_input = sample.to_string();
                                }
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // Card 3: TECHNIQUE 6 - Sequential Review Queue (Pattern Matching: while let & if let)
                    card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📋").size(15.0));
                            ui.heading(
                                RichText::new("Review Queue (Pattern Matching)")
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Pending:").size(11.0).color(Color32::from_rgb(148, 163, 184)));
                            egui::Frame::NONE
                                .fill(Color32::from_rgb(30, 41, 65))
                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(51, 65, 95)))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(6, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("{} records", self.review_queue.len()))
                                            .size(11.0)
                                            .strong()
                                            .color(Color32::from_rgb(56, 189, 248)),
                                    );
                                });
                        });

                        ui.add_space(4.0);

                        ui.horizontal(|ui| {
                            // Load all students into the review queue
                            if ui.button(RichText::new("📥 Load All").size(11.0)).clicked() {
                                self.review_queue = self.students.clone();
                                self.review_log.push(format!("Loaded {} students into review queue.", self.review_queue.len()));
                            }

                            // Pattern matching demonstration 1: `if let` for single-step queue inspection
                            let next_btn = egui::Button::new(
                                RichText::new("👉 Next (if let)")
                                    .size(11.0)
                                    .color(Color32::from_rgb(56, 189, 248)),
                            )
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(14, 116, 144)));

                            if ui.add(next_btn).clicked() {
                                if let Some(student) = self.review_queue.pop() {
                                    let status = if student.is_passed() { "PASS" } else { "FAIL" };
                                    self.review_log.push(format!(
                                        "Reviewed: {} | Score: {} | Grade: {} | Status: {}",
                                        student.name, student.score, student.letter_grade(), status
                                    ));
                                } else {
                                    self.review_log.push("Queue is already empty!".to_string());
                                }
                            }

                            // Pattern matching demonstration 2: `while let` for draining the entire queue
                            let drain_btn = egui::Button::new(
                                RichText::new("⚡ Drain (while let)")
                                    .size(11.0)
                                    .color(Color32::from_rgb(251, 191, 36)),
                            )
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(180, 83, 9)));

                            if ui.add(drain_btn).clicked() {
                                let mut processed_count = 0;
                                // Drains queue sequentially until None is returned
                                while let Some(student) = self.review_queue.pop() {
                                    processed_count += 1;
                                    self.review_log.push(format!(
                                        "[Drained] {} -> {} ({} pts)",
                                        student.name, student.letter_grade(), student.score
                                    ));
                                }
                                self.review_log.push(format!("Finished draining queue: {} items processed.", processed_count));
                            }
                        });

                        ui.add_space(4.0);

                        // Monospace Terminal Activity Log for review actions
                        console_frame().show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("review_queue_log_scroll_unique")
                                .max_height(80.0)
                                .show(ui, |ui| {
                                    if self.review_log.is_empty() {
                                        ui.label(RichText::new("No activity yet.").size(10.5).color(Color32::from_rgb(100, 116, 139)));
                                    } else {
                                        for log in self.review_log.iter().rev() {
                                            let color = if log.contains("PASS") || log.contains("Successfully") {
                                                Color32::from_rgb(52, 211, 153)
                                            } else if log.contains("FAIL") || log.contains("Error") {
                                                Color32::from_rgb(248, 113, 113)
                                            } else if log.contains("Drained") {
                                                Color32::from_rgb(251, 191, 36)
                                            } else {
                                                Color32::from_rgb(148, 163, 184)
                                            };
                                            ui.label(RichText::new(format!("• {log}")).size(10.5).color(color).monospace());
                                        }
                                    }
                                });
                        });
                    });
                },
            );

            ui.add_space(10.0);

            // ================================================================
            // RIGHT COLUMN: Analytics Cards, Filters, and Student Table
            // ================================================================
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), ui.available_height() - 36.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    // --------------------------------------------------------
                    // Card 4: Class Analytics & Performance Dashboard
                    // Demonstrates closures, fold HOF, and max/min combinators
                    // --------------------------------------------------------
                    card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📊").size(15.0));
                            ui.heading(
                                RichText::new("Class Analytics & Performance Dashboard")
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                        });
                        ui.add_space(4.0);

                        // Statistical aggregations using closures
                        let total_count = self.students.len();
                        let passed_count = filter_students(&self.students, |s| s.is_passed()).len();
                        let failed_count = total_count.saturating_sub(passed_count);
                        let pass_percentage = if total_count > 0 {
                            (passed_count as f64 / total_count as f64) * 100.0
                        } else {
                            0.0
                        };

                        // Average score computed using fold HOF
                        let avg_display = match calculate_average(&self.students) {
                            Ok(avg) => format!("{:.1}", avg),
                            Err(_) => "N/A".to_string(),
                        };

                        // Top and lowest performers found using iterator combinators
                        let top_performer = self.students.iter().max_by_key(|s| s.score);
                        let lowest_performer = self.students.iter().min_by_key(|s| s.score);

                        // 4 Metric Stat Cards
                        ui.columns(4, |stat_cols| {
                            // Stat 1: Total Students
                            stat_cols[0].vertical(|ui| {
                                stat_card_frame(Color32::from_rgb(51, 65, 85)).show(ui, |ui| {
                                    ui.label(RichText::new("👥 Total Students").size(11.0).color(Color32::from_rgb(148, 163, 184)));
                                    ui.add_space(2.0);
                                    ui.heading(RichText::new(total_count.to_string()).size(22.0).strong().color(Color32::WHITE));
                                    ui.label(RichText::new("Registered in class").size(10.0).color(Color32::from_rgb(100, 116, 139)));
                                });
                            });

                            // Stat 2: Class Average (via fold HOF)
                            stat_cols[1].vertical(|ui| {
                                stat_card_frame(Color32::from_rgb(14, 116, 144)).show(ui, |ui| {
                                    ui.label(RichText::new("📈 Class Average").size(11.0).color(Color32::from_rgb(148, 163, 184)));
                                    ui.add_space(2.0);
                                    ui.heading(RichText::new(avg_display).size(22.0).strong().color(Color32::from_rgb(56, 189, 248)));
                                    ui.label(RichText::new("Scale: 0-100 pts").size(10.0).color(Color32::from_rgb(100, 116, 139)));
                                });
                            });

                            // Stat 3: Pass Rate with visual progress bar
                            stat_cols[2].vertical(|ui| {
                                stat_card_frame(Color32::from_rgb(16, 185, 129)).show(ui, |ui| {
                                    ui.label(RichText::new("🎯 Pass Rate").size(11.0).color(Color32::from_rgb(148, 163, 184)));
                                    ui.add_space(2.0);
                                    ui.heading(RichText::new(format!("{:.0}%", pass_percentage)).size(22.0).strong().color(Color32::from_rgb(52, 211, 153)));
                                    let prog = (pass_percentage as f32 / 100.0).clamp(0.0, 1.0);
                                    ui.add(egui::ProgressBar::new(prog).fill(Color32::from_rgb(16, 185, 129)).desired_height(4.0));
                                });
                            });

                            // Stat 4: Passed / Failed Ratio
                            stat_cols[3].vertical(|ui| {
                                stat_card_frame(Color32::from_rgb(79, 70, 229)).show(ui, |ui| {
                                    ui.label(RichText::new("⚖️ Passed / Failed").size(11.0).color(Color32::from_rgb(148, 163, 184)));
                                    ui.add_space(2.0);
                                    ui.horizontal(|ui| {
                                        ui.heading(RichText::new(passed_count.to_string()).size(20.0).strong().color(Color32::from_rgb(52, 211, 153)));
                                        ui.label(RichText::new("/").size(16.0).color(Color32::from_rgb(100, 116, 139)));
                                        ui.heading(RichText::new(failed_count.to_string()).size(20.0).strong().color(Color32::from_rgb(248, 113, 113)));
                                    });
                                    ui.label(RichText::new("Pass criteria: ≥50").size(10.0).color(Color32::from_rgb(100, 116, 139)));
                                });
                            });
                        });

                        // Spotlight Banner highlighting top and lowest performers
                        if let Some(top) = top_performer {
                            ui.add_space(6.0);
                            egui::Frame::NONE
                                .fill(Color32::from_rgb(28, 25, 20))
                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(120, 85, 25)))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(10, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "🏆 Top Performer: {} with {} points (Grade {})",
                                                top.name,
                                                top.score,
                                                top.letter_grade()
                                            ))
                                            .size(11.0)
                                            .strong()
                                            .color(Color32::from_rgb(251, 191, 36)),
                                        );
                                        ui.label(RichText::new("|").color(Color32::from_rgb(80, 70, 50)));
                                        ui.label(
                                            RichText::new(format!(
                                                "⚠️ Lowest: {} ({} pts)",
                                                lowest_performer.map_or("N/A", |s| &s.name),
                                                lowest_performer.map_or(0, |s| s.score)
                                            ))
                                            .size(11.0)
                                            .color(Color32::from_rgb(248, 113, 113)),
                                        );
                                    });
                                });
                        }
                    });

                    ui.add_space(8.0);

                    // --------------------------------------------------------
                    // Card 5: Search & Filter Toolbar
                    // Live name filtering and multi-criteria sorting
                    // --------------------------------------------------------
                    card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("🔍 Search:").size(12.0).color(Color32::from_rgb(203, 213, 225)));
                            ui.add_sized([160.0, 24.0], egui::TextEdit::singleline(&mut self.search_query).hint_text("Filter by student name..."));

                            ui.separator();

                            let total_count = self.students.len();
                            let passed_count = filter_students(&self.students, |s| s.is_passed()).len();
                            let failed_count = total_count.saturating_sub(passed_count);

                            // Radio chips for status filtering
                            ui.selectable_value(&mut self.filter_mode, FilterMode::All, format!("All ({total_count})"));
                            ui.selectable_value(&mut self.filter_mode, FilterMode::Passed, format!("Passed ({passed_count})"));
                            ui.selectable_value(&mut self.filter_mode, FilterMode::Failed, format!("Failed ({failed_count})"));

                            ui.separator();

                            // Sort dropdown selector
                            ui.label(RichText::new("Sort:").size(12.0).color(Color32::from_rgb(203, 213, 225)));
                            egui::ComboBox::from_id_salt("student_sort_combo")
                                .selected_text(match self.sort_mode {
                                    SortMode::Original => "Original Order",
                                    SortMode::ScoreDesc => "Score: High to Low",
                                    SortMode::ScoreAsc => "Score: Low to High",
                                    SortMode::NameAsc => "Name: A to Z",
                                })
                                .show_ui(ui, |ui| {
                                    ui.selectable_value(&mut self.sort_mode, SortMode::Original, "Original Order");
                                    ui.selectable_value(&mut self.sort_mode, SortMode::ScoreDesc, "Score: High to Low");
                                    ui.selectable_value(&mut self.sort_mode, SortMode::ScoreAsc, "Score: Low to High");
                                    ui.selectable_value(&mut self.sort_mode, SortMode::NameAsc, "Name: A to Z");
                                });
                        });
                    });

                    ui.add_space(8.0);

                    // --------------------------------------------------------
                    // Card 6: Responsive Student Records Table
                    // Uses closures for filtering, sorting, and displays GradeReport badges
                    // --------------------------------------------------------
                    card_frame().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📑").size(15.0));
                            ui.heading(
                                RichText::new("Student Records")
                                    .size(15.0)
                                    .strong()
                                    .color(Color32::from_rgb(241, 245, 249)),
                            );
                        });

                        ui.add_space(4.0);

                        // Closure-based filtering applying search query and pass/fail filter
                        let query = self.search_query.to_lowercase();
                        let mut filtered: Vec<(usize, StudentRecord)> = self
                            .students
                            .iter()
                            .enumerate()
                            .filter(|(_, s)| {
                                let match_filter = match self.filter_mode {
                                    FilterMode::All => true,
                                    FilterMode::Passed => s.is_passed(),
                                    FilterMode::Failed => !s.is_passed(),
                                };
                                let match_query = query.is_empty() || s.name.to_lowercase().contains(&query);
                                match_filter && match_query
                            })
                            .map(|(idx, s)| (idx, s.clone()))
                            .collect();

                        // Sorting records with `.sort_by()` comparator closures
                        match self.sort_mode {
                            SortMode::Original => {}
                            SortMode::ScoreDesc => filtered.sort_by(|a, b| b.1.score.cmp(&a.1.score)),
                            SortMode::ScoreAsc => filtered.sort_by(|a, b| a.1.score.cmp(&b.1.score)),
                            SortMode::NameAsc => filtered.sort_by(|a, b| a.1.name.cmp(&b.1.name)),
                        }

                        let mut remove_index = None;

                        if filtered.is_empty() {
                            ui.add_space(16.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new("🔍 No matching student records found.").size(13.0).color(Color32::from_rgb(148, 163, 184)));
                                ui.label(RichText::new("Try adjusting your search query or filter selection.").size(11.0).color(Color32::from_rgb(100, 116, 139)));
                            });
                            ui.add_space(16.0);
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("student_records_table_scroll_unique")
                                .max_height(260.0)
                                .show(ui, |ui| {
                                    egui::Grid::new("student_table_grid_unique")
                                        .num_columns(6)
                                        .spacing([14.0, 8.0])
                                        .striped(true)
                                        .show(ui, |ui| {
                                            // Table Header Row
                                            ui.strong(RichText::new("#").color(Color32::from_rgb(148, 163, 184)));
                                            ui.strong(RichText::new("Student Name").color(Color32::from_rgb(226, 232, 240)));
                                            ui.strong(RichText::new("Score / 100").color(Color32::from_rgb(226, 232, 240)));
                                            ui.strong(RichText::new("Letter Grade").color(Color32::from_rgb(226, 232, 240)));
                                            ui.strong(RichText::new("Status").color(Color32::from_rgb(226, 232, 240)));
                                            ui.strong(RichText::new("Action").color(Color32::from_rgb(226, 232, 240)));
                                            ui.end_row();

                                            for (row_num, (orig_idx, student)) in filtered.iter().enumerate() {
                                                // Row Index
                                                ui.label(RichText::new((row_num + 1).to_string()).color(Color32::from_rgb(100, 116, 139)));

                                                // Student Name
                                                ui.label(RichText::new(&student.name).strong().size(13.0).color(Color32::from_rgb(241, 245, 249)));

                                                // Score with mini visual progress bar
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(format!("{}/100", student.score)).strong().color(Color32::from_rgb(226, 232, 240)));
                                                    let fraction = (student.score as f32 / 100.0).clamp(0.0, 1.0);
                                                    ui.add(egui::ProgressBar::new(fraction).fill(student.grade_color()).desired_width(50.0).desired_height(4.0));
                                                });

                                                // Letter Grade Pill Badge with Custom Trait color mapping
                                                egui::Frame::NONE
                                                    .fill(student.grade_color().gamma_multiply(0.20))
                                                    .stroke(egui::Stroke::new(1.0, student.grade_color()))
                                                    .corner_radius(CornerRadius::same(6))
                                                    .inner_margin(egui::Margin::symmetric(8, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(format!("Grade {}", student.letter_grade()))
                                                                .strong()
                                                                .size(11.0)
                                                                .color(student.grade_color()),
                                                        );
                                                    });

                                                // Pass/Fail Pill Badge using is_passed() trait method
                                                if student.is_passed() {
                                                    let pass_color = Color32::from_rgb(52, 211, 153);
                                                    egui::Frame::NONE
                                                        .fill(Color32::from_rgba_premultiplied(16, 185, 129, 32))
                                                        .stroke(egui::Stroke::new(1.0, pass_color))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .inner_margin(egui::Margin::symmetric(8, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(RichText::new("✔ PASS").strong().size(10.5).color(pass_color));
                                                        });
                                                } else {
                                                    let fail_color = Color32::from_rgb(248, 113, 113);
                                                    egui::Frame::NONE
                                                        .fill(Color32::from_rgba_premultiplied(239, 68, 68, 32))
                                                        .stroke(egui::Stroke::new(1.0, fail_color))
                                                        .corner_radius(CornerRadius::same(6))
                                                        .inner_margin(egui::Margin::symmetric(8, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(RichText::new("✖ FAIL").strong().size(10.5).color(fail_color));
                                                        });
                                                }

                                                // Row Deletion Action Button
                                                let del_btn = egui::Button::new(
                                                    RichText::new("🗑").size(11.0).color(Color32::from_rgb(248, 113, 113)),
                                                )
                                                .fill(Color32::from_rgb(38, 22, 30))
                                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(90, 32, 45)));

                                                if ui.add(del_btn).on_hover_text("Delete student record").clicked() {
                                                    remove_index = Some(*orig_idx);
                                                }

                                                ui.end_row();
                                            }
                                        });
                                });
                        }

                        // Remove student record safely by index after table render
                        if let Some(idx) = remove_index {
                            if idx < self.students.len() {
                                let removed = self.students.remove(idx);
                                self.status_message = Some((format!("Removed student '{}'", removed.name), false));
                            }
                        }
                    });
                },
            );
        });

        // --------------------------------------------------------------------
        // BOTTOM STATUS BAR
        // Shows active status messages, error notifications, and system info
        // --------------------------------------------------------------------
        ui.add_space(4.0);
        egui::Frame::NONE
            .fill(Color32::from_rgb(14, 19, 32))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(30, 42, 66)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(14, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some((msg, is_error)) = &self.status_message {
                        let (badge_bg, text_color, icon) = if *is_error {
                            (Color32::from_rgb(45, 20, 25), Color32::from_rgb(248, 113, 113), "⚠️")
                        } else {
                            (Color32::from_rgb(20, 40, 30), Color32::from_rgb(52, 211, 153), "✔")
                        };

                        egui::Frame::NONE
                            .fill(badge_bg)
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(8, 2))
                            .show(ui, |ui| {
                                ui.label(RichText::new(format!("{icon} {msg}")).color(text_color).strong().size(11.5));
                            });
                    } else {
                        ui.label(RichText::new("🟢 Ready • Select filters, import records, or review sequential students above.").size(11.0).color(Color32::from_rgb(148, 163, 184)));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new("🦀 Built with Rust 2024 Edition").size(11.0).color(Color32::from_rgb(100, 116, 139)));
                    });
                });
            });
    }
}

// ============================================================================
// MAIN APPLICATION ENTRY POINT
// Configures graphics backend and starts the native eframe event loop
// ============================================================================
fn main() -> eframe::Result<()> {
    // Ensure stable graphics backend on Windows: avoid Vulkan driver crashes (STATUS_ACCESS_VIOLATION)
    #[cfg(target_os = "windows")]
    if std::env::var("WGPU_BACKEND").is_err() {
        // SAFETY: Executed single-threaded at the very beginning of main()
        unsafe {
            std::env::set_var("WGPU_BACKEND", "dx12");
        }
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1140.0, 740.0])
            .with_min_inner_size([900.0, 600.0])
            .with_title("🎓 Student Grade Tracker (Assignment 2 - GUI)"),
        ..Default::default()
    };

    eframe::run_native(
        "Student Grade Tracker GUI",
        native_options,
        Box::new(|_cc| Ok(Box::<StudentTrackerApp>::default())),
    )
}

// ============================================================================
// UNIT TESTS FOR ASSIGNMENT 2
// Verifies core domain logic, macros, traits, closures, and pattern matching
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    // Test 1: Verifies student! declarative macro instantiation
    #[test]
    fn test_gui_student_macro() {
        let s = student!("John", 85);
        assert_eq!(s.name, "John");
        assert_eq!(s.score, 85);
    }

    // Test 2: Verifies safe parsing with TryFrom<&str>
    #[test]
    fn test_gui_try_from_valid() {
        let res = StudentRecord::try_from("Bob, 92");
        assert!(res.is_ok());
        let s = res.unwrap();
        assert_eq!(s.name, "Bob");
        assert_eq!(s.score, 92);
        assert_eq!(s.letter_grade(), "A");
    }

    // Test 3: Verifies score validation and error return for out-of-range scores
    #[test]
    fn test_gui_try_from_invalid_score() {
        let res = StudentRecord::try_from("Eva, 150");
        assert_eq!(res, Err(GradeError::InvalidScore(150)));
    }

    // Test 4: Verifies GradeReport trait methods (letter_grade & is_passed)
    #[test]
    fn test_gui_grade_report_trait() {
        let pass_student = student!("Pass", 65);
        let fail_student = student!("Fail", 40);
        assert_eq!(pass_student.letter_grade(), "D");
        assert!(pass_student.is_passed());
        assert_eq!(fail_student.letter_grade(), "F");
        assert!(!fail_student.is_passed());
    }

    // Test 5: Verifies closures and higher-order functions (filtering and average fold)
    #[test]
    fn test_gui_average_and_filter() {
        let list = vec![student!("A", 90), student!("B", 60), student!("C", 30)];
        let passed = filter_students(&list, |s| s.is_passed());
        assert_eq!(passed.len(), 2);

        let avg = calculate_average(&list).unwrap();
        assert_eq!(avg, 60.0);
    }

    // Test 6: Verifies while-let pattern matching queue draining
    #[test]
    fn test_gui_while_let_draining() {
        let mut queue = vec![student!("A", 10), student!("B", 20)];
        let mut count = 0;
        while let Some(_) = queue.pop() {
            count += 1;
        }
        assert_eq!(count, 2);
        assert!(queue.is_empty());
    }
}
