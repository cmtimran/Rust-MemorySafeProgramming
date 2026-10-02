use eframe::egui::{self, Color32, RichText};
use std::convert::TryFrom;
use std::fmt;

// ============================================================================
// TECHNIQUE 1: Custom Error Handling
// ============================================================================
#[derive(Debug, Clone, PartialEq)]
pub enum GradeError {
    InvalidFormat(String),
    InvalidScore(u32),
    EmptyList,
}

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

impl std::error::Error for GradeError {}

// ============================================================================
// DOMAIN MODEL & MACRO
// ============================================================================
#[derive(Debug, Clone, PartialEq)]
pub struct StudentRecord {
    pub name: String,
    pub score: u32,
}

// Declarative macro for quick student construction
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
// TECHNIQUE 2: TryFrom and TryInto Trait Conversions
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

// ============================================================================
// TECHNIQUE 3: Custom Trait Implementation (GradeReport)
// ============================================================================
pub trait GradeReport {
    fn letter_grade(&self) -> &'static str;
    fn grade_color(&self) -> Color32;
    fn is_passed(&self) -> bool;
}

impl GradeReport for StudentRecord {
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

    fn grade_color(&self) -> Color32 {
        match self.score {
            90..=100 => Color32::from_rgb(46, 204, 113),  // Emerald Green
            80..=89 => Color32::from_rgb(52, 152, 219),   // Peter River Blue
            70..=79 => Color32::from_rgb(155, 89, 182),  // Amethyst Purple
            60..=69 => Color32::from_rgb(241, 196, 15),  // Sunflower Yellow
            50..=59 => Color32::from_rgb(230, 126, 34),  // Carrot Orange
            _ => Color32::from_rgb(231, 76, 60),         // Alizarin Red
        }
    }

    fn is_passed(&self) -> bool {
        self.score >= 50
    }
}

// ============================================================================
// TECHNIQUE 4: Higher-Order Functions (HOF) & Closures
// ============================================================================
pub fn filter_students<F>(students: &[StudentRecord], predicate: F) -> Vec<&StudentRecord>
where
    F: Fn(&StudentRecord) -> bool,
{
    students.iter().filter(|s| predicate(s)).collect()
}

pub fn calculate_average(students: &[StudentRecord]) -> Result<f64, GradeError> {
    if students.is_empty() {
        return Err(GradeError::EmptyList);
    }
    let total: u32 = students.iter().fold(0, |acc, s| acc + s.score);
    Ok(total as f64 / students.len() as f64)
}

// ============================================================================
// GUI APPLICATION STATE
// ============================================================================
#[derive(PartialEq, Clone, Copy)]
enum FilterMode {
    All,
    Passed,
    Failed,
}

#[derive(PartialEq, Clone, Copy)]
enum SortMode {
    Original,
    ScoreDesc,
    ScoreAsc,
    NameAsc,
}

pub struct StudentTrackerApp {
    students: Vec<StudentRecord>,
    new_name: String,
    new_score: u32,
    raw_import_input: String,
    search_query: String,
    filter_mode: FilterMode,
    sort_mode: SortMode,
    review_queue: Vec<StudentRecord>,
    review_log: Vec<String>,
    status_message: Option<(String, bool)>, // (message, is_error)
}

