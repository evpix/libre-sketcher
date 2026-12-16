//! Tool state machines: Select, Line, Rectangle, Circle, Arc, Polygon,
//! Push/Pull, Move, Rotate, Scale, Paint, Eraser, Tape Measure, camera tools
//! and component placement. Interaction model: advance on LEFT press;
//! Escape / right-click cancels; modifiers follow the classic conventions
//! (Ctrl = copy / leave original, Shift = direction lock, arrows = axis lock).

use crate::app::App;
use crate::math::{Mat4, Ray, Vec3};
use crate::model::{Context, EntRef, Guide, Instance};
use crate::pick::{snap_to_axis, AxisDir, Inference, SnapKind};
use eframe::egui;

// ---------------------------------------------------------------------------
// Tool kinds and per-tool state
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ToolKind {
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

impl ToolKind {
    pub fn name(self) -> &'static str {
        match self {
            ToolKind::Select => "Select",
            ToolKind::Line => "Line",
            ToolKind::Rect => "Rectangle",
            ToolKind::Circle => "Circle",
            ToolKind::Arc => "Arc",
            ToolKind::Polygon => "Polygon",
            ToolKind::PushPull => "Push/Pull",
            ToolKind::Move => "Move",
            ToolKind::Rotate => "Rotate",
            ToolKind::Scale => "Scale",
            ToolKind::Paint => "Paint Bucket",
            ToolKind::Eraser => "Eraser",
            ToolKind::Tape => "Tape Measure",
            ToolKind::Orbit => "Orbit",
            ToolKind::Pan => "Pan",
            ToolKind::Zoom => "Zoom",
            ToolKind::Place => "Place Component",
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            ToolKind::Select => "Click to select. Shift/Ctrl = add to selection. Drag = box select. Double-click a group to open it.",
            ToolKind::Line => "Click to set the start point, click again to draw. Arrows lock an axis. Close a loop to create a face.",
            ToolKind::Rect => "Click to set the first corner, click again to finish. Type \"3m,2m\" for exact dimensions.",
            ToolKind::Circle => "Click to set the center, click to set the radius. Type a number or \"24s\" for sides.",
            ToolKind::Arc => "Click the center, click the start angle, click to sweep. Radius/angle can be typed.",
            ToolKind::Polygon => "Click the center, click to set the radius. Type \"6s\" for the number of sides.",
            ToolKind::PushPull => "Click a face and drag, then click to extrude. Ctrl keeps the original face. Double-click repeats the last distance.",
            ToolKind::Move => "Click the geometry to grab it, move, click to place. Ctrl = copy. Grab an endpoint to stretch. Arrows lock an axis.",
            ToolKind::Rotate => "Click the rotation center, click a base point, rotate, click to apply. Ctrl = copy.",
            ToolKind::Scale => "Click a handle, move, click to finish. Ctrl = about center. Type a factor.",
            ToolKind::Paint => "Click a face to paint with the active material. Alt = sample material.",
            ToolKind::Eraser => "Click or drag over edges, faces and guides to erase them.",
            ToolKind::Tape => "Click a start point and drag along a direction to create a guide. Ctrl = measure only.",
            ToolKind::Orbit => "Drag to orbit the camera.",
            ToolKind::Pan => "Drag to pan the camera.",
            ToolKind::Zoom => "Drag vertically to zoom. Mouse wheel zooms.",
            ToolKind::Place => "Click to place the component, Esc to cancel.",
        }
    }
    #[allow(dead_code)]
    pub fn icon(self) -> crate::ui::Icon {
        use crate::ui::Icon;
        match self {
            ToolKind::Select => Icon::Select,
            ToolKind::Line => Icon::Line,
            ToolKind::Rect => Icon::Rect,
            ToolKind::Circle => Icon::Circle,
            ToolKind::Arc => Icon::Arc,
            ToolKind::Polygon => Icon::Polygon,
            ToolKind::PushPull => Icon::PushPull,
            ToolKind::Move => Icon::Move,
            ToolKind::Rotate => Icon::Rotate,
            ToolKind::Scale => Icon::Scale,
            ToolKind::Paint => Icon::Paint,
            ToolKind::Eraser => Icon::Eraser,
            ToolKind::Tape => Icon::Tape,
            ToolKind::Orbit => Icon::Orbit,
            ToolKind::Pan => Icon::Pan,
            ToolKind::Zoom => Icon::Zoom,
            ToolKind::Place => Icon::Place,
        }
    }
}

#[derive(Default)]
pub struct ToolStates {
    pub line: LineState,
    pub rect: RectState,
    pub circle: CircleState,
    pub arc: ArcState,
    pub polygon: CircleState,
    pub pushpull: PushPullState,
    pub r#move: MoveState,
    pub rotate: RotateState,
    pub scale: ScaleState,
    pub select: SelectState,
    pub tape: TapeState,
    pub press_pos: Option<egui::Pos2>,
}

#[derive(Default)]
#[allow(dead_code)]
pub struct LineState {
    pub start: Option<Vec3>,
    pub chain: Vec<usize>,
    pub chain_start: Option<usize>,
    pub axis_lock: Option<AxisDir>,
    pub dir_lock: Option<Vec3>,
}

#[derive(Default)]
#[allow(dead_code)]
pub struct RectState {
    pub anchor: Option<Vec3>,
    pub plane_p: Vec3,
    pub plane_n: Vec3,
    pub dims: Option<(f32, f32)>,
}

#[derive(Default)]
#[allow(dead_code)]
pub struct CircleState {
    pub center: Option<Vec3>,
    pub plane_p: Vec3,
    pub plane_n: Vec3,
    pub sides: u32,
    pub radius: Option<f32>,
}

#[derive(Default)]
#[allow(dead_code)]
pub struct ArcState {
    pub center: Option<Vec3>,
    pub plane_p: Vec3,
    pub plane_n: Vec3,
    pub start_angle: Option<f32>,
    pub angle: f32,
    pub sides: u32,
    pub radius: Option<f32>,
}

#[derive(Default)]
pub struct PushPullState {
    pub face: Option<usize>,
    pub dist: f32,
    pub keep: bool,
}

#[derive(Default)]
#[allow(dead_code)]
pub struct MoveState {
    pub from: Option<Vec3>,
    pub grab_vertex: Option<usize>,
    pub copy: bool,
    pub axis_lock: Option<AxisDir>,
    pub dir_lock: Option<Vec3>,
    pub armed: bool,
}

