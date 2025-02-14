// This widget shows all log output from the program.
// You should be able to open multiple of these, so we can have "Serial Log" and "YAMS Log" as two separate instances of this widget.
// Filtering by log level?

use egui;

pub fn log_ui(ui: &mut egui::Ui) {
    // Ensure that `egui_logger::logger_ui()` returns an object compatible with `&mut egui::Ui`
    egui_logger::logger_ui().enable_ctx_menu(true).show(ui);
}