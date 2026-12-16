//! UI chrome: top menu bar, left toolbar with vector-drawn icons,
//! right panel trays (Entity Info, Materials, Tags, Outliner, Components,
//! Scenes), bottom status bar with the measurement box, About window.

use crate::app::App;
use crate::camera::StandardView;
use crate::model::{EntRef, Instance};
use crate::tools::{fmt_len, ToolKind};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Shape, Stroke, Vec2};

// ---------------------------------------------------------------------------
// Vector-drawn icons
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Icon {
    Select,
    Line,
    Rect,
    Circle,
    Arc,
    Polygon,
    PushPull,
    Move,
    Rotate,
    Scale,
    Paint,
    Eraser,
    Tape,
    Orbit,
    Pan,
    Zoom,
    Place,
}

fn l(p: &egui::Painter, a: Pos2, b: Pos2, col: Color32, w: f32) {
    p.line_segment([a, b], Stroke::new(w, col));
}

pub fn draw_icon(p: &egui::Painter, r: Rect, icon: Icon, col: Color32) {
    let mn = r.left_top();
    let mx = r.right_bottom();
    let c = r.center();
    let (w, t) = (r.width(), r.height());
    let v = |fx: f32, fy: f32| Pos2::new(mn.x + w * fx, mn.y + t * fy);
    match icon {
        Icon::Select => {
            // arrow cursor
            let pts = [v(0.15, 0.05), v(0.15, 0.8), v(0.35, 0.62), v(0.5, 0.92), v(0.62, 0.86), v(0.47, 0.58), v(0.72, 0.55)];
            p.line(pts.to_vec(), Stroke::new(1.8_f32, col));
        }
        Icon::Line => {
            l(p, v(0.15, 0.85), v(0.85, 0.15), col, 1.8);
            p.circle_filled(v(0.15, 0.85), 2.2, col);
            p.circle_filled(v(0.85, 0.15), 2.2, col);
        }
        Icon::Rect => {
            p.rect_stroke(Rect::from_min_max(v(0.12, 0.25), v(0.88, 0.75)), 0.0, Stroke::new(1.8_f32, col), egui::StrokeKind::Middle);
        }
        Icon::Circle => {
            p.circle_stroke(c, w * 0.33, Stroke::new(1.8_f32, col));
        }
        Icon::Arc => {
            let r0 = w * 0.36;
            let mut pts = Vec::new();
            for k in 0..=20 {
                let a = std::f32::consts::PI * (k as f32 / 20.0);
                pts.push(Pos2::new(c.x - r0 * a.cos(), c.y - r0 * a.sin() * 0.9 + t * 0.12));
            }
            p.line(pts, Stroke::new(1.8_f32, col));
            p.circle_filled(Pos2::new(c.x - r0, c.y + t * 0.12), 2.2, col);
        }
        Icon::Polygon => {
            let r0 = w * 0.36;
            let mut pts = Vec::new();
            for k in 0..=6 {
                let a = std::f32::consts::TAU * (k as f32 / 6.0) - std::f32::consts::FRAC_PI_2;
                pts.push(Pos2::new(c.x + r0 * a.cos(), c.y + r0 * a.sin()));
            }
            p.line(pts, Stroke::new(1.8_f32, col));
        }
        Icon::PushPull => {
            p.rect_stroke(Rect::from_min_max(v(0.1, 0.55), v(0.9, 0.95)), 0.0, Stroke::new(1.8_f32, col), egui::StrokeKind::Middle);
            l(p, c, v(0.5, 0.12), col, 1.8);
            l(p, v(0.38, 0.24), v(0.5, 0.1), col, 1.8);
            l(p, v(0.62, 0.24), v(0.5, 0.1), col, 1.8);
        }
        Icon::Move => {
            l(p, v(0.5, 0.05), v(0.5, 0.95), col, 1.6);
            l(p, v(0.05, 0.5), v(0.95, 0.5), col, 1.6);
            l(p, v(0.4, 0.15), v(0.5, 0.05), col, 1.6);
            l(p, v(0.6, 0.15), v(0.5, 0.05), col, 1.6);
            l(p, v(0.4, 0.85), v(0.5, 0.95), col, 1.6);
            l(p, v(0.6, 0.85), v(0.5, 0.95), col, 1.6);
            l(p, v(0.15, 0.4), v(0.05, 0.5), col, 1.6);
            l(p, v(0.15, 0.6), v(0.05, 0.5), col, 1.6);
            l(p, v(0.85, 0.4), v(0.95, 0.5), col, 1.6);
            l(p, v(0.85, 0.6), v(0.95, 0.5), col, 1.6);
        }
        Icon::Rotate => {
            let r0 = w * 0.32;
            let mut pts = Vec::new();
            for k in 0..=24 {
                let a = std::f32::consts::TAU * (k as f32 / 24.0) - 0.5;
                pts.push(Pos2::new(c.x + r0 * a.cos(), c.y + r0 * a.sin()));
            }
            let n = pts.len();
            let (a, b) = (pts[n - 2], pts[n - 1]);
            l(p, a, b, col, 1.8);
            // arrow head at the start
            l(p, pts[0], Pos2::new(pts[0].x - 6.0, pts[0].y - 4.0), col, 1.6);
            l(p, pts[0], Pos2::new(pts[0].x - 6.0, pts[0].y + 6.0), col, 1.6);
            p.circle_stroke(c, 1.6, Stroke::new(1.8_f32, col));
        }
        Icon::Scale => {
            p.rect_stroke(Rect::from_min_max(v(0.1, 0.45), v(0.55, 0.9)), 0.0, Stroke::new(1.8_f32, col), egui::StrokeKind::Middle);
            l(p, v(0.45, 0.55), v(0.9, 0.1), col, 1.8);
            l(p, v(0.78, 0.1), v(0.9, 0.1), col, 1.8);
            l(p, v(0.9, 0.22), v(0.9, 0.1), col, 1.8);
        }
        Icon::Paint => {
            p.rect_stroke(Rect::from_min_max(v(0.25, 0.15), v(0.75, 0.55)), 1.0, Stroke::new(1.8_f32, col), egui::StrokeKind::Middle);
            l(p, v(0.6, 0.12), v(0.85, 0.3), col, 1.8);
            p.circle_filled(v(0.45, 0.8), 3.0, col);
            p.circle_filled(v(0.6, 0.9), 2.0, col);
        }
        Icon::Eraser => {
            p.rect_stroke(Rect::from_min_max(v(0.15, 0.4), v(0.85, 0.7)), 2.0, Stroke::new(1.8_f32, col), egui::StrokeKind::Middle);
            l(p, v(0.15, 0.4), v(0.85, 0.7), col, 1.2);
            l(p, v(0.2, 0.85), v(0.8, 0.85), col, 1.8);
        }
        Icon::Tape => {
            p.rect_stroke(Rect::from_min_max(v(0.1, 0.3), v(0.9, 0.7)), 0.0, Stroke::new(1.8_f32, col), egui::StrokeKind::Middle);
            for (x, y1) in [(0.3, 0.55), (0.5, 0.45), (0.7, 0.55)] {
                l(p, v(x, 0.3), v(x, y1), col, 1.2);
            }
        }
        Icon::Orbit => {
            p.circle_stroke(c, w * 0.3, Stroke::new(1.8_f32, col));
            let r0 = w * 0.45;
            let mut pts = Vec::new();
            for k in 0..=24 {
                let a = std::f32::consts::TAU * (k as f32 / 24.0);
                pts.push(Pos2::new(
                    c.x + r0 * a.cos() * 0.85,
                    c.y + r0 * 0.32 * a.sin(),
                ));
            }
            p.line(pts, Stroke::new(1.2_f32, col));
        }
        Icon::Pan => {
            l(p, v(0.5, 0.1), v(0.5, 0.9), col, 1.6);
            l(p, v(0.15, 0.5), v(0.85, 0.5), col, 1.6);
            l(p, v(0.4, 0.2), v(0.5, 0.1), col, 1.6);
            l(p, v(0.6, 0.2), v(0.5, 0.1), col, 1.6);
            l(p, v(0.4, 0.8), v(0.5, 0.9), col, 1.6);
            l(p, v(0.6, 0.8), v(0.5, 0.9), col, 1.6);
        }
        Icon::Zoom => {
            p.circle_stroke(Pos2::new(c.x - w * 0.1, c.y - t * 0.1), w * 0.26, Stroke::new(1.8_f32, col));
            l(p, Pos2::new(c.x + w * 0.1, c.y + t * 0.1), v(0.85, 0.85), col, 2.2);
        }
        Icon::Place => {
            let r0 = w * 0.3;
            let top = Pos2::new(c.x, c.y - r0);
            let bl = Pos2::new(c.x - r0 * 0.9, c.y + r0 * 0.4);
            let br = Pos2::new(c.x + r0 * 0.9, c.y + r0 * 0.4);
            let ml = Pos2::new(c.x - r0 * 0.9, c.y - r0 * 0.2);
            let mr = Pos2::new(c.x + r0 * 0.9, c.y - r0 * 0.2);
            l(p, top, ml, col, 1.5);
            l(p, top, mr, col, 1.5);
            l(p, ml, bl, col, 1.5);
            l(p, mr, br, col, 1.5);
            l(p, bl, br, col, 1.5);
            l(p, ml, mr, col, 1.5);
            l(p, v(0.78, 0.12), v(0.95, 0.12), col, 1.5);
            l(p, v(0.865, 0.03), v(0.865, 0.21), col, 1.5);
        }
    }
    let _ = (mn, mx);
}

