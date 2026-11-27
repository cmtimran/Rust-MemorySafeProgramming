//! Evaluation & Review Queue view for Tab 2.
//!
//! Linear/macOS-style focused evaluation experience demonstrating:
//! - Pattern Matching: `if let` (single step inspection)
//! - Pattern Matching: `while let` (batch queue draining)

use crate::app::StudentTrackerApp;
use crate::traits::GradeReport;
use crate::ui::theme::{card_frame, console_frame, stat_card_frame, text_muted, text_primary, text_secondary};
use eframe::egui::{self, Color32, CornerRadius, RichText};

/// Renders the Linear/macOS-style Evaluation & Review Queue view.
pub fn render_review_view(app: &mut StudentTrackerApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;

    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.available_height()),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            // Top overview stats row (3 Equal Columns spanning full width)
            ui.columns(3, |cols| {
                // Stat 1: Queue Pending Count
                cols[0].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    stat_card_frame(Color32::from_rgb(14, 165, 233), dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(66.0);
                        ui.label(RichText::new("QUEUE STATUS").size(10.0).strong().color(text_muted(dark)));
                        ui.add_space(2.0);
                        ui.heading(
                            RichText::new(format!("{} Pending", app.review_queue.len()))
                                .size(20.0)
                                .strong()
                                .color(Color32::from_rgb(14, 165, 233)),
                        );
                        ui.label(RichText::new("Awaiting sequential evaluation").size(10.0).color(text_muted(dark)));
                    });
                });

                // Stat 2: Active Class Size
                cols[1].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    stat_card_frame(Color32::from_rgb(99, 102, 241), dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(66.0);
                        ui.label(RichText::new("TOTAL ROSTER").size(10.0).strong().color(text_muted(dark)));
                        ui.add_space(2.0);
                        ui.heading(
                            RichText::new(format!("{} Students", app.students.len()))
                                .size(20.0)
                                .strong()
                                .color(text_primary(dark)),
                        );
                        ui.label(RichText::new("Available in active session").size(10.0).color(text_muted(dark)));
                    });
                });

                // Stat 3: Audit Log Entries
                cols[2].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    stat_card_frame(Color32::from_rgb(34, 197, 94), dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_min_height(66.0);
                        ui.label(RichText::new("AUDIT TRAIL").size(10.0).strong().color(text_muted(dark)));
                        ui.add_space(2.0);
                        ui.heading(
                            RichText::new(format!("{} Actions", app.review_log.len()))
                                .size(20.0)
                                .strong()
                                .color(Color32::from_rgb(34, 197, 94)),
                        );
                        ui.label(RichText::new("Evaluations logged").size(10.0).color(text_muted(dark)));
                    });
                });
            });

            ui.add_space(8.0);

            // Main inspection & audit workspace (2 Equal Columns spanning full width)
            ui.columns(2, |cols| {
                // Left Column: Interactive Review Controls & Active Card
                cols[0].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    card_frame(dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📋").size(15.0));
                            ui.heading(
                                RichText::new("Sequential Review Controller")
                                    .size(15.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                        });
                        ui.label(
                            RichText::new("Demonstrates Technique 6: Advanced Pattern Matching (while let & if let)")
                                .size(11.0)
                                .color(text_muted(dark)),
                        );

                        ui.add_space(8.0);

                        // Primary Action Buttons
                        ui.horizontal_wrapped(|ui| {
                            // Load All Button
                            let load_btn = egui::Button::new(
                                RichText::new("📥 Load All")
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(71, 85, 105))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(51, 65, 85)));

                            if ui.add(load_btn).on_hover_text("Pushes all active students into the review queue").clicked() {
                                app.populate_review_queue(false);
                            }

                            // Load Failing Only Button
                            let failing_count = app.students.iter().filter(|s| !s.is_passed()).count();
                            let failing_btn = egui::Button::new(
                                RichText::new(format!("⚠️ Failing ({failing_count})"))
                                    .size(11.0)
                                    .strong()
                                    .color(if dark { Color32::from_rgb(252, 165, 165) } else { Color32::from_rgb(220, 38, 38) }),
                            )
                            .fill(if dark { Color32::from_rgb(45, 20, 25) } else { Color32::from_rgb(254, 242, 242) })
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(248, 113, 113)));

                            if ui.add(failing_btn).on_hover_text("Load only students who failed (< 50 pts) for targeted evaluation").clicked() {
                                app.populate_review_queue(true);
                            }

                            // Next (if let)
                            let next_btn = egui::Button::new(
                                RichText::new("👉 Next (if let)")
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(14, 165, 233))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(2, 132, 199)));

                            if ui.add(next_btn).on_hover_text("Pops exactly 1 student from queue using `if let Some(student)`").clicked() {
                                app.step_review_queue();
                            }

                            // Previous (if let) - Undo capability
                            let has_history = !app.review_history.is_empty();
                            let prev_btn = egui::Button::new(
                                RichText::new("↩ Previous (if let)")
                                    .size(11.0)
                                    .strong()
                                    .color(if has_history {
                                        Color32::WHITE
                                    } else {
                                        text_muted(dark)
                                    }),
                            )
                            .fill(if has_history {
                                Color32::from_rgb(99, 102, 241)
                            } else if dark {
                                Color32::from_rgb(30, 41, 59)
                            } else {
                                Color32::from_rgb(241, 245, 249)
                            })
                            .stroke(egui::Stroke::new(1.0, if has_history { Color32::from_rgb(79, 70, 229) } else { Color32::from_rgb(203, 213, 225) }));

                            if ui.add_enabled(has_history, prev_btn).on_hover_text("Pops the last evaluated student from history back into queue using `if let Some(prev)`").clicked() {
                                app.previous_review_student();
                            }

                            // Drain (while let)
                            let drain_btn = egui::Button::new(
                                RichText::new("⚡ Drain (while let)")
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(245, 158, 11))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(217, 119, 6)));

                            if ui.add(drain_btn).on_hover_text("Drains entire queue sequentially in a loop using `while let Some(student)`").clicked() {
                                app.drain_review_queue();
                            }
                        });

                        ui.add_space(8.0);

                        // Live Review Progress Bar
                        let evaluated_count = app.review_history.len();
                        let total_eval = app.review_total_count.max(evaluated_count + app.review_queue.len());
                        let progress_frac = if total_eval > 0 {
                            (evaluated_count as f32 / total_eval as f32).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Progress:").size(10.5).color(text_muted(dark)));
                            ui.add(egui::ProgressBar::new(progress_frac).fill(Color32::from_rgb(14, 165, 233)).desired_width(110.0).desired_height(4.0));
                            ui.label(RichText::new(format!("{evaluated_count} of {total_eval} evaluated ({:.0}%)", progress_frac * 100.0)).size(10.5).color(text_secondary(dark)));
                        });

                        ui.add_space(6.0);

                        // Active queue preview
                        if let Some(next_student) = app.review_queue.last() {
                            egui::Frame::NONE
                                .fill(if dark { Color32::from_rgb(22, 30, 48) } else { Color32::from_rgb(248, 250, 252) })
                                .stroke(egui::Stroke::new(1.0, next_student.grade_color()))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(14, 10))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("UP NEXT:").size(10.5).strong().color(text_muted(dark)));
                                        ui.heading(RichText::new(&next_student.name).size(16.0).strong().color(text_primary(dark)));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.label(
                                                RichText::new(format!("Grade {}", next_student.letter_grade()))
                                                    .size(12.0)
                                                    .strong()
                                                    .color(next_student.grade_color()),
                                            );
                                        });
                                    });
                                    ui.add_space(4.0);
                                    let fraction = (next_student.score as f32 / 100.0).clamp(0.0, 1.0);
                                    ui.add(egui::ProgressBar::new(fraction).fill(next_student.grade_color()).desired_height(6.0));
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(format!("Score: {}/100 points • Status: {}", next_student.score, if next_student.is_passed() { "PASSING" } else { "FAILING" }))
                                            .size(11.0)
                                            .color(text_secondary(dark)),
                                    );
                                });
                        } else {
                            egui::Frame::NONE
                                .fill(if dark { Color32::from_rgb(18, 24, 38) } else { Color32::from_rgb(248, 250, 252) })
                                .stroke(egui::Stroke::new(1.0, if dark { Color32::from_rgb(34, 46, 70) } else { Color32::from_rgb(226, 232, 240) }))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(egui::Margin::symmetric(14, 14))
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.label(RichText::new("🎉 Queue is empty!").size(14.0).strong().color(text_primary(dark)));
                                        ui.label(RichText::new("Click '📥 Load All' or '⚠️ Failing' to populate students into queue.").size(11.0).color(text_muted(dark)));
                                    });
                                });
                        }

                        // Last Evaluated Student Preview (History Context)
                        if let Some(prev_student) = app.review_history.last() {
                            ui.add_space(6.0);
                            egui::Frame::NONE
                                .fill(if dark { Color32::from_rgb(18, 26, 38) } else { Color32::from_rgb(241, 245, 249) })
                                .stroke(egui::Stroke::new(1.0, if dark { Color32::from_rgb(30, 41, 59) } else { Color32::from_rgb(203, 213, 225) }))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new("LAST EVALUATED:").size(9.5).color(text_muted(dark)));
                                        ui.label(RichText::new(&prev_student.name).size(11.5).strong().color(text_primary(dark)));
                                        ui.label(RichText::new(format!("({} pts, Grade {})", prev_student.score, prev_student.letter_grade())).size(11.0).color(prev_student.grade_color()));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            let pass_text = if prev_student.is_passed() { "✔ PASS" } else { "✖ FAIL" };
                                            let pass_color = if prev_student.is_passed() { Color32::from_rgb(34, 197, 94) } else { Color32::from_rgb(239, 68, 68) };
                                            ui.label(RichText::new(pass_text).size(10.0).strong().color(pass_color));
                                        });
                                    });
                                });
                        }
                    });
                });

                // Right Column: Live Terminal Activity Log
                cols[1].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    card_frame(dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("🖥️").size(15.0));
                            ui.heading(
                                RichText::new("Real-time Evaluation Log")
                                    .size(15.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.small_button(RichText::new("Clear Log").size(10.5).color(text_muted(dark))).clicked() {
                                    app.review_log.clear();
                                }
                            });
                        });
                        ui.label(RichText::new("Sequential pattern matching evaluation audit trail:").size(11.0).color(text_muted(dark)));

                        ui.add_space(6.0);

                        console_frame(dark).show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("review_tab_console_log")
                                .max_height(220.0)
                                .show(ui, |ui| {
                                    if app.review_log.is_empty() {
                                        ui.label(RichText::new("No activity recorded yet.").size(11.0).color(text_muted(dark)));
                                    } else {
                                        for log in app.review_log.iter().rev() {
                                            let color = if log.contains("PASS") || log.contains("Successfully") {
                                                Color32::from_rgb(34, 197, 94)
                                            } else if log.contains("FAIL") || log.contains("Error") {
                                                Color32::from_rgb(239, 68, 68)
                                            } else if log.contains("Drained") {
                                                Color32::from_rgb(245, 158, 11)
                                            } else {
                                                text_muted(dark)
                                            };
                                            ui.label(RichText::new(format!("• {log}")).size(10.5).color(color).monospace());
                                        }
                                    }
                                });
                        });
                    });
                });
            });
        },
    );
}
