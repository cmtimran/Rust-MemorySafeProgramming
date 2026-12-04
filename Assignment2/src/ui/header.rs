//! Header banner and Linear/macOS-style segmented navigation tab bar.

use crate::app::{ActiveTab, StudentTrackerApp};
use crate::ui::theme::{header_frame, text_muted, text_primary};
use eframe::egui::{self, Color32, CornerRadius, RichText};

/// Renders the top application header with title, pill badges, theme toggle, and segmented navigation tabs.
pub fn render_header(app: &mut StudentTrackerApp, ui: &mut egui::Ui) {
    let dark = app.dark_mode;

    header_frame(dark).show(ui, |ui| {
        // Row 1: App branding & global action buttons
        ui.horizontal(|ui| {
            ui.label(RichText::new("🎓").size(24.0));
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.heading(
                        RichText::new("Student Grade Tracker")
                            .strong()
                            .size(18.0)
                            .color(text_primary(dark)),
                    );
                    egui::Frame::NONE
                        .fill(if dark {
                            Color32::from_rgb(49, 46, 129)
                        } else {
                            Color32::from_rgb(238, 242, 255)
                        })
                        .stroke(egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(7, 2))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Assignment 2 | Hossain Md Imran - M07JVN")
                                    .size(10.5)
                                    .strong()
                                    .color(if dark {
                                        Color32::from_rgb(199, 210, 254)
                                    } else {
                                        Color32::from_rgb(67, 56, 202)
                                    }),
                            );
                        });
                });
                ui.label(
                    RichText::new("Rust: Memory-Safe Programming • University of Debrecen")
                        .size(10.5)
                        .color(text_muted(dark)),
                );
            });

            // Quick action buttons aligned to the right
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(4.0);
                // Clear All Button (Solid Red)
                let clear_btn = egui::Button::new(
                    RichText::new("🗑 Clear All")
                        .size(10.5)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(220, 38, 38))
                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(185, 28, 28)));

                if ui.add(clear_btn).clicked() {
                    app.students.clear();
                    app.status_message = Some(("Cleared all student records.".to_string(), false));
                }

                // Reset Defaults Button (Solid Slate)
                let reset_btn = egui::Button::new(
                    RichText::new("🔄 Reset Defaults")
                        .size(10.5)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(Color32::from_rgb(71, 85, 105))
                .stroke(egui::Stroke::new(1.0, Color32::from_rgb(51, 65, 85)));

                if ui.add(reset_btn).clicked() {
                    app.reset_defaults();
                    app.status_message =
                        Some(("Default dataset restored successfully.".to_string(), false));
                }

                // Theme Toggle Button (Light Mode vs Dark Mode)
                let (theme_icon, theme_label, theme_bg, theme_fg) = if dark {
                    (
                        "☀️",
                        "Light Mode",
                        Color32::from_rgb(245, 158, 11),
                        Color32::from_rgb(15, 23, 42),
                    )
                } else {
                    (
                        "🌙",
                        "Dark Mode",
                        Color32::from_rgb(15, 23, 42),
                        Color32::WHITE,
                    )
                };

                let theme_btn = egui::Button::new(
                    RichText::new(format!("{theme_icon} {theme_label}"))
                        .size(10.5)
                        .strong()
                        .color(theme_fg),
                )
                .fill(theme_bg)
                .stroke(egui::Stroke::new(1.0, theme_fg));

                if ui.add(theme_btn).clicked() {
                    app.toggle_theme();
                }
            });
        });

        ui.add_space(4.0);
        ui.separator();
        ui.add_space(2.0);

        // Row 2: macOS/Linear-style Segmented Navigation Pills
        ui.horizontal(|ui| {
            let tabs = [
                (ActiveTab::Dashboard, "📊 Dashboard & Records"),
                (ActiveTab::ReviewQueue, "📋 Review & Evaluation Queue"),
                (ActiveTab::DataHub, "💾 Data & Persistence Hub"),
            ];

            for (tab, label) in tabs {
                let is_active = app.active_tab == tab;

                let (bg, fg, stroke) = if is_active {
                    (
                        Color32::from_rgb(79, 70, 229), // Indigo 600
                        Color32::WHITE,
                        egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241)),
                    )
                } else if dark {
                    (
                        Color32::from_rgb(26, 35, 56),
                        Color32::from_rgb(148, 163, 184),
                        egui::Stroke::new(1.0, Color32::from_rgb(45, 60, 92)),
                    )
                } else {
                    (
                        Color32::from_rgb(241, 245, 249),
                        Color32::from_rgb(71, 85, 105),
                        egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240)),
                    )
                };

                let tab_btn = egui::Button::new(RichText::new(label).size(11.5).strong().color(fg))
                    .fill(bg)
                    .stroke(stroke)
                    .corner_radius(CornerRadius::same(6));

                if ui.add(tab_btn).clicked() {
                    app.active_tab = tab;
                }
            }
        });
    });
}