fn icon_button(ui: &mut egui::Ui, icon: Icon, label: &str, selected: bool, shortcut: &str) -> bool {
    let size = Vec2::splat(30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let visuals = ui.style().interact(&response);
    let bg = if selected {
        Color32::from_rgb(210, 225, 250)
    } else if response.hovered() {
        visuals.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter()
        .rect_filled(rect.expand(1.0), 3.0, bg);
    let col = if selected { Color32::from_rgb(30, 90, 200) } else { Color32::from_rgb(60, 60, 65) };
    draw_icon(ui.painter(), rect, icon, col);
    let clicked = response.clicked();
    if !shortcut.is_empty() {
        response.on_hover_text(format!("{label} ({shortcut})"));
    } else {
        response.on_hover_text(label);
    }
    clicked
}

// ---------------------------------------------------------------------------
// Top menu bar
// ---------------------------------------------------------------------------

pub fn top_menu(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::top("menubar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("File", |ui| {
                if ui.button("New (Ctrl+N)").clicked() {
                    app.new_document();
                    ui.close_menu();
                }
                if ui.button("Open… (Ctrl+O)").clicked() {
                    app.open_file_dialog();
                    ui.close_menu();
                }
                if ui.button("Save (Ctrl+S)").clicked() {
                    app.save_file_dialog(false);
                    ui.close_menu();
                }
                if ui.button("Save As… (Ctrl+Shift+S)").clicked() {
                    app.save_file_dialog(true);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Export OBJ…").clicked() {
                    app.export_obj_dialog();
                    ui.close_menu();
                }
            });
            ui.menu_button("Edit", |ui| {
                if ui.button("Undo (Ctrl+Z)").clicked() {
                    app.undo();
                    ui.close_menu();
                }
                if ui.button("Redo (Ctrl+Y)").clicked() {
                    app.redo();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Select All (Ctrl+A)").clicked() {
                    app.select_all();
                    ui.close_menu();
                }
                if ui.button("Delete (Del)").clicked() {
                    app.delete_selection();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Make Group (Ctrl+G)").clicked() {
                    app.make_group();
                    ui.close_menu();
                }
                if ui.button("Make Component (G)").clicked() {
                    app.make_component();
                    ui.close_menu();
                }
                if ui.button("Explode").clicked() {
                    app.explode_selection();
                    ui.close_menu();
                }
            });
            ui.menu_button("View", |ui| {
                ui.checkbox(&mut app.show_axes, "Axes");
                ui.checkbox(&mut app.show_grid, "Grid");
                ui.checkbox(&mut app.show_edges, "Edges");
                ui.checkbox(&mut app.show_guides, "Guides");
                ui.checkbox(&mut app.shadows, "Ground shadows");
                ui.checkbox(&mut app.sky_ground, "Sky & ground");
                ui.separator();
                if ui.button("Zoom Extents (Ctrl+Shift+E)").clicked() {
                    app.zoom_extents();
                    ui.close_menu();
                }
            });
            ui.menu_button("Camera", |ui| {
                if ui.button(app.camera.ortho.then_some("Perspective (F2)").unwrap_or("Parallel Projection (F2)")).clicked() {
                    app.toggle_projection();
                    ui.close_menu();
                }
                ui.separator();
                for (name, v) in [
                    ("Top", StandardView::Top),
                    ("Bottom", StandardView::Bottom),
                    ("Front", StandardView::Front),
                    ("Back", StandardView::Back),
                    ("Left", StandardView::Left),
                    ("Right", StandardView::Right),
                    ("Iso", StandardView::Iso),
                ] {
                    if ui.button(name).clicked() {
                        app.standard_view(v);
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button("Zoom Extents").clicked() {
                    app.zoom_extents();
                    ui.close_menu();
                }
            });
            ui.menu_button("Draw", |ui| {
                if ui.button("Line (L)").clicked() {
                    app.set_tool(ToolKind::Line);
                    ui.close_menu();
                }
                if ui.button("Rectangle (R)").clicked() {
                    app.set_tool(ToolKind::Rect);
                    ui.close_menu();
                }
                if ui.button("Circle (C)").clicked() {
                    app.set_tool(ToolKind::Circle);
                    ui.close_menu();
                }
                if ui.button("Arc (A)").clicked() {
                    app.set_tool(ToolKind::Arc);
                    ui.close_menu();
                }
                if ui.button("Polygon").clicked() {
                    app.set_tool(ToolKind::Polygon);
                    ui.close_menu();
                }
            });
            ui.menu_button("Tools", |ui| {
                for (name, t) in [
                    ("Select (Space)", ToolKind::Select),
                    ("Push/Pull (P)", ToolKind::PushPull),
                    ("Move (M)", ToolKind::Move),
                    ("Rotate (Q)", ToolKind::Rotate),
                    ("Scale (S)", ToolKind::Scale),
                    ("Paint Bucket (B)", ToolKind::Paint),
                    ("Eraser (E)", ToolKind::Eraser),
                    ("Tape Measure (T)", ToolKind::Tape),
                    ("Orbit (O)", ToolKind::Orbit),
                    ("Pan (H)", ToolKind::Pan),
                    ("Zoom (Z)", ToolKind::Zoom),
                ] {
                    if ui.button(name).clicked() {
                        app.set_tool(t);
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button("Window", |ui| {
                ui.checkbox(&mut app.show_entity_info, "Entity Info");
                ui.checkbox(&mut app.show_materials, "Materials");
                ui.checkbox(&mut app.show_tags, "Tags");
                ui.checkbox(&mut app.show_outliner, "Outliner");
                ui.checkbox(&mut app.show_components, "Components");
                ui.checkbox(&mut app.show_scenes, "Scenes");
            });
            ui.menu_button("Help", |ui| {
                if ui.button("About Libre Sketcher").clicked() {
                    app.show_about = true;
                    ui.close_menu();
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let fname = app
                    .file_path
                    .as_ref()
                    .map(|p| p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default())
                    .unwrap_or_else(|| "Untitled".into());
                let star = if app.dirty { " *" } else { "" };
                ui.label(egui::RichText::new(format!("{fname}{star}")).weak().small());
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Left toolbar
// ---------------------------------------------------------------------------

pub fn toolbar(ctx: &egui::Context, app: &mut App) {
    egui::SidePanel::left("toolbar")
        .resizable(false)
        .exact_width(38.0)
        .show(ctx, |ui| {
            ui.add_space(2.0);
            let mut clicked: Option<ToolKind> = None;
            let entries: &[(crate::ui::Icon, &str, &str, ToolKind)] = &[
                (Icon::Select, "Select", "Space", ToolKind::Select),
                (Icon::Line, "Line", "L", ToolKind::Line),
                (Icon::Rect, "Rectangle", "R", ToolKind::Rect),
                (Icon::Circle, "Circle", "C", ToolKind::Circle),
                (Icon::Arc, "Arc", "A", ToolKind::Arc),
                (Icon::Polygon, "Polygon", "", ToolKind::Polygon),
                (Icon::Eraser, "Eraser", "E", ToolKind::Eraser),
                (Icon::Paint, "Paint Bucket", "B", ToolKind::Paint),
                (Icon::Move, "Move", "M", ToolKind::Move),
                (Icon::Rotate, "Rotate", "Q", ToolKind::Rotate),
                (Icon::Scale, "Scale", "S", ToolKind::Scale),
                (Icon::PushPull, "Push/Pull", "P", ToolKind::PushPull),
                (Icon::Tape, "Tape Measure", "T", ToolKind::Tape),
            ];
            for (icon, name, sc, tool) in entries {
                if icon_button(ui, *icon, name, app.tool == *tool, sc) {
                    clicked = Some(*tool);
                }
            }
            ui.separator();
            let cams: &[(crate::ui::Icon, &str, &str, ToolKind)] = &[
                (Icon::Orbit, "Orbit", "O", ToolKind::Orbit),
                (Icon::Pan, "Pan", "H", ToolKind::Pan),
                (Icon::Zoom, "Zoom", "Z", ToolKind::Zoom),
            ];
            for (icon, name, sc, tool) in cams {
                if icon_button(ui, *icon, name, app.tool == *tool, sc) {
                    clicked = Some(*tool);
                }
            }
            if let Some(t) = clicked {
                app.set_tool(t);
            }
        });
}

// ---------------------------------------------------------------------------
// Right panels
// ---------------------------------------------------------------------------

pub fn right_panels(ctx: &egui::Context, app: &mut App) {
    let any = app.show_entity_info
        || app.show_materials
        || app.show_tags
        || app.show_outliner
        || app.show_components
        || app.show_scenes;
    if !any {
        return;
    }
    egui::SidePanel::right("panels")
        .resizable(true)
        .default_width(240.0)
        .width_range(180.0..=420.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if app.show_entity_info {
                    entity_info(ui, app);
                }
                if app.show_materials {
                    materials(ui, app);
                }
                if app.show_tags {
                    tags(ui, app);
                }
                if app.show_outliner {
                    outliner(ui, app);
                }
                if app.show_components {
                    components(ui, app);
                }
                if app.show_scenes {
                    scenes(ui, app);
                }
            });
        });
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
        .default_open(true)
        .show(ui, |ui| add(ui));
}

fn entity_info(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Entity Info", |ui| {
        let sel: Vec<EntRef> = app.selection.iter().copied().collect();
        if sel.is_empty() {
            ui.label(egui::RichText::new("Nothing selected").weak());
            return;
        }
        if sel.len() > 1 {
            ui.label(format!("{} entities selected", sel.len()));
        }
        let ctx = app.edit_ctx().clone();
        for e in &sel {
            match e {
                EntRef::Edge(i) => {
                    if let Some(ed) = ctx.edge(*i) {
                        ui.label(format!("Edge · {}", fmt_len(ctx.edge_len(ed))));
                    }
                }
                EntRef::Face(i) => {
                    if let Some(f) = ctx.face(*i) {
                        let area = ctx.face_area(f);
                        ui.label(format!("Face · area {area:.3} m²"));
                        ui.label(format!("Perimeter {}", fmt_len(ctx.face_perimeter(f))));
                        if let Some(m) = app.doc.materials.get(f.material) {
                            ui.label(format!("Material: {}", m.name));
                        }
                    }
                }
                EntRef::Instance(i) => {
                    if let Some(inst) = ctx.instances.get(*i).and_then(|o| o.as_ref()) {
                        ui.label(if inst.is_group() { "Group" } else { "Component" });
                        let mut name = inst.name().to_string();
                        let out = egui::TextEdit::singleline(&mut name).desired_width(f32::INFINITY).show(ui);
                        if out.response.changed() {
                            let cx = app.edit_ctx_mut();
                            if let Some(x) = cx.instances.get_mut(*i).and_then(|o| o.as_mut()) {
                                x.set_name(&name);
                            }
                            app.dirty = true;
                        }
                        let kind = match inst {
                            Instance::Group { data, .. } => format!("{} entities", data.entity_count()),
                            Instance::Component { def, .. } => {
                                match app.doc.def(def) {
                                    Some(d) => format!("{} entities", d.data.entity_count()),
                                    None => "definition missing".into(),
                                }
                            }
                        };
                        ui.label(kind);
                        if let Some((mn, _mx)) = app.instance_bbox_in_edit(*i) {
                            let _ = mn;
                            let vol = match inst {
                                Instance::Group { data, .. } => data.volume(),
                                Instance::Component { def, .. } => {
                                    app.doc.def(def).map(|d| d.data.volume()).unwrap_or(0.0)
                                }
                            };
                            if vol > 1e-6 {
                                ui.label(format!("Volume {vol:.3} m³"));
                            }
                        }
                    }
                }
                EntRef::Vertex(v) => {
                    if let Some(p) = ctx.vert(*v) {
                        ui.label(format!("Vertex ({:.3}, {:.3}, {:.3})", p.x, p.y, p.z));
                    }
                }
                EntRef::Guide(i) => {
                    if let Some(g) = ctx.guides.get(*i).and_then(|o| o.as_ref()) {
                        ui.label(match g {
                            crate::model::Guide::Line { .. } => "Guide line".to_string(),
                            crate::model::Guide::Point { .. } => "Guide point".to_string(),
                        });
                    }
                }
            }
            // tag selector (for the first entity)
            let cur_tag = match e {
                EntRef::Edge(i) => ctx.edge(*i).map(|x| x.tag),
                EntRef::Face(i) => ctx.face(*i).map(|x| x.tag),
                _ => None,
            };
            if let Some(tag) = cur_tag {
                let tag_names: Vec<String> = app.doc.tags.iter().map(|t| t.name.clone()).collect();
                let selected = tag_names.get(tag as usize).cloned().unwrap_or_default();
                egui::ComboBox::from_id_salt("entity_tag")
                    .selected_text(&selected)
                    .show_ui(ui, |ui| {
                        for (i, name) in tag_names.iter().enumerate() {
                            if ui.selectable_label(selected == *name, name).clicked() {
                                set_entity_tag(app, *e, i as u32);
                            }
                        }
                    });
            }
        }
    });
}

fn set_entity_tag(app: &mut App, e: EntRef, tag: u32) {
    app.dirty = true;
    let ctx = app.edit_ctx_mut();
    match e {
        EntRef::Edge(i) => {
            if let Some(x) = ctx.edges.get_mut(i).and_then(|o| o.as_mut()) {
                x.tag = tag;
            }
        }
        EntRef::Face(i) => {
            if let Some(x) = ctx.faces.get_mut(i).and_then(|o| o.as_mut()) {
                x.tag = tag;
            }
        }
        _ => {}
    }
}

fn materials(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Materials", |ui| {
        let cols = 6;
        let names: Vec<String> = app.doc.materials.iter().map(|m| m.name.clone()).collect();
        let n = names.len();
        let mut clicked = None;
        egui::Grid::new("materials_grid").num_columns(cols).spacing([4.0, 4.0]).show(ui, |ui| {
            for (i, name) in names.iter().enumerate() {
                let color = app.doc.materials[i].color;
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                let c = Color32::from_rgb(color[0], color[1], color[2]);
                ui.painter().rect_filled(rect, 2.0, c);
                if i == app.active_material {
                    ui.painter().rect_stroke(rect, 2.0, Stroke::new(2.0_f32, Color32::from_rgb(30, 90, 200)), egui::StrokeKind::Middle);
                } else {
                    ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0_f32, Color32::from_gray(160)), egui::StrokeKind::Middle);
                }
                if response.clicked() {
                    clicked = Some(i);
                }
                response.on_hover_text(name);
                if (i + 1) % cols == 0 {
                    ui.end_row();
                }
            }
            let _ = n;
        });
        if let Some(i) = clicked {
            app.active_material = i;
        }
        ui.separator();
        if ui.button("Apply to selection").clicked() {
            let mat = app.active_material;
            let sel: Vec<EntRef> = app.selection.iter().copied().collect();
            if !sel.is_empty() {
                app.push_undo();
                let ctx = app.edit_ctx_mut();
                for e in sel {
                    if let EntRef::Face(i) = e {
                        if let Some(f) = ctx.faces.get_mut(i).and_then(|o| o.as_mut()) {
                            f.material = mat;
                        }
                    }
                }
            }
        }
        // custom color
        let mut custom = [0.6f32, 0.6, 0.6];
        ui.horizontal(|ui| {
            ui.color_edit_button_rgb(&mut custom);
            if ui.button("Add").clicked() {
                let color = [
                    (custom[0] * 255.0) as u8,
                    (custom[1] * 255.0) as u8,
                    (custom[2] * 255.0) as u8,
                ];
                app.doc.materials.push(crate::model::Material {
                    name: format!("Custom {}", app.doc.materials.len()),
                    color,
                });
                app.active_material = app.doc.materials.len() - 1;
            }
        });
    });
}

fn tags(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Tags", |ui| {
        let mut renamed = false;
        for (_i, t) in app.doc.tags.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                if ui.checkbox(&mut t.visible, "").changed() {
                    app.dirty = true;
                }
                let out = egui::TextEdit::singleline(&mut t.name).desired_width(140.0).show(ui);
                if out.response.changed() {
                    renamed = true;
                }
            });
        }
        if renamed {
            app.dirty = true;
        }
        if ui.button("+ Add tag").clicked() {
            app.doc.tags.push(crate::model::Tag {
                name: format!("Tag {}", app.doc.tags.len()),
                visible: true,
            });
        }
    });
}

