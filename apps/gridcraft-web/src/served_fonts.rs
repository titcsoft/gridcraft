//! The document fonts the host serves (`gridcraft_ui_egui::web_fonts`), fetched once after the app
//! starts from the folder `?fonts=` names, `../fonts/` beside the app's own folder by default.

use gridcraft_ui_egui::web_fonts::{FILES, provide};

const TIMEOUT_MS: i32 = 120_000;

pub fn load(ctx: eframe::egui::Context, base: Option<String>) {
    let base = base.unwrap_or_else(|| "../fonts/".into());
    wasm_bindgen_futures::spawn_local(async move {
        let mut files = Vec::new();
        for name in FILES {
            match crate::fonts::fetch(&format!("{base}{name}.ttf"), "", TIMEOUT_MS).await {
                Ok(bytes) => files.push(bytes),
                Err(error) => return log::warn!("document fonts stay off: {error}"),
            }
        }
        if !provide(&ctx, files) {
            log::warn!("document fonts stay off: a file under {base} is not a font");
        }
    });
}
