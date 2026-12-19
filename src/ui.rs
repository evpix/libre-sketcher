//! UI chrome (SketchUp Make 2017 look): Russian top menu, horizontal
//! "Getting Started" toolbar with colored vector icons, right panel trays,
//! bottom status bar with the «Измерения» box, context menu, dialogs.

use crate::app::App;
use crate::math::Vec3;
use crate::camera::StandardView;
use crate::model::{EntRef, Instance};
use crate::tools::{fmt_len, ToolKind};
use eframe::egui::{self, Color32, Pos2, Sense, Stroke, Vec2};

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

/// One textured toolbar button (icon from icons/), SketchUp style.
fn tool_button(
    ui: &mut egui::Ui,
    icons: &crate::icons::IconSet,
    kind: crate::icons::IconKind,
    label: &str,
    selected: bool,
    shortcut: &str,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), Sense::click());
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
    if let Some(tex) = icons.get(kind) {
        let size = Vec2::new(22.0, 22.0);
        let pos = rect.left_top() + (rect.size() - size) * 0.5;
        ui.painter().image(tex.id(), egui::Rect::from_min_size(pos, size), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }
    let tip = if shortcut.is_empty() {
        label.to_string()
    } else {
        format!("{label} ({shortcut})")
    };
    let clicked = response.clicked();
    response.on_hover_text(tip);
    clicked
}

/// Small dropdown triangle ▼ next to flyout buttons (SketchUp style).
/// Opens a popup menu on click.
fn flyout_arrow(
    ui: &mut egui::Ui,
    id: &str,
    menu: impl FnOnce(&mut egui::Ui),
) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(11.0, 28.0), Sense::click());
    let tri = egui::Shape::convex_polygon(
        vec![
            Pos2::new(rect.center().x - 3.5, rect.center().y - 2.0),
            Pos2::new(rect.center().x + 3.5, rect.center().y - 2.0),
            Pos2::new(rect.center().x, rect.center().y + 2.5),
        ],
        if response.hovered() { Color32::BLACK } else { Color32::from_rgb(70, 70, 75) },
        Stroke::NONE,
    );
    ui.painter().add(tri);
    let popup_id = ui.make_persistent_id(id);
    if response.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup_id));
    }
    egui::popup::popup_below_widget(
        ui,
        popup_id,
        &response,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| menu(ui),
    );
}

/// Non-action button (undo/redo/scenes...) with an icon.
fn action_button(ui: &mut egui::Ui, icons: &crate::icons::IconSet, kind: crate::icons::IconKind, tip: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), Sense::click());
    let visuals = ui.style().interact(&response);
    let bg = if response.hovered() {
        visuals.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect.expand(1.0), 3.0, bg);
    if let Some(tex) = icons.get(kind) {
        let size = Vec2::new(22.0, 22.0);
        let pos = rect.left_top() + (rect.size() - size) * 0.5;
        ui.painter().image(tex.id(), egui::Rect::from_min_size(pos, size), egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
    }
    let clicked = response.clicked();
    response.on_hover_text(tip);
    clicked
}