fn outliner(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Outliner", |ui| {
        let ctx = app.edit_ctx().clone();
        let mut open: Option<usize> = None;
        let mut select: Option<usize> = None;
        for (i, inst) in ctx.instances.iter().enumerate() {
            if let Some(inst) = inst {
                let selected = app.selection.contains(&EntRef::Instance(i));
                let icon = if inst.is_group() { "▣" } else { "◈" };
                let text = format!("{icon} {}", inst.name());
                let label = egui::RichText::new(text).color(if selected {
                    Color32::from_rgb(20, 80, 200)
                } else {
                    Color32::from_gray(40)
                });
                if ui
                    .selectable_label(selected, label)
                    .clicked()
                {
                    select = Some(i);
                }
                if ui.input(|i| i.pointer.any_click()) {
                    // double click handled below via response
                }
                let resp = ui.allocate_response(Vec2::new(0.0, 0.0), Sense::click());
                if resp.double_clicked() {
                    open = Some(i);
                }
            }
        }
        if ctx.instances.iter().all(|i| i.is_none()) {
            ui.label(egui::RichText::new("No groups or components").weak());
        }
        if let Some(i) = select {
            app.selection.clear();
            app.selection.insert(EntRef::Instance(i));
        }
        if let Some(i) = open {
            app.open_instance(i);
        }
    });
}

