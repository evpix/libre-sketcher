//! The eframe application: layout, input routing, camera controls,
//! undo/redo, edit contexts (open groups), scene building and the
//! glow paint callback.

use crate::camera::{Camera, StandardView};
use crate::math::{Mat4, Vec3};
use crate::model::{Context, Document, EntRef, Instance};
use crate::pick::{infer, Inference};
use crate::render::{collect_context, push_grid, DrawOpts, Renderer, SceneBuffers};
use crate::tools::{ToolKind, ToolStates};
use eframe::egui;
use std::collections::{HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct App {
    pub doc: Document,
    pub camera: Camera,
    pub undo_stack: VecDeque<Document>,
    pub redo_stack: Vec<Document>,
    pub edit_path: Vec<usize>,
    pub selection: HashSet<EntRef>,
    pub tool: ToolKind,
    pub states: ToolStates,
    pub vcb: String,
    pub hover: Option<Inference>,
    pub hover_edge: Option<usize>,
    pub pending_arrows: Vec<egui::Key>,
    pub pending_vcb_angle: Option<f32>,
    pub circle_sides: u32,
    pub polygon_sides: u32,
    pub last_pp: f32,
    pub active_material: usize,
    pub place_def: Option<String>,
    pub eraser_sweeping: bool,
    pub pointer: Option<egui::Pos2>,
    pub viewport_rect: egui::Rect,
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_edges: bool,
    pub show_guides: bool,
    pub shadows: bool,
    pub sky_ground: bool,
    pub file_path: Option<PathBuf>,
    pub dirty: bool,
    pub status: String,
    pub snap_label: String,
    pub style: egui::Style,
    pub renderer: Arc<Mutex<Option<Renderer>>>,
    pub render_error: Arc<Mutex<Option<String>>>,
    /// toolbar icon textures loaded from icons/
    pub icons: crate::icons::IconSet,
    pub last_frame: crate::app::scene::SceneCache,
    // UI panel visibility
    pub show_entity_info: bool,
    pub show_outliner: bool,
    pub show_materials: bool,
    pub show_tags: bool,
    pub show_components: bool,
    pub show_scenes: bool,
    pub show_about: bool,
    /// "Save changes?" dialog when closing with unsaved edits
    pub confirm_close: bool,
    /// Set when the user confirmed the exit — the close handler must not
    /// intercept the resulting close_requested event again.
    pub exit_app_flagged: std::sync::atomic::AtomicBool,
    pub redraw_flag: u64,
}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> App {
        let mut doc = Document::new();
        // A small welcome shape: one 2x2 m face so the scene is never empty.
        demo_geometry(&mut doc);
        App {
            icons: crate::icons::IconSet::load(&_cc.egui_ctx),
            doc,
            camera: Camera::default(),
            undo_stack: VecDeque::new(),
            redo_stack: Vec::new(),
            edit_path: Vec::new(),
            selection: HashSet::new(),
            tool: ToolKind::Select,
            states: ToolStates {
                circle: crate::tools::CircleState {
                    sides: 24,
                    ..Default::default()
                },
                polygon: crate::tools::CircleState {
                    sides: 6,
                    ..Default::default()
                },
                arc: crate::tools::ArcState {
                    sides: 12,
                    ..Default::default()
                },
                ..Default::default()
            },
            vcb: String::new(),
            hover: None,
            hover_edge: None,
            pending_arrows: Vec::new(),
            pending_vcb_angle: None,
            circle_sides: 24,
            polygon_sides: 6,
            last_pp: 0.0,
            active_material: 0,
            place_def: None,
            eraser_sweeping: false,
            pointer: None,
            viewport_rect: egui::Rect::ZERO,
            show_grid: false,
            show_axes: true,
            show_edges: true,
            show_guides: true,
            shadows: true,
            sky_ground: true,
            file_path: None,
            dirty: false,
            status: "Welcome to Libre Sketcher".into(),
            snap_label: String::new(),
            style: egui::Style::default(),
            renderer: Arc::new(Mutex::new(None)),
            render_error: Arc::new(Mutex::new(None)),
            last_frame: Default::default(),
            show_entity_info: true,
            show_outliner: false,
            show_materials: true,
            show_tags: false,
            show_components: false,
            show_scenes: false,
            show_about: false,
            confirm_close: false,
            exit_app_flagged: std::sync::atomic::AtomicBool::new(false),
            redraw_flag: 0,
        }
    }

    // ------------------------------------------------------------------
    // Edit context navigation
    // ------------------------------------------------------------------

    pub fn edit_ctx(&self) -> &Context {
        let mut ctx = &self.doc.root;
        for &i in &self.edit_path {
            let inst = ctx.instances.get(i).and_then(|o| o.as_ref());
            match inst {
                Some(Instance::Group { data, .. }) => ctx = data,
                Some(Instance::Component { def, .. }) => {
                    if let Some(d) = self.doc.def(def) {
                        ctx = &d.data;
                    } else {
                        return ctx;
                    }
                }
                None => return ctx,
            }
        }
        ctx
    }

    pub fn edit_ctx_mut(&mut self) -> &mut Context {
        let addr = build_addr(&self.doc, &self.edit_path);
        resolve_mut(&mut self.doc, &addr)
    }

    pub fn open_instance(&mut self, id: usize) {
        if self.edit_ctx().instances.get(id).is_some() {
            self.edit_path.push(id);
            self.selection.clear();
            self.set_status("Редактирование внутри группы — Esc для выхода.".into());
        }
    }

    pub fn exit_context(&mut self) {
        if self.edit_path.pop().is_some() {
            self.selection.clear();
        }
    }

    // ------------------------------------------------------------------
    // Undo / redo
    // ------------------------------------------------------------------

    pub fn push_undo(&mut self) {
        self.undo_stack.push_back(self.doc.clone());
        if self.undo_stack.len() > 100 {
            self.undo_stack.pop_front();
        }
        self.redo_stack.clear();
        self.dirty = true;
        self.redraw_flag += 1;
    }

    pub fn undo(&mut self) {
        if let Some(d) = self.undo_stack.pop_back() {
            self.redo_stack.push(self.doc.clone());
            self.doc = d;
            self.selection.clear();
            self.after_history_change();
        }
    }

    pub fn redo(&mut self) {
        if let Some(d) = self.redo_stack.pop() {
            self.undo_stack.push_back(self.doc.clone());
            self.doc = d;
            self.selection.clear();
            self.after_history_change();
        }
    }

    fn after_history_change(&mut self) {
        self.dirty = true;
        self.redraw_flag += 1;
    }

    // ------------------------------------------------------------------
    // Selection helpers
    // ------------------------------------------------------------------

    pub fn selection_bbox(&self) -> Option<(Vec3, Vec3)> {
        let ctx = self.edit_ctx();
        let mut bb: Option<(Vec3, Vec3)> = None;
        let add = |p: Vec3, bb: &mut Option<(Vec3, Vec3)>| {
            *bb = Some(match bb {
                None => (p, p),
                Some((mn, mx)) => (
                    Vec3::new(mn.x.min(p.x), mn.y.min(p.y), mn.z.min(p.z)),
                    Vec3::new(mx.x.max(p.x), mx.y.max(p.y), mx.z.max(p.z)),
                ),
            });
        };
        for e in &self.selection {
            match e {
                EntRef::Vertex(v) => {
                    if let Some(p) = ctx.vert(*v) {
                        add(p, &mut bb);
                    }
                }
                EntRef::Edge(i) => {
                    if let Some(ed) = ctx.edge(*i) {
                        if let Some(p) = ctx.vert(ed.a) {
                            add(p, &mut bb);
                        }
                        if let Some(p) = ctx.vert(ed.b) {
                            add(p, &mut bb);
                        }
                    }
                }
                EntRef::Face(i) => {
                    if let Some(f) = ctx.face(*i) {
                        for l in &f.loops {
                            for v in l {
                                if let Some(p) = ctx.vert(*v) {
                                    add(p, &mut bb);
                                }
                            }
                        }
                    }
                }
                EntRef::Instance(i) => {
                    if let Some((mn, mx)) = self.instance_bbox_in_edit(*i) {
                        for p in crate::model::model_box_corners(mn, mx) {
                            add(p, &mut bb);
                        }
                    }
                }
                EntRef::Guide(_) => {}
            }
        }
        bb
    }

    /// World-space bbox of an instance inside the current edit context.
    pub fn instance_bbox_in_edit(&self, id: usize) -> Option<(Vec3, Vec3)> {
        let ctx = self.edit_ctx();
        let inst = ctx.instances.get(id).and_then(|o| o.as_ref())?;
        let base = match inst {
            Instance::Group { data, .. } => data.bbox_recursive(0),
            Instance::Component { def, .. } => self.doc.def(def).and_then(|d| d.data.bbox_recursive(0)),
        }?;
        let (mn, mx) = base;
        let t = inst.transform();
        let mut bb: Option<(Vec3, Vec3)> = None;
        for p in crate::model::model_box_corners(mn, mx) {
            let p = t.transform_point(p);
            bb = Some(match bb {
                None => (p, p),
                Some((a, b)) => (
                    Vec3::new(a.x.min(p.x), a.y.min(p.y), a.z.min(p.z)),
                    Vec3::new(b.x.max(p.x), b.y.max(p.y), b.z.max(p.z)),
                ),
            });
        }
        bb
    }

    pub fn delete_selection(&mut self) {
        if self.selection.is_empty() {
            return;
        }
        self.push_undo();
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let ctx = self.edit_ctx_mut();
        for e in sel {
            ctx.delete_entity(e);
        }
        self.selection.clear();
    }

    pub fn select_all(&mut self) {
        self.selection.clear();
        let mut sel = Vec::new();
        {
            let ctx = self.edit_ctx();
            for (i, e) in ctx.edges.iter().enumerate() {
                if e.is_some() {
                    sel.push(EntRef::Edge(i));
                }
            }
            for (i, f) in ctx.faces.iter().enumerate() {
                if f.is_some() {
                    sel.push(EntRef::Face(i));
                }
            }
        }
        for e in sel {
            self.selection.insert(e);
        }
    }

    /// Duplicate the current selection; returns the new entity refs.
    pub fn duplicate_selection(&mut self) -> Vec<EntRef> {
        let ctx = self.edit_ctx().clone();
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let mut out = Vec::new();
        for e in sel {
            match e {
                EntRef::Edge(i) => {
                    if let Some(ed) = ctx.edge(i) {
                        let a = ctx.vert(ed.a);
                        let b = ctx.vert(ed.b);
                        if let (Some(a), Some(b)) = (a, b) {
                            let cx = self.edit_ctx_mut();
                            let va = cx.add_vertex_weld(a);
                            let vb = cx.add_vertex_weld(b);
                            if let Some(ne) = cx.add_edge(va, vb) {
                                out.push(EntRef::Edge(ne));
                            }
                        }
                    }
                }
                EntRef::Face(i) => {
                    if let Some(f) = ctx.face(i) {
                        let cx = self.edit_ctx_mut();
                        let mut loops = Vec::new();
                        for l in &f.loops {
                            let mut nl = Vec::new();
                            for v in l {
                                if let Some(p) = ctx.vert(*v) {
                                    nl.push(cx.add_vertex_weld(p));
                                }
                            }
                            loops.push(nl);
                        }
                        let nf = cx.add_face(loops, f.material, f.tag, f.center);
                        out.push(EntRef::Face(nf));
                    }
                }
                EntRef::Instance(i) => {
                    if let Some(inst) = ctx.instances.get(i).and_then(|o| o.as_ref()).cloned() {
                        // duplicate group deep; component = new instance of same def
                        let cx = self.edit_ctx_mut();
                        match inst {
                            Instance::Group { name, transform, data } => {
                                let ni = Instance::Group {
                                    name: format!("{name} copy"),
                                    transform,
                                    data,
                                };
                                cx.instances.push(Some(ni));
                                out.push(EntRef::Instance(cx.instances.len() - 1));
                            }
                            Instance::Component { name, def, transform } => {
                                let ni = Instance::Component {
                                    name: format!("{name} copy"),
                                    def,
                                    transform,
                                };
                                cx.instances.push(Some(ni));
                                out.push(EntRef::Instance(cx.instances.len() - 1));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Make a group from the current selection.
    pub fn make_group(&mut self) {
        self.make_instance(true)
    }

    pub fn make_component(&mut self) {
        self.make_instance(false)
    }

    fn make_instance(&mut self, group: bool) {
        if self.selection.is_empty() {
            self.set_status("Сначала выберите геометрию.".into());
            return;
        }
        self.push_undo();
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let def_name = format!("Component {}", self.doc.defs.len() + 1);
        let mut data = Context::new();
        {
            let ctx = self.edit_ctx_mut();
            for e in &sel {
                match e {
                    EntRef::Edge(i) => {
                        if let Some(ed) = ctx.edges.get(*i).cloned().flatten() {
                            if let (Some(a), Some(b)) = (ctx.vert(ed.a), ctx.vert(ed.b)) {
                                let va = data.add_vertex_weld(a);
                                let vb = data.add_vertex_weld(b);
                                data.add_edge(va, vb);
                            }
                            ctx.edges[*i] = None;
                        }
                    }
                    EntRef::Face(i) => {
                        if let Some(f) = ctx.faces.get(*i).cloned().flatten() {
                            let mut loops = Vec::new();
                            for l in &f.loops {
                                let mut nl = Vec::new();
                                for v in l {
                                    if let Some(p) = ctx.vert(*v) {
                                        nl.push(data.add_vertex_weld(p));
                                    }
                                }
                                loops.push(nl);
                            }
                            data.add_face(loops, f.material, f.tag, f.center);
                            ctx.faces[*i] = None;
                        }
                    }
                    EntRef::Instance(i) => {
                        if let Some(inst) = ctx.instances.get(*i).cloned().flatten() {
                            data.instances.push(Some(inst));
                            ctx.instances[*i] = None;
                        }
                    }
                    _ => {}
                }
            }
        }
        let new_id;
        if group {
            let ctx = self.edit_ctx_mut();
            ctx.instances.push(Some(Instance::Group {
                name: format!("Group {}", ctx.instances.len() + 1),
                transform: Mat4::identity(),
                data: Box::new(data),
            }));
            new_id = ctx.instances.len() - 1;
        } else {
            let def_id = format!("Component {}", self.doc.defs.len());
            self.doc.defs.push(crate::model::Definition {
                name: def_name.clone(),
                data,
            });
            let ctx = self.edit_ctx_mut();
            ctx.instances.push(Some(Instance::Component {
                name: def_name,
                def: def_id,
                transform: Mat4::identity(),
            }));
            new_id = ctx.instances.len() - 1;
        }
        self.selection.clear();
        self.selection.insert(EntRef::Instance(new_id));
    }

    pub fn explode_selection(&mut self) {
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let insts: Vec<usize> = sel
            .iter()
            .filter_map(|e| match e {
                EntRef::Instance(i) => Some(*i),
                _ => None,
            })
            .collect();
        if insts.is_empty() {
            self.set_status("Выберите группу или компонент для разборки.".into());
            return;
        }
        self.push_undo();
        for i in insts {
            let inst = self.edit_ctx().instances.get(i).and_then(|o| o.as_ref()).cloned();
            let Some(inst) = inst else { continue };
            let (transform, sub) = match inst {
                Instance::Group { transform, data, .. } => (transform, *data),
                Instance::Component { def, transform, .. } => {
                    let Some(d) = self.doc.def(&def).cloned() else { continue };
                    (transform, d.data)
                }
            };
            let ctx = self.edit_ctx_mut();
            ctx.instances[i] = None;
            // merge sub entities into this context with the transform baked
            for (vi, v) in sub.vertices.iter().enumerate() {
                if let Some(p) = v {
                    let np = transform.transform_point(*p);
                    // remap: keep sub vertex ids aligned via a local map
                    let _ = vi;
                    let nv = ctx.add_vertex_weld(np);
                    // store remap by index: reuse a scratch map through vertices positions
                    // (welded lookup handles it)
                    let _ = nv;
                }
            }
            // re-add edges using positions (weld recreates shared vertices)
            let mut vmap: Vec<Option<usize>> = vec![None; sub.vertices.len()];
            for (vi, v) in sub.vertices.iter().enumerate() {
                if let Some(p) = v {
                    vmap[vi] = Some(ctx.add_vertex_weld(transform.transform_point(*p)));
                }
            }
            for e in sub.edges.iter().flatten() {
                if let (Some(a), Some(b)) = (vmap.get(e.a).copied().flatten(), vmap.get(e.b).copied().flatten()) {
                    ctx.add_edge(a, b);
                }
            }
            for f in sub.faces.iter().flatten() {
                let mut loops = Vec::new();
                for l in &f.loops {
                    let mut nl = Vec::new();
                    for v in l {
                        if let Some(nv) = vmap.get(*v).copied().flatten() {
                            nl.push(nv);
                        }
                    }
                    if nl.len() >= 3 {
                        loops.push(nl);
                    }
                }
                if !loops.is_empty() {
                    ctx.add_face(loops, f.material, f.tag, f.center);
                }
            }
            for g in sub.guides.iter().flatten() {
                let ng = match g {
                    crate::model::Guide::Line { point, dir } => crate::model::Guide::Line {
                        point: transform.transform_point(*point),
                        dir: transform.transform_dir(*dir),
                    },
                    crate::model::Guide::Point { pos } => crate::model::Guide::Point {
                        pos: transform.transform_point(*pos),
                    },
                };
                ctx.guides.push(Some(ng));
            }
            for sub_inst in sub.instances.iter().flatten() {
                let mut ni = clone_instance(sub_inst);
                *ni.transform_mut() = transform.mul_mat(ni.transform());
                ctx.instances.push(Some(ni));
            }
        }
        self.selection.clear();
    }

    pub fn set_tool(&mut self, t: ToolKind) {
        self.tool = t;
        self.states = ToolStates {
            circle: crate::tools::CircleState { sides: self.circle_sides, ..Default::default() },
            polygon: crate::tools::CircleState { sides: self.polygon_sides, ..Default::default() },
            arc: crate::tools::ArcState { sides: 12, ..Default::default() },
            ..Default::default()
        };
        self.vcb.clear();
        self.set_status(t.hint().into());
    }

    pub fn set_status(&mut self, s: String) {
        self.status = s;
    }

    pub fn set_snap_label(&mut self, s: String) {
        self.snap_label = s;
    }

    pub fn zoom_extents(&mut self) {
        let bb = if self.edit_path.is_empty() { self.doc.bbox() } else { self.edit_ctx().loose_bbox() };
        self.camera.fit_bbox(bb);
    }

    // ------------------------------------------------------------------
    // Frame update
    // ------------------------------------------------------------------

    fn viewport_update(&mut self, ui: &mut egui::Ui) {
        let size = ui.available_size();
        let (response, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
        self.viewport_rect = response.rect;
        let vp_size = (response.rect.width(), response.rect.height());

        // pixel-exact cursor position relative to the viewport (fixes pointer lag)
        let cursor_local = response.hover_pos().map(|p| (p.x - response.rect.left(), p.y - response.rect.top()));

        // ---- camera: MMB / scroll / camera-tools ----
        let mut cam_action: Option<(f32, f32)> = None;
        if response.dragged_by(egui::PointerButton::Middle) {
            let d = response.drag_delta();
            if ui.input(|i| i.modifiers.shift) {
                self.camera.pan(d.x, d.y, vp_size.1);
            } else {
                cam_action = Some((d.x, d.y));
            }
        }
        if let Some((dx, dy)) = cam_action {
            self.camera.orbit(dx, dy);
        }
        if response.hovered() {
            // raw (unsmoothed) scroll: the wheel must zoom exactly under the cursor
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if scroll.abs() > 0.5 {
                // zoom towards the cursor like SketchUp
                let sp = cursor_local.unwrap_or((vp_size.0 * 0.5, vp_size.1 * 0.5));
                self.camera.zoom_towards((1.1f32).powf(-scroll * 0.02), sp, vp_size);
            }
        }
        // camera tools with LMB
        match self.tool {
            ToolKind::Orbit => {
                let d = response.drag_delta();
                if response.dragged_by(egui::PointerButton::Primary) {
                    self.camera.orbit(d.x, d.y);
                }
            }
            ToolKind::Pan => {
                let d = response.drag_delta();
                if response.dragged_by(egui::PointerButton::Primary) {
                    self.camera.pan(d.x, d.y, vp_size.1);
                }
            }
            ToolKind::Zoom => {
                if response.dragged_by(egui::PointerButton::Primary) {
                    let d = response.drag_delta().y;
                    let sp = cursor_local.unwrap_or((vp_size.0 * 0.5, vp_size.1 * 0.5));
                    self.camera.zoom_towards((1.01f32).powf(d), sp, vp_size);
                }
            }
            _ => {}
        }

        // ---- pointer / inference ----
        self.pointer = response.hover_pos();
        let mods = ui.input(|i| i.modifiers);
        if let Some(local) = cursor_local {
            let ray = self.camera.unproject_ray(local, vp_size);
            let inf = infer(&self.doc, self.edit_ctx(), &ray, &self.camera, local);
            self.hover = Some(inf);
        } else {
            self.hover = None;
        }
        self.hover_edge = match self.hover.as_ref().and_then(|h| h.target) {
            Some(EntRef::Edge(e)) => Some(e),
            _ => None,
        };

        // collect arrow keys for axis locking
        ui.input(|i| {
            for k in [egui::Key::ArrowLeft, egui::Key::ArrowRight, egui::Key::ArrowUp, egui::Key::ArrowDown] {
                if i.key_pressed(k) {
                    self.pending_arrows.push(k);
                }
            }
        });

        // eraser sweep state
        if self.tool == ToolKind::Eraser {
            self.eraser_sweeping = response.is_pointer_button_down_on()
                || response.dragged_by(egui::PointerButton::Primary);
        } else {
            self.eraser_sweeping = false;
        }

        // ---- tool input ----
        if let Some(hover) = self.hover.clone() {
            self.tool_viewport_input(&response, &hover, mods);
        }

        // push/pull double-click repeat
        if response.double_clicked_by(egui::PointerButton::Primary) && self.tool == ToolKind::PushPull {
            self.pushpull_repeat();
        }

        // ---- build scene ----
        let buffers = self.build_scene();
        self.last_frame.buffers = buffers;

        // ---- glow callback ----
        let renderer_arc = self.renderer.clone();
        let err_arc = self.render_error.clone();
        let camera = self.camera.clone();
        let (w, h) = (response.rect.width(), response.rect.height());
        let show_grid = self.show_grid;
        let show_axes = self.show_axes;
        let sky_ground = self.sky_ground;
        let _ = (w, h, show_grid, show_axes, sky_ground);
        let scene_cache = self.last_frame.clone();
        let callback = egui::PaintCallback {
            rect: response.rect,
            callback: egui_glow_callback(move |info, egui_painter| {
                let gl = egui_painter.gl();
                let mut guard = renderer_arc.lock().unwrap();
                if guard.is_none() {
                    match Renderer::new(gl.as_ref()) {
                        Ok(r) => *guard = Some(r),
                        Err(e) => {
                            *err_arc.lock().unwrap() = Some(e);
                            return;
                        }
                    }
                }
                if let Some(r) = guard.as_ref() {
                    let cam = camera.clone();
                    let aspect = info.viewport.width() / info.viewport.height().max(1.0);
                    let vp = cam.view_proj(aspect);
                    let light = Vec3::new(0.45, -0.35, 0.82);
                    let ppp = info.pixels_per_point;
                    r.draw(gl.as_ref(), &info, &vp, &scene_cache.buffers, light, ppp);
                }
            }),
        };
        painter.add(callback);

        // ---- overlays ----
        self.style = (*ui.ctx().style()).clone();
        self.paint_selection_overlay(&painter);
        self.paint_tool_overlay(&painter);

        // ---- right-click context menu (SketchUp style) ----
        crate::ui::context_menu(self, &response);
    }

    /// Build the full SceneBuffers for this frame.
    fn build_scene(&mut self) -> SceneBuffers {
        let mut buffers = SceneBuffers::default();
        // background: SketchUp sky/ground gradient
        if self.sky_ground {
            buffers.bg_top = [155.0 / 255.0, 215.0 / 255.0, 252.0 / 255.0, 1.0];
            buffers.bg_bottom = [153.0 / 255.0, 189.0 / 255.0, 144.0 / 255.0, 1.0];
        } else {
            buffers.bg_top = [0.62, 0.63, 0.64, 1.0];
            buffers.bg_bottom = [0.68, 0.69, 0.70, 1.0];
        }
        // horizon NDC y: project a far point at the camera's horizontal direction
        let cam = &self.camera;
        let eye = cam.eye();
        let fwd = cam.target.sub(eye).normalized();
        let horiz = if fwd.z.abs() < 0.999 {
            let hd = Vec3::new(fwd.x, fwd.y, 0.0).normalized();
            let far = eye.add(hd.scale(1e6));
            cam.project(far, (self.viewport_rect.width(), self.viewport_rect.height()))
                .map(|(_, sy)| {
                    let h = self.viewport_rect.height().max(1.0);
                    1.0 - 2.0 * (sy / h)
                })
                .unwrap_or(0.0)
        } else {
            -fwd.z
        };
        buffers.horizon_y = horiz.clamp(-2.0, 2.0);
        buffers.clear_depth = true;

        if self.show_grid {
            push_grid(&mut buffers, cam.distance, false, self.show_axes);
            // dimension annotation lines (dark, like SketchUp)
            {
                let ctx = self.doc.root.clone();
                for d in ctx.dimensions.iter().flatten() {
                    let a = d.from.add(d.offset);
                    let b = d.to.add(d.offset);
                    let col = [0.13, 0.13, 0.13, 1.0];
                    crate::render::push_line(&mut buffers.lines, a, b, col, 1.2);
                    crate::render::push_line(&mut buffers.lines, d.from, a, col, 0.8);
                    crate::render::push_line(&mut buffers.lines, d.to, b, col, 0.8);
                }
                // dimensions inside the edit context too
                let ectx = self.edit_ctx().clone();
                for d in ectx.dimensions.iter().flatten() {
                    let a = d.from.add(d.offset);
                    let b = d.to.add(d.offset);
                    let col = [0.13, 0.13, 0.13, 1.0];
                    crate::render::push_line(&mut buffers.lines, a, b, col, 1.2);
                    crate::render::push_line(&mut buffers.lines, d.from, a, col, 0.8);
                    crate::render::push_line(&mut buffers.lines, d.to, b, col, 0.8);
                }
            }
        }

        // geometry: draw edit context full, everything else ghosted
        // SketchUp-like ground shadow tint (soft warm gray)
        let opts = DrawOpts {
            show_faces: true,
            show_edges: self.show_edges,
            show_guides: self.show_guides,
            line_width: 1.5,
            alpha: 1.0,
            sel_color: [0.1, 0.4, 0.9, 1.0],
        };
        let ghost_opts = DrawOpts {
            alpha: 0.22,
            ..opts
        };
        let shadows = self.shadows;
        collect_edit_tree(
            &self.doc,
            &self.doc.root,
            &Mat4::identity(),
            &self.edit_path,
            &opts,
            &ghost_opts,
            shadows,
            &mut buffers,
        );
        buffers
    }
}

fn clone_instance(i: &Instance) -> Instance {
    match i {
        Instance::Group { name, transform, data } => Instance::Group {
            name: name.clone(),
            transform: *transform,
            data: data.clone(),
        },
        Instance::Component { name, def, transform } => Instance::Component {
            name: name.clone(),
            def: def.clone(),
            transform: *transform,
        },
    }
}

/// Recursive navigation into an edit context (group / component definition).
enum Addr {
    Root,
    Def(usize),
    Group(Box<Addr>, usize),
}

fn build_addr(doc: &Document, path: &[usize]) -> Addr {
    let mut addr = Addr::Root;
    for &i in path {
        let ctx = resolve_imm(doc, &addr);
        match ctx.instances.get(i).and_then(|o| o.as_ref()) {
            Some(Instance::Group { .. }) => addr = Addr::Group(Box::new(addr), i),
            Some(Instance::Component { def, .. }) => {
                if let Some(idx) = doc.defs.iter().position(|d| d.name == *def) {
                    addr = Addr::Def(idx);
                }
            }
            None => break,
        }
    }
    addr
}

fn resolve_imm<'a>(doc: &'a Document, addr: &Addr) -> &'a Context {
    match addr {
        Addr::Root => &doc.root,
        Addr::Def(i) => &doc.defs[*i].data,
        Addr::Group(parent, i) => {
            let ctx = resolve_imm(doc, parent);
            match ctx.instances.get(*i).and_then(|o| o.as_ref()) {
                Some(Instance::Group { data, .. }) => data,
                _ => &doc.root,
            }
        }
    }
}

fn resolve_mut<'a>(doc: &'a mut Document, addr: &Addr) -> &'a mut Context {
    match addr {
        Addr::Root => &mut doc.root,
        Addr::Def(i) => &mut doc.defs[*i].data,
        Addr::Group(parent, i) => {
            let ctx = resolve_mut(doc, parent);
            match ctx.instances.get_mut(*i).and_then(|o| o.as_mut()) {
                Some(Instance::Group { data, .. }) => data,
                _ => unreachable!("inconsistent edit path address"),
            }
        }
    }
}

/// Draw the instance tree honoring the edit path (ghosted outside it).
fn collect_edit_tree(
    doc: &Document,
    ctx: &Context,
    transform: &Mat4,
    path: &[usize],
    opts: &DrawOpts,
    ghost_opts: &DrawOpts,
    shadows: bool,
    out: &mut SceneBuffers,
) {
    let _ = shadows;
    let my_opts = if path.is_empty() { opts } else { ghost_opts };
    collect_context(doc, ctx, transform, my_opts, out);
    if path.is_empty() {
        return;
    }
    // instances: the one on the path is full, others ghosted
    for (i, inst) in ctx.instances.iter().enumerate() {
        let Some(inst) = inst else { continue };
        let t = transform.mul_mat(inst.transform());
        if Some(&i) == path.first() {
            match inst {
                Instance::Group { data, .. } => {
                    collect_edit_tree(doc, data, &t, &path[1..], opts, ghost_opts, shadows, out);
                }
                Instance::Component { def, .. } => {
                    if let Some(d) = doc.def(def) {
                        collect_edit_tree(doc, &d.data, &t, &path[1..], opts, ghost_opts, shadows, out);
                    }
                }
            }
        } else {
            match inst {
                Instance::Group { data, .. } => {
                    collect_context(doc, data, &t, ghost_opts, out);
                }
                Instance::Component { def, .. } => {
                    if let Some(d) = doc.def(def) {
                        collect_context(doc, &d.data, &t, ghost_opts, out);
                    }
                }
            }
        }
    }
}

fn demo_geometry(doc: &mut Document) {
    // Start with an empty scene like the SketchUp welcome screenshot:
    // the user sketches from scratch on the ground plane.
    let _ = doc;
}

fn egui_glow_callback(
    f: impl Fn(egui::PaintCallbackInfo, &eframe::egui_glow::Painter) + Send + Sync + 'static,
) -> std::sync::Arc<eframe::egui_glow::CallbackFn> {
    std::sync::Arc::new(eframe::egui_glow::CallbackFn::new(f))
}

// ---------------------------------------------------------------------------
// Global input handling: shortcuts and the measurement box
// ---------------------------------------------------------------------------

impl App {
    fn handle_global_input(&mut self, ctx: &egui::Context) {
        if ctx.wants_keyboard_input() {
            return;
        }
        // VCB typing
        let chars: String = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Text(t) => Some(t.clone()),
                    _ => None,
                })
                .collect()
        });
        // digits/operators/units extend the measurement box
        for ch in chars.chars() {
            if "0123456789.,-+xXхХmMмМcCсС';°dDгГ\" ".contains(ch) {
                self.vcb.push(ch);
            }
        }
        // backspace edits the box
        if ctx.input(|i| i.key_pressed(egui::Key::Backspace)) {
            self.vcb.pop();
        }
        // enter commits the box
        let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        if enter && !self.vcb.is_empty() {
            self.commit_vcb();
        }
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if esc {
            if !self.vcb.is_empty() {
                self.vcb.clear();
            } else {
                self.cancel_current();
            }
            return;
        }
        if self.vcb.is_empty() {
            self.handle_shortcuts(ctx);
        }
    }

    fn cancel_current(&mut self) {
        // cancel any active tool operation, then exit group, then deselect
        self.states = ToolStates {
            circle: crate::tools::CircleState { sides: self.circle_sides, ..Default::default() },
            polygon: crate::tools::CircleState { sides: self.polygon_sides, ..Default::default() },
            arc: crate::tools::ArcState { sides: 12, ..Default::default() },
            ..Default::default()
        };
        if self.states.select.dragging || !self.edit_path.is_empty() || !self.selection.is_empty() {
            if !self.edit_path.is_empty() {
                self.exit_context();
            } else {
                self.selection.clear();
                self.states.select.dragging = false;
            }
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.input(|i| {
            for e in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = e
                {
                    let (ctrl, shift) = (modifiers.ctrl, modifiers.shift);
                    use egui::Key::*;
                    match key {
                        Z if ctrl && shift => self.redo(),
                        Y if ctrl => self.redo(),
                        Z if ctrl => self.undo(),
                        A if ctrl => self.select_all(),
                        S if ctrl => {
                            self.save_file_dialog(false);
                        }
                        S if shift => {
                            self.save_file_dialog(true);
                        }
                        N if ctrl => self.new_document(),
                        O if ctrl => self.open_file_dialog(),
                        G if ctrl => self.make_group(),
                        G if !ctrl && !shift => self.make_component(),
                        E if ctrl && shift => self.zoom_extents(),
                        Delete | X if !ctrl => self.delete_selection(),
                        H if !ctrl => self.set_tool(ToolKind::Pan),
                        L if !ctrl => self.set_tool(ToolKind::Line),
                        R if !ctrl => self.set_tool(ToolKind::Rect),
                        C if !ctrl => self.set_tool(ToolKind::Circle),
                        A if !ctrl => self.set_tool(ToolKind::Arc),
                        P if !ctrl => self.set_tool(ToolKind::PushPull),
                        M if !ctrl => self.set_tool(ToolKind::Move),
                        Q if !ctrl => self.set_tool(ToolKind::Rotate),
                        S if !ctrl && !shift => self.set_tool(ToolKind::Scale),
                        B if !ctrl => self.set_tool(ToolKind::Paint),
                        E if !ctrl && !shift => self.set_tool(ToolKind::Eraser),
                        T if !ctrl => self.set_tool(ToolKind::Tape),
                        O if !ctrl => self.set_tool(ToolKind::Orbit),
                        Z if !ctrl => self.set_tool(ToolKind::Zoom),
                        F if !ctrl => self.set_tool(ToolKind::Offset),
                        U if !ctrl => self.set_tool(ToolKind::FollowMe),
                        D if !ctrl => self.set_tool(ToolKind::Dimensions),
                        Space => self.set_tool(ToolKind::Select),
                        F2 => self.toggle_projection(),
                        _ => {}
                    }
                }
            }
        });
    }

    pub fn toggle_projection(&mut self) {
        self.camera.ortho = !self.camera.ortho;
    }

    pub fn standard_view(&mut self, v: StandardView) {
        self.camera.standard_view(v);
    }

    // ------------------------------------------------------------------
    // File operations
    // ------------------------------------------------------------------

    pub fn new_document(&mut self) {
        let mut doc = Document::new();
        demo_geometry(&mut doc);
        self.doc = doc;
        self.file_path = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.selection.clear();
        self.edit_path.clear();
        self.dirty = false;
        self.set_status("Новый документ".into());
    }

    /// Close actions from the confirmation dialog.
    /// `save_and_close` = save (dialog if no path) then exit;
    /// otherwise just exit. Cancel is handled in the UI layer.
    pub fn confirm_close_save(&mut self, ctx: &egui::Context) {
        // save synchronously (blocking file dialog if no path yet), then exit
        if let Some(p) = self.file_path.clone() {
            self.save_to(p);
        } else {
            // no path yet: open the save dialog, exit after it finishes
            self.save_file_dialog(true);
        }
        if !self.dirty {
            self.confirm_close = false;
            self.exit_app(ctx);
        }
        // if still dirty (user cancelled the save dialog) — keep the model open
    }

    pub fn confirm_close_discard(&mut self, ctx: &egui::Context) {
        self.confirm_close = false;
        self.exit_app(ctx);
    }

    pub fn exit_app(&self, ctx: &egui::Context) {
        self.exit_app_flagged.store(true, std::sync::atomic::Ordering::Relaxed);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    pub fn open_file_dialog(&mut self) {
        if let Some(path) = file_dialog_open() {
            if let Ok(data) = std::fs::read_to_string(&path) {
                match serde_json::from_str::<Document>(&data) {
                    Ok(doc) => {
                        self.doc = doc;
                        self.file_path = Some(path);
                        self.undo_stack.clear();
                        self.redo_stack.clear();
                        self.selection.clear();
                        self.edit_path.clear();
                        self.dirty = false;
                        self.zoom_extents();
                        self.set_status(format!("Открыт файл {}", self.file_path.as_ref().unwrap().display()));
                    }
                    Err(e) => self.set_status(format!("Не удалось открыть: {e}")),
                }
            }
        }
    }

    pub fn save_file_dialog(&mut self, save_as: bool) {
        if !save_as {
            if let Some(p) = &self.file_path {
                self.save_to(p.clone());
                return;
            }
        }
        if let Some(path) = file_dialog_save() {
            self.save_to(path);
        }
    }

    fn save_to(&mut self, path: PathBuf) {
        let mut doc = self.doc.clone();
        doc.root.compact();
        match serde_json::to_string_pretty(&doc) {
            Ok(s) => match std::fs::write(&path, s) {
                Ok(()) => {
                    self.file_path = Some(path.clone());
                    self.dirty = false;
                    self.doc = doc;
                    self.set_status(format!("Сохранено: {}", path.display()));
                }
                Err(e) => self.set_status(format!("Не удалось сохранить: {e}")),
            },
            Err(e) => self.set_status(format!("Ошибка сериализации: {e}")),
        }
    }

    pub fn export_obj_dialog(&mut self) {
        let Some(path) = file_dialog_save() else { return };
        let mut out = String::from("# Exported from Libre Sketcher\n");
        let mut vcount = 1usize;
        self.write_ctx_obj(&self.doc, &self.doc.root, Mat4::identity(), &mut out, &mut vcount);
        match std::fs::write(&path, out) {
            Ok(()) => self.set_status(format!("Exported OBJ {}", path.display())),
            Err(e) => self.set_status(format!("Export failed: {e}")),
        }
    }

    fn write_ctx_obj(
        &self,
        doc: &Document,
        ctx: &Context,
        transform: Mat4,
        out: &mut String,
        vcount: &mut usize,
    ) {
        for v in ctx.vertices.iter().flatten() {
            let p = transform.transform_point(*v);
            out.push_str(&format!("v {:.6} {:.6} {:.6}\n", p.x, p.y, p.z));
        }
        for f in ctx.faces.iter().flatten() {
            out.push_str("f");
            for l in &f.loops {
                for v in l {
                    out.push_str(&format!(" {}", *v + *vcount));
                }
            }
            out.push('\n');
        }
        *vcount += ctx.vertices.len();
        for inst in ctx.instances.iter().flatten() {
            let t = transform.mul_mat(inst.transform());
            match inst {
                Instance::Group { data, .. } => self.write_ctx_obj(doc, data, t, out, vcount),
                Instance::Component { def, .. } => {
                    if let Some(d) = doc.def(def) {
                        self.write_ctx_obj(doc, &d.data, t, out, vcount);
                    }
                }
            }
        }
    }
}

fn file_dialog_open() -> Option<PathBuf> {
    let f = pollster::block_on(rfd::AsyncFileDialog::new().add_filter("Libre Sketcher (.lsk)", &["lsk"]).pick_file());
    f.map(|h| h.path().to_path_buf())
}

fn file_dialog_save() -> Option<PathBuf> {
    let f = pollster::block_on(
        rfd::AsyncFileDialog::new()
            .set_file_name("model.lsk")
            .add_filter("Libre Sketcher (.lsk)", &["lsk"])
            .save_file(),
    );
    f.map(|h| h.path().to_path_buf())
}

// ---------------------------------------------------------------------------
// eframe App impl
// ---------------------------------------------------------------------------

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // ---- close handling: ask before quitting with unsaved changes ----
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        let exiting = self.exit_app_flagged.load(std::sync::atomic::Ordering::Relaxed);
        if close_requested && !exiting {
            if self.dirty && !self.confirm_close {
                self.confirm_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
            // not dirty: let the close through
        }

        self.handle_global_input(ctx);
        self.snap_label = String::new();
        if let Some(err) = self.render_error.lock().unwrap().clone() {
            self.status = format!("Renderer error: {err}");
        }

        // window title like SketchUp: "Без имени - Libre Sketcher" + * when dirty
        {
            let fname = self
                .file_path
                .as_ref()
                .map(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default())
                .unwrap_or_else(|| "Без имени".into());
            let title = if self.dirty {
                format!("*{fname} - Libre Sketcher")
            } else {
                format!("{fname} - Libre Sketcher")
            };
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));
        }

        crate::ui::top_menu(ctx, self);
        crate::ui::toolbar(ctx, self);
        crate::ui::right_panels(ctx, self);
        crate::ui::bottom_bar(ctx, self);
        if self.show_about {
            crate::ui::about_window(ctx, self);
        }
        if self.confirm_close {
            crate::ui::confirm_close_dialog(ctx, self);
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                self.viewport_update(ui);
            });
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        // documents are saved explicitly via .lsk files, not app state persistence
    }
}

/// Small scene cache shared with the render callback.
pub mod scene {
    use crate::render::SceneBuffers;

    #[derive(Clone, Default)]
    pub struct SceneCache {
        pub buffers: SceneBuffers,
    }
}