#[derive(Default)]
pub struct RotateState {
    pub center: Option<Vec3>,
    pub axis: Vec3,
    pub base: Option<Vec3>,
    pub copy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub struct ScaleHandle {
    pub dx: i8,
    pub dy: i8,
    pub dz: i8,
}

#[derive(Default)]
pub struct ScaleState {
    pub handle: Option<ScaleHandle>,
    pub start_bbox: Option<(Vec3, Vec3)>,
    pub about_center: bool,
    pub armed: bool,
}

#[derive(Default)]
pub struct SelectState {
    pub dragging: bool,
    pub drag_from: Option<egui::Pos2>,
}

#[derive(Default)]
pub struct TapeState {
    pub from: Option<Vec3>,
    pub along: Option<Vec3>,
    pub measure_only: bool,
}

// ---------------------------------------------------------------------------
// Measurement box (VCB) parsing
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum VcbValue {
    Length(f32),
    Dim2(f32, f32),
    Sides(u32),
    Angle(f32),
    Factor(f32),
}

pub fn fmt_len(v: f32) -> String {
    if v.abs() >= 1.0 {
        format!("{:.3} m", v)
    } else if v.abs() >= 0.01 {
        format!("{:.1} cm", v * 100.0)
    } else {
        format!("{:.1} mm", v * 1000.0)
    }
}

pub fn fmt_dim(a: f32, b: f32) -> String {
    format!("{:.3}m, {:.3}m", a, b)
}

fn parse_len_token(tok: &str) -> Option<f32> {
    let t = tok.trim();
    if t.is_empty() {
        return None;
    }
    let lower = t.to_lowercase();
    let (num_part, mult) = if lower.ends_with("mm") {
        (&t[..t.len() - 2], 0.001)
    } else if lower.ends_with("cm") {
        (&t[..t.len() - 2], 0.01)
    } else if lower.ends_with('m') {
        (&t[..t.len() - 1], 1.0)
    } else {
        (t, 1.0)
    };
    num_part.trim().parse::<f32>().ok().map(|v| v * mult)
}

pub fn parse_vcb(s: &str) -> Option<VcbValue> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let lower = s.to_lowercase();
    if lower.ends_with('s') {
        let n = s[..s.len() - 1].trim().parse::<u32>().ok()?;
        if (3..=360).contains(&n) {
            return Some(VcbValue::Sides(n));
        }
        return None;
    }
    if lower.ends_with("°") || lower.ends_with("deg") || lower.ends_with("d") {
        let t = s.trim_end_matches(['°', 'd', 'e', 'g', 'D', 'E', 'G']);
        let t = t.trim_end_matches(['°']);
        let v = t.trim().parse::<f32>().ok()?;
        return Some(VcbValue::Angle(v));
    }
    if s.contains(',') || s.contains(';') || s.contains('x') || s.contains('X') {
        let parts: Vec<&str> = s
            .split([',', ';', 'x', 'X'])
            .map(|p| p.trim())
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() >= 2 {
            let a = parse_len_token(parts[0])?;
            let b = parse_len_token(parts[1])?;
            return Some(VcbValue::Dim2(a, b));
        }
    }
    let v = parse_len_token(s)?;
    Some(VcbValue::Length(v))
}

// ---------------------------------------------------------------------------
// Tool input dispatch
// ---------------------------------------------------------------------------

impl App {
    /// Feed viewport input into the active tool. Called each frame with the
    /// viewport response and the freshly computed hover inference.
    pub fn tool_viewport_input(
        &mut self,
        response: &egui::Response,
        hover: &Inference,
        modifiers: egui::Modifiers,
    ) {
        self.states.press_pos = self.states.press_pos.or_else(|| {
            if response.drag_started_by(egui::PointerButton::Primary) {
                response.interact_pointer_pos()
            } else {
                None
            }
        });

        let pressed = response.drag_started_by(egui::PointerButton::Primary)
            || response.clicked_by(egui::PointerButton::Primary);
        let released = response.drag_stopped_by(egui::PointerButton::Primary);
        let moved_far = match (self.states.press_pos, response.interact_pointer_pos()) {
            (Some(p), Some(c)) => p.distance(c) > 4.0,
            _ => false,
        };

        match self.tool {
            ToolKind::Select => self.select_input(response, hover, pressed, modifiers),
            ToolKind::Line => self.line_input(hover, pressed, released, moved_far, modifiers),
            ToolKind::Rect => self.rect_input(hover, pressed, modifiers),
            ToolKind::Circle => self.circle_input(hover, pressed, modifiers, false),
            ToolKind::Polygon => self.circle_input(hover, pressed, modifiers, true),
            ToolKind::Arc => self.arc_input(hover, pressed, modifiers),
            ToolKind::PushPull => self.pushpull_input(hover, pressed, modifiers),
            ToolKind::Move => self.move_input(hover, pressed, released, moved_far, modifiers),
            ToolKind::Rotate => self.rotate_input(hover, pressed, modifiers),
            ToolKind::Scale => self.scale_input(response, hover, pressed, released, moved_far, modifiers),
            ToolKind::Paint => self.paint_input(hover, pressed, modifiers),
            ToolKind::Eraser => self.eraser_input(hover, pressed),
            ToolKind::Tape => self.tape_input(hover, pressed, modifiers),
            ToolKind::Orbit | ToolKind::Pan | ToolKind::Zoom => {
                // LMB camera handled via drag in viewport_update
            }
            ToolKind::Place => self.place_input(hover, pressed),
        }
    }

    // ------------------------------ Select ------------------------------

    fn select_input(&mut self, response: &egui::Response, hover: &Inference, pressed: bool, mods: egui::Modifiers) {
        if pressed {
            let p = response.interact_pointer_pos().unwrap_or(egui::Pos2::ZERO);
            self.states.select.drag_from = Some(p);
            self.states.select.dragging = true;
            if let Some(t) = hover.target {
                if mods.shift || mods.ctrl {
                    if !self.selection.remove(&t) {
                        self.selection.insert(t);
                    }
                } else {
                    self.selection.clear();
                    self.selection.insert(t);
                }
            } else if !mods.shift && !mods.ctrl {
                self.selection.clear();
            }
        }
        if response.drag_stopped_by(egui::PointerButton::Primary) {
            let from = self.states.select.drag_from;
            let to = response.interact_pointer_pos();
            if let (Some(a), Some(b)) = (from, to) {
                if a.distance(b) > 4.0 {
                    self.rubber_select(a, b, mods.shift || mods.ctrl);
                }
            }
            self.states.select.dragging = false;
            self.states.select.drag_from = None;
        }
        // double click opens a group / component
        if response.double_clicked() {
            if let Some(EntRef::Instance(id)) = hover.target {
                self.open_instance(id);
            }
        }
    }

