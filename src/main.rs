use chrono::Local;
use eframe::egui;
use std::time::Duration;

struct JamDigital;

impl eframe::App for JamDigital {
    fn update(
        &mut self,
        ctx: &egui::Context,
        _frame: &mut eframe::Frame,
    ) {
        ctx.set_visuals(egui::Visuals::dark());
        ctx.request_repaint_after(Duration::from_millis(250));

        let sekarang = Local::now();
        let waktu = sekarang.format("%H:%M:%S").to_string();
        let tanggal = sekarang.format("%d-%m-%Y").to_string();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(65.0);

                ui.label(
                    egui::RichText::new("DIGITAL CLOCK")
                        .size(30.0)
                        .strong()
                        .color(egui::Color32::LIGHT_BLUE)
                );

                ui.add_space(35.0);

                ui.label(
                    egui::RichText::new(waktu)
                        .size(75.0)
                        .strong()
                        .color(egui::Color32::WHITE)
                );

                ui.add_space(20.0);

                ui.label(
                    egui::RichText::new(tanggal)
                        .size(24.0)
                        .color(egui::Color32::LIGHT_GRAY)
                );

                ui.add_space(30.0);

                ui.label("LIVE CLOCK");
            });
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([550.0, 350.0])
            .with_title("Jam Digital Rust"),
        ..Default::default()
    };

    eframe::run_native(
        "Jam Digital Rust",
        options,
        Box::new(|_cc| Ok(Box::new(JamDigital))),
    )
}
