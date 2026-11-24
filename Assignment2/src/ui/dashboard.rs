//! Dashboard view displaying analytics KPIs, distribution charts, and the student data table.
//! Styled with Modern Linear / macOS desktop aesthetic with full-width responsive layout.

use crate::analytics::{
    calculate_average, calculate_median, filter_students, find_lowest_performer, find_top_performer,
    grade_distribution,
};
use crate::app::{FilterMode, SortMode, StudentTrackerApp};
use crate::models::StudentRecord;
use crate::traits::GradeReport;
use crate::ui::theme::{card_frame, stat_card_frame, text_muted, text_primary, text_secondary};
use eframe::egui::{self, Color32, CornerRadius, RichText};

/// Renders the main dashboard containing class analytics, balanced toolbar, and full-width records table.
pub fn render_dashboard(app: &mut StudentTrackerApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;

    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.available_height()),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            // ----------------------------------------------------------------
            // 1. TOP METRICS ROW (4 Equal 25% KPI Cards)
            // ----------------------------------------------------------------
            let total_count = app.students.len();
            let passed_count = filter_students(&app.students, |s| s.is_passed()).len();
            let failed_count = total_count.saturating_sub(passed_count);
            let pass_percentage = if total_count > 0 {
                (passed_count as f64 / total_count as f64) * 100.0
            } else {
                0.0
            };

            let avg_display = match calculate_average(&app.students) {
                Ok(avg) => format!("{:.1}", avg),
                Err(_) => "N/A".to_string(),
            };
            let median_display = match calculate_median(&app.students) {
                Ok(med) => format!("{:.1}", med),
                Err(_) => "N/A".to_string(),
            };

            let top_performer = find_top_performer(&app.students);
            let lowest_performer = find_lowest_performer(&app.students);

            ui.columns(4, |cols| {
                // Stat 1: Total Students
                cols[0].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    stat_card_frame(if dark { Color32::from_rgb(51, 65, 85) } else { Color32::from_rgb(148, 163, 184) }, dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(66.0);
                        ui.label(RichText::new("TOTAL STUDENTS").size(9.5).strong().color(text_muted(dark)));
                        ui.add_space(2.0);
                        ui.heading(RichText::new(total_count.to_string()).size(22.0).strong().color(text_primary(dark)));
                        ui.label(RichText::new(format!("Median: {median_display} pts")).size(10.0).color(text_muted(dark)));
                    });
                });

                // Stat 2: Class Average (via fold HOF)
                cols[1].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    stat_card_frame(Color32::from_rgb(14, 165, 233), dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(66.0);
                        ui.label(RichText::new("CLASS AVERAGE").size(9.5).strong().color(text_muted(dark)));
                        ui.add_space(2.0);
                        ui.heading(RichText::new(avg_display).size(22.0).strong().color(Color32::from_rgb(14, 165, 233)));
                        ui.label(RichText::new("Scale: 0-100 pts").size(10.0).color(text_muted(dark)));
                    });
                });

                // Stat 3: Pass Rate with visual progress bar
                cols[2].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    stat_card_frame(Color32::from_rgb(34, 197, 94), dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(66.0);
                        ui.label(RichText::new("PASS RATE").size(9.5).strong().color(text_muted(dark)));
                        ui.add_space(2.0);
                        ui.heading(RichText::new(format!("{:.0}%", pass_percentage)).size(22.0).strong().color(Color32::from_rgb(34, 197, 94)));
                        let prog = (pass_percentage as f32 / 100.0).clamp(0.0, 1.0);
                        ui.add(egui::ProgressBar::new(prog).fill(Color32::from_rgb(34, 197, 94)).desired_height(4.0));
                    });
                });

                // Stat 4: Passed / Failed Ratio
                cols[3].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    stat_card_frame(Color32::from_rgb(99, 102, 241), dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(66.0);
                        ui.label(RichText::new("PASSED / FAILED").size(9.5).strong().color(text_muted(dark)));
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.heading(RichText::new(passed_count.to_string()).size(20.0).strong().color(Color32::from_rgb(34, 197, 94)));
                            ui.label(RichText::new("/").size(16.0).color(text_muted(dark)));
                            ui.heading(RichText::new(failed_count.to_string()).size(20.0).strong().color(Color32::from_rgb(239, 68, 68)));
                        });
                        ui.label(RichText::new("Pass criteria: ≥50").size(10.0).color(text_muted(dark)));
                    });
                });
            });

            ui.add_space(6.0);

            // ----------------------------------------------------------------
            // 2. SPOTLIGHT & PERFORMANCE BANNER
            // ----------------------------------------------------------------
            if let Some(top) = top_performer {
                let (banner_bg, banner_stroke) = if dark {
                    (Color32::from_rgb(28, 25, 20), Color32::from_rgb(120, 85, 25))
                } else {
                    (Color32::from_rgb(254, 252, 232), Color32::from_rgb(250, 204, 21))
                };

                egui::Frame::NONE
                    .fill(banner_bg)
                    .stroke(egui::Stroke::new(1.0, banner_stroke))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(14, 6))
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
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
                                .color(if dark { Color32::from_rgb(251, 191, 36) } else { Color32::from_rgb(180, 83, 9) }),
                            );
                            ui.label(RichText::new("|").color(text_muted(dark)));
                            ui.label(
                                RichText::new(format!(
                                    "⚠️ Lowest: {} ({} pts)",
                                    lowest_performer.map_or("N/A", |s| &s.name),
                                    lowest_performer.map_or(0, |s| s.score)
                                ))
                                .size(11.0)
                                .color(Color32::from_rgb(239, 68, 68)),
                            );

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.add_space(6.0);
                                let dist = grade_distribution(&app.students);
                                ui.label(RichText::new(format!("A:{} B:{} C:{} D:{} E:{} F:{}", dist[0], dist[1], dist[2], dist[3], dist[4], dist[5])).size(10.5).color(text_muted(dark)));
                                ui.label(RichText::new("Distribution:").size(10.5).color(text_muted(dark)));
                            });
                        });
                    });
            }

            ui.add_space(6.0);

            // ----------------------------------------------------------------
            // 3. BALANCED ACTION & FILTER TOOLBAR (Full Width)
            // ----------------------------------------------------------------
            card_frame(dark).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    // Left side: Quick Add Form
                    ui.label(RichText::new("➕").size(13.0));
                    ui.add_sized([135.0, 22.0], egui::TextEdit::singleline(&mut app.new_name).hint_text("Student Name"));
                    ui.add_sized([90.0, 22.0], egui::Slider::new(&mut app.new_score, 0..=100).text("pts"));

                    let add_btn = egui::Button::new(
                        RichText::new("Add").size(11.0).strong().color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(79, 70, 229))
                    .stroke(egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)));

                    if ui.add(add_btn).clicked() {
                        match app.add_student(&app.new_name.clone(), app.new_score) {
                            Ok(()) => {
                                let name = app.new_name.trim().to_string();
                                app.status_message = Some((format!("Added student '{name}' ({})!", app.new_score), false));
                                app.new_name.clear();
                            }
                            Err(err) => {
                                app.status_message = Some((format!("Error: {err}"), true));
                            }
                        }
                    }

                    // Right side: Search, Filter chips, and Sort dropdown
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(6.0);
                        // Sort dropdown
                        egui::ComboBox::from_id_salt("student_sort_combo_linear")
                            .selected_text(match app.sort_mode {
                                SortMode::Original => "Original Order",
                                SortMode::ScoreDesc => "Score: High to Low",
                                SortMode::ScoreAsc => "Score: Low to High",
                                SortMode::NameAsc => "Name: A to Z",
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut app.sort_mode, SortMode::Original, "Original Order");
                                ui.selectable_value(&mut app.sort_mode, SortMode::ScoreDesc, "Score: High to Low");
                                ui.selectable_value(&mut app.sort_mode, SortMode::ScoreAsc, "Score: Low to High");
                                ui.selectable_value(&mut app.sort_mode, SortMode::NameAsc, "Name: A to Z");
                            });
                        ui.label(RichText::new("Sort:").size(11.0).color(text_secondary(dark)));

                        ui.separator();

                        // Status segmented chips
                        ui.selectable_value(&mut app.filter_mode, FilterMode::Failed, format!("Failed ({failed_count})"));
                        ui.selectable_value(&mut app.filter_mode, FilterMode::Passed, format!("Passed ({passed_count})"));
                        ui.selectable_value(&mut app.filter_mode, FilterMode::All, format!("All ({total_count})"));

                        ui.separator();

                        // Search box
                        ui.add_sized([140.0, 22.0], egui::TextEdit::singleline(&mut app.search_query).hint_text("Filter records..."));
                        ui.label(RichText::new("🔍").size(12.0));
                    });
                });
            });

            ui.add_space(6.0);

            // ----------------------------------------------------------------
            // 4. FULL-WIDTH RESPONSIVE DATA TABLE WITH INLINE ROW EDITING
            // ----------------------------------------------------------------
            card_frame(dark).show(ui, |ui| {
                ui.set_min_width(ui.available_width());

                let query = app.search_query.to_lowercase();
                let mut filtered: Vec<(usize, StudentRecord)> = app
                    .students
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| {
                        let match_filter = match app.filter_mode {
                            FilterMode::All => true,
                            FilterMode::Passed => s.is_passed(),
                            FilterMode::Failed => !s.is_passed(),
                        };
                        let match_query = query.is_empty() || s.name.to_lowercase().contains(&query);
                        match_filter && match_query
                    })
                    .map(|(idx, s)| (idx, s.clone()))
                    .collect();

                match app.sort_mode {
                    SortMode::Original => {}
                    SortMode::ScoreDesc => filtered.sort_by(|a, b| b.1.score.cmp(&a.1.score)),
                    SortMode::ScoreAsc => filtered.sort_by(|a, b| a.1.score.cmp(&b.1.score)),
                    SortMode::NameAsc => filtered.sort_by(|a, b| a.1.name.cmp(&b.1.name)),
                }

                let mut start_edit_idx = None;
                let mut remove_index = None;
                let mut save_edit_requested = false;
                let mut cancel_edit_requested = false;

                if filtered.is_empty() {
                    ui.add_space(18.0);
                    ui.vertical_centered(|ui| {
                        ui.label(RichText::new("🔍 No student records match the current filter.").size(12.0).color(text_muted(dark)));
                        ui.label(RichText::new("Add records above or reset search query.").size(10.5).color(text_muted(dark)));
                    });
                    ui.add_space(18.0);
                } else {
                    let total_w = ui.available_width() - 36.0;
                    let col_rank_w = 55.0f32;
                    let col_grade_w = 120.0f32;
                    let col_status_w = 110.0f32;
                    let col_actions_w = 150.0f32;
                    let spacing_total = 5.0 * 14.0f32;
                    let fixed_total = col_rank_w + col_grade_w + col_status_w + col_actions_w + spacing_total;

                    // Remaining space distributed 52% to name, 48% to score
                    let remaining = (total_w - fixed_total).max(400.0);
                    let col_name_w = (remaining * 0.52).max(220.0);
                    let col_score_w = (remaining * 0.48).max(200.0);

                    egui::ScrollArea::vertical()
                        .id_salt("records_table_scroll_linear")
                        .max_height(235.0)
                        .show(ui, |ui| {
                            egui::Grid::new("student_table_grid_linear")
                                .num_columns(6)
                                .spacing([14.0, 7.0])
                                .striped(true)
                                .show(ui, |ui| {
                                    // Table Header Row
                                    ui.allocate_ui_with_layout(egui::vec2(col_rank_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(col_rank_w);
                                        ui.set_max_width(col_rank_w);
                                        ui.strong(RichText::new("RANK").size(10.5).color(text_muted(dark)));
                                    });
                                    ui.allocate_ui_with_layout(egui::vec2(col_name_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(col_name_w);
                                        ui.set_max_width(col_name_w);
                                        ui.strong(RichText::new("STUDENT NAME").size(10.5).color(text_primary(dark)));
                                    });
                                    ui.allocate_ui_with_layout(egui::vec2(col_score_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(col_score_w);
                                        ui.set_max_width(col_score_w);
                                        ui.strong(RichText::new("SCORE").size(10.5).color(text_primary(dark)));
                                    });
                                    ui.allocate_ui_with_layout(egui::vec2(col_grade_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(col_grade_w);
                                        ui.set_max_width(col_grade_w);
                                        ui.strong(RichText::new("LETTER GRADE").size(10.5).color(text_primary(dark)));
                                    });
                                    ui.allocate_ui_with_layout(egui::vec2(col_status_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(col_status_w);
                                        ui.set_max_width(col_status_w);
                                        ui.strong(RichText::new("STATUS").size(10.5).color(text_primary(dark)));
                                    });
                                    ui.allocate_ui_with_layout(egui::vec2(col_actions_w, 20.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                        ui.set_min_width(col_actions_w);
                                        ui.set_max_width(col_actions_w);
                                        ui.strong(RichText::new("ACTIONS").size(10.5).color(text_primary(dark)));
                                    });
                                    ui.end_row();

                                    for (row_num, (orig_idx, student)) in filtered.iter().enumerate() {
                                        let is_editing = app.editing_idx == Some(*orig_idx);

                                        // Column 1: Rank #
                                        ui.allocate_ui_with_layout(egui::vec2(col_rank_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                            ui.set_min_width(col_rank_w);
                                            ui.set_max_width(col_rank_w);
                                            ui.label(RichText::new(format!("#{:>2}", row_num + 1)).color(text_muted(dark)).monospace());
                                        });

                                        if is_editing {
                                            // INLINE EDIT MODE FOR ROW
                                            // Column 2: Editable Name TextEdit
                                            ui.allocate_ui_with_layout(egui::vec2(col_name_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_name_w);
                                                ui.set_max_width(col_name_w);
                                                ui.add_sized([col_name_w - 8.0, 22.0], egui::TextEdit::singleline(&mut app.edit_name));
                                            });

                                            // Column 3: Editable Score Slider
                                            ui.allocate_ui_with_layout(egui::vec2(col_score_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_score_w);
                                                ui.set_max_width(col_score_w);
                                                ui.add_sized([col_score_w - 8.0, 22.0], egui::Slider::new(&mut app.edit_score, 0..=100).text("pts"));
                                            });

                                            // Column 4: Dynamic Letter Grade Preview
                                            let preview_grade = match app.edit_score {
                                                90..=100 => ("A", Color32::from_rgb(34, 197, 94)),
                                                80..=89 => ("B", Color32::from_rgb(14, 165, 233)),
                                                70..=79 => ("C", Color32::from_rgb(168, 85, 247)),
                                                60..=69 => ("D", Color32::from_rgb(234, 179, 8)),
                                                50..=59 => ("E", Color32::from_rgb(249, 115, 22)),
                                                _ => ("F", Color32::from_rgb(239, 68, 68)),
                                            };
                                            ui.allocate_ui_with_layout(egui::vec2(col_grade_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_grade_w);
                                                ui.set_max_width(col_grade_w);
                                                egui::Frame::NONE
                                                    .fill(preview_grade.1.gamma_multiply(0.18))
                                                    .stroke(egui::Stroke::new(1.0, preview_grade.1))
                                                    .corner_radius(CornerRadius::same(5))
                                                    .inner_margin(egui::Margin::symmetric(7, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(RichText::new(format!("Grade {}", preview_grade.0)).strong().size(10.5).color(preview_grade.1));
                                                    });
                                            });

                                            // Column 5: Dynamic Pass/Fail Preview
                                            let is_pass = app.edit_score >= 50;
                                            ui.allocate_ui_with_layout(egui::vec2(col_status_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_status_w);
                                                ui.set_max_width(col_status_w);
                                                if is_pass {
                                                    let pass_color = Color32::from_rgb(34, 197, 94);
                                                    egui::Frame::NONE
                                                        .fill(if dark { Color32::from_rgba_premultiplied(16, 185, 129, 32) } else { Color32::from_rgb(240, 253, 244) })
                                                        .stroke(egui::Stroke::new(1.0, pass_color))
                                                        .corner_radius(CornerRadius::same(5))
                                                        .inner_margin(egui::Margin::symmetric(7, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(RichText::new("✔ PASS").strong().size(10.0).color(pass_color));
                                                        });
                                                } else {
                                                    let fail_color = Color32::from_rgb(239, 68, 68);
                                                    egui::Frame::NONE
                                                        .fill(if dark { Color32::from_rgba_premultiplied(239, 68, 68, 32) } else { Color32::from_rgb(254, 242, 242) })
                                                        .stroke(egui::Stroke::new(1.0, fail_color))
                                                        .corner_radius(CornerRadius::same(5))
                                                        .inner_margin(egui::Margin::symmetric(7, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(RichText::new("✖ FAIL").strong().size(10.0).color(fail_color));
                                                        });
                                                }
                                            });

                                            // Column 6: Save & Cancel Buttons
                                            ui.allocate_ui_with_layout(egui::vec2(col_actions_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_actions_w);
                                                ui.set_max_width(col_actions_w);
                                                let save_btn = egui::Button::new(
                                                    RichText::new("✔ Save").size(10.5).strong().color(Color32::WHITE),
                                                )
                                                .fill(Color32::from_rgb(16, 185, 129))
                                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(5, 150, 105)));

                                                if ui.add(save_btn).on_hover_text("Save changes to student and persist to CSV").clicked() {
                                                    save_edit_requested = true;
                                                }

                                                let cancel_btn = egui::Button::new(
                                                    RichText::new("✖").size(10.5).color(text_muted(dark)),
                                                )
                                                .fill(if dark { Color32::from_rgb(30, 41, 59) } else { Color32::from_rgb(241, 245, 249) })
                                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(148, 163, 184)));

                                                if ui.add(cancel_btn).on_hover_text("Cancel editing").clicked() {
                                                    cancel_edit_requested = true;
                                                }
                                            });
                                        } else {
                                            // NORMAL DISPLAY MODE FOR ROW
                                            // Column 2: Student Name
                                            ui.allocate_ui_with_layout(egui::vec2(col_name_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_name_w);
                                                ui.set_max_width(col_name_w);
                                                ui.label(RichText::new(&student.name).strong().size(13.0).color(text_primary(dark)));
                                            });

                                            // Column 3: Score + Progress Bar
                                            ui.allocate_ui_with_layout(egui::vec2(col_score_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_score_w);
                                                ui.set_max_width(col_score_w);
                                                ui.horizontal(|ui| {
                                                    ui.label(RichText::new(format!("{}/100", student.score)).strong().color(text_primary(dark)));
                                                    let fraction = (student.score as f32 / 100.0).clamp(0.0, 1.0);
                                                    let bar_w = (col_score_w - 75.0).max(60.0);
                                                    ui.add(egui::ProgressBar::new(fraction).fill(student.grade_color()).desired_width(bar_w).desired_height(4.0));
                                                });
                                            });

                                            // Column 4: Letter Grade Pill
                                            ui.allocate_ui_with_layout(egui::vec2(col_grade_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_grade_w);
                                                ui.set_max_width(col_grade_w);
                                                egui::Frame::NONE
                                                    .fill(student.grade_color().gamma_multiply(0.18))
                                                    .stroke(egui::Stroke::new(1.0, student.grade_color()))
                                                    .corner_radius(CornerRadius::same(5))
                                                    .inner_margin(egui::Margin::symmetric(7, 2))
                                                    .show(ui, |ui| {
                                                        ui.label(
                                                            RichText::new(format!("Grade {}", student.letter_grade()))
                                                                .strong()
                                                                .size(10.5)
                                                                .color(student.grade_color()),
                                                        );
                                                    });
                                            });

                                            // Column 5: Status Pill
                                            ui.allocate_ui_with_layout(egui::vec2(col_status_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_status_w);
                                                ui.set_max_width(col_status_w);
                                                if student.is_passed() {
                                                    let pass_color = Color32::from_rgb(34, 197, 94);
                                                    egui::Frame::NONE
                                                        .fill(if dark { Color32::from_rgba_premultiplied(16, 185, 129, 32) } else { Color32::from_rgb(240, 253, 244) })
                                                        .stroke(egui::Stroke::new(1.0, pass_color))
                                                        .corner_radius(CornerRadius::same(5))
                                                        .inner_margin(egui::Margin::symmetric(7, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(RichText::new("✔ PASS").strong().size(10.0).color(pass_color));
                                                        });
                                                } else {
                                                    let fail_color = Color32::from_rgb(239, 68, 68);
                                                    egui::Frame::NONE
                                                        .fill(if dark { Color32::from_rgba_premultiplied(239, 68, 68, 32) } else { Color32::from_rgb(254, 242, 242) })
                                                        .stroke(egui::Stroke::new(1.0, fail_color))
                                                        .corner_radius(CornerRadius::same(5))
                                                        .inner_margin(egui::Margin::symmetric(7, 2))
                                                        .show(ui, |ui| {
                                                            ui.label(RichText::new("✖ FAIL").strong().size(10.0).color(fail_color));
                                                        });
                                                }
                                            });

                                            // Column 6: Edit & Delete Action Buttons
                                            ui.allocate_ui_with_layout(egui::vec2(col_actions_w, 24.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                                ui.set_min_width(col_actions_w);
                                                ui.set_max_width(col_actions_w);
                                                let edit_btn = egui::Button::new(
                                                    RichText::new("✏ Edit").size(10.5).color(Color32::from_rgb(59, 130, 246)),
                                                )
                                                .fill(if dark { Color32::from_rgb(20, 30, 48) } else { Color32::from_rgb(239, 246, 255) })
                                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(147, 197, 253)));

                                                if ui.add(edit_btn).on_hover_text("Edit student name and score inline").clicked() {
                                                    start_edit_idx = Some(*orig_idx);
                                                }

                                                let del_btn = egui::Button::new(
                                                    RichText::new("🗑").size(10.5).color(Color32::from_rgb(239, 68, 68)),
                                                )
                                                .fill(if dark { Color32::from_rgb(38, 22, 30) } else { Color32::from_rgb(254, 242, 242) })
                                                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(248, 113, 113)));

                                                if ui.add(del_btn).on_hover_text("Delete student record").clicked() {
                                                    remove_index = Some(*orig_idx);
                                                }
                                            });
                                        }

                                        ui.end_row();
                                    }
                                });
                        });
                }

                // Handle row actions safely outside the UI rendering loop
                if let Some(idx) = start_edit_idx {
                    app.start_editing(idx);
                }
                if save_edit_requested {
                    if let Err(err) = app.save_editing() {
                        app.status_message = Some((format!("Validation error: {err}"), true));
                    }
                }
                if cancel_edit_requested {
                    app.cancel_editing();
                }
                if let Some(idx) = remove_index {
                    app.remove_student(idx);
                }
            });
        },
    );
}