    fn rubber_select(&mut self, a: egui::Pos2, b: egui::Pos2, additive: bool) {
        let rect = egui::Rect::from_two_pos(a, b);
        let crossing = b.x < a.x; // right-to-left = crossing select
        if !additive {
            self.selection.clear();
        }
        let cam = self.camera.clone();
        let size = (self.viewport_rect.width(), self.viewport_rect.height());
        let mut picked: Vec<EntRef> = Vec::new();
        // edges
        let ctx = self.edit_ctx().clone();
        for (i, e) in ctx.edges.iter().enumerate() {
            if let Some(e) = e {
                let (Some(va), Some(vb)) = (ctx.vert(e.a), ctx.vert(e.b)) else { continue };
                let (Some(pa), Some(pb)) = (cam.project(va, size), cam.project(vb, size)) else { continue };
                let pmin = egui::Pos2::new(pa.0.min(pb.0), pa.1.min(pb.1));
                let pmax = egui::Pos2::new(pa.0.max(pb.0), pa.1.max(pb.1));
                let er = egui::Rect::from_min_max(pmin, pmax);
                if sel_test(er, &rect, crossing) {
                    picked.push(EntRef::Edge(i));
                }
            }
        }
        for (i, f) in ctx.faces.iter().enumerate() {
            if let Some(f) = f {
                let Some(l) = f.loops.first() else { continue };
                let mut pmin = egui::Pos2::new(f32::MAX, f32::MAX);
                let mut pmax = egui::Pos2::new(f32::MIN, f32::MIN);
                let mut ok = true;
                for vid in l {
                    let Some(v) = ctx.vert(*vid) else { continue };
                    let Some(p) = cam.project(v, size) else { ok = false; break };
                    pmin = pmin.min(egui::pos2(p.0, p.1));
                    pmax = pmax.max(egui::pos2(p.0, p.1));
                }
                if ok && sel_test(egui::Rect::from_min_max(pmin, pmax), &rect, crossing) {
                    picked.push(EntRef::Face(i));
                }
            }
        }
        for (i, inst) in ctx.instances.iter().enumerate() {
            if inst.is_some() {
                let bb = self.instance_bbox_in_edit(i);
                if let Some((mn, mx)) = bb {
                    let mut pmin = egui::Pos2::new(f32::MAX, f32::MAX);
                    let mut pmax = egui::Pos2::new(f32::MIN, f32::MIN);
                    let mut ok = true;
                    for p in crate::model::model_box_corners(mn, mx) {
                        let Some(s) = cam.project(p, size) else { ok = false; break };
                        pmin = pmin.min(egui::pos2(s.0, s.1));
                        pmax = pmax.max(egui::pos2(s.0, s.1));
                    }
                    if ok && sel_test(egui::Rect::from_min_max(pmin, pmax), &rect, crossing) {
                        picked.push(EntRef::Instance(i));
                    }
                }
            }
        }
        for e in picked {
            self.selection.insert(e);
        }
    }

    // ------------------------------ Line --------------------------------

    fn line_input(&mut self, hover: &Inference, pressed: bool, released: bool, moved_far: bool, mods: egui::Modifiers) {
        if self.states.line.start.is_none() {
            if pressed {
                self.states.line.start = Some(hover.pos);
                self.states.line.axis_lock = None;
                self.states.line.dir_lock = None;
                self.set_status("Pick the end point".into());
            }
            return;
        }
        let start = self.states.line.start.unwrap();
        // axis / direction lock
        if let Some(key) = self.consume_arrow_key() {
            self.states.line.axis_lock = match key {
                egui::Key::ArrowRight => Some(AxisDir::X),
                egui::Key::ArrowLeft => Some(AxisDir::Y),
                egui::Key::ArrowUp => Some(AxisDir::Z),
                _ => self.states.line.axis_lock,
            };
        }
        if mods.shift && self.states.line.axis_lock.is_none() {
            let d = hover.pos.sub(start);
            if d.length() > 1e-6 {
                self.states.line.dir_lock = Some(d.normalized());
            }
        } else {
            self.states.line.dir_lock = None;
        }
        let end = self.line_locked_end(start, hover);
        let commit = pressed || (released && moved_far);
        if commit {
            self.commit_line_segment(start, end);
            self.states.line.start = Some(end);
            self.states.line.axis_lock = None;
            self.states.line.dir_lock = None;
        }
    }

    fn line_locked_end(&self, start: Vec3, hover: &Inference) -> Vec3 {
        let st = &self.states.line;
        if let Some(ax) = st.axis_lock {
            return snap_to_axis(start, hover.pos, ax);
        }
        if let Some(d) = st.dir_lock {
            let v = hover.pos.sub(start).dot(d);
            return start.add(d.scale(v));
        }
        hover.pos
    }

    /// Create the drawn edge (with welding / edge splitting / face closing).
    fn commit_line_segment(&mut self, start: Vec3, end: Vec3) -> bool {
        let hover = self.hover_snapshot();
        if start.distance(end) < 1e-4 {
            return true;
        }
        self.push_undo();
        let vid_a = self.weld_point(start, hover.as_ref().map(|h| h.kind));
        let vid_b = self.weld_point(end, None);
        // split a face whose boundary contains both endpoints
        let (mut new_faces, mut new_face) = (None, None);
        {
            let ctx = self.edit_ctx();
            for (fi, f) in ctx.faces.iter().enumerate() {
                if let Some(f) = f {
                    let l = f.loops.first().cloned().unwrap_or_default();
                    if l.contains(&vid_a) && l.contains(&vid_b) {
                        new_face = Some(fi);
                        break;
                    }
                }
            }
        }
        if let Some(fi) = new_face {
            let ctx = self.edit_ctx_mut();
            new_faces = ctx.split_face_by_vertices(fi, vid_a, vid_b);
        }
        let _ = new_faces;
        // add the edge
        {
            let ctx = self.edit_ctx_mut();
            ctx.add_edge(vid_a, vid_b);
        }
        // chain face creation
        {
            let chain_len = self.states.line.chain.len();
            let last = self.states.line.chain.last().copied();
            let chain_start = self.states.line.chain_start;
            if last != Some(vid_a) || chain_len == 0 {
                self.states.line.chain.clear();
                self.states.line.chain_start = Some(vid_a);
                self.states.line.chain.push(vid_a);
            }
            self.states.line.chain.push(vid_b);
            if let Some(cs) = chain_start {
                if vid_b == cs && self.states.line.chain.len() >= 4 {
                    let loop_vids: Vec<usize> =
                        self.states.line.chain[..self.states.line.chain.len() - 1].to_vec();
                    let coplanar = {
                        let ctx = self.edit_ctx();
                        is_loop_coplanar(ctx, &loop_vids)
                    };
                    if coplanar {
                        let mat = self.active_material;
                        let fid = self.edit_ctx_mut().add_face(vec![loop_vids], mat, 0, None);
                        self.selection.clear();
                        self.selection.insert(EntRef::Face(fid));
                        self.states.line.chain.clear();
                        self.states.line.chain_start = None;
                        self.set_status("Face created".into());
                    }
                } else if self.states.line.chain.last() == Some(&cs) && self.states.line.chain.len() > 1 {
                    self.states.line.chain.clear();
                    self.states.line.chain_start = None;
                }
            }
        }
        true
    }

    /// Weld a 3D point into the context: reuse vertex, or split an edge the
    /// point sits on.
    fn weld_point(&mut self, p: Vec3, kind: Option<SnapKind>) -> usize {
        let ctx = self.edit_ctx();
        if let Some(v) = ctx.find_vertex(p) {
            return v;
        }
        // on-edge (incl. midpoint): split the edge
        if let Some(k) = kind {
            if matches!(k, SnapKind::OnEdge | SnapKind::Midpoint) {
                if let Some(id) = self.hover_edge {
                    let e = ctx.edge(id).cloned();
                    if let Some(e) = e {
                        let (Some(a), Some(b)) = (ctx.vert(e.a), ctx.vert(e.b)) else { return self.edit_ctx_mut().add_vertex_weld(p) };
                        let t = {
                            let ab = b.sub(a);
                            let len2 = ab.length2();
                            if len2 < 1e-12 { 0.5 } else { p.sub(a).dot(ab) / len2 }
                        };
                        if let Some(v) = self.edit_ctx_mut().split_edge_at(id, t) {
                            return v;
                        }
                    }
                }
            }
        }
        self.edit_ctx_mut().add_vertex_weld(p)
    }

