//! Data & Persistence Hub view for Tab 3.
//!
//! Houses TryFrom safe string parsing and native CSV File I/O operations.

use crate::analytics::format_class_summary;
use crate::app::StudentTrackerApp;
use crate::models::StudentRecord;
use crate::ui::theme::{card_frame, console_frame, text_muted, text_primary, text_secondary};
use eframe::egui::{self, Color32, CornerRadius, RichText};
use std::convert::TryFrom;
use std::path::Path;

/// Renders the Data & Persistence Hub view.
pub fn render_data_hub(app: &mut StudentTrackerApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;

    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), ui.available_height()),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.columns(2, |cols| {
                // Left Column: TryFrom Import & Native File I/O
                cols[0].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    // Card 1: Safe Type Conversions (TryFrom Trait)
                    card_frame(dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📥").size(15.0));
                            ui.heading(
                                RichText::new("Quick Import (TryFrom Trait)")
                                    .size(15.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                        });
                        ui.label(
                            RichText::new("Demonstrates Technique 3: Safe type conversion with TryFrom<&str>")
                                .size(11.0)
                                .color(text_muted(dark)),
                        );

                        ui.add_space(4.0);

                        ui.horizontal(|ui| {
                            ui.add_sized(
                                [240.0, 24.0],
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

                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new("Quick Samples:").size(11.0).color(text_muted(dark)));
                            for (label, sample) in &[
                                ("Marie Curie, 96", "Marie Curie, 96"),
                                ("Alan Turing, 92", "Alan Turing, 92"),
                                ("Isaac Newton, 48", "Isaac Newton, 48"),
                            ] {
                                if ui.small_button(RichText::new(*label).size(10.5).color(text_secondary(dark))).clicked() {
                                    app.raw_import_input = sample.to_string();
                                }
                            }
                        });
                    });

                    ui.add_space(8.0);

                    // Card 2: Native File I/O Persistence
                    card_frame(dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("💾").size(15.0));
                            ui.heading(
                                RichText::new("Data Persistence (Native File Dialogs)")
                                    .size(15.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );
                        });
                        ui.label(
                            RichText::new("Choose save/load destination using native OS dialogs:")
                                .size(11.0)
                                .color(text_muted(dark)),
                        );

                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            // Save As with native folder/file picker
                            let save_as_btn = egui::Button::new(
                                RichText::new("📤 Save As...")
                                    .size(11.5)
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
                                    .size(11.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(Color32::from_rgb(14, 165, 233))
                            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(2, 132, 199)));

                            if ui.add(import_file_btn).on_hover_text("Browse and pick any CSV file from disk").clicked() {
                                app.load_with_dialog();
                            }
                        });

                        ui.add_space(4.0);
                        let file_name = Path::new(&app.storage_path)
                            .file_name()
                            .and_then(|n| n.to_str())
                            .unwrap_or("grades.csv");

                        let file_size_str = std::fs::metadata(&app.storage_path)
                            .map(|m| format!("{} bytes", m.len()))
                            .unwrap_or_else(|_| "synced".to_string());

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Active File:").size(11.0).color(text_muted(dark)));
                            ui.label(RichText::new(file_name).size(11.0).strong().color(text_secondary(dark)))
                                .on_hover_text(&app.storage_path);
                            ui.label(RichText::new("•").size(11.0).color(text_muted(dark)));
                            ui.label(RichText::new(format!("{} records", app.students.len())).size(10.5).color(text_muted(dark)));
                            ui.label(RichText::new("•").size(11.0).color(text_muted(dark)));
                            ui.label(RichText::new(file_size_str).size(10.5).color(text_muted(dark)));
                        });

                        // Direct In-Card Feedback Message (Compact single-line badge)
                        if let Some((msg, is_error)) = &app.persistence_message {
                            ui.add_space(4.0);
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
                                .inner_margin(egui::Margin::symmetric(8, 3))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(format!("{icon} {msg}")).size(11.0).color(fg).strong())
                                        .on_hover_text(&app.storage_path);
                                });
                        }
                    });
                });

                // Right Column: Live Generic Academic Report Preview (Technique 7)
                cols[1].vertical(|ui| {
                    ui.set_min_width(ui.available_width());
                    card_frame(dark).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        let summary_text = format_class_summary(&app.students);

                        ui.horizontal(|ui| {
                            ui.label(RichText::new("📜").size(15.0));
                            ui.heading(
                                RichText::new("Academic Summary Report")
                                    .size(15.0)
                                    .strong()
                                    .color(text_primary(dark)),
                            );

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let copy_btn = egui::Button::new(
                                    RichText::new("📋 Copy Report").size(10.5).color(text_primary(dark)),
                                )
                                .fill(if dark { Color32::from_rgb(30, 41, 59) } else { Color32::from_rgb(241, 245, 249) })
                                .stroke(egui::Stroke::new(1.0, if dark { Color32::from_rgb(71, 85, 105) } else { Color32::from_rgb(203, 213, 225) }));

                                if ui.add(copy_btn).on_hover_text("Copy formatted academic report to clipboard").clicked() {
                                    ui.ctx().copy_text(summary_text.clone());
                                    app.status_message = Some(("Copied academic summary report to clipboard!".to_string(), false));
                                }
                            });
                        });
                        ui.label(
                            RichText::new("Demonstrates Technique 7: Generics with Trait Bounds (format_class_summary<T: GradeReport>)")
                                .size(11.0)
                                .color(text_muted(dark)),
                        );

                        ui.add_space(6.0);

                        console_frame(dark).show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("academic_summary_scroll")
                                .max_height(240.0)
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(&summary_text)
                                            .size(11.0)
                                            .color(text_primary(dark))
                                            .monospace(),
                                    );
                                });
                        });
                    });
                });
            });
        },
    );
}
