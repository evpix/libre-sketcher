//! egui overlay painting on top of the 3D view: snap indicators,
//! tool previews (rubber bands, protractor, scale handles),
//! selection rectangle and axis inference lines.

use crate::app::App;
use crate::math::Vec3;
use crate::model::EntRef;
use crate::pick::{AxisDir, Inference, SnapKind};
use crate::tools::{fmt_dim, fmt_len, ToolKind};
use eframe::egui::{self, Color32, Painter, Pos2, Stroke};

fn c(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

const ENDPOINT: Color32 = Color32::from_rgb(0, 160, 0);
const MIDPOINT: Color32 = Color32::from_rgb(0, 190, 190);
const CENTER: Color32 = Color32::from_rgb(200, 0, 200);
const ON_EDGE: Color32 = Color32::from_rgb(220, 40, 30);
const ON_FACE: Color32 = Color32::from_rgb(40, 100, 200);
const DIM: Color32 = Color32::from_rgb(90, 90, 90);

impl App {
    pub fn paint_tool_overlay(&mut self, painter: &Painter) {
        let Some(hover) = self.hover.clone() else { return };
        let cam = self.camera.clone();
        let vr = self.viewport_rect;
        let to_screen = move |p: Vec3| -> Option<Pos2> {
            cam.project(p, (vr.width(), vr.height()))
                .map(|(x, y)| Pos2::new(x + vr.left(), y + vr.top()))
        };

        self.paint_snap(painter, &hover, &to_screen);
        self.paint_axis_hints(painter, &to_screen);

        match self.tool {
            ToolKind::Select => {
                if self.states.select.dragging {
                    if let (Some(a), Some(cur)) = (self.states.select.drag_from, self.pointer) {
                        let rect = egui::Rect::from_two_pos(a, cur);
                        let crossing = cur.x < a.x;
                        let fill = if crossing {
                            Color32::from_rgba_unmultiplied(60, 120, 220, 28)
                        } else {
                            Color32::from_rgba_unmultiplied(60, 200, 90, 28)
                        };
                        let stroke = if crossing { c(60, 120, 220) } else { c(40, 160, 60) };
                        painter.rect_filled(rect, 0.0, fill);
                        painter.rect_stroke(rect, 0.0, Stroke::new(1.0_f32, stroke), egui::StrokeKind::Middle);
                    }
                }
            }
            ToolKind::Line => {
                if let Some(start) = self.states.line.start {
                    let end = self.line_preview_end(&hover);
                    if let (Some(a), Some(b)) = (to_screen(start), to_screen(end)) {
                        painter.line_segment(
                            [a, b],
                            Stroke::new(1.5_f32, c(40, 90, 160)),
                        );
                        if let Some(ax) = self.states.line.axis_lock {
                            self.paint_axis_line(painter, ax, start, &to_screen);
                        }
                        let d = start.distance(end);
                        self.label(painter, b, &fmt_len(d));
                    }
                }
            }
            ToolKind::Rect => {
                if let Some(anchor) = self.states.rect.anchor {
                    let (u, v) = crate::math::plane_basis(self.states.rect.plane_n);
                    let rel = hover.pos.sub(anchor);
                    let mut w = rel.dot(u);
                    let mut h = rel.dot(v);
                    if let Some((ew, eh)) = self.states.rect.dims {
                        w = ew;
                        h = eh;
                    }
                    let c0 = anchor;
                    let c1 = anchor.add(u.scale(w));
                    let c2 = anchor.add(u.scale(w)).add(v.scale(h));
                    let c3 = anchor.add(v.scale(h));
                    if let (Some(s0), Some(s1), Some(s2), Some(s3)) =
                        (to_screen(c0), to_screen(c1), to_screen(c2), to_screen(c3))
                    {
                        let pts = [s0, s1, s2, s3];
                        let mut closed: Vec<Pos2> = pts.to_vec();
                        closed.push(s0);
                        painter.line(closed, Stroke::new(1.5_f32, c(40, 90, 160)));
                        self.label(painter, s2, &fmt_dim(w.abs(), h.abs()));
                    }
                }
            }
            ToolKind::Circle | ToolKind::Polygon => {
                let st = if self.tool == ToolKind::Polygon { &self.states.polygon } else { &self.states.circle };
                if let Some(center) = st.center {
                    let sides = st.sides.max(3);
                    let (u, v) = crate::math::plane_basis(st.plane_n);
                    let rel = hover.pos.sub(center);
                    let mut r = (rel.dot(u).powi(2) + rel.dot(v).powi(2)).sqrt();
                    if let Some(er) = st.radius {
                        r = er;
                    }
                    let mut pts: Vec<Pos2> = Vec::new();
                    for k in 0..=sides {
                        let ang = (k as f32 % sides as f32) * std::f32::consts::TAU / (sides as f32);
                        let p = center.add(u.scale(r * ang.cos())).add(v.scale(r * ang.sin()));
                        if let Some(s) = to_screen(p) {
                            pts.push(s);
                        }
                    }
                    if pts.len() > 1 {
                        painter.line(pts.clone(), Stroke::new(1.5_f32, c(40, 90, 160)));
                        if let Some(cs) = to_screen(center) {
                            if let Some(first) = pts.first() {
                                painter.line_segment([cs, *first], Stroke::new(1.0_f32, DIM));
                            }
                            self.label(painter, cs, &format!("R = {}", fmt_len(r)));
                        }
                    }
                }
            }
            ToolKind::Arc => {
                let st = &self.states.arc;
                if let Some(center) = st.center {
                    let (u, v) = crate::math::plane_basis(st.plane_n);
                    let rel = hover.pos.sub(center);
                    let ang = rel.dot(u).atan2(rel.dot(v));
                    let rad = (rel.dot(u).powi(2) + rel.dot(v).powi(2)).sqrt();
                    let s0 = st.start_angle;
                    let sweep = s0
                        .map(|s| {
                            let mut sw = ang - s;
                            while sw <= 0.0 {
                                sw += std::f32::consts::TAU;
                            }
                            sw.min(std::f32::consts::TAU)
                        })
                        .unwrap_or(0.4);
                    let from = s0.unwrap_or(ang - sweep * 0.5);
                    let r = st.radius.unwrap_or(rad);
                    let steps = 48;
                    let mut pts: Vec<Pos2> = Vec::new();
                    for k in 0..=steps {
                        let t = from + sweep * (k as f32 / steps as f32);
                        let p = center.add(u.scale(r * t.cos())).add(v.scale(r * t.sin()));
                        if let Some(s) = to_screen(p) {
                            pts.push(s);
                        }
                    }
                    if pts.len() > 1 {
                        painter.line(pts.clone(), Stroke::new(1.5_f32, c(40, 90, 160)));
                    }
                    if let Some(cs) = to_screen(center) {
                        self.label(painter, cs, &format!("R = {}", fmt_len(r)));
                        if let Some(s) = pts.first() {
                            painter.line_segment([cs, *s], Stroke::new(1.0_f32, DIM));
                        }
                        if s0.is_some() {
                            self.label(painter, Pos2::new(cs.x + 30.0, cs.y), &format!("{:.1}°", sweep.to_degrees()));
                        }
                    }
                }
            }
            ToolKind::PushPull => {
                if let Some(fid) = self.states.pushpull.face {
                    let dist = self.states.pushpull.dist;
                    // wireframe preview: the face outline extruded by dist
                    let ctx = self.edit_ctx();
                    if let Some(f) = ctx.face(fid) {
                        let n = ctx.face_normal(f);
                        for l in &f.loops {
                            let count = l.len();
                            for i in 0..count {
                                let a = ctx.vert(l[i]);
                                let b = ctx.vert(l[(i + 1) % count]);
                                if let (Some(a), Some(b)) = (a, b) {
                                    let a2 = a.add(n.scale(dist));
                                    let b2 = b.add(n.scale(dist));
                                    if let (Some(sa), Some(sb), Some(sa2), Some(sb2)) =
                                        (to_screen(a), to_screen(b), to_screen(a2), to_screen(b2))
                                    {
                                        painter.line_segment([sa, sb], Stroke::new(1.5_f32, c(40, 90, 160)));
                                        painter.line_segment([sa2, sb2], Stroke::new(1.5_f32, c(40, 90, 160)));
                                        painter.line_segment([sa, sa2], Stroke::new(1.0_f32, DIM));
                                        painter.line_segment([sb, sb2], Stroke::new(1.0_f32, DIM));
                                    }
                                }
                            }
                        }
                        if let Some(sp) = to_screen(ctx.face_center(f).add(n.scale(dist))) {
                            self.label(painter, sp, &fmt_len(dist));
                        }
                    }
                } else if let Some(EntRef::Face(fid)) = hover.target {
                    // highlight the face to extrude
                    let ctx = self.edit_ctx();
                    if let Some(f) = ctx.face(fid) {
                        paint_face_tint(painter, ctx, f, ON_FACE, &to_screen);
                    }
                }
            }
            ToolKind::Move => {
                if let Some(from) = self.states.r#move.from {
                    let mut end = hover.pos;
                    if let Some(ax) = self.states.r#move.axis_lock {
                        end = crate::pick::snap_to_axis(from, end, ax);
                        self.paint_axis_line(painter, ax, from, &to_screen);
                    }
                    if let (Some(a), Some(b)) = (to_screen(from), to_screen(end)) {
                        painter.line_segment([a, b], Stroke::new(1.5_f32, c(40, 90, 160)));
                        let off = end.sub(from);
                        self.label(painter, b, &fmt_len(off.length()));
                    }
                }
            }
            ToolKind::Rotate => {
                let st = &self.states.rotate;
                if let Some(center) = st.center {
                    // protractor circle on the rotation plane
                    let n = st.axis.normalized();
                    let (u, v) = crate::math::plane_basis(n);
                    let r = self.camera.distance * 0.18;
                    let steps = 64;
                    let mut pts: Vec<Pos2> = Vec::new();
                    for k in 0..=steps {
                        let t = (k as f32 / steps as f32) * std::f32::consts::TAU;
                        let p = center.add(u.scale(r * t.cos())).add(v.scale(r * t.sin()));
                        if let Some(s) = to_screen(p) {
                            pts.push(s);
                        }
                    }
                    if !pts.is_empty() {
                        painter.line(pts.clone(), Stroke::new(1.5_f32, c(120, 120, 130)));
                    }
                    let bs = st.base.and_then(|b| to_screen(b));
                    if let Some(cs) = to_screen(center) {
                        if let Some(bs) = bs {
                            painter.line_segment([cs, bs], Stroke::new(1.0_f32, DIM));
                        }
                        // current angle line
                        if let Some(cur) = hover.target.as_ref().map(|_| to_screen(hover.pos)).flatten() {
                            painter.line_segment([cs, cur], Stroke::new(1.5_f32, c(40, 90, 160)));
                            let a1 = hover.pos.sub(center);
                            let a0 = st.base.unwrap_or(center.add(u.scale(r)));
                            let ang = crate::tools::signed_angle_pub(a0.sub(center), a1, n);
                            self.label(painter, cur, &format!("{:.1}°", ang.to_degrees()));
                        }
                    }
                }
            }
            ToolKind::Scale => {
                if let Some((mn, mx)) = self.selection_bbox() {
                    let bb = if let (Some(h), Some((smn, smx))) = (self.states.scale.handle, self.states.scale.start_bbox) {
                        let f = self.current_scale_factor(h, smn, smx, self.states.scale.about_center);
                        let anchor = if self.states.scale.about_center { smn.lerp(smx, 0.5) } else {
                            Vec3::new(
                                if h.dx < 0 { smx.x } else if h.dx > 0 { smn.x } else { 0.0 },
                                if h.dy < 0 { smx.y } else if h.dy > 0 { smn.y } else { 0.0 },
                                if h.dz < 0 { smx.z } else if h.dz > 0 { smn.z } else { 0.0 },
                            )
                        };
                        let _ = anchor;
                        // apply factor to the box
                        let s = Vec3::new(
                            if h.dx != 0 { f.0 } else { 1.0 },
                            if h.dy != 0 { f.1 } else { 1.0 },
                            if h.dz != 0 { f.2 } else { 1.0 },
                        );
                        let ctr = smn.lerp(smx, 0.5);
                        (
                            Vec3::new(ctr.x + (smn.x - ctr.x) * s.x, ctr.y + (smn.y - ctr.y) * s.y, ctr.z + (smn.z - ctr.z) * s.z),
                            Vec3::new(ctr.x + (smx.x - ctr.x) * s.x, ctr.y + (smx.y - ctr.y) * s.y, ctr.z + (smx.z - ctr.z) * s.z),
                        )
                    } else {
                        (mn, mx)
                    };
                    // wireframe box
                    let corners = crate::model::model_box_corners(bb.0, bb.1);
                    let mut sp = Vec::with_capacity(8);
                    for p in corners {
                        if let Some(s) = to_screen(p) {
                            sp.push(s);
                        } else {
                            sp.clear();
                            break;
                        }
                    }
                    if sp.len() == 8 {
                        for (a, b) in [(0, 1), (1, 3), (3, 2), (2, 0), (4, 5), (5, 7), (7, 6), (6, 4), (0, 4), (1, 5), (2, 6), (3, 7)] {
                            painter.line_segment([sp[a], sp[b]], Stroke::new(1.5_f32, c(40, 90, 160)));
                        }
                        // handles (3D axes coloring)
                        for dx in -1..=1i32 {
                            for dy in -1..=1i32 {
                                for dz in -1..=1i32 {
                                    if dx == 0 && dy == 0 && dz == 0 {
                                        continue;
                                    }
                                    let p = Vec3::new(
                                        if dx < 0 { bb.0.x } else if dx > 0 { bb.1.x } else { (bb.0.x + bb.1.x) * 0.5 },
                                        if dy < 0 { bb.0.y } else if dy > 0 { bb.1.y } else { (bb.0.y + bb.1.y) * 0.5 },
                                        if dz < 0 { bb.0.z } else if dz > 0 { bb.1.z } else { (bb.0.z + bb.1.z) * 0.5 },
                                    );
                                    if let Some(s) = to_screen(p) {
                                        let col = match (dx != 0, dy != 0, dz != 0) {
                                            (true, false, false) => c(220, 70, 60),
                                            (false, true, false) => c(70, 200, 90),
                                            (false, false, true) => c(70, 110, 230),
                                            _ => c(240, 190, 40),
                                        };
                                        let r = 3.5;
                                        painter.rect_filled(
                                            egui::Rect::from_center_size(s, egui::vec2(r * 2.0, r * 2.0)),
                                            1.0,
                                            col,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
            ToolKind::Tape => {
                if let Some(from) = self.states.tape.from {
                    if let Some(sa) = to_screen(from) {
                        if let Some(sb) = to_screen(hover.pos) {
                            painter.line_segment([sa, sb], Stroke::new(1.5_f32, c(200, 100, 30)));
                            self.label(painter, sb, &fmt_len(hover.pos.distance(from)));
                        }
                    }
                }
            }
            ToolKind::Paint => {
                if let Some(EntRef::Face(fid)) = hover.target {
                    let ctx = self.edit_ctx();
                    if let Some(f) = ctx.face(fid) {
                        let _ = fid;
                        paint_face_tint(painter, ctx, f, c(230, 170, 40), &to_screen);
                    }
                }
            }
            ToolKind::Eraser => {
                if let Some(t) = &hover.target {
                    match t {
                        EntRef::Edge(e) => {
                            let ctx = self.edit_ctx();
                            if let Some(ed) = ctx.edge(*e) {
                                if let (Some(a), Some(b)) = (ctx.vert(ed.a), ctx.vert(ed.b)) {
                                    if let (Some(sa), Some(sb)) = (to_screen(a), to_screen(b)) {
                                        painter.line_segment([sa, sb], Stroke::new(2.0_f32, c(220, 40, 30)));
                                    }
                                }
                            }
                        }
                        EntRef::Face(fid) => {
                            let ctx = self.edit_ctx();
                            if let Some(f) = ctx.face(*fid) {
                                paint_face_tint(painter, ctx, f, c(220, 40, 30), &to_screen);
                            }
                        }
                        EntRef::Guide(_) => {
                            if let Some(s) = to_screen(hover.pos) {
                                painter.circle_filled(s, 6.0, c(220, 40, 30));
                            }
                        }
                        _ => {}
                    }
                }
            }
            ToolKind::Place => {
                if self.place_def.is_some() {
                    if let Some(s) = to_screen(hover.pos) {
                        painter.circle_stroke(s, 8.0, Stroke::new(1.5_f32, c(60, 160, 220)));
                        self.label(painter, s, &self.place_def.clone().unwrap_or_default());
                    }
                }
            }
            ToolKind::Offset => {
                if let Some(fid) = self.states.offset.face {
                    let ctx = self.edit_ctx();
                    if let Some(f) = ctx.face(fid) {
                        paint_face_tint(painter, ctx, f, c(230, 170, 40), &to_screen);
                        // preview the offset loop
                        let d = self.states.offset.dist;
                        if let Some(l) = f.loops.first() {
                            let pts: Vec<Vec3> = l.iter().map(|v| ctx.vert(*v).unwrap_or(Vec3::ZERO)).collect();
                            let m = pts.len();
                            let centroid = pts.iter().fold(Vec3::ZERO, |a, p| a.add(*p)).scale(1.0 / m as f32);
                            let mut prev: Option<Pos2> = None;
                            for i in 0..m {
                                let p = pts[i];
                                let inward = centroid.sub(p).normalized();
                                let q = p.add(inward.scale(d));
                                if let Some(s) = to_screen(q) {
                                    if let Some(pp) = prev {
                                        painter.line_segment([pp, s], Stroke::new(1.5_f32, c(40, 90, 160)));
                                    }
                                    prev = Some(s);
                                }
                            }
                            // close the loop
                            if let (Some(first), Some(last)) = (
                                to_screen(pts[0].add(centroid.sub(pts[0]).normalized().scale(d))),
                                prev,
                            ) {
                                painter.line_segment([last, first], Stroke::new(1.5_f32, c(40, 90, 160)));
                            }
                        }
                        if let Some(sp) = to_screen(ctx.face_center(f)) {
                            self.label(painter, sp, &fmt_len(self.states.offset.dist));
                        }
                    }
                } else if let Some(EntRef::Face(fid)) = hover.target {
                    let ctx = self.edit_ctx();
                    if let Some(f) = ctx.face(fid) {
                        paint_face_tint(painter, ctx, f, c(230, 170, 40), &to_screen);
                    }
                }
            }
            ToolKind::FollowMe => {
                if self.states.followme.profile.is_some() {
                    // highlight the chosen profile
                    if let Some(fid) = self.states.followme.profile {
                        let ctx = self.edit_ctx();
                        if let Some(f) = ctx.face(fid) {
                            paint_face_tint(painter, ctx, f, c(60, 160, 220), &to_screen);
                        }
                    }
                    // highlight the hovered path edge
                    if let Some(EntRef::Edge(ei)) = hover.target {
                        let ctx = self.edit_ctx();
                        if let Some(ed) = ctx.edge(ei) {
                            if let (Some(a), Some(b)) = (ctx.vert(ed.a), ctx.vert(ed.b)) {
                                if let (Some(sa), Some(sb)) = (to_screen(a), to_screen(b)) {
                                    painter.line_segment([sa, sb], Stroke::new(2.5_f32, c(220, 130, 30)));
                                }
                            }
                        }
                    }
                } else if let Some(EntRef::Face(fid)) = hover.target {
                    let ctx = self.edit_ctx();
                    if let Some(f) = ctx.face(fid) {
                        paint_face_tint(painter, ctx, f, c(60, 160, 220), &to_screen);
                    }
                }
            }
            ToolKind::Dimensions => {
                // preview of the dimension being placed
                let st = &self.states.dimension;
                if let Some(from) = st.from {
                    let to = st.to.unwrap_or(hover.pos);
                    if let (Some(sa), Some(sb)) = (to_screen(from), to_screen(to)) {
                        painter.line_segment([sa, sb], Stroke::new(1.2_f32, c(60, 60, 60)));
                        let d = fmt_len(from.distance(to));
                        self.label(painter, sb, &d);
                    }
                }
            }
            _ => {}
        }

        // distance labels on placed dimensions (root + edit context)
        {
            let cam = self.camera.clone();
            let vr = self.viewport_rect;
            let to_screen = move |p: Vec3| -> Option<Pos2> {
                cam.project(p, (vr.width(), vr.height()))
                    .map(|(x, y)| Pos2::new(x + vr.left(), y + vr.top()))
            };
            let doc_dims: Vec<(Vec3, Vec3, Vec3)> = self
                .doc
                .root
                .dimensions
                .iter()
                .flatten()
                .map(|d| (d.from, d.to, d.offset))
                .collect();
            let ectx_dims: Vec<(Vec3, Vec3, Vec3)> = self
                .edit_ctx()
                .dimensions
                .iter()
                .flatten()
                .map(|d| (d.from, d.to, d.offset))
                .collect();
            for (from, to, offset) in doc_dims.iter().chain(ectx_dims.iter()) {
                let a = from.add(*offset);
                let b = to.add(*offset);
                if let (Some(sa), Some(sb)) = (to_screen(a), to_screen(b)) {
                    let mid = Pos2::new((sa.x + sb.x) * 0.5, (sa.y + sb.y) * 0.5);
                    self.label(painter, mid, &fmt_len(from.distance(*to)));
                }
            }
        }
    }

    /// The line tool end point honoring axis / direction locks.
    fn line_preview_end(&self, hover: &Inference) -> Vec3 {
        let start = self.states.line.start.unwrap_or(hover.pos);
        if let Some(ax) = self.states.line.axis_lock {
            return crate::pick::snap_to_axis(start, hover.pos, ax);
        }
        if let Some(d) = self.states.line.dir_lock {
            let v = hover.pos.sub(start).dot(d);
            return start.add(d.scale(v));
        }
        hover.pos
    }

    fn paint_snap(
        &mut self,
        painter: &Painter,
        hover: &Inference,
        to_screen: &impl Fn(Vec3) -> Option<Pos2>,
    ) {
        let Some(s) = to_screen(hover.pos) else { return };
        match hover.kind {
            SnapKind::Endpoint => {
                painter.rect_filled(egui::Rect::from_center_size(s, egui::vec2(9.0, 9.0)), 1.0, ENDPOINT);
                self.set_snap_label("Endpoint".into());
            }
            SnapKind::Midpoint => {
                painter.circle_stroke(s, 5.0, Stroke::new(2.0_f32, MIDPOINT));
                self.set_snap_label("Midpoint".into());
            }
            SnapKind::Center => {
                painter.circle_stroke(s, 5.0, Stroke::new(2.0_f32, CENTER));
                self.set_snap_label("Center".into());
            }
            SnapKind::Intersection => {
                self.set_snap_label("Intersection".into());
            }
            SnapKind::OnEdge => {
                painter.rect_stroke(egui::Rect::from_center_size(s, egui::vec2(9.0, 9.0)), 1.0, Stroke::new(2.0_f32, ON_EDGE), egui::StrokeKind::Middle);
                self.set_snap_label("On Edge".into());
            }
            SnapKind::OnFace => {
                let d = 6.0;
                painter.line(
                    vec![
                        Pos2::new(s.x, s.y - d),
                        Pos2::new(s.x + d, s.y),
                        Pos2::new(s.x, s.y + d),
                        Pos2::new(s.x - d, s.y),
                        Pos2::new(s.x, s.y - d),
                    ],
                    Stroke::new(2.0_f32, ON_FACE),
                );
                self.set_snap_label("On Face".into());
            }
            SnapKind::OnGround => {
                self.set_snap_label("On Ground".into());
            }
            _ => self.set_snap_label(String::new()),
        }
    }

    fn paint_axis_hints(&mut self, painter: &Painter, to_screen: &impl Fn(Vec3) -> Option<Pos2>) {
        let (start, kind) = match self.tool {
            ToolKind::Line => (self.states.line.start, self.states.line.axis_lock),
            ToolKind::Move => (self.states.r#move.from, self.states.r#move.axis_lock),
            _ => return,
        };
        let Some(start) = start else { return };
        if let Some(ax) = kind {
            self.paint_axis_line(painter, ax, start, to_screen);
        }
    }

    fn paint_axis_line(
        &self,
        painter: &Painter,
        ax: AxisDir,
        from: Vec3,
        to_screen: &impl Fn(Vec3) -> Option<Pos2>,
    ) {
        let d = ax.dir();
        let far = 100_000.0;
        let a = from.sub(d.scale(far));
        let b = from.add(d.scale(far));
        let (Some(sa), Some(sb)) = (to_screen(a), to_screen(b)) else { return };
        let col = match ax {
            AxisDir::X => c(230, 50, 40),
            AxisDir::Y => c(40, 190, 60),
            AxisDir::Z => c(50, 90, 230),
        };
        // dashed: egui paints only solid lines, emulate with segments
        let steps = 60;
        let mut prev: Option<Pos2> = None;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let p = Pos2::new(sa.x + (sb.x - sa.x) * t, sa.y + (sb.y - sa.y) * t);
            if k % 2 == 1 {
                if let Some(pp) = prev {
                    painter.line_segment([pp, p], Stroke::new(1.5_f32, col));
                }
            }
            prev = Some(p);
        }
    }


    fn label(&self, painter: &Painter, at: Pos2, text: &str) {
        let galley = painter.layout_no_wrap(
            text.to_string(),
            egui::TextStyle::Small.resolve(&self.style),
            Color32::BLACK,
        );
        let r = galley.rect;
        painter.rect_filled(
            egui::Rect::from_min_size(
                Pos2::new(at.x - r.width() * 0.5 - 4.0, at.y - r.height() - 12.0),
                r.size() + egui::vec2(8.0, 4.0),
            ),
            3.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 210),
        );
        painter.galley(
            Pos2::new(at.x - r.width() * 0.5, at.y - r.height() - 10.0),
            galley,
            Color32::BLACK,
        );
    }

    /// Selection & hover tint rendering helper (screen-space).
    pub fn paint_selection_overlay(&mut self, painter: &Painter) {
        let cam = self.camera.clone();
        let vr = self.viewport_rect;
        let to_screen = move |p: Vec3| -> Option<Pos2> {
            cam.project(p, (vr.width(), vr.height()))
                .map(|(x, y)| Pos2::new(x + vr.left(), y + vr.top()))
        };
        let ctx = self.edit_ctx().clone();
        let sel: Vec<EntRef> = self.selection.iter().copied().collect();
        let sel_color = c(30, 90, 220);
        // selected faces tint
        let mut face_ids = Vec::new();
        for e in &sel {
            if let EntRef::Face(fid) = e {
                face_ids.push(*fid);
            }
        }
        let mut face_tris: Vec<([Vec3; 3], )> = Vec::new();
        for fid in face_ids.iter().copied() {
            if let Some(f) = ctx.face(fid) {
                for t in ctx.face_tris(f) {
                    face_tris.push((t, ));
                }
            }
        }
        for (t, ) in &face_tris {
            if let (Some(a), Some(b), Some(cc)) = (to_screen(t[0]), to_screen(t[1]), to_screen(t[2])) {
                painter.add(egui::Shape::convex_polygon(
                    vec![a, b, cc],
                    Color32::from_rgba_unmultiplied(60, 120, 230, 70),
                    Stroke::NONE,
                ));
            }
        }
        // selected edges and instances outlines
        for e in &sel {
            match e {
                EntRef::Edge(ei) => {
                    if let Some(ed) = ctx.edge(*ei) {
                        if let (Some(a), Some(b)) = (ctx.vert(ed.a), ctx.vert(ed.b)) {
                            if let (Some(sa), Some(sb)) = (to_screen(a), to_screen(b)) {
                                painter.line_segment([sa, sb], Stroke::new(2.5_f32, sel_color));
                            }
                        }
                    }
                }
                EntRef::Vertex(_) => {}
                EntRef::Instance(ii) => {
                    if let Some((mn, mx)) = self.instance_bbox_in_edit(*ii) {
                        let corners = crate::model::model_box_corners(mn, mx);
                        let mut sp = Vec::new();
                        for p in corners {
                            if let Some(s) = to_screen(p) {
                                sp.push(s);
                            }
                        }
                        if sp.len() == 8 {
                            for (a, b) in [(0, 1), (1, 3), (3, 2), (2, 0), (4, 5), (5, 7), (7, 6), (6, 4), (0, 4), (1, 5), (2, 6), (3, 7)] {
                                painter.line_segment([sp[a], sp[b]], Stroke::new(2.0_f32, sel_color));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        // select tool hover highlight
        if self.tool == ToolKind::Select {
            if let Some(h) = &self.hover {
                if let Some(EntRef::Face(fid)) = h.target {
                    if let Some(f) = ctx.face(fid) {
                        paint_face_tint(painter, &ctx, f, c(60, 120, 220), &to_screen);
                    }
                } else if let Some(EntRef::Edge(ei)) = h.target {
                    if let Some(ed) = ctx.edge(ei) {
                        if let (Some(a), Some(b)) = (ctx.vert(ed.a), ctx.vert(ed.b)) {
                            if let (Some(sa), Some(sb)) = (to_screen(a), to_screen(b)) {
                                painter.line_segment([sa, sb], Stroke::new(2.5_f32, sel_color));
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Tint a face on screen (hover/erase highlight).
pub fn paint_face_tint(
    painter: &Painter,
    ctx: &crate::model::Context,
    f: &crate::model::Face,
    color: Color32,
    to_screen: &impl Fn(Vec3) -> Option<Pos2>,
) {
    let Some(l) = f.loops.first() else { return };
    let mut pts: Vec<Pos2> = Vec::with_capacity(l.len());
    for vid in l {
        let Some(v) = ctx.vert(*vid) else { return };
        let Some(s) = to_screen(v) else { return };
        pts.push(s);
    }
    if pts.len() >= 3 {
        let mut idx = crate::model::ear_clip(&pts.iter().map(|p| (p.x, p.y)).collect::<Vec<_>>());
        for tri in idx.drain(..) {
            let tri_pts = [pts[tri[0]], pts[tri[1]], pts[tri[2]]];
            painter.add(egui::Shape::convex_polygon(
                tri_pts.to_vec(),
                color.gamma_multiply(0.25),
                Stroke::NONE,
            ));
        }
        let mut closed: Vec<Pos2> = pts.to_vec();
        closed.push(pts[0]);
        painter.line(closed, Stroke::new(1.5_f32, color));
    }
}

