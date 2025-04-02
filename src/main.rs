#[cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use scucheck_rs::app::App;

#[tokio::main]
async fn main() {
    env_logger::init();
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "scu检查工具",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    ).unwrap();
}