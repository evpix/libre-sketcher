//! UI chrome (SketchUp Make 2017 look): Russian top menu, horizontal
//! "Getting Started" toolbar with colored vector icons, right panel trays,
//! bottom status bar with the «Измерения» box, context menu, dialogs.

use crate::app::App;
use crate::math::Vec3;
use crate::camera::StandardView;
use crate::model::{EntRef, Instance};
use crate::tools::{fmt_len, ToolKind};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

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
    Offset,
    FollowMe,
    ZoomExtents,
}

/// SketchUp palette used by the toolbar icons.
const RED: Color32 = Color32::from_rgb(200, 30, 30);
const DARK: Color32 = Color32::from_rgb(50, 50, 55);
const GRAY: Color32 = Color32::from_rgb(120, 120, 128);
const YELLOW: Color32 = Color32::from_rgb(240, 190, 40);
const GREEN: Color32 = Color32::from_rgb(60, 150, 70);

fn l(p: &egui::Painter, a: Pos2, b: Pos2, col: Color32, w: f32) {
    p.line_segment([a, b], Stroke::new(w, col));
}

pub fn draw_icon(p: &egui::Painter, r: Rect, icon: Icon, col: Color32) {
    let _ = col;
    let mn = r.left_top();
    let (w, t) = (r.width(), r.height());
    let c = r.center();
    let v = |fx: f32, fy: f32| Pos2::new(mn.x + w * fx, mn.y + t * fy);
    match icon {
        Icon::Select => {
            // arrow cursor (dark with white outline look)
            let pts = [
                v(0.18, 0.06),
                v(0.18, 0.78),
                v(0.38, 0.60),
                v(0.52, 0.92),
                v(0.63, 0.86),
                v(0.49, 0.57),
                v(0.72, 0.54),
            ];
            let mut first = true;
            for w2 in [2.6_f32, 1.2] {
                p.line(pts.to_vec(), Stroke::new(w2, if first { Color32::WHITE } else { DARK }));
                first = false;
            }
        }
        Icon::Line => {
            // pencil
            l(p, v(0.20, 0.82), v(0.78, 0.20), RED, 2.2);
            l(p, v(0.20, 0.82), v(0.16, 0.90), DARK, 2.2);
            l(p, v(0.78, 0.20), v(0.86, 0.28), RED, 2.2);
            p.line(
                vec![v(0.14, 0.70), v(0.30, 0.86)],
                Stroke::new(1.0_f32, DARK),
            );
        }
        Icon::Rect => {
            p.rect_stroke(
                Rect::from_min_max(v(0.12, 0.28), v(0.88, 0.78)),
                0.0,
                Stroke::new(1.8_f32, DARK),
                egui::StrokeKind::Middle,
            );
        }
        Icon::Circle => {
            p.circle_stroke(c, w * 0.34, Stroke::new(1.9_f32, RED));
        }
        Icon::Arc => {
            let r0 = w * 0.34;
            let mut pts = Vec::new();
            for k in 0..=22 {
                let a = std::f32::consts::PI * (k as f32 / 22.0);
                pts.push(Pos2::new(c.x - r0 * a.cos(), c.y + r0 * a.sin() * 0.85 - t * 0.10));
            }
            p.line(pts, Stroke::new(1.9_f32, RED));
            p.circle_filled(Pos2::new(c.x - r0, c.y - t * 0.10), 2.4, RED);
            p.circle_filled(Pos2::new(c.x + r0, c.y - t * 0.10), 2.4, RED);
        }
        Icon::Polygon => {
            let r0 = w * 0.36;
            let mut pts = Vec::new();
            for k in 0..=6 {
                let a = std::f32::consts::TAU * (k as f32 / 6.0) - std::f32::consts::FRAC_PI_2;
                pts.push(Pos2::new(c.x + r0 * a.cos(), c.y + r0 * a.sin()));
            }
            p.line(pts, Stroke::new(1.9_f32, RED));
        }
        Icon::PushPull => {
            // box with a red extrusion arrow (like SketchUp)
            p.rect_stroke(
                Rect::from_min_max(v(0.10, 0.52), v(0.90, 0.94)),
                0.0,
                Stroke::new(1.8_f32, DARK),
                egui::StrokeKind::Middle,
            );
            l(p, c, v(0.5, 0.10), RED, 2.2);
            l(p, v(0.36, 0.24), v(0.5, 0.08), RED, 2.0);
            l(p, v(0.64, 0.24), v(0.5, 0.08), RED, 2.0);
        }
        Icon::Move => {
            // red four-way arrows
            l(p, v(0.5, 0.04), v(0.5, 0.96), RED, 1.8);
            l(p, v(0.04, 0.5), v(0.96, 0.5), RED, 1.8);
            l(p, v(0.40, 0.14), v(0.5, 0.04), RED, 1.8);
            l(p, v(0.60, 0.14), v(0.5, 0.04), RED, 1.8);
            l(p, v(0.40, 0.86), v(0.5, 0.96), RED, 1.8);
            l(p, v(0.60, 0.86), v(0.5, 0.96), RED, 1.8);
            l(p, v(0.14, 0.40), v(0.04, 0.5), RED, 1.8);
            l(p, v(0.14, 0.60), v(0.04, 0.5), RED, 1.8);
            l(p, v(0.86, 0.40), v(0.96, 0.5), RED, 1.8);
            l(p, v(0.86, 0.60), v(0.96, 0.5), RED, 1.8);
        }
        Icon::Rotate => {
            let r0 = w * 0.34;
            let mut pts = Vec::new();
            for k in 0..=26 {
                let a = std::f32::consts::TAU * (k as f32 / 26.0) - 0.55;
                pts.push(Pos2::new(c.x + r0 * a.cos(), c.y + r0 * a.sin()));
            }
            p.line(pts, Stroke::new(2.0_f32, RED));
            // arrow heads at both ends
            let a0 = std::f32::consts::TAU - 0.55;
            let tip = Pos2::new(c.x + r0 * a0.cos(), c.y + r0 * a0.sin());
            l(p, tip, Pos2::new(tip.x - 6.0, tip.y - 4.0), RED, 1.8);
            l(p, tip, Pos2::new(tip.x - 6.0, tip.y + 6.0), RED, 1.8);
            p.circle_filled(c, 2.0, DARK);
        }
        Icon::Scale => {
            p.rect_stroke(
                Rect::from_min_max(v(0.10, 0.42), v(0.56, 0.90)),
                0.0,
                Stroke::new(1.8_f32, DARK),
                egui::StrokeKind::Middle,
            );
            p.rect_stroke(
                Rect::from_min_max(v(0.44, 0.10), v(0.90, 0.58)),
                0.0,
                Stroke::new(1.8_f32, GRAY),
                egui::StrokeKind::Middle,
            );
            l(p, v(0.44, 0.10), v(0.90, 0.10), RED, 1.8);
            l(p, v(0.90, 0.10), v(0.90, 0.58), RED, 1.8);
            l(p, v(0.56, 0.42), v(0.90, 0.10), YELLOW, 1.4);
        }
        Icon::Paint => {
            // paint bucket with a red drop
            let pts = vec![
                v(0.30, 0.20),
                v(0.62, 0.14),
                v(0.80, 0.44),
                v(0.52, 0.72),
                v(0.26, 0.40),
            ];
            p.line(pts, Stroke::new(1.8_f32, DARK));
            p.line(
                vec![v(0.30, 0.20), v(0.26, 0.40), v(0.52, 0.72)],
                Stroke::new(1.8_f32, DARK),
            );
            p.circle_filled(v(0.60, 0.86), 3.2, RED);
            p.circle_filled(v(0.74, 0.94), 2.2, RED);
        }
        Icon::Eraser => {
            // pink parallelogram eraser
            let pts = vec![v(0.16, 0.62), v(0.42, 0.24), v(0.86, 0.44), v(0.60, 0.82)];
            p.add(egui::Shape::convex_polygon(
                pts,
                Color32::from_rgb(235, 130, 150),
                Stroke::new(1.6_f32, DARK),
            ));
            l(p, v(0.14, 0.86), v(0.88, 0.86), DARK, 1.8);
        }
        Icon::Tape => {
            // yellow measuring tape
            let pts = vec![
                v(0.12, 0.70),
                v(0.40, 0.18),
                v(0.62, 0.30),
                v(0.34, 0.82),
                v(0.12, 0.70),
            ];
            p.add(egui::Shape::convex_polygon(pts, YELLOW, Stroke::new(1.5_f32, DARK)));
            l(p, v(0.62, 0.30), v(0.92, 0.24), DARK, 1.6);
            l(p, v(0.92, 0.24), v(0.94, 0.44), DARK, 1.6);
        }
        Icon::Orbit => {
            p.circle_stroke(c, w * 0.22, Stroke::new(2.0_f32, RED));
            let r0 = w * 0.42;
            let mut pts = Vec::new();
            for k in 0..=28 {
                let a = std::f32::consts::TAU * (k as f32 / 28.0);
                pts.push(Pos2::new(c.x + r0 * a.cos() * 0.95, c.y + r0 * 0.34 * a.sin()));
            }
            p.line(pts, Stroke::new(1.6_f32, GREEN));
        }
        Icon::Pan => {
            // hand
            l(p, v(0.30, 0.90), v(0.24, 0.52), DARK, 2.4);
            l(p, v(0.24, 0.52), v(0.36, 0.30), DARK, 2.4);
            l(p, v(0.36, 0.30), v(0.52, 0.22), DARK, 2.4);
            l(p, v(0.52, 0.22), v(0.70, 0.34), DARK, 2.4);
            l(p, v(0.70, 0.34), v(0.78, 0.62), DARK, 2.4);
            l(p, v(0.78, 0.62), v(0.62, 0.90), DARK, 2.4);
            l(p, v(0.62, 0.90), v(0.30, 0.90), DARK, 2.4);
        }
        Icon::Zoom => {
            p.circle_stroke(
                Pos2::new(c.x - w * 0.08, c.y - t * 0.10),
                w * 0.26,
                Stroke::new(2.0_f32, DARK),
            );
            l(p, Pos2::new(c.x + w * 0.10, c.y + t * 0.08), v(0.86, 0.86), DARK, 2.6);
        }
        Icon::ZoomExtents => {
            p.circle_stroke(c, w * 0.24, Stroke::new(1.8_f32, DARK));
            // four red arrows pointing in
            l(p, v(0.5, 0.0), v(0.5, 0.16), RED, 1.8);
            l(p, v(0.44, 0.09), v(0.5, 0.16), RED, 1.5);
            l(p, v(0.56, 0.09), v(0.5, 0.16), RED, 1.5);
            l(p, v(0.5, 1.0), v(0.5, 0.84), RED, 1.8);
            l(p, v(0.44, 0.91), v(0.5, 0.84), RED, 1.5);
            l(p, v(0.56, 0.91), v(0.5, 0.84), RED, 1.5);
            l(p, v(0.0, 0.5), v(0.16, 0.5), RED, 1.8);
            l(p, v(0.09, 0.44), v(0.16, 0.5), RED, 1.5);
            l(p, v(0.09, 0.56), v(0.16, 0.5), RED, 1.5);
            l(p, v(1.0, 0.5), v(0.84, 0.5), RED, 1.8);
            l(p, v(0.91, 0.44), v(0.84, 0.5), RED, 1.5);
            l(p, v(0.91, 0.56), v(0.84, 0.5), RED, 1.5);
        }
        Icon::Place => {
            let r0 = w * 0.3;
            let top = Pos2::new(c.x, c.y - r0);
            let bl = Pos2::new(c.x - r0 * 0.9, c.y + r0 * 0.4);
            let br = Pos2::new(c.x + r0 * 0.9, c.y + r0 * 0.4);
            let ml = Pos2::new(c.x - r0 * 0.9, c.y - r0 * 0.2);
            let mr = Pos2::new(c.x + r0 * 0.9, c.y - r0 * 0.2);
            l(p, top, ml, DARK, 1.5);
            l(p, top, mr, DARK, 1.5);
            l(p, ml, bl, DARK, 1.5);
            l(p, mr, br, DARK, 1.5);
            l(p, bl, br, DARK, 1.5);
            l(p, ml, mr, DARK, 1.5);
            l(p, v(0.78, 0.12), v(0.95, 0.12), RED, 1.6);
            l(p, v(0.865, 0.03), v(0.865, 0.21), RED, 1.6);
        }
        Icon::Offset => {
            // two nested rounded rects, red arrow between
            p.rect_stroke(
                Rect::from_min_max(v(0.14, 0.30), v(0.86, 0.86)),
                0.0,
                Stroke::new(1.8_f32, DARK),
                egui::StrokeKind::Middle,
            );
            p.rect_stroke(
                Rect::from_min_max(v(0.30, 0.14), v(0.70, 0.50)),
                0.0,
                Stroke::new(1.6_f32, RED),
                egui::StrokeKind::Middle,
            );
            l(p, v(0.50, 0.50), v(0.50, 0.68), RED, 1.8);
            l(p, v(0.43, 0.61), v(0.50, 0.68), RED, 1.5);
            l(p, v(0.57, 0.61), v(0.50, 0.68), RED, 1.5);
        }
        Icon::FollowMe => {
            // curved tube along a path
            let mut path = Vec::new();
            for k in 0..=24 {
                let t = k as f32 / 24.0;
                let x = 0.12 + 0.76 * t;
                let y = 0.72 - 0.55 * (t * std::f32::consts::PI * 0.5).sin();
                path.push(v(x, y));
            }
            p.line(path.clone(), Stroke::new(5.0_f32, Color32::from_rgb(190, 195, 205)));
            p.line(path, Stroke::new(2.0_f32, RED));
            p.circle_filled(v(0.12, 0.72), 3.0, DARK);
            p.circle_filled(v(0.88, 0.17), 3.0, RED);
        }
    }
}

