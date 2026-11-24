//! Sidebar component containing forms, import/export controls, and the review queue.

use crate::app::StudentTrackerApp;
use crate::models::StudentRecord;
use crate::ui::theme::{card_frame, console_frame, text_muted, text_primary, text_secondary};
use eframe::egui::{self, Color32, CornerRadius, RichText};
use std::convert::TryFrom;

/// Renders the left sidebar with a smooth vertical scroll area to prevent any screen overflow.
pub fn render_sidebar(app: &mut StudentTrackerApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;

    ui.allocate_ui_with_layout(
        egui::vec2(360.0, ui.available_height()),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            egui::ScrollArea::vertical()
                .id_salt("sidebar_main_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(350.0);

                    // --------------------------------------------------------
                    // Card 1: Add New Student
                    // --------------------------------------------------------
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("➕").size(14.0));
                            ui.heading(
                                RichText::new("Add New Student")
                                    .size(14.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                        });
                        ui.add_space(3.0);

                        // Student name text input
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Name:").size(11.5).color(text_secondary(dark)));
                            ui.add_sized(
                                [210.0, 22.0],
                                egui::TextEdit::singleline(&mut app.new_name).hint_text("e.g. Marie Curie"),
                            );
                        });

                        ui.add_space(3.0);

                        // Score slider (range 0..=100)
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Score:").size(11.5).color(text_secondary(dark)));
                            ui.add(egui::Slider::new(&mut app.new_score, 0..=100).text("pts"));
                        });

                        ui.add_space(4.0);

                        // Submit button with non-empty validation
                        let add_btn = egui::Button::new(
                            RichText::new("➕ Add Student Record")
                                .size(11.5)
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(Color32::from_rgb(79, 70, 229))
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)));

                        if ui.add_sized([ui.available_width(), 26.0], add_btn).clicked() {
                            match app.add_student(&app.new_name.clone(), app.new_score) {
                                Ok(()) => {
                                    let name = app.new_name.trim().to_string();
                                    app.status_message = Some((
                                        format!("Successfully added student '{name}' ({})!", app.new_score),
                                        false,
                                    ));
                                    app.new_name.clear();
                                }
                                Err(err) => {
                                    app.status_message = Some((format!("Error: {err}"), true));
                                }
                            }
                        }
                    });

                    ui.add_space(6.0);

                    // --------------------------------------------------------
                    // Card 2: Quick Import via TryFrom Trait Conversion
                    // --------------------------------------------------------
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📥").size(14.0));
                            ui.heading(
                                RichText::new("Quick Import (TryFrom)")
                                    .size(14.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                        });
                        ui.label(
                            RichText::new("Parses raw string using TryFrom<&str> trait:")
                                .size(10.5)
                                .color(text_muted(dark)),
                        );

                        ui.add_space(2.0);

                        // Safe type conversion via TryFrom trait
                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [210.0, 22.0],
                                egui::TextEdit::singleline(&mut app.raw_import_input).hint_text("Name, Score"),
                            );
                            let import_btn = egui::Button::new(
                                RichText::new("⚡ Import")
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(79, 70, 229))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)));

                            if ui.add(import_btn).clicked() {
                                match StudentRecord::try_from(app.raw_import_input.as_str()) {
                                    Ok(student) => {
                                        let msg = format!("Imported: {} with score {}", student.name, student.score);
                                        app.students.push(student);
                                        app.status_message = Some((msg, false));
                                        app.raw_import_input.clear();
                                    }
                                    Err(err) => {
                                        app.status_message = Some((format!("TryFrom Error: {err}"), true));
                                    }
                                }
                            }
                        });

                        ui.add_space(3.0);
                        // Clickable sample buttons for fast testing
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Samples:").size(10.5).color(text_muted(dark)));
                            for (label, sample) in &[
                                ("Marie Curie, 96", "Marie Curie, 96"),
                                ("Alan Turing, 92", "Alan Turing, 92"),
                                ("Isaac Newton, 48", "Isaac Newton, 48"),
                            ] {
                                if ui.small_button(RichText::new(*label).size(10.0).color(text_secondary(dark))).clicked() {
                                    app.raw_import_input = sample.to_string();
                                }
                            }
                        });
                    });

                    ui.add_space(6.0);

                    // --------------------------------------------------------
                    // Card 3: File I/O & Persistence (Native File Dialogs)
                    // --------------------------------------------------------
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("💾").size(14.0));
                            ui.heading(
                                RichText::new("Data Persistence (File I/O)")
                                    .size(14.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                        });
                        ui.label(
                            RichText::new("Choose save/load destination with native dialog:")
                                .size(10.5)
                                .color(text_muted(dark)),
                        );

                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            // Save As with native folder/file picker
                            let save_as_btn = egui::Button::new(
                                RichText::new("📤 Save As...")
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(16, 185, 129))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(5, 150, 105)));

                            if ui.add(save_as_btn).on_hover_text("Choose folder and filename to save CSV").clicked() {
                                app.save_with_dialog();
                            }

                            // Open File Picker dialog
                            let import_file_btn = egui::Button::new(
                                RichText::new("📥 Import CSV...")
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(14, 165, 233))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(2, 132, 199)));

                            if ui.add(import_file_btn).on_hover_text("Browse and pick any CSV file from disk").clicked() {
                                app.load_with_dialog();
                            }

                            // Reveal in Windows Explorer
                            let explore_btn = egui::Button::new(
                                RichText::new("📂 Open Folder")
                                    .size(11.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(245, 158, 11))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(217, 119, 6)));

                            if ui.add(explore_btn).on_hover_text("Opens Windows Explorer highlighting the saved CSV file").clicked() {
                                app.open_storage_location();
                            }
                        });

                        ui.add_space(3.0);
                        let file_name = std::path::Path::new(&app.storage_path)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("grades.csv");

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("File:").size(10.5).color(text_muted(dark)));
                            ui.label(RichText::new(file_name).size(10.5).strong().color(text_secondary(dark)))
                                .on_hover_text(&app.storage_path);
                        });

                        // Direct In-Card Feedback Message (Compact single-line badge, zero layout shift)
                        if let Some((msg, is_error)) = &app.persistence_message {
                            ui.add_space(3.0);
                            let (bg, fg, icon) = if *is_error {
                                if dark {
                                    (Color32::from_rgb(45, 20, 25), Color32::from_rgb(248, 113, 113), "⚠️")
                                } else {
                                    (Color32::from_rgb(254, 242, 242), Color32::from_rgb(220, 38, 38), "⚠️")
                                }
                            } else if dark {
                                (Color32::from_rgb(16, 38, 28), Color32::from_rgb(52, 211, 153), "✔")
                            } else {
                                (Color32::from_rgb(240, 253, 244), Color32::from_rgb(22, 163, 74), "✔")
                            };

                            egui::Frame::NONE
                                .fill(bg)
                                .stroke(egui::Stroke::new(1.0, fg))
                                .corner_radius(CornerRadius::same(5))
                                .inner_margin(egui::Margin::symmetric(8, 2))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("{icon} {msg}")).size(10.5).color(fg).strong())
                                        .on_hover_text(&app.storage_path);
                                });
                        }
                    });

                    ui.add_space(6.0);

                    // --------------------------------------------------------
                    // Card 4: Review Queue (Pattern Matching: while let & if let)
                    // --------------------------------------------------------
                    card_frame(dark).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📋").size(14.0));
                            ui.heading(
                                RichText::new("Review Queue (Pattern Matching)")
                                    .size(14.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                        });

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Pending:").size(11.0).color(text_muted(dark)));
                            egui::Frame::NONE
                                .fill(if dark { Color32::from_rgb(30, 41, 65) } else { Color32::from_rgb(241, 245, 249) })
                                .stroke(egui::Stroke::new(1.0, if dark { Color32::from_rgb(51, 65, 95) } else { Color32::from_rgb(203, 213, 225) }))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(egui::Margin::symmetric(6, 1))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(format!("{} records", app.review_queue.len()))
                                            .size(11.0)
                                            .strong()
                                            .color(if dark { Color32::from_rgb(56, 189, 248) } else { Color32::from_rgb(2, 132, 199) }),
                                    );
                                });
                        });

                        ui.add_space(3.0);

                        ui.horizontal(|ui| {
                            // Load all students into the review queue
                            let load_all_btn = egui::Button::new(
                                RichText::new("📥 Load All").size(10.5).strong().color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(71, 85, 105))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(51, 65, 85)));

                            if ui.add(load_all_btn).clicked() {
                                app.review_queue = app.students.clone();
                                app.review_log.push(format!("Loaded {} students into review queue.", app.review_queue.len()));
                            }

                            // Pattern matching demonstration 1: `if let`
                            let next_btn = egui::Button::new(
                                RichText::new("👉 Next (if let)")
                                    .size(10.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(14, 165, 233))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(2, 132, 199)));

                            if ui.add(next_btn).clicked() {
                                app.step_review_queue();
                            }

                            // Pattern matching demonstration 2: `while let`
                            let drain_btn = egui::Button::new(
                                RichText::new("⚡ Drain (while let)")
                                    .size(10.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(245, 158, 11))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(217, 119, 6)));

                            if ui.add(drain_btn).clicked() {
                                app.drain_review_queue();
                            }
                        });

                        ui.add_space(3.0);

                        // Monospace Terminal Activity Log for review actions
                        console_frame(dark).show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("review_queue_log_scroll_compact")
                                .max_height(65.0)
                                .show(ui, |ui| {
                                    if app.review_log.is_empty() {
                                        ui.label(RichText::new("No activity yet.").size(10.0).color(text_muted(dark)));
                                    } else {
                                        for log in app.review_log.iter().rev() {
                                            let color = if log.contains("PASS") || log.contains("Successfully") {
                                                if dark { Color32::from_rgb(52, 211, 153) } else { Color32::from_rgb(22, 163, 74) }
                                            } else if log.contains("FAIL") || log.contains("Error") {
                                                if dark { Color32::from_rgb(248, 113, 113) } else { Color32::from_rgb(220, 38, 38) }
                                            } else if log.contains("Drained") {
                                                if dark { Color32::from_rgb(251, 191, 36) } else { Color32::from_rgb(180, 83, 9) }
                                            } else {
                                                text_muted(dark)
                                            };
                                            ui.label(RichText::new(format!("• {log}")).size(10.0).color(color).monospace());
                                        }
                                    }
                                });
                        });
                    });

                    ui.add_space(10.0);
                });
        },
    );
}
