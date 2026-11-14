//! Recipe photos on screen: loads files from the library's photos folder into textures (once),
//! and draws them cropped to fill a frame, or the painted placeholder when there's no photo.

use super::widgets::{food_image, framed_food_image, gray};
use eframe::egui::{self, pos2, Color32, Painter, Rect, Stroke, StrokeKind, TextureHandle};
use std::collections::HashMap;
use std::path::PathBuf;

/// Longest side kept in memory for drawing (the saved file stays up to 1200 px).
const TEXTURE_MAX_SIDE: u32 = 600;

pub struct PhotoCache {
    pub dir: PathBuf,
    map: HashMap<String, (Option<TextureHandle>, f64)>,
}

impl PhotoCache {
    pub fn new(dir: PathBuf) -> PhotoCache {
        PhotoCache { dir, map: HashMap::new() }
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }

    pub fn forget(&mut self, name: &str) {
        self.map.remove(name);
    }

    /// The texture for a photo file, loading it on first use. A missing file (e.g. a picture still
    /// downloading) is retried every 2 seconds.
    pub fn get(&mut self, ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
        if name.is_empty() {
            return None;
        }
        let now = ctx.input(|i| i.time);
        if let Some((tex, tried)) = self.map.get(name) {
            if tex.is_some() || now - *tried < 2.0 {
                return tex.clone();
            }
        }
        let tex = image::open(self.dir.join(name)).ok().map(|img| {
            let img = if img.width() > TEXTURE_MAX_SIDE || img.height() > TEXTURE_MAX_SIDE {
                img.resize(TEXTURE_MAX_SIDE, TEXTURE_MAX_SIDE, image::imageops::FilterType::Triangle)
            } else {
                img
            };
            let rgba = img.to_rgba8();
            let ci = egui::ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], rgba.as_raw());
            ctx.load_texture(format!("photo-{}", name), ci, egui::TextureOptions::LINEAR)
        });
        if tex.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_secs(2));
        }
        self.map.insert(name.to_string(), (tex.clone(), now));
        tex
    }
}

/// Draw a photo cropped to fill `rect` (centre crop), or the painted placeholder.
pub fn draw_picture(p: &Painter, rect: Rect, tex: Option<&TextureHandle>, seed: u32, framed: bool) {
    match tex {
        Some(t) => {
            let [w, h] = t.size();
            let (iw, ih) = (w as f32, h as f32);
            let (ra, ia) = (rect.width() / rect.height(), iw / ih);
            let uv = if ia > ra {
                let f = ra / ia;
                Rect::from_min_max(pos2((1.0 - f) / 2.0, 0.0), pos2((1.0 + f) / 2.0, 1.0))
            } else {
                let f = ia / ra;
                Rect::from_min_max(pos2(0.0, (1.0 - f) / 2.0), pos2(1.0, (1.0 + f) / 2.0))
            };
            p.image(t.id(), rect, uv, Color32::WHITE);
            if framed {
                p.rect_stroke(rect, 0.0, Stroke::new(1.0, gray(222)), StrokeKind::Inside);
            }
        }
        None => {
            if framed {
                framed_food_image(p, rect, seed)
            } else {
                food_image(p, rect, seed)
            }
        }
    }
}
