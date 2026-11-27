//! Application state management and eframe::App trait implementation.

use crate::errors::GradeError;
use crate::models::StudentRecord;
use crate::storage::{load_from_csv, reveal_in_explorer, save_to_csv};
use crate::student;
use crate::traits::GradeReport;
use crate::ui::dashboard::render_dashboard;
use crate::ui::data_hub::render_data_hub;
use crate::ui::header::render_header;
use crate::ui::review_view::render_review_view;
use crate::ui::theme::{configure_theme, status_bar_frame, text_muted, window_background};
use eframe::egui::{self, Color32, CornerRadius, RichText};
use std::path::Path;

/// Primary navigation tabs in Modern Linear/macOS workspace
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum ActiveTab {
    Dashboard,
    ReviewQueue,
    DataHub,
}

/// Filtering options for the student table
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum FilterMode {
    All,
    Passed,
    Failed,
    Grade(char),
}

/// Sorting options for the student table
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum SortMode {
    Original,
    ScoreDesc,
    ScoreAsc,
    NameAsc,
    NameDesc,
    GradeAsc,
    GradeDesc,
}

/// Central application state managed across frames by egui
pub struct StudentTrackerApp {
    /// Active list of student records
    pub students: Vec<StudentRecord>,
    /// Controlled input for new student name
    pub new_name: String,
    /// Controlled input for new student score slider
    pub new_score: u32,
    /// Controlled input for raw TryFrom string import
    pub raw_import_input: String,
    /// Controlled input for real-time table search
    pub search_query: String,
    /// Currently selected filter mode
    pub filter_mode: FilterMode,
    /// Currently selected sort mode
    pub sort_mode: SortMode,
    /// Review queue demonstrating pattern matching
    pub review_queue: Vec<StudentRecord>,
    /// History of evaluated students enabling bidirectional navigation / undo
    pub review_history: Vec<StudentRecord>,
    /// Total count of students when queue was populated, for progress tracking
    pub review_total_count: usize,
    /// Activity audit log entries for review queue
    pub review_log: Vec<String>,
    /// Status message banner: (text, is_error)
    pub status_message: Option<(String, bool)>,
    /// Dedicated in-card status message for File I/O persistence
    pub persistence_message: Option<(String, bool)>,
    /// File path for CSV persistence
    pub storage_path: String,
    /// Controls Light (default) vs Dark mode
    pub dark_mode: bool,
    /// Currently active workspace navigation tab
    pub active_tab: ActiveTab,
    /// Index of student record currently undergoing inline editing
    pub editing_idx: Option<usize>,
    /// Controlled input for student name during inline editing
    pub edit_name: String,
    /// Controlled input for student score during inline editing
    pub edit_score: u32,
}

impl Default for StudentTrackerApp {
    /// Initializes application state, auto-loading persistent 'grades.csv' or creating it with default records.
    fn default() -> Self {
        let storage_path = "grades.csv".to_string();

        let (students, init_msg) = if Path::new(&storage_path).exists() {
            match load_from_csv(&storage_path) {
                Ok(loaded) if !loaded.is_empty() => {
                    let count = loaded.len();
                    (loaded, format!("Loaded {count} persistent records from '{storage_path}'."))
                }
                _ => {
                    let default_students = vec![
                        student!("Alice Johnson", 94),
                        student!("Bob Smith", 45),
                        student!("Charlie Brown", 82),
                        student!("David Miller", 58),
                        student!("Frank Castle", 73),
                        student!("Grace Hopper", 98),
                        student!("Hannah Abbott", 64),
                    ];
                    let _ = save_to_csv(&storage_path, &default_students);
                    (default_students, "Initialized with default syllabus roster and saved to 'grades.csv'.".to_string())
                }
            }
        } else {
            let default_students = vec![
                student!("Alice Johnson", 94),
                student!("Bob Smith", 45),
                student!("Charlie Brown", 82),
                student!("David Miller", 58),
                student!("Frank Castle", 73),
                student!("Grace Hopper", 98),
                student!("Hannah Abbott", 64),
            ];
            let _ = save_to_csv(&storage_path, &default_students);
            (default_students, "Created persistent 'grades.csv' with initial syllabus records.".to_string())
        };

        Self {
            students,
            new_name: String::new(),
            new_score: 75,
            raw_import_input: "Elon Musk, 89".to_string(),
            search_query: String::new(),
            filter_mode: FilterMode::All,
            sort_mode: SortMode::Original,
            review_queue: Vec::new(),
            review_history: Vec::new(),
            review_total_count: 0,
            review_log: vec![init_msg],
            status_message: None,
            persistence_message: None,
            storage_path,
            dark_mode: false, // Light theme is default!
            active_tab: ActiveTab::Dashboard,
            editing_idx: None,
            edit_name: String::new(),
            edit_score: 75,
        }
    }
}