    // ------------------------------ Rectangle ---------------------------

    fn rect_input(&mut self, hover: &Inference, pressed: bool, _mods: egui::Modifiers) {
        if self.states.rect.anchor.is_none() {
            if pressed {
                self.states.rect.anchor = Some(hover.pos);
                let (p, n) = if let SnapKind::OnFace = hover.kind {
                    (hover.plane.0, hover.plane.1)
                } else {
                    (hover.pos, Vec3::Z)
                };
                self.states.rect.plane_p = p;
                self.states.rect.plane_n = n;
                self.set_status("Pick the opposite corner".into());
            }
            return;
        }
        if pressed {
            let anchor = self.states.rect.anchor.unwrap();
            let n = self.states.rect.plane_n;
            let (u, v) = crate::math::plane_basis(n);
            let rel = hover.pos.sub(anchor);
            let (mut w, mut h) = (rel.dot(u).abs(), rel.dot(v).abs());
            if let Some((ew, eh)) = self.states.rect.dims {
                (w, h) = (ew.abs(), eh.abs());
            }
            self.states.rect.anchor = None;
            self.states.rect.dims = None;
            self.commit_rect(anchor, u, v, w, h);
        }
    }

    fn commit_rect(&mut self, anchor: Vec3, u: Vec3, v: Vec3, w: f32, h: f32) {
        if w < 1e-4 || h < 1e-4 {
            return;
        }
        self.push_undo();
        let mat = self.active_material;
        let ctx = self.edit_ctx_mut();
        let p0 = ctx.add_vertex_weld(anchor);
        let p1 = ctx.add_vertex_weld(anchor.add(u.scale(w)));
        let p2 = ctx.add_vertex_weld(anchor.add(u.scale(w)).add(v.scale(h)));
        let p3 = ctx.add_vertex_weld(anchor.add(v.scale(h)));
        ctx.add_edge(p0, p1);
        ctx.add_edge(p1, p2);
        ctx.add_edge(p2, p3);
        ctx.add_edge(p3, p0);
        let fid = ctx.add_face(vec![vec![p0, p1, p2, p3]], mat, 0, None);
        self.selection.clear();
        self.selection.insert(EntRef::Face(fid));
    }

    // ------------------------------ Circle / Polygon --------------------

    fn circle_input(&mut self, hover: &Inference, pressed: bool, _mods: egui::Modifiers, polygon: bool) {
        let sides = if polygon { self.polygon_sides } else { self.circle_sides };
        if polygon {
            self.states.polygon.sides = sides;
        } else {
            self.states.circle.sides = sides;
        }
        let has_center = if polygon { self.states.polygon.center.is_some() } else { self.states.circle.center.is_some() };
        if !has_center {
            if pressed {
                let (p, n) = if let SnapKind::OnFace = hover.kind {
                    (hover.plane.0, hover.plane.1)
                } else {
                    (hover.pos, Vec3::Z)
                };
                if polygon {
                    self.states.polygon.center = Some(hover.pos);
                    self.states.polygon.plane_p = p;
                    self.states.polygon.plane_n = n;
                } else {
                    self.states.circle.center = Some(hover.pos);
                    self.states.circle.plane_p = p;
                    self.states.circle.plane_n = n;
                }
                self.set_status("Set the radius".into());
            }
            return;
        }
        if pressed {
            let (c, n, r_over) = if polygon {
                let st = &self.states.polygon;
                (st.center.unwrap(), st.plane_n, st.radius)
            } else {
                let st = &self.states.circle;
                (st.center.unwrap(), st.plane_n, st.radius)
            };
            let (u, v) = crate::math::plane_basis(n);
            let rel = hover.pos.sub(c);
            let mut r = (rel.dot(u).powi(2) + rel.dot(v).powi(2)).sqrt();
            if let Some(er) = r_over {
                r = er.abs();
            }
            if polygon {
                self.states.polygon.center = None;
                self.states.polygon.radius = None;
            } else {
                self.states.circle.center = None;
                self.states.circle.radius = None;
            }
            if r > 1e-4 {
                self.commit_circle(c, n, u, v, r, sides, polygon);
            }
        }
    }

    fn commit_circle(&mut self, c: Vec3, n: Vec3, u: Vec3, v: Vec3, r: f32, sides: u32, _polygon: bool) {
        self.push_undo();
        let mat = self.active_material;
        let ctx = self.edit_ctx_mut();
        let mut vids = Vec::with_capacity(sides as usize);
        for k in 0..sides {
            let ang = (k as f32) * std::f32::consts::TAU / (sides as f32);
            let p = c.add(u.scale(r * ang.cos())).add(v.scale(r * ang.sin()));
            vids.push(ctx.add_vertex_weld(p));
        }
        for k in 0..sides {
            let _ = ctx.add_edge(vids[k as usize], vids[((k + 1) % sides) as usize]);
        }
        // orient the loop so the normal matches the drawing plane normal
        let fid = ctx.add_face(vec![vids.clone()], mat, 0, Some(c));
        let normal_ok = {
            let f = ctx.face(fid).unwrap();
            let fn_ = ctx.face_normal(f);
            fn_.dot(n) >= 0.0
        };
        if !normal_ok {
            ctx.faces[fid].as_mut().unwrap().loops[0].reverse();
        }
        self.selection.clear();
        self.selection.insert(EntRef::Face(fid));
    }

    // ------------------------------ Arc ----------------------------------

    fn arc_input(&mut self, hover: &Inference, pressed: bool, _mods: egui::Modifiers) {
        if self.states.arc.center.is_none() {
            if pressed {
                let (p, n) = if let SnapKind::OnFace = hover.kind {
                    (hover.plane.0, hover.plane.1)
                } else {
                    (hover.pos, Vec3::Z)
                };
                self.states.arc.center = Some(hover.pos);
                self.states.arc.plane_p = p;
                self.states.arc.plane_n = n;
                self.set_status("Set the start angle".into());
            }
            return;
        }
        let c = self.states.arc.center.unwrap();
        let n = self.states.arc.plane_n;
        let (u, v) = crate::math::plane_basis(n);
        let rel = hover.pos.sub(c);
        let ang = rel.dot(u).atan2(rel.dot(v));
        let rad = (rel.dot(u).powi(2) + rel.dot(v).powi(2)).sqrt();
        if self.states.arc.start_angle.is_none() {
            if pressed {
                self.states.arc.start_angle = Some(ang);
                self.states.arc.radius = Some(rad);
                self.set_status("Sweep the arc, click to finish".into());
            }
            return;
        }
        if pressed {
            let s0 = self.states.arc.start_angle.unwrap();
            let r = self.states.arc.radius.unwrap_or(rad).abs();
            let sides = self.states.arc.sides.max(2);
            let mut sweep = ang - s0;
            while sweep <= 0.0 {
                sweep += std::f32::consts::TAU;
            }
            if sweep < 1e-3 {
                sweep = std::f32::consts::TAU;
            }
            self.states.arc.center = None;
            self.states.arc.start_angle = None;
            self.states.arc.radius = None;
            self.commit_arc(c, u, v, s0, sweep, r, sides);
        }
    }

