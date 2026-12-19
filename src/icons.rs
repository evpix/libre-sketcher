//! Toolbar icon loading: PNG files from the `icons/` folder, embedded into
//! the binary at compile time and uploaded to egui as textures on first use.

use eframe::egui;
use std::collections::HashMap;
use std::sync::Arc;

/// Every icon shipped in `icons/`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconKind {
    Select,
    Eraser,
    Line,
    Freehand,
    Arc,
    Pie,
    Rect,
    Circle,
    Polygon,
    PushPull,
    Offset,
    FollowMe,
    Move,
    Rotate,
    Scale,
    Tape,
    Dimensions,
    Text,
    Paint,
    Orbit,
    Pan,
    Zoom,
    ZoomExtents,
    Undo,
    Redo,
    AddScene,
    SceneTabs,
    SceneManager,
    Materials,
    Components,
    Axes,
}

impl IconKind {
    pub fn file_name(self) -> &'static str {
        match self {
            IconKind::Select => "select",
            IconKind::Eraser => "eraser",
            IconKind::Line => "line",
            IconKind::Freehand => "freehand",
            IconKind::Arc => "arc",
            IconKind::Pie => "pie",
            IconKind::Rect => "rect",
            IconKind::Circle => "circle",
            IconKind::Polygon => "polygon",
            IconKind::PushPull => "pushpull",
            IconKind::Offset => "offset",
            IconKind::FollowMe => "followme",
            IconKind::Move => "move",
            IconKind::Rotate => "rotate",
            IconKind::Scale => "scale",
            IconKind::Tape => "tape",
            IconKind::Dimensions => "dimensions",
            IconKind::Text => "text",
            IconKind::Paint => "paint",
            IconKind::Orbit => "orbit",
            IconKind::Pan => "pan",
            IconKind::Zoom => "zoom",
            IconKind::ZoomExtents => "zoomextents",
            IconKind::Undo => "undo",
            IconKind::Redo => "redo",
            IconKind::AddScene => "addscene",
            IconKind::SceneTabs => "scenetabs",
            IconKind::SceneManager => "scenemanager",
            IconKind::Materials => "materials",
            IconKind::Components => "components",
            IconKind::Axes => "axes",
        }
    }

    fn png_bytes(self) -> &'static [u8] {
        match self {
            IconKind::Select => include_bytes!("../icons/select.png"),
            IconKind::Eraser => include_bytes!("../icons/eraser.png"),
            IconKind::Line => include_bytes!("../icons/line.png"),
            IconKind::Freehand => include_bytes!("../icons/freehand.png"),
            IconKind::Arc => include_bytes!("../icons/arc.png"),
            IconKind::Pie => include_bytes!("../icons/pie.png"),
            IconKind::Rect => include_bytes!("../icons/rect.png"),
            IconKind::Circle => include_bytes!("../icons/circle.png"),
            IconKind::Polygon => include_bytes!("../icons/polygon.png"),
            IconKind::PushPull => include_bytes!("../icons/pushpull.png"),
            IconKind::Offset => include_bytes!("../icons/offset.png"),
            IconKind::FollowMe => include_bytes!("../icons/followme.png"),
            IconKind::Move => include_bytes!("../icons/move.png"),
            IconKind::Rotate => include_bytes!("../icons/rotate.png"),
            IconKind::Scale => include_bytes!("../icons/scale.png"),
            IconKind::Tape => include_bytes!("../icons/tape.png"),
            IconKind::Dimensions => include_bytes!("../icons/dimensions.png"),
            IconKind::Text => include_bytes!("../icons/text.png"),
            IconKind::Paint => include_bytes!("../icons/paint.png"),
            IconKind::Orbit => include_bytes!("../icons/orbit.png"),
            IconKind::Pan => include_bytes!("../icons/pan.png"),
            IconKind::Zoom => include_bytes!("../icons/zoom.png"),
            IconKind::ZoomExtents => include_bytes!("../icons/zoomextents.png"),
            IconKind::Undo => include_bytes!("../icons/undo.png"),
            IconKind::Redo => include_bytes!("../icons/redo.png"),
            IconKind::AddScene => include_bytes!("../icons/addscene.png"),
            IconKind::SceneTabs => include_bytes!("../icons/scenetabs.png"),
            IconKind::SceneManager => include_bytes!("../icons/scenemanager.png"),
            IconKind::Materials => include_bytes!("../icons/materials.png"),
            IconKind::Components => include_bytes!("../icons/components.png"),
            IconKind::Axes => include_bytes!("../icons/axes.png"),
        }
    }
}

/// Cache of icon textures, shared through the App.
#[derive(Default, Clone)]
pub struct IconSet {
    textures: Arc<HashMap<IconKind, egui::TextureHandle>>,
}

