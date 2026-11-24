//! Main binary entry point for Student Grade Tracker GUI (Assignment 2).
//!
//! Configures native windowing, hardware acceleration backends, and launches the eframe application.

use eframe::egui;
use student_grade_gui::app::StudentTrackerApp;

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
            .with_inner_size([1080.0, 640.0])
            .with_min_inner_size([800.0, 480.0])
            .with_title("🎓 Student Grade Tracker (Assignment 2 - GUI)"),
        ..Default::default()
    };

    eframe::run_native(
        "Student Grade Tracker GUI",
        native_options,
        Box::new(|_cc| Ok(Box::<StudentTrackerApp>::default())),
    )
}