fn components(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Components", |ui| {
        if app.doc.defs.is_empty() {
            ui.label(egui::RichText::new("No component definitions").weak());
            ui.label(egui::RichText::new("Select geometry and press G").weak());
        }
        let mut place: Option<String> = None;
        let defs: Vec<String> = app.doc.defs.iter().map(|d| d.name.clone()).collect();
        for name in defs {
            let count = app
                .doc
                .root
                .instances
                .iter()
                .flatten()
                .filter(|i| matches!(i, Instance::Component { def, .. } if *def == name))
                .count();
            ui.horizontal(|ui| {
                ui.label(format!("◈ {name} ({count})"));
                if ui.small_button("Place").clicked() {
                    place = Some(name);
                }
            });
        }
        if let Some(name) = place {
            app.place_def = Some(name);
            app.set_tool(ToolKind::Place);
        }
        if ui.button("Purge unused").clicked() {
            let used: Vec<String> = collect_used_defs(&app.doc.root);
            app.doc.defs.retain(|d| used.contains(&d.name));
        }
    });
}

fn collect_used_defs(ctx: &crate::model::Context) -> Vec<String> {
    let mut out = Vec::new();
    for inst in ctx.instances.iter().flatten() {
        match inst {
            Instance::Group { data, .. } => out.extend(collect_used_defs(data)),
            Instance::Component { def, .. } => out.push(def.clone()),
        }
    }
    out
}

