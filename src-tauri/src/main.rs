// No console window for the GUI app in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    recam::diag::init();
    if let Some(code) = recam::portable::handle_args() {
        std::process::exit(code);
    }
    recam::app::run();
}