pub fn toolbar(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::top("toolbar")
        .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(4, 2)))
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let mut clicked: Option<ToolKind> = None;
                let icons = app.icons.clone();

                // ---- main tool buttons, order 1:1 with the SketchUp
                //      "Getting Started" toolbar from the screenshots ----
                if tool_button(ui, &icons, crate::icons::IconKind::Select, "Выбор", app.tool == ToolKind::Select, "Пробел") {
                    clicked = Some(ToolKind::Select);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Eraser, "Ластик", app.tool == ToolKind::Eraser, "E") {
                    clicked = Some(ToolKind::Eraser);
                }

                // Line ▼ (Line / Freehand)
                if tool_button(ui, &icons, crate::icons::IconKind::Line, "Линия", app.tool == ToolKind::Line, "L") {
                    clicked = Some(ToolKind::Line);
                }
                flyout_arrow(ui, "line_flyout", |ui| {
                    if ui.button("Линия (L)").clicked() { ui.close_menu(); }
                    if ui.button("Произвольная линия").clicked() { ui.close_menu(); }
                });

                // Arc ▼ (Arc / Pie)
                if tool_button(ui, &icons, crate::icons::IconKind::Arc, "Дуга", app.tool == ToolKind::Arc, "A") {
                    clicked = Some(ToolKind::Arc);
                }
                flyout_arrow(ui, "arc_flyout", |ui| {
                    if ui.button("Дуга (A)").clicked() { ui.close_menu(); }
                    if ui.button("Сектор").clicked() { ui.close_menu(); }
                });

                // Rectangle ▼ (Rect / Circle / Polygon)
                if tool_button(ui, &icons, crate::icons::IconKind::Rect, "Прямоугольник", app.tool == ToolKind::Rect, "R") {
                    clicked = Some(ToolKind::Rect);
                }
                flyout_arrow(ui, "rect_flyout", |ui| {
                    if ui.button("Прямоугольник (R)").clicked() { ui.close_menu(); }
                    if ui.button("Окружность (C)").clicked() { ui.close_menu(); }
                    if ui.button("Многоугольник").clicked() { ui.close_menu(); }
                });

                ui.separator();

                if tool_button(ui, &icons, crate::icons::IconKind::PushPull, "Тянуть/Толкать", app.tool == ToolKind::PushPull, "P") {
                    clicked = Some(ToolKind::PushPull);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Offset, "Смещение", app.tool == ToolKind::Offset, "F") {
                    clicked = Some(ToolKind::Offset);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::FollowMe, "Следование по пути", app.tool == ToolKind::FollowMe, "U") {
                    clicked = Some(ToolKind::FollowMe);
                }

                ui.separator();

                if tool_button(ui, &icons, crate::icons::IconKind::Move, "Переместить", app.tool == ToolKind::Move, "M") {
                    clicked = Some(ToolKind::Move);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Rotate, "Повернуть", app.tool == ToolKind::Rotate, "Q") {
                    clicked = Some(ToolKind::Rotate);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Scale, "Масштаб", app.tool == ToolKind::Scale, "S") {
                    clicked = Some(ToolKind::Scale);
                }

                ui.separator();

                if tool_button(ui, &icons, crate::icons::IconKind::Tape, "Рулетка", app.tool == ToolKind::Tape, "T") {
                    clicked = Some(ToolKind::Tape);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Dimensions, "Размеры", app.tool == ToolKind::Dimensions, "D") {
                    clicked = Some(ToolKind::Dimensions);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Text, "Текст", false, "") {
                    // text tool: not implemented yet — noted in TODO.md
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Paint, "Ведро с краской", app.tool == ToolKind::Paint, "B") {
                    clicked = Some(ToolKind::Paint);
                }

                ui.separator();

                if tool_button(ui, &icons, crate::icons::IconKind::Orbit, "Орбита", app.tool == ToolKind::Orbit, "O") {
                    clicked = Some(ToolKind::Orbit);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Pan, "Панорама", app.tool == ToolKind::Pan, "H") {
                    clicked = Some(ToolKind::Pan);
                }
                if tool_button(ui, &icons, crate::icons::IconKind::Zoom, "Масштаб (лупа)", app.tool == ToolKind::Zoom, "Z") {
                    clicked = Some(ToolKind::Zoom);
                }
                if action_button(ui, &icons, crate::icons::IconKind::ZoomExtents, "Показать всё (Ctrl+Shift+E)") {
                    app.zoom_extents();
                }

                ui.separator();

                // Undo / Redo
                let undo_enabled = !app.undo_stack.is_empty();
                let redo_enabled = !app.redo_stack.is_empty();
                if action_button(ui, &icons, crate::icons::IconKind::Undo, "Отменить (Ctrl+Z)") && undo_enabled {
                    app.undo();
                }
                if action_button(ui, &icons, crate::icons::IconKind::Redo, "Повторить (Ctrl+Y)") && redo_enabled {
                    app.redo();
                }

                ui.separator();

                // Scenes group
                if action_button(ui, &icons, crate::icons::IconKind::AddScene, "Добавить сцену") {
                    let camera = app.camera.to_state();
                    app.doc.scenes.push(crate::model::Scene {
                        name: format!("Сцена {}", app.doc.scenes.len() + 1),
                        camera,
                        tag_visibility: app.doc.tags.iter().map(|t| t.visible).collect(),
                        show_edges: app.show_edges,
                        show_grid: app.show_grid,
                        show_axes: app.show_axes,
                    });
                    app.dirty = true;
                }
                if action_button(ui, &icons, crate::icons::IconKind::SceneTabs, "Сцены") {
                    app.show_scenes = !app.show_scenes;
                }
                if action_button(ui, &icons, crate::icons::IconKind::SceneManager, "Диспетчер сцен") {
                    app.show_scenes = !app.show_scenes;
                }

                // Materials
                if action_button(ui, &icons, crate::icons::IconKind::Materials, "Материалы") {
                    app.show_materials = !app.show_materials;
                }
                // Components
                if action_button(ui, &icons, crate::icons::IconKind::Components, "Компоненты") {
                    app.show_components = !app.show_components;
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
