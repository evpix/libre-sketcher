//! Ray picking and the inference engine: hover detection for vertices,
//! edges, faces, guides and instances, plus the classic snap system
//! (endpoint / midpoint / center / on-edge / on-face / axis inference).

use crate::camera::Camera;
use crate::math::{closest_point_on_segment, point_ray_distance, Ray, Vec3};
use crate::model::{Context, Document, EntRef, Instance, WELD_EPS};

pub const PICK_PX: f32 = 9.0; // pixel radius for vertex/edge snapping

/// What the cursor hovers over.
#[derive(Clone, Debug)]
pub struct Pick {
    /// exact 3D point under cursor (on the hit surface / snapped)
    pub pos: Vec3,
    pub target: PickTarget,
}

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub enum PickTarget {
    Vertex(Vec3),
    Edge { id: usize, t: f32 },
    Face { id: usize },
    Guide(usize),
    Instance { id: usize, point: Vec3 },
    /// free point in space on a chosen plane (the ray hit nothing)
    Free,
}

/// Inference snap, in priority order.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum SnapKind {
    Endpoint,
    Midpoint,
    Center,
    Intersection,
    OnEdge,
    OnFace,
    OnAxis(AxisDir),
    OnGround,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum AxisDir {
    X,
    Y,
    Z,
}

#[allow(dead_code)]
impl AxisDir {
    pub fn dir(self) -> Vec3 {
        match self {
            AxisDir::X => Vec3::X,
            AxisDir::Y => Vec3::Y,
            AxisDir::Z => Vec3::Z,
        }
    }
    pub fn color(self) -> [f32; 3] {
        match self {
            AxisDir::X => [0.90, 0.25, 0.20],
            AxisDir::Y => [0.25, 0.75, 0.30],
            AxisDir::Z => [0.25, 0.40, 0.90],
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            AxisDir::X => "On Red Axis",
            AxisDir::Y => "On Green Axis",
            AxisDir::Z => "On Blue Axis",
        }
    }
}

/// Full inference result for the current cursor position.
#[derive(Clone, Debug)]
pub struct Inference {
    pub pos: Vec3,
    pub kind: SnapKind,
    /// the picked entity (hover target) for selection
    pub target: Option<EntRef>,
    /// the plane the cursor is on (point, normal) — used by draw tools
    pub plane: (Vec3, Vec3),
}

/// Convert pixel radius to a world-space tolerance at distance t.
fn px_to_world(cam: &Camera, t: f32, px: f32, viewport_h: f32) -> f32 {
    let fov = cam.fov_deg.to_radians();
    let world_h = 2.0 * t * (fov * 0.5).tan();
    world_h * (px / viewport_h.max(1.0))
}