/// One toolbar button: icon + optional dropdown arrow (SketchUp style).
struct ToolBtn {
    icon: Icon,
    label: &'static str,
    shortcut: &'static str,
    tool: ToolKind,
}

fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    label: &str,
    selected: bool,
    shortcut: &str,
    dropdown: bool,
) -> bool {
    let size = Vec2::new(if dropdown { 40.0 } else { 30.0 }, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let visuals = ui.style().interact(&response);
    let bg = if selected {
        Color32::from_rgb(205, 225, 250)
    } else if response.hovered() {
        visuals.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect.expand(1.0), 3.0, bg);
    if selected {
        ui.painter().rect_stroke(
            rect,
            3.0,
            Stroke::new(1.5_f32, Color32::from_rgb(70, 120, 210)),
            egui::StrokeKind::Middle,
        );
    }
    let icon_rect = Rect::from_min_size(rect.left_top(), Vec2::new(28.0, 28.0));
    draw_icon(ui.painter(), icon_rect, icon, Color32::BLACK);
    if dropdown {
        // small triangle like SketchUp's tool palette flyouts
        let tri = egui::Shape::convex_polygon(
            vec![
                Pos2::new(rect.right() - 9.0, rect.center().y - 3.0),
                Pos2::new(rect.right() - 3.0, rect.center().y - 3.0),
                Pos2::new(rect.right() - 6.0, rect.center().y + 2.0),
            ],
            Color32::from_rgb(70, 70, 75),
            Stroke::NONE,
        );
        ui.painter().add(tri);
    }
    let clicked = response.clicked();
    let tip = if shortcut.is_empty() {
        label.to_string()
    } else {
        format!("{label} ({shortcut})")
    };
    response.on_hover_text(tip);
    clicked
}

// ---------------------------------------------------------------------------
// Top menu bar (Russian, SketchUp order)
// ---------------------------------------------------------------------------

pub fn top_menu(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::top("menubar").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.menu_button("Файл", |ui| {
                if ui.button("Создать").clicked() {
                    app.new_document();
                    ui.close_menu();
                }
                if ui.button("Открыть…").clicked() {
                    app.open_file_dialog();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Сохранить").clicked() {
                    app.save_file_dialog(false);
                    ui.close_menu();
                }
                if ui.button("Сохранить как…").clicked() {
                    app.save_file_dialog(true);
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Экспорт OBJ…").clicked() {
                    app.export_obj_dialog();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Выход").clicked() {
                    if app.dirty {
                        app.confirm_close = true;
                    } else {
                        app.exit_app(&ui.ctx().clone());
                    }
                    ui.close_menu();
                }
            });
            ui.menu_button("Изменить", |ui| {
                if ui.button("Отменить").clicked() {
                    app.undo();
                    ui.close_menu();
                }
                if ui.button("Повторить").clicked() {
                    app.redo();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Выделить всё").clicked() {
                    app.select_all();
                    ui.close_menu();
                }
                if ui.button("Удалить").clicked() {
                    app.delete_selection();
                    ui.close_menu();
                }
                ui.separator();
                if ui.button("Создать группу").clicked() {
                    app.make_group();
                    ui.close_menu();
                }
                if ui.button("Создать компонент").clicked() {
                    app.make_component();
                    ui.close_menu();
                }
                if ui.button("Разобрать").clicked() {
                    app.explode_selection();
                    ui.close_menu();
                }
            });
            ui.menu_button("Вид", |ui| {
                ui.checkbox(&mut app.show_axes, "Осевые линии");
                ui.checkbox(&mut app.show_grid, "Сетка");
                ui.checkbox(&mut app.show_edges, "Рёбра");
                ui.checkbox(&mut app.show_guides, "Направляющие");
                ui.checkbox(&mut app.shadows, "Тени на землю");
                ui.checkbox(&mut app.sky_ground, "Небо и земля");
                ui.separator();
                if ui.button("Показать всё").clicked() {
                    app.zoom_extents();
                    ui.close_menu();
                }
            });
            ui.menu_button("Камера", |ui| {
                if ui
                    .button(app.camera.ortho.then_some("Перспективная проекция").unwrap_or("Параллельная проекция"))
                    .clicked()
                {
                    app.toggle_projection();
                    ui.close_menu();
                }
                ui.separator();
                for (name, v) in [
                    ("Сверху", StandardView::Top),
                    ("Снизу", StandardView::Bottom),
                    ("Спереди", StandardView::Front),
                    ("Сзади", StandardView::Back),
                    ("Слева", StandardView::Left),
                    ("Справа", StandardView::Right),
                    ("Изометрия", StandardView::Iso),
                ] {
                    if ui.button(name).clicked() {
                        app.standard_view(v);
                        ui.close_menu();
                    }
                }
                ui.separator();
                if ui.button("Показать всё").clicked() {
                    app.zoom_extents();
                    ui.close_menu();
                }
            });
            ui.menu_button("Рисовать", |ui| {
                if ui.button("Линия").clicked() {
                    app.set_tool(ToolKind::Line);
                    ui.close_menu();
                }
                if ui.button("Прямоугольник").clicked() {
                    app.set_tool(ToolKind::Rect);
                    ui.close_menu();
                }
                if ui.button("Окружность").clicked() {
                    app.set_tool(ToolKind::Circle);
                    ui.close_menu();
                }
                if ui.button("Дуга").clicked() {
                    app.set_tool(ToolKind::Arc);
                    ui.close_menu();
                }
                if ui.button("Многоугольник").clicked() {
                    app.set_tool(ToolKind::Polygon);
                    ui.close_menu();
                }
            });
            ui.menu_button("Инструменты", |ui| {
                for (name, t) in [
                    ("Выбор", ToolKind::Select),
                    ("Тянуть/Толкать", ToolKind::PushPull),
                    ("Переместить", ToolKind::Move),
                    ("Повернуть", ToolKind::Rotate),
                    ("Масштаб", ToolKind::Scale),
                    ("Смещение", ToolKind::Offset),
                    ("Следование по пути", ToolKind::FollowMe),
                    ("Ведро с краской", ToolKind::Paint),
                    ("Ластик", ToolKind::Eraser),
                    ("Рулетка", ToolKind::Tape),
                    ("Орбита", ToolKind::Orbit),
                    ("Панорама", ToolKind::Pan),
                    ("Масштаб (лупа)", ToolKind::Zoom),
                ] {
                    if ui.button(name).clicked() {
                        app.set_tool(t);
                        ui.close_menu();
                    }
                }
            });
            ui.menu_button("Окно", |ui| {
                ui.checkbox(&mut app.show_entity_info, "Информация об объекте");
                ui.checkbox(&mut app.show_materials, "Материалы");
                ui.checkbox(&mut app.show_tags, "Слои");
                ui.checkbox(&mut app.show_outliner, "Структура");
                ui.checkbox(&mut app.show_components, "Компоненты");
                ui.checkbox(&mut app.show_scenes, "Сцены");
            });
            ui.menu_button("Справка", |ui| {
                if ui.button("О программе Libre Sketcher").clicked() {
                    app.show_about = true;
                    ui.close_menu();
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Horizontal "Getting Started" toolbar (SketchUp style)
// ---------------------------------------------------------------------------

pub fn toolbar(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::top("toolbar")
        .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(4, 2)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let mut clicked: Option<ToolKind> = None;
                let groups: &[&[ToolBtn]] = &[
                    &[
                        ToolBtn { icon: Icon::Select, label: "Выбор", shortcut: "Пробел", tool: ToolKind::Select },
                        ToolBtn { icon: Icon::Eraser, label: "Ластик", shortcut: "E", tool: ToolKind::Eraser },
                    ],
                    &[
                        ToolBtn { icon: Icon::Line, label: "Линия", shortcut: "L", tool: ToolKind::Line },
                        ToolBtn { icon: Icon::Arc, label: "Дуга", shortcut: "A", tool: ToolKind::Arc },
                        ToolBtn { icon: Icon::Rect, label: "Прямоугольник", shortcut: "R", tool: ToolKind::Rect },
                        ToolBtn { icon: Icon::Circle, label: "Окружность", shortcut: "C", tool: ToolKind::Circle },
                        ToolBtn { icon: Icon::Polygon, label: "Многоугольник", shortcut: "", tool: ToolKind::Polygon },
                    ],
                    &[
                        ToolBtn { icon: Icon::PushPull, label: "Тянуть/Толкать", shortcut: "P", tool: ToolKind::PushPull },
                        ToolBtn { icon: Icon::Offset, label: "Смещение", shortcut: "F", tool: ToolKind::Offset },
                        ToolBtn { icon: Icon::FollowMe, label: "Следование по пути", shortcut: "U", tool: ToolKind::FollowMe },
                    ],
                    &[
                        ToolBtn { icon: Icon::Move, label: "Переместить", shortcut: "M", tool: ToolKind::Move },
                        ToolBtn { icon: Icon::Rotate, label: "Повернуть", shortcut: "Q", tool: ToolKind::Rotate },
                        ToolBtn { icon: Icon::Scale, label: "Масштаб", shortcut: "S", tool: ToolKind::Scale },
                    ],
                    &[
                        ToolBtn { icon: Icon::Tape, label: "Рулетка", shortcut: "T", tool: ToolKind::Tape },
                        ToolBtn { icon: Icon::Paint, label: "Ведро с краской", shortcut: "B", tool: ToolKind::Paint },
                    ],
                    &[
                        ToolBtn { icon: Icon::Orbit, label: "Орбита", shortcut: "O", tool: ToolKind::Orbit },
                        ToolBtn { icon: Icon::Pan, label: "Панорама", shortcut: "H", tool: ToolKind::Pan },
                        ToolBtn { icon: Icon::Zoom, label: "Масштаб (лупа)", shortcut: "Z", tool: ToolKind::Zoom },
                    ],
                ];
                for (gi, group) in groups.iter().enumerate() {
                    if gi > 0 {
                        ui.separator();
                    }
                    for b in group.iter() {
                        if icon_button(ui, b.icon, b.label, app.tool == b.tool, b.shortcut, false) {
                            clicked = Some(b.tool);
                        }
                    }
                }
                ui.separator();
                // Zoom Extents button
                let (rect, response) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), Sense::click());
                let visuals = ui.style().interact(&response);
                let bg = if response.hovered() {
                    visuals.weak_bg_fill
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter().rect_filled(rect.expand(1.0), 3.0, bg);
                draw_icon(ui.painter(), rect, Icon::ZoomExtents, Color32::BLACK);
                let ze_clicked = response.clicked();
                response.on_hover_text("Показать всё (Ctrl+Shift+E)");
                if ze_clicked {
                    app.zoom_extents();
                }
                if let Some(t) = clicked {
                    app.set_tool(t);
                }
            });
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
    section(ui, "Информация об объекте", |ui| {
        let sel: Vec<EntRef> = app.selection.iter().copied().collect();
        if sel.is_empty() {
            ui.label(egui::RichText::new("Ничего не выбрано").weak());
            return;
        }
        if sel.len() > 1 {
            ui.label(format!("Выбрано объектов: {}", sel.len()));
        }
        let ctx = app.edit_ctx().clone();
        for e in &sel {
            match e {
                EntRef::Edge(i) => {
                    if let Some(ed) = ctx.edge(*i) {
                        ui.label(format!("Ребро · {}", fmt_len(ctx.edge_len(ed))));
                    }
                }
                EntRef::Face(i) => {
                    if let Some(f) = ctx.face(*i) {
                        let area = ctx.face_area(f);
                        ui.label(format!("Грань · площадь {area:.3} м²"));
                        ui.label(format!("Периметр {}", fmt_len(ctx.face_perimeter(f))));
                        if let Some(m) = app.doc.materials.get(f.material) {
                            ui.label(format!("Материал: {}", m.name));
                        }
                    }
                }
                EntRef::Instance(i) => {
                    if let Some(inst) = ctx.instances.get(*i).and_then(|o| o.as_ref()) {
                        ui.label(if inst.is_group() { "Группа" } else { "Компонент" });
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
                            Instance::Group { data, .. } => format!("Объектов: {}", data.entity_count()),
                            Instance::Component { def, .. } => match app.doc.def(def) {
                                Some(d) => format!("Объектов: {}", d.data.entity_count()),
                                None => "определение отсутствует".into(),
                            },
                        };
                        ui.label(kind);
                        let vol = match inst {
                            Instance::Group { data, .. } => data.volume(),
                            Instance::Component { def, .. } => {
                                app.doc.def(def).map(|d| d.data.volume()).unwrap_or(0.0)
                            }
                        };
                        if vol > 1e-6 {
                            ui.label(format!("Объём {vol:.3} м³"));
                        }
                    }
                }
                EntRef::Vertex(v) => {
                    if let Some(p) = ctx.vert(*v) {
                        ui.label(format!("Вершина ({:.3}, {:.3}, {:.3})", p.x, p.y, p.z));
                    }
                }
                EntRef::Guide(i) => {
                    if let Some(g) = ctx.guides.get(*i).and_then(|o| o.as_ref()) {
                        ui.label(match g {
                            crate::model::Guide::Line { .. } => "Направляющая линия".to_string(),
                            crate::model::Guide::Point { .. } => "Направляющая точка".to_string(),
                        });
                    }
                }
            }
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
    section(ui, "Материалы", |ui| {
        let cols = 6;
        let names: Vec<String> = app.doc.materials.iter().map(|m| m.name.clone()).collect();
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
        });
        if let Some(i) = clicked {
            app.active_material = i;
        }
        ui.separator();
        if ui.button("Применить к выбранному").clicked() {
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
        let mut custom = [0.6f32, 0.6, 0.6];
        ui.horizontal(|ui| {
            ui.color_edit_button_rgb(&mut custom);
            if ui.button("Добавить").clicked() {
                let color = [
                    (custom[0] * 255.0) as u8,
                    (custom[1] * 255.0) as u8,
                    (custom[2] * 255.0) as u8,
                ];
                app.doc.materials.push(crate::model::Material {
                    name: format!("Свой {}", app.doc.materials.len()),
                    color,
                });
                app.active_material = app.doc.materials.len() - 1;
            }
        });
    });
}

fn tags(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Слои", |ui| {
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
        if ui.button("+ Добавить слой").clicked() {
            app.doc.tags.push(crate::model::Tag {
                name: format!("Слой {}", app.doc.tags.len()),
                visible: true,
            });
        }
    });
}

fn outliner(ui: &mut egui::Ui, app: &mut App) {
    section(ui, "Структура", |ui| {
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
                let resp = ui.selectable_label(selected, label);
                if resp.clicked() {
                    select = Some(i);
                }
                if resp.double_clicked() {
                    open = Some(i);
                }
            }
        }
        if ctx.instances.iter().all(|i| i.is_none()) {
            ui.label(egui::RichText::new("Нет групп и компонентов").weak());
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
    section(ui, "Компоненты", |ui| {
        if app.doc.defs.is_empty() {
            ui.label(egui::RichText::new("Нет определений компонентов").weak());
            ui.label(egui::RichText::new("Выберите геометрию и нажмите G").weak());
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
                if ui.small_button("Разместить").clicked() {
                    place = Some(name);
                }
            });
        }
        if let Some(name) = place {
            app.place_def = Some(name);
            app.set_tool(ToolKind::Place);
        }
        if ui.button("Очистить неиспользуемые").clicked() {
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
    section(ui, "Сцены", |ui| {
        if app.doc.scenes.is_empty() {
            ui.label(egui::RichText::new("Пока нет сцен").weak());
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
        if ui.button("+ Добавить сцену из вида").clicked() {
            let camera = app.camera.to_state();
            app.doc.scenes.push(crate::model::Scene {
                name: format!("Сцена {}", app.doc.scenes.len() + 1),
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
// Bottom bar: status hint + measurement box («Измерения»)
// ---------------------------------------------------------------------------

/// The label SketchUp shows left of the VCB field, per tool.
fn vcb_label(app: &App) -> &'static str {
    match app.tool {
        ToolKind::Line | ToolKind::Move | ToolKind::PushPull | ToolKind::Tape | ToolKind::Offset => "Расстояние",
        ToolKind::Rect => "Размеры",
        ToolKind::Circle | ToolKind::Polygon => "Радиус",
        ToolKind::Arc => "Радиус",
        ToolKind::Rotate => "Угол",
        ToolKind::Scale => "Масштаб",
        _ => "Измерения",
    }
}

pub fn bottom_bar(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::bottom("statusbar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            // left: snap indicator (replaces SketchUp's status icons)
            let snap = app.snap_label.clone();
            if !snap.is_empty() {
                ui.label(egui::RichText::new(snap).small().color(Color32::from_rgb(90, 90, 160)));
                ui.separator();
            }
            ui.label(egui::RichText::new(app.status.clone()).small());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // measurement box (VCB)
                let live = app.vcb_display();
                let (rect, _r) = ui.allocate_exact_size(Vec2::new(150.0, 18.0), Sense::hover());
                ui.painter().rect_filled(rect, 2.0, Color32::from_rgb(255, 255, 255));
                ui.painter().rect_stroke(rect, 2.0, Stroke::new(1.0_f32, Color32::from_rgb(120, 120, 120)), egui::StrokeKind::Middle);
                let galley = ui.painter().layout_no_wrap(
                    live,
                    egui::TextStyle::Monospace.resolve(ui.style()),
                    Color32::from_rgb(20, 20, 20),
                );
                let anchor = Pos2::new(rect.right() - 6.0, rect.center().y);
                ui.painter().galley(
                    Pos2::new(anchor.x - galley.rect.width(), rect.center().y - galley.rect.height() * 0.5),
                    galley,
                    Color32::BLACK,
                );
                // label to the left of the field (SketchUp style)
                ui.label(egui::RichText::new(vcb_label(app)).small());
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Context menu (right click), SketchUp style
// ---------------------------------------------------------------------------

pub fn context_menu(app: &mut App, response: &egui::Response) {
    response.context_menu(|ui| {
        // hover target based entries
        if let Some(h) = app.hover.clone() {
            match h.target {
                Some(EntRef::Face(fid)) => {
                    if ui.button("Обратная сторона").clicked() {
                        app.push_undo();
                        let ctx = app.edit_ctx_mut();
                        if let Some(f) = ctx.faces.get_mut(fid).and_then(|x| x.as_mut()) {
                            if let Some(l) = f.loops.first_mut() {
                                l.reverse();
                            }
                        }
                        ui.close_menu();
                    }
                    if ui.button("Тянуть/Толкать").clicked() {
                        app.set_tool(ToolKind::PushPull);
                        ui.close_menu();
                    }
                    if ui.button("Смещение").clicked() {
                        app.set_tool(ToolKind::Offset);
                        ui.close_menu();
                    }
                }
                Some(EntRef::Edge(_)) => {
                    if ui.button("Разделить ребро").clicked() {
                        // split at the hovered point
                        if let Some(ei) = app.hover_edge {
                            let p = h.pos;
                            let (a, b) = {
                                let ctx = app.edit_ctx();
                                match ctx.edge(ei) {
                                    Some(e) => (
                                        ctx.vert(e.a).unwrap_or_default(),
                                        ctx.vert(e.b).unwrap_or_default(),
                                    ),
                                    None => (Vec3::ZERO, Vec3::ZERO),
                                }
                            };
                            let ab = b.sub(a);
                            let len2 = ab.length2();
                            let t = if len2 < 1e-12 { 0.5 } else { p.sub(a).dot(ab) / len2 };
                            app.push_undo();
                            app.edit_ctx_mut().split_edge_at(ei, t.clamp(0.02, 0.98));
                        }
                        ui.close_menu();
                    }
                }
                Some(EntRef::Instance(_)) => {
                    if ui.button("Разобрать").clicked() {
                        app.explode_selection();
                        ui.close_menu();
                    }
                }
                _ => {}
            }
        }
        ui.separator();
        if ui.button("Удалить").clicked() {
            app.delete_selection();
            ui.close_menu();
        }
        if ui.button("Создать группу").clicked() {
            app.make_group();
            ui.close_menu();
        }
        if ui.button("Создать компонент").clicked() {
            app.make_component();
            ui.close_menu();
        }
        if ui.button("Отменить").clicked() {
            app.undo();
            ui.close_menu();
        }
        if ui.button("Повторить").clicked() {
            app.redo();
            ui.close_menu();
        }
        if ui.button("Показать всё").clicked() {
            app.zoom_extents();
            ui.close_menu();
        }
    });
}

// ---------------------------------------------------------------------------
// Close-confirmation dialog
// ---------------------------------------------------------------------------

pub fn confirm_close_dialog(ctx: &egui::Context, app: &mut App) {
    let mut keep = true;
    egui::Window::new("Сохранить изменения?")
        .open(&mut keep)
        .resizable(false)
        .collapsible(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.label("Документ был изменён. Сохранить изменения перед выходом?");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Сохранить и выйти").clicked() {
                    let ctx2 = ui.ctx().clone();
                    app.confirm_close_save(&ctx2);
                }
                if ui.button("Выйти без сохранения").clicked() {
                    let ctx2 = ui.ctx().clone();
                    app.confirm_close_discard(&ctx2);
                }
                if ui.button("Отмена").clicked() {
                    app.confirm_close = false;
                }
            });
        });
    if !keep {
        app.confirm_close = false;
    }
}

// ---------------------------------------------------------------------------
// About
// ---------------------------------------------------------------------------

pub fn about_window(ctx: &egui::Context, app: &mut App) {
    let mut open = app.show_about;
    let mut close = false;
    egui::Window::new("О программе")
        .open(&mut open)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.heading("Libre Sketcher");
            ui.label("Свободное 3D-приложение для эскизного моделирования в духе классических push/pull-редакторов.");
            ui.label("Написано на Rust с egui (eframe + glow). Лицензия MIT.");
            ui.separator();
            ui.label("Средняя кнопка мыши — орбита, Shift+СКМ — панорама, колесо — масштаб.");
            ui.label("Точные размеры вводятся в поле «Измерения» справа внизу.");
            if ui.button("Закрыть").clicked() {
                close = true;
            }
        });
    if close {
        open = false;
    }
    app.show_about = open;
}

// ---------------------------------------------------------------------------
// VCB live display (SketchUp RU format)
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
                    return format!("{}, {}", fmt_len(rel.dot(u).abs()), fmt_len(rel.dot(v).abs()));
                }
                String::new()
            }
            ToolKind::Circle | ToolKind::Polygon => {
                let st = if self.tool == ToolKind::Polygon { &self.states.polygon } else { &self.states.circle };
                if let (Some(c), Some(h)) = (st.center, self.hover.as_ref().map(|h| h.pos)) {
                    let (u, v) = crate::math::plane_basis(st.plane_n);
                    let rel = h.sub(c);
                    let r = (rel.dot(u).powi(2) + rel.dot(v).powi(2)).sqrt();
                    return format!("{} · {}с", fmt_len(r), st.sides);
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
            ToolKind::Offset => {
                if let (Some(_), Some(_)) = (self.states.offset.face, self.hover.as_ref().map(|h| h.pos)) {
                    return fmt_len(self.states.offset.dist);
                }
                String::new()
            }
            _ => String::new(),
        }
    }
}
