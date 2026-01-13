#![windows_subsystem = "windows"]
use eframe::egui;
use egui::{Color32, RichText, Visuals, Stroke};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([340.0, 560.0])
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "🔥 アウトドア計算機 🔥",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    )
}

struct MyApp {
    size_index: usize,
    style_index: usize,
    temp_index: usize,
}

impl MyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "jp".to_owned(),
            egui::FontData::from_static(include_bytes!("C:/Windows/Fonts/msgothic.ttc")).into(),
        );
        fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "jp".to_owned());
        fonts.families.get_mut(&egui::FontFamily::Monospace).unwrap().insert(0, "jp".to_owned());
        cc.egui_ctx.set_fonts(fonts);

        let mut visuals = Visuals::dark();
        visuals.panel_fill = Color32::from_rgb(10, 20, 10);
        visuals.window_fill = Color32::from_rgb(10, 20, 10);
        visuals.widgets.active.bg_fill = Color32::from_rgb(255, 120, 0);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(255, 150, 40);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(40, 50, 40);
        cc.egui_ctx.set_visuals(visuals);

        Self {
            size_index: 2,
            style_index: 0,
            temp_index: 6,
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let sizes = [6, 8, 10, 12, 14];
        let temps_c = [90, 110, 120, 135, 150, 160, 180, 190, 205, 220, 230];

        let my_frame = egui::Frame::none()
            .fill(Color32::from_rgb(10, 20, 10))
            .inner_margin(15.0);

        egui::CentralPanel::default().frame(my_frame).show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading(
                    RichText::new("🔥 DUTCH OVEN CALC 🔥")
                        .color(Color32::from_rgb(255, 180, 0))
                        .strong()
                        .size(26.0),
                );
                ui.label(RichText::new("～ 焚き火の相棒・2026修正版 ～").italics().color(Color32::LIGHT_GREEN));
                
                ui.add_space(15.0);
                ui.separator();
                ui.add_space(20.0);

                // --- 入力エリア（ここが中央揃えのキモです） ---
                ui.horizontal(|ui| {
                    ui.add_space(ui.available_width() / 2.0 - 130.0); // 左側に動的な余白を挿入
                    
                    egui::Frame::none()
                        .fill(Color32::from_rgb(30, 40, 30))
                        .stroke(Stroke::new(1.5, Color32::from_rgb(255, 200, 0)))
                        .corner_radius(12.0)
                        .inner_margin(15.0)
                        .show(ui, |ui| {
                            ui.set_width(240.0); // 枠の幅を固定
                            egui::Grid::new("input_grid")
                                .num_columns(2)
                                .spacing([15.0, 18.0])
                                .show(ui, |ui| {
                                    ui.label(RichText::new("📏 鍋サイズ:").strong().color(Color32::LIGHT_GREEN));
                                    egui::ComboBox::from_id_salt("size_combo")
                                        .width(110.0)
                                        .selected_text(format!("{} インチ", sizes[self.size_index]))
                                        .show_ui(ui, |ui| {
                                            for (i, size) in sizes.iter().enumerate() {
                                                ui.selectable_value(&mut self.size_index, i, format!("{} インチ", size));
                                            }
                                        });
                                    ui.end_row();

                                    ui.label(RichText::new("🍳 スタイル:").strong().color(Color32::LIGHT_GREEN));
                                    ui.horizontal(|ui| {
                                        ui.radio_value(&mut self.style_index, 0, "焼き");
                                        ui.radio_value(&mut self.style_index, 1, "炒め");
                                    });
                                    ui.end_row();

                                    ui.label(RichText::new("🌡 設定温度:").strong().color(Color32::LIGHT_GREEN));
                                    egui::ComboBox::from_id_salt("temp_combo")
                                        .width(110.0)
                                        .selected_text(format!("{} ℃", temps_c[self.temp_index]))
                                        .show_ui(ui, |ui| {
                                            for (i, t) in temps_c.iter().enumerate() {
                                                ui.selectable_value(&mut self.temp_index, i, format!("{} ℃", t));
                                            }
                                        });
                                    ui.end_row();
                                });
                        });
                });

                ui.add_space(30.0);

                // --- 計算結果エリア ---
                let size = sizes[self.size_index];
                let temp_c = temps_c[self.temp_index];
                let style = if self.style_index == 0 { "bake" } else { "fry" };

                if let Some((top, bottom)) = calc_briquettes(size as i32, style, temp_c as i32) {
                    ui.label(RichText::new("🔥 必要ブリケット数 🔥").size(18.0).color(Color32::GOLD).strong());
                    ui.add_space(8.0);
                    
                    egui::Frame::canvas(ui.style())
                        .fill(Color32::BLACK)
                        .stroke(Stroke::new(2.5, Color32::from_rgb(255, 120, 0)))
                        .corner_radius(10.0)
                        .inner_margin(20.0)
                        .show(ui, |ui| {
                            ui.set_width(240.0); // 上の枠と幅を合わせる
                            ui.label(RichText::new(format!("上火: {} 個", top)).color(Color32::from_rgb(255, 80, 0)).size(32.0).strong());
                            ui.add_space(8.0);
                            ui.label(RichText::new(format!("下火: {} 個", bottom)).color(Color32::from_rgb(255, 160, 0)).size(32.0).strong());
                        });
                }
            });
        });
    }
}

fn calc_briquettes(size_inch: i32, style: &str, temp_c: i32) -> Option<(i32, i32)> {
    let temp_f = (temp_c as f32 * 9.0 / 5.0 + 32.0).round() as i32;
    let base = ((size_inch * 2) + ((temp_f - 350) / 25) * 2) as f32;
    let briq = base.max(4.0) as i32;

    match style {
        "bake" => {
            let top = (briq as f32 * 0.7).ceil() as i32;
            Some((top, (briq - top).max(1)))
        },
        _ => Some((briq / 2, briq / 2)),
    }
}