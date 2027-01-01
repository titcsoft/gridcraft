//! Fonts a browser host serves beside the app. A browser has no installed fonts to draw a workbook
//! with, so the host keeps these files, the web app fetches them and hands them here. They are the
//! four families of [`StandIn`], which says which of them a cell's font is drawn in. Until the files
//! arrive, and without them, the interface font stays in use.

use std::sync::{Arc, OnceLock};

use egui::{FontData, FontFamily};
use gridcraft_engine::stand_in::StandIn;

use crate::theme::{CELL, CELL_BOLD, CELL_BOLD_ITALIC, CELL_ITALIC, SERIF};

/// The files [`provide`] understands, without `.ttf`: the families in the order of [`StandIn::ALL`],
/// each in the order of [`STYLES`].
pub const FILES: [&str; 16] = [
    "LiberationSerif-Regular",
    "LiberationSerif-Bold",
    "LiberationSerif-Italic",
    "LiberationSerif-BoldItalic",
    "LiberationSans-Regular",
    "LiberationSans-Bold",
    "LiberationSans-Italic",
    "LiberationSans-BoldItalic",
    "LiberationMono-Regular",
    "LiberationMono-Bold",
    "LiberationMono-Italic",
    "LiberationMono-BoldItalic",
    "Carlito-Regular",
    "Carlito-Bold",
    "Carlito-Italic",
    "Carlito-BoldItalic",
];

/// Bold and italic of the four faces of a family.
const STYLES: [(bool, bool); 4] = [(false, false), (true, false), (false, true), (true, true)];

/// The egui family of each file in [`FILES`], in that order.
fn roles() -> impl Iterator<Item = String> {
    StandIn::ALL.into_iter().flat_map(|font| STYLES.map(|(bold, italic)| crate::fonts::role_key(font.family(), bold, italic)))
}

static FACES: OnceLock<Vec<&'static [u8]>> = OnceLock::new();

/// Takes the bytes of every file in [`FILES`], in that order. All or nothing: a missing or damaged
/// file leaves the fonts as they are. Only the first call that succeeds counts.
pub fn provide(ctx: &egui::Context, files: Vec<Vec<u8>>) -> bool {
    if files.len() != FILES.len() || !files.iter().all(|bytes| is_font(bytes)) {
        return false;
    }
    // Kept for the rest of the run, so that every reinstall of the fonts shares one copy.
    let taken = FACES.set(files.into_iter().map(|bytes| &*Box::leak(bytes.into_boxed_slice())).collect()).is_ok();
    ctx.request_repaint();
    taken
}

/// Whether egui can open the file and draw from it: it panics on bytes it cannot read.
fn is_font(bytes: &[u8]) -> bool {
    use skrifa::MetadataProvider as _;
    skrifa::FontRef::from_index(bytes, 0).is_ok_and(|font| font.charmap().has_map())
}

/// Puts the faces into the context's fonts when they are not there: after they arrive, and again
/// after anything reinstalls the fonts. Call once per frame, inside a pass.
pub(crate) fn apply(ctx: &egui::Context) {
    let Some(faces) = FACES.get() else { return };
    let mut fonts = ctx.fonts(|f| f.definitions().clone());
    if fonts.font_data.contains_key(FILES[0]) {
        // The new families exist from the pass after `set_fonts`; only then may cells name them.
        roles().for_each(crate::fonts::bind_served);
        return;
    }
    add_to(&mut fonts, faces);
    crate::fonts::unbind_served();
    ctx.set_fonts(fonts);
    ctx.request_repaint();
}

/// Gives each face a family of its own, and puts Liberation Serif in front of the cell and serif
/// roles, which draw text that names no font.
/// Every chain keeps what it had behind the new face, for the characters that face lacks.
fn add_to(fonts: &mut egui::FontDefinitions, faces: &[&'static [u8]]) {
    for (file, bytes) in FILES.into_iter().zip(faces) {
        fonts.font_data.insert(file.to_string(), Arc::new(FontData::from_static(bytes)));
    }
    let behind = |fonts: &egui::FontDefinitions, role: &str| fonts.families.get(&FontFamily::Name(role.into())).cloned().unwrap_or_default();
    for (role, file) in roles().zip(FILES) {
        let mut chain = vec![file.to_string()];
        chain.extend(behind(fonts, CELL));
        fonts.families.insert(FontFamily::Name(role.into()), chain);
    }
    for (role, file) in [(CELL, FILES[0]), (CELL_BOLD, FILES[1]), (CELL_ITALIC, FILES[2]), (CELL_BOLD_ITALIC, FILES[3]), (SERIF, FILES[0])] {
        fonts.families.entry(FontFamily::Name(role.into())).or_default().insert(0, file.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_or_damaged_set_is_refused() {
        let ctx = egui::Context::default();
        assert!(!provide(&ctx, vec![vec![0; 16]; FILES.len()]));
        assert!(!provide(&ctx, Vec::new()));
    }

    #[test]
    fn each_role_leads_with_its_face_and_keeps_the_fallbacks() {
        let mut fonts = egui::FontDefinitions::default();
        fonts.families.insert(FontFamily::Name(CELL.into()), vec!["ui".into(), "emoji".into()]);
        let faces: [&'static [u8]; 16] = [&[0]; 16];
        add_to(&mut fonts, &faces);
        let chain = |role: &str| fonts.families[&FontFamily::Name(role.into())].clone();
        assert_eq!(chain(&crate::fonts::role_key("Carlito", true, false)), ["Carlito-Bold", "ui", "emoji"]);
        assert_eq!(chain(&crate::fonts::role_key("Liberation Sans", false, true)), ["LiberationSans-Italic", "ui", "emoji"]);
        assert_eq!(chain(&crate::fonts::role_key("Liberation Mono", true, true)), ["LiberationMono-BoldItalic", "ui", "emoji"]);
        assert_eq!(chain(CELL), ["LiberationSerif-Regular", "ui", "emoji"]);
        assert_eq!(chain(SERIF), ["LiberationSerif-Regular"]);
    }
}
