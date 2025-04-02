use eframe::egui;
use crate::font::font::add_font;

pub struct App {
    pub name: String,
}

impl Default for App {
    fn default() -> Self {
        Self { name: "SCUCheck-RS".to_string() }
    }
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        add_font(&cc.egui_ctx);
        Self::default()
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label("欢迎使用SCUCheck-RS应用程序");
        });
    }
}