    fn commit_arc(&mut self, c: Vec3, u: Vec3, v: Vec3, s0: f32, sweep: f32, r: f32, sides: u32) {
        if r < 1e-4 {
            return;
        }
        self.push_undo();
        let ctx = self.edit_ctx_mut();
        let steps = ((sides as f32) * (sweep / std::f32::consts::TAU)).max(2.0).ceil() as usize;
        let mut prev: Option<usize> = None;
        let mut first: Option<usize> = None;
        for k in 0..=steps {
            let t = s0 + sweep * (k as f32 / steps as f32);
            let p = c.add(u.scale(r * t.cos())).add(v.scale(r * t.sin()));
            let vid = ctx.add_vertex_weld(p);
            if let Some(pv) = prev {
                if let Some(e) = ctx.add_edge(pv, vid) {
                    if let Some(x) = ctx.edges.get_mut(e) {
                        if let Some(x) = x {
                            x.soft = true;
                        }
                    }
                }
            } else {
                first = Some(vid);
            }
            prev = Some(vid);
        }
        let _ = first;
    }

    // ------------------------------ Push/Pull ----------------------------

    fn pushpull_input(&mut self, hover: &Inference, pressed: bool, mods: egui::Modifiers) {
        if self.states.pushpull.face.is_none() {
            if pressed {
                if let Some(EntRef::Face(f)) = hover.target {
                    self.states.pushpull.face = Some(f);
                    self.states.pushpull.keep = mods.ctrl;
                    self.states.pushpull.dist = 0.0;
                    self.set_status("Move to extrude, click to finish (Ctrl = new face)".into());
                }
            }
            return;
        }
        let fid = self.states.pushpull.face.unwrap();
        // preview distance from the face plane
        let (n, p0) = {
            let ctx = self.edit_ctx();
            let f = ctx.face(fid);
            match f {
                Some(f) => (ctx.face_normal(f), ctx.face_center(f)),
                None => {
                    self.states.pushpull.face = None;
                    return;
                }
            }
        };
        if let Some(ray) = self.hover_ray() {
            if let Some(t) = crate::math::ray_plane(&ray, p0, n) {
                self.states.pushpull.dist = ray.point_at(t).sub(p0).dot(n);
            }
        }
        if pressed {
            let d = if mods.ctrl { -self.states.pushpull.dist } else { self.states.pushpull.dist };
            self.states.pushpull.face = None;
            if d.abs() > 1e-4 {
                self.commit_pushpull(fid, d, mods.ctrl);
                self.last_pp = d;
            }
        }
    }

    fn commit_pushpull(&mut self, fid: usize, d: f32, keep: bool) {
        self.push_undo();
        let mat = self.active_material;
        let ctx = self.edit_ctx_mut();
        let top = ctx.extrude_face(fid, d, keep, mat);
        if let Some(t) = top {
            self.selection.clear();
            self.selection.insert(EntRef::Face(t));
        }
    }

    pub fn pushpull_repeat(&mut self) {
        // double-click on a face repeats the last distance
        let Some(EntRef::Face(fid)) = self.hover.as_ref().and_then(|h| h.target) else {
            return;
        };
        if self.last_pp.abs() < 1e-4 {
            return;
        }
        self.commit_pushpull(fid, self.last_pp, false);
    }

    // ------------------------------ Move ---------------------------------