/// Pick entities in a context (assumed already in local space of that context).
/// `cam` and `viewport` are used for pixel-accurate tolerance.
pub fn pick_context(
    doc: &Document,
    ctx: &Context,
    ray: &Ray,
    cam: &Camera,
    viewport_h: f32,
    hidden_tag: impl Fn(u32) -> bool + Copy,
) -> Option<Pick> {
    // 1. vertices
    let mut best: Option<(f32, f32, Vec3, usize)> = None; // (dist, t, pos, vid)
    for (i, v) in ctx.vertices.iter().enumerate() {
        if let Some(p) = v {
            let (d, t) = point_ray_distance(*p, ray);
            if best.map(|(bd, _, _, _)| d < bd).unwrap_or(true) {
                best = Some((d, t, *p, i));
            }
        }
    }
    if let Some((d, t, p, vid)) = best {
        let tol = px_to_world(cam, t, PICK_PX, viewport_h);
        if d < tol {
            let _ = vid;
            return Some(Pick {
                pos: p,
                target: PickTarget::Vertex(p),
            });
        }
    }

    // 2. edges (closest segment)
    let mut best_edge: Option<(f32, f32, Vec3, usize, f32)> = None;
    for (i, e) in ctx.edges.iter().enumerate() {
        if let Some(e) = e {
            if hidden_tag(e.tag) {
                continue;
            }
            let (Some(a), Some(b)) = (ctx.vert(e.a), ctx.vert(e.b)) else {
                continue;
            };
            // distance from ray to segment
            let (d, t, p) = ray_segment_closest(ray, a, b);
            if best_edge.map(|x| d < x.0).unwrap_or(true) {
                best_edge = Some((d, t, p, i, 0.0));
            }
        }
    }
    if let Some((d, t, p, i, _tt)) = best_edge {
        let tol = px_to_world(cam, t, PICK_PX, viewport_h);
        if d < tol {
            let e = ctx.edge(i).unwrap();
            let a = ctx.vert(e.a).unwrap();
            let b = ctx.vert(e.b).unwrap();
            let (_, tt) = closest_point_on_segment(p, a, b);
            return Some(Pick {
                pos: p,
                target: PickTarget::Edge { id: i, t: tt },
            });
        }
    }

    // 3. faces (nearest along ray)
    let mut best_face: Option<(f32, usize, Vec3)> = None;
    for (i, f) in ctx.faces.iter().enumerate() {
        if let Some(f) = f {
            if hidden_tag(f.tag) {
                continue;
            }
            for tri in ctx.face_tris(f) {
                if let Some((t, _, _)) = crate::math::ray_triangle(ray, tri[0], tri[1], tri[2]) {
                    if best_face.map(|(bt, _, _)| t < bt).unwrap_or(true) {
                        best_face = Some((t, i, ray.point_at(t)));
                    }
                }
            }
        }
    }
    if let Some((_t, i, p)) = best_face {
        return Some(Pick {
            pos: p,
            target: PickTarget::Face { id: i },
        });
    }

    // 4. guides
    for (i, g) in ctx.guides.iter().enumerate() {
        if let Some(g) = g {
            match g {
                crate::model::Guide::Line { point, dir } => {
                    // pick if cursor ray passes near the infinite line
                    let d = ray_line_distance(ray, *point, *dir);
                    if d < px_to_world(cam, cam.distance, PICK_PX * 1.5, viewport_h) {
                        let p = closest_on_ray_to_line(ray, *point, *dir);
                        return Some(Pick {
                            pos: p,
                            target: PickTarget::Guide(i),
                        });
                    }
                }
                crate::model::Guide::Point { pos } => {
                    let (d, _) = point_ray_distance(*pos, ray);
                    if d < px_to_world(cam, cam.distance, PICK_PX, viewport_h) {
                        return Some(Pick {
                            pos: *pos,
                            target: PickTarget::Guide(i),
                        });
                    }
                }
            }
        }
    }

    // 5. instances (groups / components) — recurse with transformed ray
    let mut best_inst: Option<(f32, usize, Vec3, PickTarget)> = None;
    for (i, inst) in ctx.instances.iter().enumerate() {
        if let Some(inst) = inst {
            let t = inst.transform();
            let Some(inv) = t.inverse() else { continue };
            let local_o = inv.transform_point(ray.origin);
            let local_d = inv.transform_dir(ray.dir);
            let local_ray = Ray::new(local_o, local_d);
            let sub_hit = match inst {
                Instance::Group { data, .. } => {
                    pick_context(doc, data, &local_ray, cam, viewport_h, hidden_tag)
                }
                // components: pick against their definition's geometry
                Instance::Component { def: dname, .. } => doc
                    .def(dname)
                    .and_then(|d| pick_context(doc, &d.data, &local_ray, cam, viewport_h, hidden_tag)),
            };
            if let Some(sub) = sub_hit {
                let p = t.transform_point(sub.pos);
                let t_hit = ray.origin.distance(p);
                if best_inst.as_ref().map(|b| t_hit < b.0).unwrap_or(true) {
                    best_inst = Some((t_hit, i, p, sub.target));
                }
            }
        }
    }
    if let Some((_, i, p, _mapped)) = best_inst {
        return Some(Pick {
            pos: p,
            target: PickTarget::Instance { id: i, point: p },
        });
    }

    None
}