fn scenes(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Scenes", |ui| {
        if app.doc.scenes.is_empty() {
            ui.label(egui::RichText::new("No scenes yet").weak());
        }
        let mut apply: Option<usize> = None;
        let mut delete: Option<usize> = None;
        for (i, s) in app.doc.scenes.iter().enumerate() {
            ui.horizontal(|ui| {
                if ui.selectable_label(false, &s.name).clicked() {
                    apply = Some(i);
                }
                if ui.small_button("✕").clicked() {
                    delete = Some(i);
                }
            });
        }
        if let Some(i) = apply {
            let s = app.doc.scenes[i].clone();
            app.camera.from_state(&s.camera);
            for (t, vis) in app.doc.tags.iter_mut().zip(s.tag_visibility.iter()) {
                t.visible = *vis;
            }
            app.show_edges = s.show_edges;
            app.show_grid = s.show_grid;
            app.show_axes = s.show_axes;
        }
        if let Some(i) = delete {
            app.doc.scenes.remove(i);
        }
        if ui.button("+ Add scene from view").clicked() {
            let camera = app.camera.to_state();
            app.doc.scenes.push(crate::model::Scene {
                name: format!("Scene {}", app.doc.scenes.len() + 1),
                camera,
                tag_visibility: app.doc.tags.iter().map(|t| t.visible).collect(),
                show_edges: app.show_edges,
                show_grid: app.show_grid,
                show_axes: app.show_axes,
            });
        }
    });
}

