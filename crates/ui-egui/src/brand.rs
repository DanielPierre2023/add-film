//! The ADD brand mark of ADD Individual Solutions Ltd (the app icon, `assets/app-icon/`) beside the
//! maker's name, decoded once and kept as a texture. It replaces the ArtCraft wordmark of the
//! original FilmCraft, which is not part of ADD Film.

const MARK: &[u8] = include_bytes!("../../../assets/app-icon/hicolor/128x128/apps/com.addindividualsolutions.add-film.png");

/// The maker's name drawn beside the mark (a proper name: never translated).
pub const MAKER: &str = "ADD Individual Solutions";

/// The ADD mark as a texture (square).
pub fn mark(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let id = egui::Id::unique("add-brand-mark");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return Some(t);
    }
    let img = image::load_from_memory_with_format(MARK, image::ImageFormat::Png).ok()?.to_rgba8();
    let color = egui::ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw());
    let tex = ctx.load_texture("add-brand-mark", color, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, tex.clone()));
    Some(tex)
}

/// Draw the mark `height` points tall with its left edge at `left_center` (vertically centred),
/// then the maker's name in light ink on dark themes (`dark = true`) and dark ink on light ones.
/// Returns the drawn rect (mark and name).
pub fn paint_wordmark(ui: &egui::Ui, left_center: egui::Pos2, height: f32, dark: bool) -> Option<egui::Rect> {
    let tex = mark(ui.ctx())?;
    let r = egui::Rect::from_min_size(egui::pos2(left_center.x, left_center.y - height / 2.0), egui::vec2(height, height));
    ui.painter().image(tex.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    let ink = if dark { egui::Color32::from_rgb(0xf2, 0xf2, 0xf2) } else { egui::Color32::from_rgb(0x14, 0x14, 0x1a) };
    let text = ui.painter().text(
        egui::pos2(r.max.x + height * 0.4, left_center.y),
        egui::Align2::LEFT_CENTER,
        MAKER,
        crate::theme::Tokens::semibold(height * 0.75),
        ink,
    );
    Some(r.union(text))
}
