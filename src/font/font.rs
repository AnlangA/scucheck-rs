use eframe::egui::epaint::text::{FontInsert, InsertFontFamily};
use eframe::egui;

pub fn add_font(ctx: &egui::Context) {
    ctx.add_font(FontInsert::new(
        "宋体",
        egui::FontData::from_static(include_bytes!(
            "./STsong.ttf"
        )),
        vec![
            InsertFontFamily {
                family: egui::FontFamily::Proportional,
                priority: egui::epaint::text::FontPriority::Highest,
            },
            InsertFontFamily {
                family: egui::FontFamily::Monospace,
                priority: egui::epaint::text::FontPriority::Lowest,
            },
        ],
    ));
}