impl StudentTrackerApp {
    /// Resets the application state back to the default dataset and updates persistent storage.
    pub fn reset_defaults(&mut self) {
        let cur_theme = self.dark_mode;
        let cur_tab = self.active_tab;
        let default_students = vec![
            student!("Alice Johnson", 94),
            student!("Bob Smith", 45),
            student!("Charlie Brown", 82),
            student!("David Miller", 58),
            student!("Frank Castle", 73),
            student!("Grace Hopper", 98),
            student!("Hannah Abbott", 64),
        ];
        let _ = save_to_csv(&self.storage_path, &default_students);
        self.students = default_students;
        self.editing_idx = None;
        self.edit_name.clear();
        self.review_queue.clear();
        self.review_history.clear();
        self.review_total_count = 0;
        self.dark_mode = cur_theme;
        self.active_tab = cur_tab;
        self.status_message = Some(("Reset to default roster and synced 'grades.csv'.".to_string(), false));
    }

    /// Toggles between Light and Dark mode.
    pub fn toggle_theme(&mut self) {
        self.dark_mode = !self.dark_mode;
    }

    /// Adds a validated student record to the collection and automatically persists to CSV.
    pub fn add_student(&mut self, name: &str, score: u32) -> Result<(), GradeError> {
        let record = StudentRecord::new(name, score)?;
        self.students.push(record);
        let _ = save_to_csv(&self.storage_path, &self.students);
        Ok(())
    }

    /// Initiates inline editing for a student at the given index.
    pub fn start_editing(&mut self, idx: usize) {
        if let Some(student) = self.students.get(idx) {
            self.editing_idx = Some(idx);
            self.edit_name = student.name.clone();
            self.edit_score = student.score;
        }
    }

    /// Cancels the current inline editing session.
    pub fn cancel_editing(&mut self) {
        self.editing_idx = None;
        self.edit_name.clear();
    }

    /// Validates and saves changes for the student currently being edited, persisting to CSV.
    pub fn save_editing(&mut self) -> Result<(), GradeError> {
        if let Some(idx) = self.editing_idx {
            if idx < self.students.len() {
                let updated = StudentRecord::new(&self.edit_name, self.edit_score)?;
                let old_name = self.students[idx].name.clone();
                self.students[idx] = updated;
                let _ = save_to_csv(&self.storage_path, &self.students);
                self.editing_idx = None;
                self.edit_name.clear();
                self.status_message = Some((format!("Updated '{old_name}' successfully."), false));
                return Ok(());
            }
        }
        self.editing_idx = None;
        Ok(())
    }

    /// Removes a student at the given index and automatically persists changes to CSV.
    pub fn remove_student(&mut self, idx: usize) {
        if idx < self.students.len() {
            let removed = self.students.remove(idx);
            let _ = save_to_csv(&self.storage_path, &self.students);
            if self.editing_idx == Some(idx) {
                self.cancel_editing();
            } else if let Some(edit_idx) = self.editing_idx {
                if edit_idx > idx {
                    self.editing_idx = Some(edit_idx - 1);
                }
            }
            self.status_message = Some((format!("Removed student '{}'", removed.name), false));
        }
    }