    fn move_input(&mut self, hover: &Inference, pressed: bool, released: bool, moved_far: bool, mods: egui::Modifiers) {
        if self.states.r#move.from.is_none() {
            if pressed {
                // nothing selected: click-drag selects & grabs
                if self.selection.is_empty() {
                    if let Some(t) = hover.target {
                        self.selection.insert(t);
                    }
                }
                if !self.selection.is_empty() {
                    self.states.r#move.from = Some(hover.pos);
                    self.states.r#move.grab_vertex = None;
                    self.states.r#move.armed = false;
                    self.states.r#move.copy = mods.ctrl;
                    // direct vertex grab for stretching
                    if let Some(EntRef::Vertex(vid)) = hover.target {
                        self.states.r#move.grab_vertex = Some(vid);
                    } else if let Some(EntRef::Edge(ei)) = hover.target {
                        // grab the nearest endpoint of the edge
                        let ctx = self.edit_ctx();
                        if let Some(e) = ctx.edge(ei) {
                            let da = hover.pos.distance(ctx.vert(e.a).unwrap_or(Vec3::ZERO));
                            let db = hover.pos.distance(ctx.vert(e.b).unwrap_or(Vec3::ZERO));
                            self.states.r#move.grab_vertex = Some(if da <= db { e.a } else { e.b });
                        }
                    }
                    self.set_status("Move, then click to place (Ctrl = copy)".into());
                }
            }
            return;
        }
        let from = self.states.r#move.from.unwrap();
        if let Some(key) = self.consume_arrow_key() {
            self.states.r#move.axis_lock = match key {
                egui::Key::ArrowRight => Some(AxisDir::X),
                egui::Key::ArrowLeft => Some(AxisDir::Y),
                egui::Key::ArrowUp => Some(AxisDir::Z),
                _ => self.states.r#move.axis_lock,
            };
        }
        let mut end = hover.pos;
        if let Some(ax) = self.states.r#move.axis_lock {
            end = snap_to_axis(from, end, ax);
        }
        let armed = self.states.r#move.armed;
        let commit = (pressed && armed) || (released && moved_far);
        if commit {
            self.states.r#move.from = None;
            self.states.r#move.axis_lock = None;
            self.states.r#move.grab_vertex = None;
            self.states.r#move.armed = false;
            let off = end.sub(from);
            if off.length() > 1e-5 {
                self.commit_move(from, end, mods.ctrl);
            }
        } else if released {
            // click-click mode: arm after the first click
            self.states.r#move.armed = true;
        }
    }

    fn commit_move(&mut self, from: Vec3, to: Vec3, copy: bool) {
        let off = to.sub(from);
        self.push_undo();
        if copy {
            let cloned: Vec<EntRef> = self.duplicate_selection();
            self.selection.clear();
            for c in cloned {
                self.selection.insert(c);
            }
        }
        // vertex grab = stretch that single vertex
        let grab = self.states.r#move.grab_vertex;
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let ctx = self.edit_ctx_mut();
        if let Some(vid) = grab {
            if let Some(p) = ctx.vert(vid) {
                ctx.vertices[vid] = Some(p.add(off));
            }
            return;
        }
        for e in &sel {
            match e {
                EntRef::Vertex(v) => {
                    if let Some(p) = ctx.vert(*v) {
                        ctx.vertices[*v] = Some(p.add(off));
                    }
                }
                EntRef::Edge(i) => {
                    if let Some(ed) = ctx.edges.get(*i).and_then(|x| x.as_ref()).cloned() {
                        for v in [ed.a, ed.b] {
                            if let Some(p) = ctx.vert(v) {
                                ctx.vertices[v] = Some(p.add(off));
                            }
                        }
                    }
                }
                EntRef::Face(i) => {
                    if let Some(f) = ctx.faces.get(*i).and_then(|x| x.as_ref()).cloned() {
                        for l in &f.loops {
                            for v in l {
                                if let Some(p) = ctx.vert(*v) {
                                    ctx.vertices[*v] = Some(p.add(off));
                                }
                            }
                        }
                    }
                }
                EntRef::Instance(i) => {
                    if let Some(inst) = ctx.instances.get_mut(*i).and_then(|x| x.as_mut()) {
                        let t = inst.transform();
                        *inst.transform_mut() = Mat4::translation(off).mul_mat(&t);
                    }
                }
                EntRef::Guide(_) => {}
            }
        }
        // guides move too
        for e in &sel {
            if let EntRef::Guide(i) = e {
                if let Some(Some(g)) = ctx.guides.get_mut(*i) {
                    match g {
                        Guide::Line { point, .. } => *point = point.add(off),
                        Guide::Point { pos } => *pos = pos.add(off),
                    }
                }
            }
        }
    }

    // ------------------------------ Rotate -------------------------------

    fn rotate_input(&mut self, hover: &Inference, pressed: bool, mods: egui::Modifiers) {
        if self.states.rotate.center.is_none() {
            if pressed {
                self.states.rotate.center = Some(hover.pos);
                self.states.rotate.axis = if let SnapKind::OnFace = hover.kind {
                    hover.plane.1
                } else {
                    let eye = self.camera.eye();
                    eye.sub(hover.pos).normalized()
                };
                self.states.rotate.copy = mods.ctrl;
                self.set_status("Pick the base angle".into());
            }
            return;
        }
        let c = self.states.rotate.center.unwrap();
        if self.states.rotate.base.is_none() {
            if pressed {
                self.states.rotate.base = Some(hover.pos);
                self.set_status("Rotate, click to apply (Ctrl = copy)".into());
            }
            return;
        }
        if pressed {
            let b = self.states.rotate.base.unwrap();
            let a1 = hover.pos.sub(c);
            let a0 = b.sub(c);
            let axis = self.states.rotate.axis.normalized();
            let mut ang = signed_angle(a0, a1, axis);
            if let Some(a) = self.pending_vcb_angle {
                ang = a.to_radians();
            }
            self.states.rotate.center = None;
            self.states.rotate.base = None;
            self.pending_vcb_angle = None;
            self.commit_rotate(c, axis, ang, self.states.rotate.copy || mods.ctrl);
        }
    }

    fn commit_rotate(&mut self, c: Vec3, axis: Vec3, ang: f32, copy: bool) {
        if self.selection.is_empty() {
            return;
        }
        self.push_undo();
        if copy {
            let cloned: Vec<EntRef> = self.duplicate_selection();
            self.selection.clear();
            for e in cloned {
                self.selection.insert(e);
            }
        }
        let rot = Mat4::rotation_axis(axis, ang);
        let pivot = Mat4::translation(c).mul_mat(&rot).mul_mat(&Mat4::translation(c.scale(-1.0)));
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let ctx = self.edit_ctx_mut();
        let mut vids: Vec<usize> = Vec::new();
        for e in &sel {
            match e {
                EntRef::Vertex(v) => vids.push(*v),
                EntRef::Edge(i) => {
                    if let Some(ed) = ctx.edges.get(*i).and_then(|x| x.as_ref()).cloned() {
                        vids.push(ed.a);
                        vids.push(ed.b);
                    }
                }
                EntRef::Face(i) => {
                    if let Some(f) = ctx.faces.get(*i).and_then(|x| x.as_ref()).cloned() {
                        for l in &f.loops {
                            vids.extend(l.iter().copied());
                        }
                    }
                }
                EntRef::Instance(i) => {
                    if let Some(inst) = ctx.instances.get_mut(*i).and_then(|x| x.as_mut()) {
                        let t = inst.transform();
                        *inst.transform_mut() = pivot.mul_mat(&t);
                    }
                }
                EntRef::Guide(_) => {}
            }
        }
        for v in vids {
            if let Some(p) = ctx.vert(v) {
                ctx.vertices[v] = Some(pivot.transform_point(p));
            }
        }
    }

    // ------------------------------ Scale --------------------------------

    fn scale_input(&mut self, response: &egui::Response, hover: &Inference, pressed: bool, released: bool, moved_far: bool, mods: egui::Modifiers) {
        let _ = hover;
        let bb = self.selection_bbox();
        let Some((mn, mx)) = bb else {
            if pressed {
                self.set_status("Select something to scale".into());
            }
            return;
        };
        if self.states.scale.handle.is_none() {
            if pressed {
                if let Some(p) = response.interact_pointer_pos() {
                    if let Some(h) = self.pick_scale_handle(p, mn, mx) {
                        self.states.scale.handle = Some(h);
                        self.states.scale.start_bbox = Some((mn, mx));
                        self.states.scale.about_center = mods.ctrl;
                        self.set_status("Move, click to finish. Ctrl = about center".into());
                    }
                }
            }
            return;
        }
        let armed = self.states.scale.armed;
        let commit = (pressed && armed) || (released && moved_far);
        if commit {
            let h = self.states.scale.handle.unwrap();
            let (mn0, mx0) = self.states.scale.start_bbox.unwrap_or((mn, mx));
            let about_center = self.states.scale.about_center;
            let f = self.current_scale_factor(h, mn0, mx0, about_center);
            self.states.scale.handle = None;
            self.states.scale.armed = false;
            self.commit_scale(mn0, mx0, h, f, about_center);
        } else if released {
            self.states.scale.armed = true;
        }
    }

    pub fn pick_scale_handle(&self, p: egui::Pos2, mn: Vec3, mx: Vec3) -> Option<ScaleHandle> {
        let cam = &self.camera;
        let size = (self.viewport_rect.width(), self.viewport_rect.height());
        let mut best: Option<(f32, ScaleHandle)> = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    let pos = Vec3::new(
                        if dx < 0 { mn.x } else if dx > 0 { mx.x } else { (mn.x + mx.x) * 0.5 },
                        if dy < 0 { mn.y } else if dy > 0 { mx.y } else { (mn.y + mx.y) * 0.5 },
                        if dz < 0 { mn.z } else if dz > 0 { mx.z } else { (mn.z + mx.z) * 0.5 },
                    );
                    let Some(s) = cam.project(pos, size) else { continue };
                    let sp = egui::pos2(s.0, s.1);
                    let d = p.distance(sp);
                    if best.as_ref().map(|(bd, _)| d < *bd).unwrap_or(true) {
                        best = Some((d, ScaleHandle { dx: dx as i8, dy: dy as i8, dz: dz as i8 }));
                    }
                }
            }
        }
        best.filter(|(d, _)| *d < 14.0).map(|(_, h)| h)
    }

    pub fn current_scale_factor(&self, h: ScaleHandle, mn: Vec3, mx: Vec3, about_center: bool) -> (f32, f32, f32) {
        let Some(hover) = &self.hover else { return (1.0, 1.0, 1.0) };
        let p = hover.pos;
        let c = mn.lerp(mx, 0.5);
        let mut fx = 1.0;
        let mut fy = 1.0;
        let mut fz = 1.0;
        if h.dx != 0 {
            let anchor_x = if about_center { c.x } else if h.dx < 0 { mx.x } else { mn.x };
            let span = (mx.x - mn.x).abs().max(1e-4);
            fx = if h.dx < 0 { (anchor_x - p.x) / span } else { (p.x - anchor_x) / span };
            if !about_center {
                fx = -fx;
            }
            fx = fx.max(0.0).min(100.0);
            if fx.is_finite() == false { fx = 1.0; }
        }
        if h.dy != 0 {
            let anchor_y = if about_center { c.y } else if h.dy < 0 { mx.y } else { mn.y };
            let span = (mx.y - mn.y).abs().max(1e-4);
            fy = if h.dy < 0 { (anchor_y - p.y) / span } else { (p.y - anchor_y) / span };
            if !about_center {
                fy = -fy;
            }
            fy = fy.max(0.0).min(100.0);
            if fy.is_finite() == false { fy = 1.0; }
        }
        if h.dz != 0 {
            let anchor_z = if about_center { c.z } else if h.dz < 0 { mx.z } else { mn.z };
            let span = (mx.z - mn.z).abs().max(1e-4);
            fz = if h.dz < 0 { (anchor_z - p.z) / span } else { (p.z - anchor_z) / span };
            if !about_center {
                fz = -fz;
            }
            fz = fz.max(0.0).min(100.0);
            if fz.is_finite() == false { fz = 1.0; }
        }
        (fx, fy, fz)
    }

    fn commit_scale(&mut self, mn: Vec3, mx: Vec3, h: ScaleHandle, f: (f32, f32, f32), about_center: bool) {
        let c = mn.lerp(mx, 0.5);
        self.push_undo();
        // build scale matrix about the anchor
        let anchor = if about_center { c } else { Vec3::new(
            if h.dx < 0 { mx.x } else if h.dx > 0 { mn.x } else { c.x },
            if h.dy < 0 { mx.y } else if h.dy > 0 { mn.y } else { c.y },
            if h.dz < 0 { mx.z } else if h.dz > 0 { mn.z } else { c.z },
        ) };
        let sx = if h.dx != 0 { f.0 } else { 1.0 };
        let sy = if h.dy != 0 { f.1 } else { 1.0 };
        let sz = if h.dz != 0 { f.2 } else { 1.0 };
        let m = Mat4::translation(anchor)
            .mul_mat(&Mat4::scaling(Vec3::new(sx, sy, sz)))
            .mul_mat(&Mat4::translation(anchor.scale(-1.0)));
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let ctx = self.edit_ctx_mut();
        let mut vids: Vec<usize> = Vec::new();
        for e in &sel {
            match e {
                EntRef::Vertex(v) => vids.push(*v),
                EntRef::Edge(i) => {
                    if let Some(ed) = ctx.edges.get(*i).and_then(|x| x.as_ref()).cloned() {
                        vids.push(ed.a);
                        vids.push(ed.b);
                    }
                }
                EntRef::Face(i) => {
                    if let Some(fce) = ctx.faces.get(*i).and_then(|x| x.as_ref()).cloned() {
                        for l in &fce.loops {
                            vids.extend(l.iter().copied());
                        }
                    }
                }
                EntRef::Instance(i) => {
                    if let Some(inst) = ctx.instances.get_mut(*i).and_then(|x| x.as_mut()) {
                        let t = inst.transform();
                        *inst.transform_mut() = m.mul_mat(&t);
                    }
                }
                EntRef::Guide(_) => {}
            }
        }
        for v in vids {
            if let Some(p) = ctx.vert(v) {
                ctx.vertices[v] = Some(m.transform_point(p));
            }
        }
    }

    // ------------------------------ Paint --------------------------------

    fn paint_input(&mut self, hover: &Inference, pressed: bool, mods: egui::Modifiers) {
        if !pressed {
            return;
        }
        if let Some(EntRef::Face(fid)) = hover.target {
            self.push_undo();
            if mods.alt {
                // eyedropper
                if let Some(f) = self.edit_ctx().face(fid) {
                    self.active_material = f.material;
                    self.set_status("Material sampled".into());
                }
            } else {
                let mat = self.active_material;
                let ctx = self.edit_ctx_mut();
                if let Some(f) = ctx.faces.get_mut(fid).and_then(|x| x.as_mut()) {
                    f.material = mat;
                }
            }
        }
    }

    // ------------------------------ Eraser -------------------------------

    fn eraser_input(&mut self, hover: &Inference, pressed: bool) {
        let target = hover.target;
        if pressed && target.is_some() {
            self.erase_hover(target);
        }
        // sweep erase while held: handled via repeated hover erases in viewport_update
        if self.eraser_sweeping && target.is_some() {
            self.erase_hover(target);
        }
    }

    fn erase_hover(&mut self, target: Option<EntRef>) {
        if let Some(t) = target {
            match t {
                EntRef::Face(_) | EntRef::Edge(_) | EntRef::Guide(_) => {
                    self.push_undo();
                    self.edit_ctx_mut().delete_entity(t);
                    self.selection.remove(&t);
                }
                _ => {}
            }
        }
    }

    // ------------------------------ Tape ---------------------------------

    fn tape_input(&mut self, hover: &Inference, pressed: bool, mods: egui::Modifiers) {
        if self.states.tape.from.is_none() {
            if pressed {
                self.states.tape.from = Some(hover.pos);
                self.states.tape.measure_only = mods.ctrl;
                self.states.tape.along = None;
                if let Some(EntRef::Edge(ei)) = hover.target {
                    let ctx = self.edit_ctx();
                    if let Some(e) = ctx.edge(ei) {
                        let a = ctx.vert(e.a).unwrap_or(Vec3::ZERO);
                        let b = ctx.vert(e.b).unwrap_or(Vec3::ZERO);
                        if b.sub(a).length() > 1e-9 {
                            self.states.tape.along = Some(b.sub(a).normalized());
                        }
                    }
                }
                self.set_status("Drag along a direction, click to create the guide".into());
            }
            return;
        }
        if pressed {
            let from = self.states.tape.from.unwrap();
            let had_along = self.states.tape.along.is_some();
            let along = self.states.tape.along.unwrap_or_else(|| hover.pos.sub(from).normalized());
            self.states.tape.from = None;
            self.states.tape.along = None;
            if along.length() > 1e-9 {
                self.push_undo();
                let measure_only = self.states.tape.measure_only;
                let ctx = self.edit_ctx_mut();
                if measure_only {
                    let d = hover.pos.distance(from);
                    self.set_status(format!("Measured: {}", fmt_len(d)));
                } else if !had_along && hover.pos.distance(from) < 1e-3 {
                    ctx.guides.push(Some(Guide::Point { pos: from }));
                } else {
                    ctx.guides.push(Some(Guide::Line { point: from, dir: along }));
                }
            }
        }
    }

    // ------------------------------ Place --------------------------------

    fn place_input(&mut self, hover: &Inference, pressed: bool) {
        if !pressed {
            return;
        }
        let Some(def) = self.place_def.clone() else {
            self.set_tool(ToolKind::Select);
            return;
        };
        self.push_undo();
        let pos = hover.pos;
        let ctx = self.edit_ctx_mut();
        let name = format!("Inst {}", ctx.instances.len() + 1);
        let count = ctx.instances.iter().flatten().filter(|i| matches!(i, Instance::Component { def: d, .. } if *d == def)).count();
        let _ = count;
        ctx.instances.push(Some(Instance::Component {
            name,
            def,
            transform: Mat4::translation(pos),
        }));
    }

    // ------------------------------ VCB ----------------------------------

    pub fn commit_vcb(&mut self) {
        let text = self.vcb.clone();
        let Some(v) = parse_vcb(&text) else {
            return;
        };
        match self.tool {
            ToolKind::Line => {
                if let (Some(start), VcbValue::Length(l)) = (self.states.line.start, v) {
                    let hover = self.hover_snapshot();
                    let end = self.line_locked_end(start, hover.as_ref().unwrap_or(&Inference {
                        pos: start.add(Vec3::X),
                        kind: SnapKind::Free,
                        target: None,
                        plane: (start, Vec3::Z),
                    }));
                    let d = end.sub(start);
                    if d.length() > 1e-6 {
                        let end = start.add(d.normalized().scale(l));
                        self.commit_line_segment(start, end);
                        self.states.line.start = Some(end);
                    }
                }
            }
            ToolKind::Rect => match v {
                VcbValue::Dim2(a, b) => self.states.rect.dims = Some((a, b)),
                VcbValue::Length(l) => self.states.rect.dims = Some((l, l)),
                _ => {}
            },
            ToolKind::Circle => match v {
                VcbValue::Length(r) => self.states.circle.radius = Some(r),
                VcbValue::Sides(n) => self.circle_sides = n,
                _ => {}
            },
            ToolKind::Polygon => match v {
                VcbValue::Length(r) => self.states.polygon.radius = Some(r),
                VcbValue::Sides(n) => self.polygon_sides = n,
                _ => {}
            },
            ToolKind::Arc => match v {
                VcbValue::Length(r) => self.states.arc.radius = Some(r),
                VcbValue::Sides(n) => self.states.arc.sides = n,
                VcbValue::Angle(a) => {
                    self.pending_vcb_angle = Some(a);
                }
                _ => {}
            },
            ToolKind::PushPull => {
                if let (Some(fid), VcbValue::Length(d)) = (self.states.pushpull.face, v) {
                    self.commit_pushpull(fid, d, self.states.pushpull.keep);
                    self.last_pp = d;
                    self.states.pushpull.face = None;
                } else if let VcbValue::Length(d) = v {
                    // apply directly to hovered face
                    if let Some(EntRef::Face(fid)) = self.hover.as_ref().and_then(|h| h.target) {
                        self.commit_pushpull(fid, d, false);
                        self.last_pp = d;
                    }
                }
            }
            ToolKind::Move => {
                if let (Some(from), VcbValue::Length(l)) = (self.states.r#move.from, v) {
                    let hover = self.hover_snapshot();
                    let end = hover.map(|h| h.pos).unwrap_or(from);
                    let d = end.sub(from);
                    if d.length() > 1e-6 {
                        let end = from.add(d.normalized().scale(l));
                        self.commit_move(from, end, self.states.r#move.copy);
                        self.states.r#move.from = None;
                    }
                }
            }
            ToolKind::Rotate => {
                if let VcbValue::Angle(a) = v {
                    if let Some(c) = self.states.rotate.center {
                        // rotate by the typed angle about the current axis
                        self.commit_rotate(c, self.states.rotate.axis, a.to_radians(), self.states.rotate.copy);
                        self.states.rotate.center = None;
                        self.states.rotate.base = None;
                    }
                }
            }
            ToolKind::Scale => {
                if let VcbValue::Length(f) = v {
                    let Some((mn, mx)) = self.states.scale.start_bbox.or_else(|| self.selection_bbox()) else { return };
                    let Some(h) = self.states.scale.handle else { return };
                    self.commit_scale(mn, mx, h, (f, f, f), self.states.scale.about_center);
                    self.states.scale.handle = None;
                }
            }
            _ => {}
        }
        self.vcb.clear();
    }

    // ---------------------------------------------------------------------

    fn consume_arrow_key(&mut self) -> Option<egui::Key> {
        let mut hit = None;
        self.pending_arrows.retain(|k| {
            if hit.is_none() {
                hit = Some(*k);
                false
            } else {
                true
            }
        });
        hit
    }
}