impl IconSet {
    /// Decode every PNG once (on startup) and upload to the GPU.
    pub fn load(ctx: &egui::Context) -> IconSet {
        let mut map = HashMap::new();
        for kind in [
            IconKind::Select,
            IconKind::Eraser,
            IconKind::Line,
            IconKind::Freehand,
            IconKind::Arc,
            IconKind::Pie,
            IconKind::Rect,
            IconKind::Circle,
            IconKind::Polygon,
            IconKind::PushPull,
            IconKind::Offset,
            IconKind::FollowMe,
            IconKind::Move,
            IconKind::Rotate,
            IconKind::Scale,
            IconKind::Tape,
            IconKind::Dimensions,
            IconKind::Text,
            IconKind::Paint,
            IconKind::Orbit,
            IconKind::Pan,
            IconKind::Zoom,
            IconKind::ZoomExtents,
            IconKind::Undo,
            IconKind::Redo,
            IconKind::AddScene,
            IconKind::SceneTabs,
            IconKind::SceneManager,
            IconKind::Materials,
            IconKind::Components,
            IconKind::Axes,
        ] {
            if let Some(image) = decode_png(kind.png_bytes()) {
                let tex = ctx.load_texture(
                    format!("icon_{}", kind.file_name()),
                    image,
                    egui::TextureOptions::LINEAR,
                );
                map.insert(kind, tex);
            }
        }
        IconSet {
            textures: Arc::new(map),
        }
    }

    pub fn get(&self, kind: IconKind) -> Option<&egui::TextureHandle> {
        self.textures.get(&kind)
    }

    #[allow(dead_code)]
    pub fn texture_id(&self, kind: IconKind) -> Option<egui::TextureId> {
        self.get(kind).map(|t| t.id())
    }
}

/// Minimal PNG decoding into an egui ColorImage (RGBA8, no alpha multiply).
pub fn decode_png(bytes: &[u8]) -> Option<egui::ColorImage> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let w = info.width as usize;
    let h = info.height as usize;
    match info.color_type {
        png::ColorType::Rgba => {
            let pixels = buf[..w * h * 4].to_vec();
            Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &pixels))
        }
        png::ColorType::Rgb => {
            // expand to RGBA
            let mut pixels = Vec::with_capacity(w * h * 4);
            for p in buf[..w * h * 3].chunks_exact(3) {
                pixels.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
            Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &pixels))
        }
        png::ColorType::Grayscale => {
            let mut pixels = Vec::with_capacity(w * h * 4);
            for p in buf[..w * h].iter() {
                pixels.extend_from_slice(&[*p, *p, *p, 255]);
            }
            Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &pixels))
        }
        png::ColorType::GrayscaleAlpha => {
            let mut pixels = Vec::with_capacity(w * h * 4);
            for p in buf[..w * h * 2].chunks_exact(2) {
                pixels.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
            }
            Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &pixels))
        }
        _ => None, // palette: expand via conversion first (not shipped)
    }
}

/// RGBA bytes of the app icon (for the window icon).
pub fn app_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let bytes: &[u8] = include_bytes!("../icons/app_icon.png");
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba {
        return None;
    }
    Some((buf, info.width, info.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_icons_decode() {
        // every embedded PNG must decode into a 24x24 RGBA image
        for kind in [
            IconKind::Select,
            IconKind::Eraser,
            IconKind::Line,
            IconKind::Freehand,
            IconKind::Arc,
            IconKind::Pie,
            IconKind::Rect,
            IconKind::Circle,
            IconKind::Polygon,
            IconKind::PushPull,
            IconKind::Offset,
            IconKind::FollowMe,
            IconKind::Move,
            IconKind::Rotate,
            IconKind::Scale,
            IconKind::Tape,
            IconKind::Dimensions,
            IconKind::Text,
            IconKind::Paint,
            IconKind::Orbit,
            IconKind::Pan,
            IconKind::Zoom,
            IconKind::ZoomExtents,
            IconKind::Undo,
            IconKind::Redo,
            IconKind::AddScene,
            IconKind::SceneTabs,
            IconKind::SceneManager,
            IconKind::Materials,
            IconKind::Components,
            IconKind::Axes,
        ] {
            let img = decode_png(kind.png_bytes())
                .unwrap_or_else(|| panic!("icon {} failed to decode", kind.file_name()));
            assert_eq!(img.size, [24, 24], "icon {}", kind.file_name());
            assert_eq!(img.pixels.len(), 24 * 24);
        }
    }

    #[test]
    fn test_app_icon_decodes() {
        let (_, w, h) = app_icon_rgba().expect("app icon decodes");
        assert_eq!((w, h), (32, 32));
    }
}