// ---------------------------------------------------------------------------
// Bottom bar: status + measurement box
// ---------------------------------------------------------------------------

pub fn bottom_bar(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::bottom("statusbar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            let snap = app.snap_label.clone();
            let snap = if snap.is_empty() {
                String::new()
            } else {
                format!("  [{snap}]")
            };
            ui.label(egui::RichText::new(format!("{}{}", app.status, snap)).small());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // measurement box (VCB)
                let live = app.vcb_display();
                let (rect, _r) = ui.allocate_exact_size(Vec2::new(150.0, 18.0), Sense::hover());
                ui.painter()
                    .rect_filled(rect, 2.0, Color32::from_rgb(245, 245, 242));
                ui.painter()
                    .rect_stroke(rect, 2.0, Stroke::new(1.0_f32, Color32::from_gray(140)), egui::StrokeKind::Middle);
                let galley = ui.painter().layout_no_wrap(
                    live,
                    egui::TextStyle::Monospace.resolve(ui.style()),
                    Color32::from_rgb(20, 20, 20),
                );
                let anchor = Pos2::new(rect.right() - 6.0, rect.center().y);
                ui.painter()
                    .galley(Pos2::new(anchor.x - galley.rect.width(), rect.center().y - galley.rect.height() * 0.5), galley, Color32::BLACK);
                if app.tool != ToolKind::Select {
                    ui.label(egui::RichText::new(app.tool.name()).small().weak());
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------
// About
// ---------------------------------------------------------------------------

pub fn about_window(ctx: &egui::Context, app: &mut App) {
    let mut open = app.show_about;
    let mut close = false;
    egui::Window::new("About")
        .open(&mut open)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.heading("Libre Sketcher");
            ui.label("A free 3D sketching application inspired by push/pull modelers.");
            ui.label("Written in Rust with egui (eframe + glow). MIT licensed.");
            ui.separator();
            ui.label("Middle mouse = orbit, Shift+MMB = pan, wheel = zoom.");
            ui.label("Type dimensions in the box at the bottom right.");
            if ui.button("Close").clicked() {
                close = true;
            }
        });
    if close {
        open = false;
    }
    app.show_about = open;
}

// ---------------------------------------------------------------------------
// VCB live display
// ---------------------------------------------------------------------------

impl App {
    fn vcb_display(&self) -> String {
        if !self.vcb.is_empty() {
            return self.vcb.clone();
        }
        match self.tool {
            ToolKind::Line => self
                .states
                .line
                .start
                .zip(self.hover.as_ref().map(|h| h.pos))
                .map(|(s, e)| fmt_len(s.distance(e)))
                .unwrap_or_default(),
            ToolKind::Rect => {
                if let (Some(a), Some(h)) = (self.states.rect.anchor, self.hover.as_ref().map(|h| h.pos)) {
                    let (u, v) = crate::math::plane_basis(self.states.rect.plane_n);
                    let rel = h.sub(a);
                    return format!("{:.2}m, {:.2}m", rel.dot(u).abs(), rel.dot(v).abs());
                }
                String::new()
            }
            ToolKind::Circle | ToolKind::Polygon => {
                let st = if self.tool == ToolKind::Polygon { &self.states.polygon } else { &self.states.circle };
                if let (Some(c), Some(h)) = (st.center, self.hover.as_ref().map(|h| h.pos)) {
                    let (u, v) = crate::math::plane_basis(st.plane_n);
                    let rel = h.sub(c);
                    let r = (rel.dot(u).powi(2) + rel.dot(v).powi(2)).sqrt();
                    return format!("{r:.3}m · {}s", st.sides);
                }
                String::new()
            }
            ToolKind::PushPull => {
                if self.states.pushpull.face.is_some() {
                    return fmt_len(self.states.pushpull.dist);
                }
                String::new()
            }
            ToolKind::Move => {
                if let (Some(f), Some(h)) = (self.states.r#move.from, self.hover.as_ref().map(|h| h.pos)) {
                    return fmt_len(f.distance(h));
                }
                String::new()
            }
            _ => String::new(),
        }
    }
}

// silence unused imports for shapes we may not have used
#[allow(unused)]
fn _unused(s: Shape) {
    let _ = s;
}