fn sel_test(entity: egui::Rect, sel: &egui::Rect, crossing: bool) -> bool {
    if crossing {
        entity.intersects(*sel)
    } else {
        sel.contains_rect(entity)
    }
}

fn signed_angle(a: Vec3, b: Vec3, axis: Vec3) -> f32 {
    let n = axis.normalized();
    let a2 = a.sub(n.scale(a.dot(n))).normalized();
    let b2 = b.sub(n.scale(b.dot(n))).normalized();
    let mut ang = a2.dot(b2).clamp(-1.0, 1.0).acos();
    if n.dot(a2.cross(b2)) < 0.0 {
        ang = -ang;
    }
    ang
}

/// Public re-export of signed_angle for overlay drawing.
pub fn signed_angle_pub(a: Vec3, b: Vec3, axis: Vec3) -> f32 {
    signed_angle(a, b, axis)
}

fn is_loop_coplanar(ctx: &Context, loop_vids: &[usize]) -> bool {
    if loop_vids.len() < 3 {
        return false;
    }
    let pts: Vec<Vec3> = loop_vids.iter().filter_map(|v| ctx.vert(*v)).collect();
    if pts.len() != loop_vids.len() {
        return false;
    }
    // Newell normal
    let mut n = Vec3::ZERO;
    for i in 0..pts.len() {
        let c = pts[i];
        let d = pts[(i + 1) % pts.len()];
        n = n.add(Vec3::new(
            (c.y - d.y) * (c.z + d.z),
            (c.z - d.z) * (c.x + d.x),
            (c.x - d.x) * (c.y + d.y),
        ));
    }
    if n.length() < 1e-9 {
        return false;
    }
    let n = n.normalized();
    let p0 = pts[0];
    pts.iter().all(|p| (p.sub(p0)).dot(n).abs() < 1e-3)
}

/// Ray snapshot for tools that need the current pointer ray.
impl App {
    pub fn hover_ray(&self) -> Option<Ray> {
        self.pointer
            .map(|p| self.camera.unproject_ray((p.x, p.y), (self.viewport_rect.width(), self.viewport_rect.height())))
    }

    pub fn hover_snapshot(&self) -> Option<Inference> {
        self.hover.clone()
    }
}