impl Default for StudentTrackerApp {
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

impl eframe::App for StudentTrackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // Top Header
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.heading(RichText::new("🎓 Student Grade Tracker").strong().size(22.0));
                ui.label(RichText::new("(Assignment 2 - GUI)").color(Color32::LIGHT_GRAY));
            });
            ui.label(
                RichText::new("A desktop application featuring Rust memory safety, closures, traits, macros, and pattern matching.")
                    .italics()
                    .color(Color32::GRAY),
            );
            ui.separator();
        });

        // Main Layout: Split into Left Control Panel and Right Display Area
        ui.columns(2, |columns| {
            // LEFT COLUMN: Forms, Import, and Actions
            columns[0].vertical(|ui| {
                ui.group(|ui| {
                    ui.heading(RichText::new("➕ Add New Student").size(16.0));
                    ui.add_space(4.0);

                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut self.new_name);
                    });

                    ui.horizontal(|ui| {
                        ui.label("Score (0-100):");
                        ui.add(egui::Slider::new(&mut self.new_score, 0..=100));
                    });

                    ui.add_space(4.0);
                    if ui.button("➕ Add Student Record").clicked() {
                        let trimmed = self.new_name.trim();
                        if trimmed.is_empty() {
                            self.status_message = Some(("Student name cannot be empty!".to_string(), true));
                        } else {
                            self.students.push(StudentRecord {
                                name: trimmed.to_string(),
                                score: self.new_score,
                            });
                            self.status_message = Some((format!("Successfully added student '{}'!", trimmed), false));
                            self.new_name.clear();
                        }
                    }
                });

                ui.add_space(8.0);

                // Quick Raw Import via TryFrom
                ui.group(|ui| {
                    ui.heading(RichText::new("📥 Quick Import (TryFrom)").size(16.0));
                    ui.label("Parse string using TryFrom trait (e.g. 'Name, Score'):");
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut self.raw_import_input);
                        if ui.button("Import").clicked() {
                            match StudentRecord::try_from(self.raw_import_input.as_str()) {
                                Ok(student) => {
                                    let msg = format!("Imported: {} with score {}", student.name, student.score);
                                    self.students.push(student);
                                    self.status_message = Some((msg, false));
                                    self.raw_import_input.clear();
                                }
                                Err(err) => {
                                    self.status_message = Some((format!("TryFrom Error: {err}"), true));
                                }
                            }
                        }
                    });
                });

                ui.add_space(8.0);

                // Sequential Queue Reviewer (Demonstrating `while let` and `if let`)
                ui.group(|ui| {
                    ui.heading(RichText::new("📋 Review Queue (Pattern Matching)").size(16.0));
                    ui.label(format!("Queue count: {} pending", self.review_queue.len()));

                    ui.horizontal(|ui| {
                        if ui.button("📥 Load Students to Queue").clicked() {
                            self.review_queue = self.students.clone();
                            self.review_log.push(format!("Loaded {} students into review queue.", self.review_queue.len()));
                        }

                        // if let demonstration
                        if ui.button("Step Next (if let)").clicked() {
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

                        // while let demonstration
                        if ui.button("Drain All (while let)").clicked() {
                            let mut processed_count = 0;
                            while let Some(student) = self.review_queue.pop() {
                                processed_count += 1;
                                self.review_log.push(format!(
                                    "[Drained] {} -> {} ({})",
                                    student.name, student.letter_grade(), student.score
                                ));
                            }
                            self.review_log.push(format!("Finished draining queue: {} items processed.", processed_count));
                        }
                    });

                    ui.add_space(4.0);
                    egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
                        for log in self.review_log.iter().rev() {
                            ui.label(RichText::new(format!("• {log}")).size(11.0).color(Color32::LIGHT_GRAY));
                        }
                    });
                });

                ui.add_space(8.0);

                // Quick Batch / Sample controls
                ui.horizontal(|ui| {
                    if ui.button("🔄 Reset Sample Data").clicked() {
                        *self = StudentTrackerApp::default();
                    }
                    if ui.button("🗑 Clear All").clicked() {
                        self.students.clear();
                        self.status_message = Some(("Cleared all student records.".to_string(), false));
                    }
                });
            });

            // RIGHT COLUMN: Statistics Dashboard, Filter & Student Table
            columns[1].vertical(|ui| {
                // Key Statistics Cards
                ui.group(|ui| {
                    ui.heading(RichText::new("📊 Class Analytics & Statistics").size(16.0));
                    ui.add_space(4.0);

                    let total_count = self.students.len();
                    let passed_count = filter_students(&self.students, |s| s.is_passed()).len();
                    let failed_count = total_count - passed_count;
                    let pass_percentage = if total_count > 0 {
                        (passed_count as f64 / total_count as f64) * 100.0
                    } else {
                        0.0
                    };

                    let avg_display = match calculate_average(&self.students) {
                        Ok(avg) => format!("{:.1}", avg),
                        Err(_) => "N/A".to_string(),
                    };

                    let top_performer = self.students.iter().max_by_key(|s| s.score);
                    let lowest_performer = self.students.iter().min_by_key(|s| s.score);

                    ui.columns(4, |stat_cols| {
                        stat_cols[0].vertical(|ui| {
                            ui.label(RichText::new("Total Students").size(12.0).color(Color32::GRAY));
                            ui.heading(RichText::new(total_count.to_string()).size(20.0));
                        });
                        stat_cols[1].vertical(|ui| {
                            ui.label(RichText::new("Class Average").size(12.0).color(Color32::GRAY));
                            ui.heading(RichText::new(avg_display).color(Color32::from_rgb(52, 152, 219)).size(20.0));
                        });
                        stat_cols[2].vertical(|ui| {
                            ui.label(RichText::new("Pass Rate").size(12.0).color(Color32::GRAY));
                            ui.heading(RichText::new(format!("{:.0}%", pass_percentage)).color(Color32::from_rgb(46, 204, 113)).size(20.0));
                        });
                        stat_cols[3].vertical(|ui| {
                            ui.label(RichText::new("Passed / Failed").size(12.0).color(Color32::GRAY));
                            ui.heading(RichText::new(format!("{passed_count} / {failed_count}")).size(18.0));
                        });
                    });

                    if let Some(top) = top_performer {
                        ui.add_space(4.0);
                        ui.label(RichText::new(format!(
                            "🏆 Top Performer: {} with {} points | ⚠️ Lowest: {} ({} points)",
                            top.name,
                            top.score,
                            lowest_performer.map_or("N/A", |s| &s.name),
                            lowest_performer.map_or(0, |s| s.score)
                        )).size(11.0).color(Color32::KHAKI));
                    }
                });

                ui.add_space(6.0);

                // Filters and Search Bar
                ui.horizontal(|ui| {
                    ui.label("Search:");
                    ui.text_edit_singleline(&mut self.search_query);

                    ui.separator();

                    ui.selectable_value(&mut self.filter_mode, FilterMode::All, "All");
                    ui.selectable_value(&mut self.filter_mode, FilterMode::Passed, "Passed (>=50)");
                    ui.selectable_value(&mut self.filter_mode, FilterMode::Failed, "Failed (<50)");

                    ui.separator();

                    egui::ComboBox::from_label("Sort")
                        .selected_text(match self.sort_mode {
                            SortMode::Original => "Original",
                            SortMode::ScoreDesc => "Score: High to Low",
                            SortMode::ScoreAsc => "Score: Low to High",
                            SortMode::NameAsc => "Name: A to Z",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.sort_mode, SortMode::Original, "Original");
                            ui.selectable_value(&mut self.sort_mode, SortMode::ScoreDesc, "Score: High to Low");
                            ui.selectable_value(&mut self.sort_mode, SortMode::ScoreAsc, "Score: Low to High");
                            ui.selectable_value(&mut self.sort_mode, SortMode::NameAsc, "Name: A to Z");
                        });
                });

                ui.add_space(6.0);

                // Student Records List Table
                ui.group(|ui| {
                    ui.heading(RichText::new("📑 Student Records").size(15.0));

                    // Filter students with closures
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

                    // Sort records based on selected mode
                    match self.sort_mode {
                        SortMode::Original => {}
                        SortMode::ScoreDesc => filtered.sort_by(|a, b| b.1.score.cmp(&a.1.score)),
                        SortMode::ScoreAsc => filtered.sort_by(|a, b| a.1.score.cmp(&b.1.score)),
                        SortMode::NameAsc => filtered.sort_by(|a, b| a.1.name.cmp(&b.1.name)),
                    }

                    let mut remove_index = None;

                    egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                        egui::Grid::new("student_table")
                            .num_columns(6)
                            .spacing([12.0, 8.0])
                            .striped(true)
                            .show(ui, |ui| {
                                // Header
                                ui.strong("#");
                                ui.strong("Student Name");
                                ui.strong("Score");
                                ui.strong("Grade");
                                ui.strong("Status");
                                ui.strong("Action");
                                ui.end_row();

                                for (row_num, (orig_idx, student)) in filtered.iter().enumerate() {
                                    ui.label((row_num + 1).to_string());
                                    ui.label(RichText::new(&student.name).strong());
                                    ui.label(format!("{}/100", student.score));

                                    // Letter Grade with custom trait color
                                    ui.label(
                                        RichText::new(student.letter_grade())
                                            .strong()
                                            .color(student.grade_color()),
                                    );

                                    // Status pill
                                    if student.is_passed() {
                                        ui.label(RichText::new("PASS").color(Color32::GREEN));
                                    } else {
                                        ui.label(RichText::new("FAIL").color(Color32::RED));
                                    }

                                    // Delete button
                                    if ui.button("❌").on_hover_text("Delete student record").clicked() {
                                        remove_index = Some(*orig_idx);
                                    }

                                    ui.end_row();
                                }
                            });
                    });

                    // Remove student if delete clicked
                    if let Some(idx) = remove_index {
                        if idx < self.students.len() {
                            let removed = self.students.remove(idx);
                            self.status_message = Some((format!("Removed '{}'", removed.name), false));
                        }
                    }
                });
            });
        });

        // Bottom Status Bar
        ui.separator();
        ui.horizontal(|ui| {
            if let Some((msg, is_error)) = &self.status_message {
                let color = if *is_error { Color32::LIGHT_RED } else { Color32::LIGHT_GREEN };
                ui.label(RichText::new(format!("📢 {msg}")).color(color).strong());
            } else {
                ui.label(RichText::new("Ready. Select or add students above.").color(Color32::GRAY));
            }
        });
    }
}