    /// Toggles sorting order on a specific column header
    pub fn toggle_sort_column(&mut self, col: &str) {
        self.sort_mode = match (col, self.sort_mode) {
            ("rank", SortMode::Original) => SortMode::ScoreDesc,
            ("rank", _) => SortMode::Original,

            ("name", SortMode::NameAsc) => SortMode::NameDesc,
            ("name", _) => SortMode::NameAsc,

            ("score", SortMode::ScoreDesc) => SortMode::ScoreAsc,
            ("score", _) => SortMode::ScoreDesc,

            ("grade", SortMode::GradeAsc) => SortMode::GradeDesc,
            ("grade", _) => SortMode::GradeAsc,

            _ => SortMode::Original,
        };
    }

    /// Automatically populates and adds a notable historical scientist for quick testing
    pub fn add_sample_student(&mut self) {
        let samples = [
            ("Nikola Tesla", 95),
            ("Ada Lovelace", 98),
            ("Alan Turing", 92),
            ("Marie Curie", 96),
            ("Richard Feynman", 89),
            ("Katherine Johnson", 94),
            ("Carl Sagan", 88),
            ("Isaac Newton", 91),
        ];
        let next_sample = samples[self.students.len() % samples.len()];
        let _ = self.add_student(next_sample.0, next_sample.1);
        self.status_message = Some((format!("Added sample student '{}' ({} pts)!", next_sample.0, next_sample.1), false));
    }

    /// Populates the review queue with all roster students or only failing students
    pub fn populate_review_queue(&mut self, only_failing: bool) {
        let students_to_load: Vec<StudentRecord> = if only_failing {
            self.students.iter().filter(|s| !s.is_passed()).cloned().collect()
        } else {
            self.students.clone()
        };
        let count = students_to_load.len();
        self.review_queue = students_to_load;
        self.review_history.clear();
        self.review_total_count = count;
        let desc = if only_failing { "failing students (< 50 pts)" } else { "students" };
        self.review_log.push(format!("Loaded {count} {desc} into review queue."));
    }

    /// Pattern matching demonstration 1: `if let` for single-step queue inspection.
    pub fn step_review_queue(&mut self) {
        if let Some(student) = self.review_queue.pop() {
            let status = if student.is_passed() { "PASS" } else { "FAIL" };
            self.review_log.push(format!(
                "Reviewed: {} | Score: {} | Grade: {} | Status: {}",
                student.name,
                student.score,
                student.letter_grade(),
                status
            ));
            self.review_history.push(student);
        } else {
            self.review_log.push("Queue is already empty!".to_string());
        }
    }

    /// Pattern matching demonstration 1b: `if let` for popping from history stack back onto review queue (Undo).
    pub fn previous_review_student(&mut self) {
        if let Some(prev) = self.review_history.pop() {
            let name = prev.name.clone();
            let score = prev.score;
            self.review_queue.push(prev);
            self.review_log.push(format!(
                "[↩ Re-queued] Restored student '{}' ({} pts) back to queue.",
                name, score
            ));
        } else {
            self.review_log.push("No previous student in review history to restore.".to_string());
        }
    }

    /// Pattern matching demonstration 2: `while let` for draining the entire queue sequentially.
    pub fn drain_review_queue(&mut self) {
        let mut processed_count = 0;
        // Drains queue sequentially until None is returned
        while let Some(student) = self.review_queue.pop() {
            processed_count += 1;
            self.review_log.push(format!(
                "[Drained] {} -> {} ({} pts)",
                student.name,
                student.letter_grade(),
                student.score
            ));
            self.review_history.push(student);
        }
        self.review_log.push(format!("Finished draining queue: {} items processed.", processed_count));
    }