/// Distance from ray to segment; returns (distance, t_along_ray, closest_world_point).
fn ray_segment_closest(ray: &Ray, a: Vec3, b: Vec3) -> (f32, f32, Vec3) {
    // sample-based fallback for robustness, refined by projection
    let n = 24;
    let mut best = (f32::MAX, 0.0f32, a);
    for k in 0..=n {
        let t = k as f32 / n as f32;
        let p = a.lerp(b, t);
        let (d, tr) = point_ray_distance(p, ray);
        if d < best.0 {
            best = (d, tr, p);
        }
    }
    (best.0, best.1, best.2)
}

fn ray_line_distance(ray: &Ray, point: Vec3, dir: Vec3) -> f32 {
    let n = dir.cross(ray.dir);
    if n.length() < 1e-9 {
        return point.sub(ray.origin).cross(ray.dir).length();
    }
    let n = n.normalized();
    (point.sub(ray.origin)).dot(n).abs()
}

fn closest_on_ray_to_line(ray: &Ray, point: Vec3, dir: Vec3) -> Vec3 {
    // approximate: closest approach point on the ray to the line
    let n = dir.cross(ray.dir);
    if n.length() < 1e-9 {
        return point;
    }
    let n = n.normalized();
    let d = (point.sub(ray.origin)).dot(n);
    // slide ray origin to the line plane, then intersect
    let o2 = ray.origin.add(n.scale(d));
    // find t minimizing distance between o2+t*rd and the line
    let rd = ray.dir;
    let w0 = o2.sub(point);
    let a = rd.dot(rd);
    let b = rd.dot(dir);
    let c = dir.dot(dir);
    let d2 = rd.dot(w0);
    let e = dir.dot(w0);
    let denom = a * c - b * b;
    if denom.abs() < 1e-9 {
        return point;
    }
    let t = (b * e - c * d2) / denom;
    let t = t.max(0.0);
    o2.add(rd.scale(t))
}

/// Full inference for the cursor: run pick, then upgrade with snap logic.
pub fn infer(
    doc: &Document,
    ctx: &Context,
    ray: &Ray,
    cam: &Camera,
    viewport: (f32, f32),
) -> Inference {
    let hidden = |tag: u32| !doc.tag_visible(tag);
    let mut result = Inference {
        pos: ray.point_at(cam.distance),
        kind: SnapKind::Free,
        target: None,
        plane: (Vec3::ZERO, Vec3::Z),
    };

    if let Some(pick) = pick_context(doc, ctx, ray, cam, viewport.1, hidden) {
        // base position from pick
        match &pick.target {
            PickTarget::Vertex(p) => {
                result.pos = *p;
                result.kind = SnapKind::Endpoint;
                if let Some(vid) = ctx.find_vertex(*p) {
                    result.target = Some(EntRef::Vertex(vid));
                }
            }
            PickTarget::Edge { id, t } => {
                // check midpoint first
                if (t - 0.5).abs() < 0.04 {
                    if let Some(e) = ctx.edge(*id) {
                        let mid = ctx.edge_mid(e);
                        result.pos = mid;
                        result.kind = SnapKind::Midpoint;
                    }
                } else {
                    result.pos = pick.pos;
                    result.kind = SnapKind::OnEdge;
                }
                result.target = Some(EntRef::Edge(*id));
            }
            PickTarget::Face { id } => {
                result.pos = pick.pos;
                result.kind = SnapKind::OnFace;
                result.target = Some(EntRef::Face(*id));
                if let Some(f) = ctx.face(*id) {
                    // circle centers
                    if let Some(c) = f.center {
                        let (d, _) = point_ray_distance(c, ray);
                        if d < px_to_world(cam, cam.distance, PICK_PX * 1.4, viewport.1) {
                            result.pos = c;
                            result.kind = SnapKind::Center;
                        }
                    }
                    let n = ctx.face_normal(f);
                    result.plane = (result.pos, n);
                }
            }
            PickTarget::Guide(_) => {
                result.pos = pick.pos;
                result.kind = SnapKind::OnEdge; // guides behave like references
            }
            PickTarget::Instance { id, point } => {
                result.pos = *point;
                result.kind = SnapKind::Free;
                result.target = Some(EntRef::Instance(*id));
            }
            PickTarget::Free => {}
        }
    }

    // plane default: ground, or the hovered face plane
    if result.kind != SnapKind::OnFace {
        let n = result.plane.1;
        if let Some(t) = crate::math::ray_plane(ray, result.plane.0, n) {
            if result.kind == SnapKind::Free {
                let p = ray.point_at(t);
                result.plane = (p, n);
                // free hovering over nothing: project onto ground z=0
                if let Some(tg) = crate::math::ray_plane(ray, Vec3::ZERO, Vec3::Z) {
                    let p = ray.point_at(tg);
                    result.pos = p;
                    result.kind = SnapKind::OnGround;
                    result.plane = (p, Vec3::Z);
                } else {
                    result.pos = p;
                }
            }
        }
    }

    result
}