// ============================================================================
// MAIN ENTRY POINT
// ============================================================================
fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([960.0, 680.0])
            .with_min_inner_size([700.0, 500.0])
            .with_title("Student Grade Tracker (Assignment 2 - GUI)"),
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
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gui_student_macro() {
        let s = student!("John", 85);
        assert_eq!(s.name, "John");
        assert_eq!(s.score, 85);
    }

    #[test]
    fn test_gui_try_from_valid() {
        let res = StudentRecord::try_from("Bob, 92");
        assert!(res.is_ok());
        let s = res.unwrap();
        assert_eq!(s.name, "Bob");
        assert_eq!(s.score, 92);
        assert_eq!(s.letter_grade(), "A");
    }

    #[test]
    fn test_gui_try_from_invalid_score() {
        let res = StudentRecord::try_from("Eva, 150");
        assert_eq!(res, Err(GradeError::InvalidScore(150)));
    }

    #[test]
    fn test_gui_grade_report_trait() {
        let pass_student = student!("Pass", 65);
        let fail_student = student!("Fail", 40);
        assert_eq!(pass_student.letter_grade(), "D");
        assert!(pass_student.is_passed());
        assert_eq!(fail_student.letter_grade(), "F");
        assert!(!fail_student.is_passed());
    }

    #[test]
    fn test_gui_average_and_filter() {
        let list = vec![student!("A", 90), student!("B", 60), student!("C", 30)];
        let passed = filter_students(&list, |s| s.is_passed());
        assert_eq!(passed.len(), 2);

        let avg = calculate_average(&list).unwrap();
        assert_eq!(avg, 60.0);
    }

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
