//! Styling helpers, frames, and theme configuration for egui.
//! Supports both Light Mode (default) and Dark Mode with cohesive background fills.

use eframe::egui::{self, Color32, CornerRadius};

/// Standard card frame container with subtle border and padding
pub fn card_frame(dark_mode: bool) -> egui::Frame {
    if dark_mode {
        egui::Frame::NONE
            .fill(Color32::from_rgb(18, 24, 38))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(34, 46, 70)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(14, 12))
    } else {
        egui::Frame::NONE
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(14, 12))
    }
}

/// Analytics stat card frame with customizable accent color border
pub fn stat_card_frame(accent_border: Color32, dark_mode: bool) -> egui::Frame {
    if dark_mode {
        egui::Frame::NONE
            .fill(Color32::from_rgb(22, 30, 48))
            .stroke(egui::Stroke::new(1.0, accent_border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 10))
    } else {
        egui::Frame::NONE
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.5, accent_border))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(egui::Margin::symmetric(12, 10))
    }
}

/// Terminal console box frame for review queue activity logs
pub fn console_frame(dark_mode: bool) -> egui::Frame {
    if dark_mode {
        egui::Frame::NONE
            .fill(Color32::from_rgb(11, 15, 24))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(28, 38, 58)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
    } else {
        egui::Frame::NONE
            .fill(Color32::from_rgb(248, 250, 252))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
    }
}

/// Header banner frame
pub fn header_frame(dark_mode: bool) -> egui::Frame {
    if dark_mode {
        egui::Frame::NONE
            .fill(Color32::from_rgb(18, 24, 38))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(34, 46, 70)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(16, 10))
    } else {
        egui::Frame::NONE
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240)))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(egui::Margin::symmetric(16, 10))
    }
}

/// Status bar frame
pub fn status_bar_frame(dark_mode: bool) -> egui::Frame {
    if dark_mode {
        egui::Frame::NONE
            .fill(Color32::from_rgb(18, 24, 38))
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(34, 46, 70)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(14, 6))
    } else {
        egui::Frame::NONE
            .fill(Color32::WHITE)
            .stroke(egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(14, 6))
    }
}

/// High-contrast primary text color
pub fn text_primary(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(248, 250, 252)
    } else {
        Color32::from_rgb(15, 23, 42)
    }
}

/// Secondary label text color
pub fn text_secondary(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(203, 213, 225)
    } else {
        Color32::from_rgb(51, 65, 85)
    }
}

/// Muted subtitle text color
pub fn text_muted(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(148, 163, 184)
    } else {
        Color32::from_rgb(100, 116, 139)
    }
}

/// Window background color for central panel fill
pub fn window_background(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(11, 15, 25) // Deep Slate-950
    } else {
        Color32::from_rgb(241, 245, 249) // Soft Slate-100
    }
}

/// Configures global theme visuals, widget styles, and high-contrast accents
pub fn configure_theme(ctx: &egui::Context, dark_mode: bool) {
    if dark_mode {
        let mut visuals = egui::Visuals::dark();
        visuals.dark_mode = true;
        visuals.panel_fill = Color32::from_rgb(11, 15, 25);
        visuals.window_fill = Color32::from_rgb(18, 24, 38);
        visuals.faint_bg_color = Color32::from_rgb(24, 32, 50);
        visuals.extreme_bg_color = Color32::from_rgb(11, 15, 24);
        visuals.code_bg_color = Color32::from_rgb(14, 18, 28);

        let radius = CornerRadius::same(6);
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

        visuals.selection.bg_fill = Color32::from_rgb(79, 70, 229);
        visuals.selection.stroke = egui::Stroke::new(1.0, Color32::from_rgb(165, 180, 252));

        ctx.set_visuals(visuals);
    } else {
        // LIGHT THEME (Default)
        let mut visuals = egui::Visuals::light();
        visuals.dark_mode = false;
        visuals.panel_fill = Color32::from_rgb(241, 245, 249);
        visuals.window_fill = Color32::WHITE;
        visuals.faint_bg_color = Color32::from_rgb(248, 250, 252);
        visuals.extreme_bg_color = Color32::WHITE;
        visuals.code_bg_color = Color32::from_rgb(241, 245, 249);

        let radius = CornerRadius::same(6);
        visuals.widgets.noninteractive.corner_radius = radius;
        visuals.widgets.noninteractive.bg_fill = Color32::WHITE;
        visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(226, 232, 240));
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(15, 23, 42));

        visuals.widgets.inactive.corner_radius = radius;
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(248, 250, 252);
        visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(203, 213, 225));
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(30, 41, 59));

        visuals.widgets.hovered.corner_radius = radius;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(238, 242, 255);
        visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(99, 102, 241));
        visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(67, 56, 202));

        visuals.widgets.active.corner_radius = radius;
        visuals.widgets.active.bg_fill = Color32::from_rgb(224, 231, 255);
        visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(79, 70, 229));
        visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, Color32::from_rgb(49, 46, 129));

        visuals.selection.bg_fill = Color32::from_rgb(99, 102, 241);
        visuals.selection.stroke = egui::Stroke::new(1.0, Color32::from_rgb(79, 70, 229));

        ctx.set_visuals(visuals);
    }
}