    /// Exports active records to CSV disk file with compact feedback message.
    pub fn export_to_file(&mut self) {
        match save_to_csv(&self.storage_path, &self.students) {
            Ok(()) => {
                let file_name = Path::new(&self.storage_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("grades.csv");
                let msg = format!("Saved {} records to '{file_name}'", self.students.len());
                self.status_message = Some((msg.clone(), false));
                self.persistence_message = Some((msg, false));
            }
            Err(e) => {
                let msg = format!("Export failed: {e}");
                self.status_message = Some((msg.clone(), true));
                self.persistence_message = Some((msg, true));
            }
        }
    }

    /// Loads student records from CSV disk file with compact feedback message.
    pub fn load_from_file(&mut self) {
        match load_from_csv(&self.storage_path) {
            Ok(loaded) => {
                let count = loaded.len();
                self.students = loaded;
                let file_name = Path::new(&self.storage_path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("grades.csv");
                let msg = format!("Loaded {count} records from '{file_name}'");
                self.status_message = Some((msg.clone(), false));
                self.persistence_message = Some((msg, false));
            }
            Err(e) => {
                let msg = format!("Import failed: {e}");
                self.status_message = Some((msg.clone(), true));
                self.persistence_message = Some((msg, true));
            }
        }
    }

    /// Prompts user with native Save File Dialog to choose destination location and saves records.
    pub fn save_with_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("CSV Spreadsheet (*.csv)", &["csv"])
            .set_file_name("grades.csv")
            .save_file()
        {
            self.storage_path = path.display().to_string();
            self.export_to_file();
        }
    }

    /// Prompts user with native Open File Dialog to pick any CSV file and loads records.
    pub fn load_with_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter("CSV Spreadsheet (*.csv)", &["csv"])
            .pick_file()
        {
            self.storage_path = path.display().to_string();
            self.load_from_file();
        }
    }

    /// Opens Windows File Explorer highlighting the storage file.
    pub fn open_storage_location(&self) {
        reveal_in_explorer(&self.storage_path);
    }
}

// ============================================================================
// GUI APPLICATION IMPLEMENTATION (eframe::App)
// Immediate-mode frame rendering callback executed each display tick
// ============================================================================
impl eframe::App for StudentTrackerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        configure_theme(ui.ctx(), self.dark_mode);

        let bg = window_background(self.dark_mode);

        // 1. Paints entire window surface so there is zero unpainted gap or black backbuffer
        ui.painter().rect_filled(ui.max_rect(), 0.0, bg);

        // 2. Cohesive root container with balanced margins (ensures right side is never cut off!)
        egui::Frame::NONE
            .fill(bg)
            .inner_margin(egui::Margin::symmetric(16, 10))
            .show(ui, |ui| {
                let inner_avail = ui.available_size();
                ui.set_min_size(inner_avail);
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 6.0);
                ui.spacing_mut().button_padding = egui::vec2(8.0, 4.0);

                // 1. TOP HEADER & NAVIGATION TABS
                render_header(self, ui);

                ui.add_space(6.0);

                // 2. MAIN ACTIVE TAB WORKSPACE
                let available_h = ui.available_height().max(380.0) - 36.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), available_h),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| match self.active_tab {
                        ActiveTab::Dashboard => render_dashboard(self, ui),
                        ActiveTab::ReviewQueue => render_review_view(self, ui),
                        ActiveTab::DataHub => render_data_hub(self, ui),
                    },
                );

                // 3. BOTTOM STATUS BAR (Always visible at the bottom)
                ui.add_space(4.0);
                status_bar_frame(self.dark_mode).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if let Some((msg, is_error)) = &self.status_message {
                            let (badge_bg, text_color, icon) = if *is_error {
                                if self.dark_mode {
                                    (Color32::from_rgb(45, 20, 25), Color32::from_rgb(248, 113, 113), "⚠️")
                                } else {
                                    (Color32::from_rgb(254, 242, 242), Color32::from_rgb(220, 38, 38), "⚠️")
                                }
                            } else if self.dark_mode {
                                (Color32::from_rgb(20, 40, 30), Color32::from_rgb(52, 211, 153), "✔")
                            } else {
                                (Color32::from_rgb(240, 253, 244), Color32::from_rgb(22, 163, 74), "✔")
                            };

                            egui::Frame::NONE
                                .fill(badge_bg)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(egui::Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("{icon} {msg}")).color(text_color).strong().size(11.0));
                                });
                        } else {
                            ui.label(
                                RichText::new("● Ready • Select tabs, filter records, or edit students.")
                                    .size(10.5)
                                    .color(text_muted(self.dark_mode)),
                            );
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("Rust: Memory-Safe Programming • University of Debrecen")
                                    .size(10.5)
                                    .color(text_muted(self.dark_mode)),
                            );
                        });
                    });
                });
            });
    }
}
