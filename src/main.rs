#![windows_subsystem = "windows"]
use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([300.0, 250.0])
            .with_resizable(false), // ★ リサイズ禁止
        ..Default::default()
    };

    eframe::run_native(
        "ダッチオーブン・ブリケット計算",
        options,
        Box::new(|cc| Ok(Box::new(MyApp::new(cc)))),
    )
}

struct MyApp {
    size_index: usize,
    style_index: usize,
    temp_index: usize,
    result_text: String,
}

impl MyApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // ★ 日本語フォント設定 ★
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
            "jp".to_owned(),
            egui::FontData::from_static(include_bytes!("C:/Windows/Fonts/msgothic.ttc")).into(),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "jp".to_owned());
        fonts
            .families
            .get_mut(&egui::FontFamily::Monospace)
            .unwrap()
            .insert(0, "jp".to_owned());
        cc.egui_ctx.set_fonts(fonts);

        Self {
            size_index: 2,  // デフォルト 10インチ
            style_index: 0, // デフォルト オーブン焼き
            temp_index: 6,  // デフォルト 180℃
            result_text: "ここに結果が表示されます".to_string(),
        }
    }
}

impl eframe::App for MyApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let sizes = [6, 8, 10, 12, 14];
        let temps_c = [90, 110, 120, 135, 150, 160, 180, 190, 205, 220, 230];

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("ダッチオーブン・ブリケット計算");
            ui.separator();

            // サイズ
            ui.label("【サイズ（インチ）】");
            egui::ComboBox::from_id_source("size_combo")
                .selected_text(format!("{} インチ", sizes[self.size_index]))
                .show_ui(ui, |ui| {
                    for (i, size) in sizes.iter().enumerate() {
                        ui.selectable_value(&mut self.size_index, i, format!("{} インチ", size));
                    }
                });

            ui.separator();

            // 調理方法
            ui.label("【調理方法】");
            ui.radio_value(&mut self.style_index, 0, "オーブン焼き");
            ui.radio_value(&mut self.style_index, 1, "炒め焼き");

            ui.separator();

            // 温度
            ui.label("【温度（℃）】");
            egui::ComboBox::from_id_source("temp_combo")
                .selected_text(format!("{} ℃", temps_c[self.temp_index]))
                .show_ui(ui, |ui| {
                    for (i, t) in temps_c.iter().enumerate() {
                        ui.selectable_value(&mut self.temp_index, i, format!("{} ℃", t));
                    }
                });

            ui.separator();

            // ★ 自動計算
            let size = sizes[self.size_index];
            let temp_c = temps_c[self.temp_index];
            let style = if self.style_index == 0 { "bake" } else { "fry" };

            match calc_briquettes(size, style, temp_c) {
                Some((top, bottom)) => {
                    self.result_text = format!("上： {:>2} 個\n下： {:>2} 個", top, bottom);
                }
                None => {
                    self.result_text = "計算不能".to_string();
                }
            }

            ui.add_space(4.0);

            ui.monospace(egui::RichText::new("チャコールブリケット数").size(16.0));

            ui.add_space(3.0);

            ui.monospace(&self.result_text);
        });
    }
}

// ★ 計算ロジック
fn calc_briquettes(size_inch: i32, style: &str, temp_c: i32) -> Option<(i32, i32)> {
    let temp_f = (temp_c as f32 * 9.0 / 5.0 + 32.0).round() as i32;

    let base = (((size_inch * 2) + (((temp_f - 350) / 25) * 2)) * 100 + 5) as f32 / 100.0;
    let mut briq = base.ceil() as i32;

    let (top, bottom) = match style {
        "bake" => ((3 * briq) / 4, (1 * briq) / 4),
        "fry" => {
            briq = (size_inch + 2) + ((temp_f - 375) / 25);
            (0, briq)
        }
        _ => return None,
    };

    if bottom == 0 {
        None
    } else {
        Some((top, bottom))
    }
}