/// Axis inference: given a fixed `from` point and the current snap position,
/// test whether the direction aligns with a world axis.
#[allow(dead_code)]
pub fn axis_inference(from: Vec3, pos: Vec3, locked: Option<AxisDir>) -> Option<AxisDir> {
    if let Some(a) = locked {
        return Some(a);
    }
    let d = pos.sub(from);
    let l = d.length();
    if l < WELD_EPS * 10.0 {
        return None;
    }
    let d = d.scale(1.0 / l);
    let best = [
        (AxisDir::X, d.dot(Vec3::X).abs()),
        (AxisDir::Y, d.dot(Vec3::Y).abs()),
        (AxisDir::Z, d.dot(Vec3::Z).abs()),
    ];
    let (ax, dot) = best.into_iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())?;
    if dot > 0.9962 {
        // within ~5 degrees
        Some(ax)
    } else {
        None
    }
}

/// Project the cursor point onto the axis line through `from`.
pub fn snap_to_axis(from: Vec3, pos: Vec3, ax: AxisDir) -> Vec3 {
    let d = ax.dir();
    let v = pos.sub(from).dot(d);
    from.add(d.scale(v))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pick_face() {
        let mut ctx = Context::new();
        let a = ctx.add_vertex(Vec3::ZERO);
        let b = ctx.add_vertex(Vec3::new(2.0, 0.0, 0.0));
        let c = ctx.add_vertex(Vec3::new(0.0, 2.0, 0.0));
        ctx.add_face(vec![vec![a, b, c]], 0, 0, None);
        let ray = Ray::new(Vec3::new(0.5, 0.5, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let cam = Camera::default();
        let doc = Document::new();
        let pick = pick_context(&doc, &ctx, &ray, &cam, 900.0, |_| false);
        assert!(pick.is_some());
        assert!(matches!(pick.unwrap().target, PickTarget::Face { .. }));
    }

    #[test]
    fn test_pick_vertex() {
        let ctx = {
            let mut c = Context::new();
            c.add_vertex(Vec3::new(0.0, 0.0, 0.0));
            c
        };
        let ray = Ray::new(Vec3::new(0.01, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let cam = Camera::default();
        let doc = Document::new();
        let pick = pick_context(&doc, &ctx, &ray, &cam, 900.0, |_| false);
        assert!(pick.is_some());
        assert!(matches!(pick.unwrap().target, PickTarget::Vertex(_)));
    }

    #[test]
    fn test_axis_inference() {
        let a = axis_inference(Vec3::ZERO, Vec3::new(3.0, 0.02, 0.0), None);
        assert_eq!(a, Some(AxisDir::X));
        let b = axis_inference(Vec3::ZERO, Vec3::new(1.0, 1.0, 0.0), None);
        assert_eq!(b, None);
    }
}
