//! Document data model: contexts (groups), entities, component definitions,
//! materials, tags (layers), scenes, and geometry operations
//! (triangulation, extrude, face splitting, measurements).

use crate::math::{plane_basis, ray_triangle, Mat4, Ray, Vec3};
use serde::{Deserialize, Serialize};

pub type VId = usize;
pub type EId = usize;
pub type FId = usize;
pub type InstId = usize;

pub const WELD_EPS: f32 = 1e-4;

// ---------------------------------------------------------------------------
// Entities
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Edge {
    pub a: VId,
    pub b: VId,
    pub tag: u32,
    /// true if this edge belongs to a circle/arc (rendered slightly differently)
    pub soft: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Face {
    /// loops of vertex indices; loops[0] = outer boundary, rest = holes
    pub loops: Vec<Vec<VId>>,
    pub material: usize,
    pub tag: u32,
    /// stored center for circular faces (inference snapping)
    pub center: Option<Vec3>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Guide {
    Line { point: Vec3, dir: Vec3 },
    Point { pos: Vec3 },
}

/// A dimension annotation (like the SketchUp Dimensions tool):
/// two measured points + an offset line with the distance label.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Dimension {
    pub from: Vec3,
    pub to: Vec3,
    /// where the label line is drawn (perpendicular offset from the segment)
    pub offset: Vec3,
    pub tag: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Instance {
    Group {
        name: String,
        transform: Mat4,
        data: Box<Context>,
    },
    /// Component instances share a definition by name.
    Component {
        name: String,
        def: String,
        transform: Mat4,
    },
}

impl Instance {
    pub fn transform(&self) -> &Mat4 {
        match self {
            Instance::Group { transform, .. } => transform,
            Instance::Component { transform, .. } => transform,
        }
    }
    pub fn transform_mut(&mut self) -> &mut Mat4 {
        match self {
            Instance::Group { transform, .. } => transform,
            Instance::Component { transform, .. } => transform,
        }
    }
    pub fn name(&self) -> &str {
        match self {
            Instance::Group { name, .. } => name,
            Instance::Component { name, .. } => name,
        }
    }
    pub fn set_name(&mut self, n: &str) {
        match self {
            Instance::Group { name, .. } => *name = n.to_string(),
            Instance::Component { name, .. } => *name = n.to_string(),
        }
    }
    pub fn is_group(&self) -> bool {
        matches!(self, Instance::Group { .. })
    }
}

/// Everything an entity can be inside one context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(dead_code)]
pub enum EntRef {
    Vertex(VId),
    Edge(EId),
    Face(FId),
    Instance(InstId),
    Guide(usize),
}

// ---------------------------------------------------------------------------
// Context (contents of root document or a group/component definition)
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Context {
    pub vertices: Vec<Option<Vec3>>,
    pub edges: Vec<Option<Edge>>,
    pub faces: Vec<Option<Face>>,
    pub guides: Vec<Option<Guide>>,
    pub dimensions: Vec<Option<Dimension>>,
    pub instances: Vec<Option<Instance>>,
}

impl Context {
    pub fn new() -> Context {
        Context::default()
    }

    pub fn vert(&self, id: VId) -> Option<Vec3> {
        self.vertices.get(id).copied().flatten()
    }
    pub fn edge(&self, id: EId) -> Option<&Edge> {
        self.edges.get(id).and_then(|e| e.as_ref())
    }
    pub fn face(&self, id: FId) -> Option<&Face> {
        self.faces.get(id).and_then(|f| f.as_ref())
    }

    /// Add a vertex, welding to an existing one within epsilon distance.
    pub fn add_vertex_weld(&mut self, p: Vec3) -> VId {
        for (i, v) in self.vertices.iter().enumerate() {
            if let Some(v) = v {
                if v.distance(p) < WELD_EPS {
                    return i;
                }
            }
        }
        self.vertices.push(Some(p));
        self.vertices.len() - 1
    }

    pub fn add_vertex(&mut self, p: Vec3) -> VId {
        self.vertices.push(Some(p));
        self.vertices.len() - 1
    }

    /// Find vertex at position within epsilon.
    pub fn find_vertex(&self, p: Vec3) -> Option<VId> {
        for (i, v) in self.vertices.iter().enumerate() {
            if let Some(v) = v {
                if v.distance(p) < WELD_EPS {
                    return Some(i);
                }
            }
        }
        None
    }

    pub fn add_edge(&mut self, a: VId, b: VId) -> Option<EId> {
        if a == b {
            return None;
        }
        // avoid duplicates
        for (i, e) in self.edges.iter().enumerate() {
            if let Some(e) = e {
                if (e.a == a && e.b == b) || (e.a == b && e.b == a) {
                    return Some(i);
                }
            }
        }
        self.edges.push(Some(Edge { a, b, tag: 0, soft: false }));
        Some(self.edges.len() - 1)
    }

    /// Split an existing edge at parameter t (0..1), updating faces that use it.
    pub fn split_edge_at(&mut self, eid: EId, t: f32) -> Option<VId> {
        let e = self.edges.get(eid)?.clone()?;
        let pa = self.vert(e.a)?;
        let pb = self.vert(e.b)?;
        let pv = pa.lerp(pb, t.clamp(0.02, 0.98));
        let vi = self.add_vertex_weld(pv);
        let (na, nb) = (e.a, e.b);
        self.edges[eid] = None;
        let e1 = self.add_edge(na, vi)?;
        let e2 = self.add_edge(vi, nb)?;
        // keep soft flag
        if let Some(x) = self.edges.get_mut(e1) {
            if let Some(x) = x {
                x.soft = e.soft;
            }
        }
        if let Some(x) = self.edges.get_mut(e2) {
            if let Some(x) = x {
                x.soft = e.soft;
            }
        }
        // update every face loop that contained a-b consecutively
        for f in self.faces.iter_mut().flatten() {
            for l in f.loops.iter_mut() {
                if let Some(idx) = find_pair(l, na, nb) {
                    let mut nl = Vec::with_capacity(l.len() + 1);
                    nl.extend_from_slice(&l[..idx + 1]);
                    nl.push(vi);
                    nl.extend_from_slice(&l[idx + 1..]);
                    *l = nl;
                }
            }
        }
        Some(vi)
    }

    #[allow(dead_code)]
    pub fn delete_edge(&mut self, eid: EId) {
        // deleting an edge destroys every face bounded by it (classic behavior)
        self.erase_edge(eid);
    }

    /// Delete an edge AND every face whose boundary uses it (classic behavior).
    pub fn erase_edge(&mut self, eid: EId) {
        if let Some(Some(e)) = self.edges.get(eid) {
            let (a, b) = (e.a, e.b);
            self.edges[eid] = None;
            let mut dead = Vec::new();
            for (i, f) in self.faces.iter().enumerate() {
                if let Some(f) = f {
                    if face_uses_edge(f, a, b) {
                        dead.push(i);
                    }
                }
            }
            for d in dead {
                self.faces[d] = None;
            }
        }
    }

    pub fn delete_face(&mut self, fid: FId) {
        if self.faces.get(fid).is_some() {
            self.faces[fid] = None;
        }
    }

    pub fn delete_vertex(&mut self, vid: VId) {
        // remove edges using this vertex (and faces on those edges)
        let mut dead_edges: Vec<EId> = Vec::new();
        for (i, e) in self.edges.iter().enumerate() {
            if let Some(e) = e {
                if e.a == vid || e.b == vid {
                    dead_edges.push(i);
                }
            }
        }
        for de in dead_edges {
            self.erase_edge(de);
        }
        if vid < self.vertices.len() {
            self.vertices[vid] = None;
        }
    }

    pub fn delete_instance(&mut self, iid: InstId) {
        if self.instances.get(iid).is_some() {
            self.instances[iid] = None;
        }
    }

    /// Delete any entity reference.
    pub fn delete_entity(&mut self, e: EntRef) {
        match e {
            EntRef::Vertex(v) => self.delete_vertex(v),
            EntRef::Edge(i) => self.erase_edge(i),
            EntRef::Face(i) => self.delete_face(i),
            EntRef::Instance(i) => self.delete_instance(i),
            EntRef::Guide(i) => {
                if self.guides.get(i).is_some() {
                    self.guides[i] = None;
                }
            }
        }
    }

    /// Remove vertices and other slots that no longer exist.
    pub fn compact(&mut self) {
        let mut vmap: Vec<Option<VId>> = vec![None; self.vertices.len()];
        let mut nv: Vec<Option<Vec3>> = Vec::new();
        for (i, v) in self.vertices.iter().enumerate() {
            if v.is_some() {
                vmap[i] = Some(nv.len());
                nv.push(*v);
            }
        }
        let remap = |v: VId| vmap[v].unwrap_or(usize::MAX);
        let mut ne: Vec<Option<Edge>> = Vec::new();
        let e_dead = |e: &Edge, ne: &mut Vec<Option<Edge>>| -> bool {
            let (a, b) = (remap(e.a), remap(e.b));
            if a == usize::MAX || b == usize::MAX || a == b {
                false
            } else {
                ne.push(Some(Edge { a, b, tag: e.tag, soft: e.soft }));
                true
            }
        };
        let mut nf: Vec<Option<Face>> = Vec::new();
        let mut new_face_id: Vec<Option<FId>> = vec![None; self.faces.len()];
        for (i, f) in self.faces.iter().enumerate() {
            if let Some(f) = f {
                let mut loops = Vec::new();
                for l in &f.loops {
                    let l: Vec<VId> = l.iter().map(|v| remap(*v)).collect();
                    if l.len() >= 3 && !l.contains(&usize::MAX) {
                        loops.push(l);
                    }
                }
                if !loops.is_empty() {
                    new_face_id[i] = Some(nf.len());
                    nf.push(Some(Face {
                        loops,
                        material: f.material,
                        tag: f.tag,
                        center: f.center,
                    }));
                }
            }
        }
        for e in self.edges.iter().flatten() {
            e_dead(e, &mut ne);
        }
        self.vertices = nv;
        self.edges = ne;
        self.faces = nf;
        self.guides.retain(|g| g.is_some());
        self.dimensions.retain(|d| d.is_some());
        self.instances.retain(|g| g.is_some());
    }

    /// Add a dimension annotation; returns its index.
    pub fn add_dimension(&mut self, d: Dimension) -> usize {
        self.dimensions.push(Some(d));
        self.dimensions.len() - 1
    }

    pub fn edge_len(&self, e: &Edge) -> f32 {
        match (self.vert(e.a), self.vert(e.b)) {
            (Some(a), Some(b)) => a.distance(b),
            _ => 0.0,
        }
    }

    /// Geometric Newell normal of a face's outer loop.
    pub fn face_normal(&self, f: &Face) -> Vec3 {
        let mut n = Vec3::ZERO;
        for l in &f.loops {
            for i in 0..l.len() {
                let cur = self.vert(l[i]).unwrap_or(Vec3::ZERO);
                let next = self.vert(l[(i + 1) % l.len()]).unwrap_or(Vec3::ZERO);
                n.x += (cur.y - next.y) * (cur.z + next.z);
                n.y += (cur.z - next.z) * (cur.x + next.x);
                n.z += (cur.x - next.x) * (cur.y + next.y);
            }
        }
        n.normalized()
    }

    pub fn face_area(&self, f: &Face) -> f32 {
        let n = self.face_normal(f);
        if n.length() < 1e-9 {
            return 0.0;
        }
        let mut area = 0.0;
        for l in &f.loops {
            let u = plane_basis(n).0;
            let v = plane_basis(n).1;
            let mut a2 = 0.0;
            for i in 0..l.len() {
                let c = self.vert(l[i]).unwrap_or(Vec3::ZERO);
                let d = self.vert(l[(i + 1) % l.len()]).unwrap_or(Vec3::ZERO);
                a2 += c.dot(u) * d.dot(v) - d.dot(u) * c.dot(v);
            }
            area += a2.abs() * 0.5;
        }
        area
    }

    pub fn face_perimeter(&self, f: &Face) -> f32 {
        let mut p = 0.0;
        for l in &f.loops {
            for i in 0..l.len() {
                let c = self.vert(l[i]).unwrap_or(Vec3::ZERO);
                let d = self.vert(l[(i + 1) % l.len()]).unwrap_or(Vec3::ZERO);
                p += c.distance(d);
            }
        }
        p
    }

    /// Center of the face (average of outer loop vertices).
    pub fn face_center(&self, f: &Face) -> Vec3 {
        let l = match f.loops.first() {
            Some(l) if !l.is_empty() => l,
            _ => return Vec3::ZERO,
        };
        let mut c = Vec3::ZERO;
        for v in l {
            c = c.add(self.vert(*v).unwrap_or(Vec3::ZERO));
        }
        c.scale(1.0 / l.len() as f32)
    }

    pub fn edge_mid(&self, e: &Edge) -> Vec3 {
        let a = self.vert(e.a).unwrap_or(Vec3::ZERO);
        let b = self.vert(e.b).unwrap_or(Vec3::ZERO);
        a.lerp(b, 0.5)
    }

    #[allow(dead_code)]
    pub fn face_on_point(&self, f: &Face, p: Vec3) -> bool {
        let n = self.face_normal(f);
        let (u, v) = plane_basis(n);
        let Some(l) = f.loops.first() else { return false };
        let mut poly: Vec<(f32, f32)> = l
            .iter()
            .map(|vid| {
                let q = self.vert(*vid).unwrap_or(Vec3::ZERO);
                (q.dot(u), q.dot(v))
            })
            .collect();
        if poly.len() < 3 {
            return false;
        }
        let pu = p.dot(u);
        let pv = p.dot(v);
        // point in polygon (ray casting)
        let mut inside = false;
        let mut j = poly.len() - 1;
        for i in 0..poly.len() {
            let (xi, yi) = poly[i];
            let (xj, yj) = poly[j];
            if ((yi > pv) != (yj > pv)) && (pu < (xj - xi) * (pv - yi) / (yj - yi + 1e-12) + xi) {
                inside = !inside;
            }
            j = i;
        }
        // holes: if inside any hole -> outside
        if inside {
            for hole in f.loops.iter().skip(1) {
                if hole.len() >= 3 {
                    poly = hole
                        .iter()
                        .map(|vid| {
                            let q = self.vert(*vid).unwrap_or(Vec3::ZERO);
                            (q.dot(u), q.dot(v))
                        })
                        .collect();
                    let mut inh = false;
                    let mut j = poly.len() - 1;
                    for i in 0..poly.len() {
                        let (xi, yi) = poly[i];
                        let (xj, yj) = poly[j];
                        if ((yi > pv) != (yj > pv))
                            && (pu < (xj - xi) * (pv - yi) / (yj - yi + 1e-12) + xi)
                        {
                            inh = !inh;
                        }
                        j = i;
                    }
                    if inh {
                        return false;
                    }
                }
            }
        }
        inside
    }

    /// Raycast against all faces. Returns (face id, t, point).
    #[allow(dead_code)]
    pub fn raycast_faces(&self, ray: &Ray) -> Option<(FId, f32, Vec3)> {
        let mut best: Option<(FId, f32, Vec3)> = None;
        for (fid, f) in self.faces.iter().enumerate() {
            let Some(f) = f else { continue };
            for tri in self.face_tris(f) {
                if let Some((t, _, _)) = ray_triangle(ray, tri[0], tri[1], tri[2]) {
                    if best.as_ref().map(|b| t < b.1).unwrap_or(true) {
                        let p = ray.point_at(t);
                        if self.face_on_point(f, p) {
                            best = Some((fid, t, p));
                        }
                    }
                }
            }
        }
        best
    }

    /// Triangulate a face (fan for convex-ish, ear clipping for concave outer loop).
    /// Holes: bridge not supported — returns outer loop triangulation only.
    pub fn face_tris(&self, f: &Face) -> Vec<[Vec3; 3]> {
        let Some(l) = f.loops.first() else { return Vec::new() };
        if l.len() < 3 {
            return Vec::new();
        }
        let pts: Vec<Vec3> = l.iter().map(|v| self.vert(*v).unwrap_or(Vec3::ZERO)).collect();
        let n = self.face_normal(f);
        let (u, v) = plane_basis(n);
        let pts2: Vec<(f32, f32)> = pts
            .iter()
            .map(|p| (p.dot(u), p.dot(v)))
            .collect();
        let idx = ear_clip(&pts2);
        idx.iter()
            .map(|t| [pts[t[0]], pts[t[1]], pts[t[2]]])
            .collect()
    }

    /// Add a face from loops. Returns face id.
    pub fn add_face(&mut self, loops: Vec<Vec<VId>>, material: usize, tag: u32, center: Option<Vec3>) -> FId {
        self.faces.push(Some(Face {
            loops,
            material,
            tag,
            center,
        }));
        self.faces.len() - 1
    }

    /// Extrude a face along its normal by distance d. Returns the new top face id.
    /// If keep_original, the original face stays (separate volume); otherwise it is replaced.
    pub fn extrude_face(&mut self, fid: FId, d: f32, keep_original: bool, material: usize) -> Option<FId> {
        let f = self.faces.get(fid)?.clone()?;
        let n = self.face_normal(&f);
        if n.length() < 1e-9 {
            return None;
        }
        let dir = n.scale(d);
        let mut top_loops: Vec<Vec<VId>> = Vec::new();
        let mut top_map: Vec<(VId, VId)> = Vec::new();
        for l in &f.loops {
            let mut tl = Vec::with_capacity(l.len());
            for vid in l {
                let p = self.vert(*vid)?;
                let nid = self.add_vertex(p.add(dir));
                top_map.push((*vid, nid));
                tl.push(nid);
            }
            top_loops.push(tl);
        }
        // side walls (both loop directions, so normals face outward consistently below)
        for l in &f.loops {
            for i in 0..l.len() {
                let a0 = l[i];
                let b0 = l[(i + 1) % l.len()];
                let a1 = top_map
                    .iter()
                    .find(|(o, _)| *o == a0)
                    .map(|(_, n)| *n)
                    .unwrap_or(a0);
                let b1 = top_map
                    .iter()
                    .find(|(o, _)| *o == b0)
                    .map(|(_, n)| *n)
                    .unwrap_or(b0);
                let _ = self.add_face(
                    vec![vec![a0, b0, b1, a1]],
                    material,
                    f.tag,
                    None,
                );
            }
        }
        let top_fid = self.add_face(top_loops, f.material, f.tag, f.center.map(|c| c.add(dir)));
        // The original face always stays as the bottom of the prism.
        // With keep_original (Ctrl), an extra separate bottom face is added
        // so the new volume is an independent solid.
        if keep_original {
            let _ = self.add_face(f.loops.clone(), f.material, f.tag, f.center);
        }
        Some(top_fid)
    }

    /// Split a face by an edge whose endpoints lie on its outer boundary loop.
    /// Both endpoint vertices must already exist in the loop.
    /// Returns the two new face ids.
    pub fn split_face_by_vertices(&mut self, fid: FId, va: VId, vb: VId) -> Option<(FId, FId)> {
        let f = self.faces.get(fid)?.clone()?;
        let l = f.loops.first()?.clone();
        let ia = l.iter().position(|v| *v == va)?;
        let ib = l.iter().position(|v| *v == vb)?;
        if ia == ib || (ia + 1) % l.len() == ib || (ib + 1) % l.len() == ia {
            return None; // same or adjacent: nothing to split
        }
        let mut side1 = Vec::new();
        let mut i = ia;
        while i != ib {
            side1.push(l[i]);
            i = (i + 1) % l.len();
        }
        side1.push(l[ib]);
        let mut side2 = Vec::new();
        let mut i = ib;
        while i != ia {
            side2.push(l[i]);
            i = (i + 1) % l.len();
        }
        side2.push(l[ia]);
        if side1.len() < 3 || side2.len() < 3 {
            return None;
        }
        let mut holes = f.loops.clone();
        holes.remove(0);
        let h1 = holes.clone();
        let h2 = holes;
        let f1 = self.add_face(
            {
                let mut v = vec![side1];
                v.extend(h1);
                v
            },
            f.material,
            f.tag,
            None,
        );
        let f2 = self.add_face(
            {
                let mut v = vec![side2];
                v.extend(h2);
                v
            },
            f.material,
            f.tag,
            None,
        );
        self.faces[fid] = None;
        Some((f1, f2))
    }

    /// Bounding box of all loose geometry in this context (instances not included).
    pub fn loose_bbox(&self) -> Option<(Vec3, Vec3)> {
        let mut bb: Option<(Vec3, Vec3)> = None;
        for v in self.vertices.iter().flatten() {
            bb = Some(match bb {
                None => (*v, *v),
                Some((mn, mx)) => (
                    Vec3::new(mn.x.min(v.x), mn.y.min(v.y), mn.z.min(v.z)),
                    Vec3::new(mx.x.max(v.x), mx.y.max(v.y), mx.z.max(v.z)),
                ),
            });
        }
        bb
    }

    /// Recursive bounding box including instances.
    pub fn bbox_recursive(&self, depth: usize) -> Option<(Vec3, Vec3)> {
        let mut bb = self.loose_bbox();
        if depth > 8 {
            return bb;
        }
        for inst in self.instances.iter().flatten() {
            let sub = match inst {
                Instance::Group { data, .. } => data.bbox_recursive(depth + 1),
                Instance::Component { .. } => None, // definitions live in the document
            };
            if let Some((mn, mx)) = sub {
                let t = inst.transform();
                let pts = [
                    t.transform_point(mn),
                    t.transform_point(Vec3::new(mx.x, mn.y, mn.z)),
                    t.transform_point(Vec3::new(mn.x, mx.y, mn.z)),
                    t.transform_point(mx),
                    t.transform_point(Vec3::new(mn.x, mn.y, mx.z)),
                    t.transform_point(Vec3::new(mx.x, mn.y, mx.z)),
                    t.transform_point(Vec3::new(mn.x, mx.y, mx.z)),
                    t.transform_point(mx),
                ];
                for p in pts {
                    bb = Some(match bb {
                        None => (p, p),
                        Some((a, b)) => (
                            Vec3::new(a.x.min(p.x), a.y.min(p.y), a.z.min(p.z)),
                            Vec3::new(b.x.max(p.x), b.y.max(p.y), b.z.max(p.z)),
                        ),
                    });
                }
            }
        }
        bb
    }

    /// Signed volume of all geometry (valid only if watertight; used for Entity Info).
    pub fn volume(&self) -> f32 {
        let mut vol = 0.0;
        for f in self.faces.iter().flatten() {
            for tri in self.face_tris(f) {
                vol += tri[0].dot(tri[1].cross(tri[2])) / 6.0;
            }
        }
        vol.abs()
    }

    pub fn entity_count(&self) -> usize {
        self.edges.iter().flatten().count()
            + self.faces.iter().flatten().count()
            + self.instances.iter().flatten().count()
    }
}

fn find_pair(l: &[VId], a: VId, b: VId) -> Option<usize> {
    for i in 0..l.len() {
        let cur = l[i];
        let next = l[(i + 1) % l.len()];
        if (cur == a && next == b) || (cur == b && next == a) {
            return Some(i);
        }
    }
    None
}

fn face_uses_edge(f: &Face, a: VId, b: VId) -> bool {
    f.loops.iter().any(|l| find_pair(l, a, b).is_some())
}

// ---------------------------------------------------------------------------
// Ear clipping triangulation (2D polygon)
// ---------------------------------------------------------------------------

fn cross2(o: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
}

pub fn ear_clip(pts: &[(f32, f32)]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 {
        return Vec::new();
    }
    // orientation
    let mut area2 = 0.0;
    for i in 0..n {
        let j = (i + 1) % n;
        area2 += pts[i].0 * pts[j].1 - pts[j].0 * pts[i].1;
    }
    let ccw = area2 > 0.0;
    let mut idx: Vec<usize> = (0..n).collect();
    let mut tris = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard < 10_000 {
        guard += 1;
        let mut clipped = false;
        for k in 0..idx.len() {
            let i0 = idx[(k + idx.len() - 1) % idx.len()];
            let i1 = idx[k];
            let i2 = idx[(k + 1) % idx.len()];
            let cr = cross2(pts[i0], pts[i1], pts[i2]);
            let convex = if ccw { cr > 1e-9 } else { cr < -1e-9 };
            if !convex {
                continue;
            }
            // any other point inside this ear?
            let mut bad = false;
            for &other in idx.iter() {
                if other == i0 || other == i1 || other == i2 {
                    continue;
                }
                if point_in_tri(pts[other], pts[i0], pts[i1], pts[i2]) {
                    bad = true;
                    break;
                }
            }
            if !bad {
                tris.push([i0, i1, i2]);
                idx.remove(k);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break; // degenerate — fall back to fan below
        }
    }
    if idx.len() == 3 {
        tris.push([idx[0], idx[1], idx[2]]);
    } else if idx.len() > 3 {
        // fallback fan
        for k in 1..idx.len() - 1 {
            tris.push([idx[0], idx[k], idx[k + 1]]);
        }
    }
    tris
}

fn point_in_tri(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let d1 = cross2(a, b, p);
    let d2 = cross2(b, c, p);
    let d3 = cross2(c, a, p);
    let has_neg = d1 < -1e-9 || d2 < -1e-9 || d3 < -1e-9;
    let has_pos = d1 > 1e-9 || d2 > 1e-9 || d3 > 1e-9;
    !(has_neg && has_pos)
}

// ---------------------------------------------------------------------------
// Materials, tags, scenes, document
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Material {
    pub name: String,
    pub color: [u8; 3],
}

impl Material {
    pub fn rgb(&self) -> [f32; 3] {
        [
            self.color[0] as f32 / 255.0,
            self.color[1] as f32 / 255.0,
            self.color[2] as f32 / 255.0,
        ]
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tag {
    pub name: String,
    pub visible: bool,
}

#[allow(dead_code)]
pub const DEFAULT_TAG: u32 = 0;

/// The 8 corners of a bounding box.
pub fn model_box_corners(mn: Vec3, mx: Vec3) -> [Vec3; 8] {
    [
        mn,
        Vec3::new(mx.x, mn.y, mn.z),
        Vec3::new(mn.x, mx.y, mn.z),
        Vec3::new(mx.x, mx.y, mn.z),
        Vec3::new(mn.x, mn.y, mx.z),
        Vec3::new(mx.x, mn.y, mx.z),
        Vec3::new(mn.x, mx.y, mx.z),
        mx,
    ]
}

/// Camera state saved in scenes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CameraState {
    pub target: Vec3,
    pub distance: f32,
    pub azimuth: f32,
    pub elevation: f32,
    pub ortho: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scene {
    pub name: String,
    pub camera: CameraState,
    pub tag_visibility: Vec<bool>,
    pub show_edges: bool,
    pub show_grid: bool,
    pub show_axes: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Definition {
    pub name: String,
    pub data: Context,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub root: Context,
    pub defs: Vec<Definition>,
    pub materials: Vec<Material>,
    pub tags: Vec<Tag>,
    pub scenes: Vec<Scene>,
    pub version: u32,
}

pub const DEFAULT_MATERIALS: &[(&str, [u8; 3])] = &[
    ("Default", [225, 223, 218]),
    ("Asphalt", [90, 90, 95]),
    ("Brick", [160, 82, 60]),
    ("Concrete", [180, 180, 178]),
    ("Grass", [110, 155, 80]),
    ("Metal", [150, 155, 165]),
    ("Roofing", [110, 60, 55]),
    ("Sand", [205, 190, 140]),
    ("Water", [70, 130, 180]),
    ("Wood", [175, 130, 80]),
    ("Glass", [170, 205, 230]),
    ("Red", [200, 60, 55]),
    ("Green", [80, 160, 90]),
    ("Blue", [65, 110, 190]),
    ("Yellow", [230, 195, 60]),
    ("Orange", [235, 140, 50]),
    ("Purple", [145, 95, 180]),
    ("White", [248, 248, 248]),
    ("Black", [40, 40, 45]),
];

impl Document {
    pub fn new() -> Document {
        Document {
            root: Context::new(),
            defs: Vec::new(),
            materials: DEFAULT_MATERIALS
                .iter()
                .map(|(n, c)| Material {
                    name: n.to_string(),
                    color: *c,
                })
                .collect(),
            tags: vec![Tag {
                name: "Untagged".to_string(),
                visible: true,
            }],
            scenes: Vec::new(),
            version: 1,
        }
    }

    #[allow(dead_code)]
    pub fn material_color(&self, idx: usize) -> [f32; 3] {
        self.materials
            .get(idx)
            .map(|m| m.rgb())
            .unwrap_or([0.88, 0.87, 0.85])
    }

    pub fn tag_visible(&self, tag: u32) -> bool {
        self.tags
            .get(tag as usize)
            .map(|t| t.visible)
            .unwrap_or(true)
    }

    pub fn def(&self, name: &str) -> Option<&Definition> {
        self.defs.iter().find(|d| d.name == name)
    }

    /// Recursive bbox incl. component definitions instanced at root.
    pub fn bbox(&self) -> Option<(Vec3, Vec3)> {
        let mut bb = self.root.bbox_recursive(0);
        for inst in self.root.instances.iter().flatten() {
            if let Instance::Component { name: _, def, transform } = inst {
                if let Some((mn, mx)) = self.def(def).map(|d| d.data.bbox_recursive(0)).flatten() {
                    let pts = [
                        transform.transform_point(mn),
                        transform.transform_point(Vec3::new(mx.x, mn.y, mn.z)),
                        transform.transform_point(Vec3::new(mn.x, mx.y, mn.z)),
                        transform.transform_point(mx),
                        transform.transform_point(Vec3::new(mn.x, mn.y, mx.z)),
                        transform.transform_point(Vec3::new(mx.x, mn.y, mx.z)),
                        transform.transform_point(Vec3::new(mn.x, mx.y, mx.z)),
                        transform.transform_point(mx),
                    ];
                    for p in pts {
                        bb = Some(match bb {
                            None => (p, p),
                            Some((a, b)) => (
                                Vec3::new(a.x.min(p.x), a.y.min(p.y), a.z.min(p.z)),
                                Vec3::new(b.x.max(p.x), b.y.max(p.y), b.z.max(p.z)),
                        ),
                        });
                    }
                }
            }
        }
        bb
    }
}

impl Default for Document {
    fn default() -> Self {
        Document::new()
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_dimension_serialization_roundtrip() {
        let mut ctx = super::Context::new();
        let d = super::Dimension {
            from: super::Vec3::new(1.0, 2.0, 0.0),
            to: super::Vec3::new(5.0, 2.0, 0.0),
            offset: super::Vec3::new(0.0, 1.0, 0.0),
            tag: 0,
        };
        ctx.add_dimension(d.clone());
        let json = serde_json::to_string(&ctx).expect("serialize");
        let back: super::Context = serde_json::from_str(&json).expect("deserialize");
        let d2 = back.dimensions[0].clone().expect("dimension kept");
        assert_eq!((d2.from.x, d2.from.y), (1.0, 2.0));
        assert_eq!((d2.to.x, d2.offset.y), (5.0, 1.0));
        // the measured length is preserved through roundtrip
        assert!((d2.from.distance(d2.to) - 4.0).abs() < 1e-6);
    }


    use super::*;

    fn square(cx: &mut Context, x: f32, y: f32, s: f32) -> (FId, [VId; 4]) {
        let a = cx.add_vertex_weld(Vec3::new(x, y, 0.0));
        let b = cx.add_vertex_weld(Vec3::new(x + s, y, 0.0));
        let c = cx.add_vertex_weld(Vec3::new(x + s, y + s, 0.0));
        let d = cx.add_vertex_weld(Vec3::new(x, y + s, 0.0));
        let _ = cx.add_edge(a, b);
        let _ = cx.add_edge(b, c);
        let _ = cx.add_edge(c, d);
        let _ = cx.add_edge(d, a);
        let f = cx.add_face(vec![vec![a, b, c, d]], 0, 0, None);
        (f, [a, b, c, d])
    }

    #[test]
    fn test_square_area() {
        let mut cx = Context::new();
        let (f, _) = square(&mut cx, 0.0, 0.0, 2.0);
        let area = cx.face_area(cx.face(f).unwrap());
        assert!((area - 4.0).abs() < 1e-3, "area = {area}");
    }

    #[test]
    fn test_extrude_volume() {
        let mut cx = Context::new();
        let (f, _) = square(&mut cx, 0.0, 0.0, 2.0);
        let _top = cx.extrude_face(f, 3.0, false, 0).unwrap();
        let v = cx.volume();
        assert!((v - 12.0).abs() < 1e-2, "volume = {v}");
        assert_eq!(cx.faces.iter().flatten().count(), 6);
    }

    #[test]
    fn test_extrude_keep_original() {
        let mut cx = Context::new();
        let (f, _) = square(&mut cx, 0.0, 0.0, 1.0);
        let _top = cx.extrude_face(f, 1.0, true, 0).unwrap();
        assert_eq!(cx.faces.iter().flatten().count(), 7); // original + top + 4 sides
    }

    #[test]
    fn test_split_face() {
        let mut cx = Context::new();
        let (f, vs) = square(&mut cx, 0.0, 0.0, 2.0);
        let (f1, f2) = cx.split_face_by_vertices(f, vs[0], vs[2]).unwrap();
        let a1 = cx.face_area(cx.face(f1).unwrap());
        let a2 = cx.face_area(cx.face(f2).unwrap());
        assert!((a1 - 2.0).abs() < 1e-3 && (a2 - 2.0).abs() < 1e-3, "{a1} {a2}");
        assert!(cx.face(f).is_none());
    }

    #[test]
    fn test_ear_clip_concave() {
        // L-shape
        let pts = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ];
        let tris = ear_clip(&pts);
        assert_eq!(tris.len(), 4);
        let area: f32 = tris
            .iter()
            .map(|t| {
                let a = pts[t[0]];
                let b = pts[t[1]];
                let c = pts[t[2]];
                ((b.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (b.1 - a.1)).abs() * 0.5
            })
            .sum();
        assert!((area - 3.0).abs() < 1e-5, "area {area}");
    }

    #[test]
    fn test_split_edge_updates_face() {
        let mut cx = Context::new();
        let (f, _) = square(&mut cx, 0.0, 0.0, 2.0);
        let e = cx.edges.iter().flatten().next().unwrap().clone();
        let v = cx.split_edge_at(0, 0.5).unwrap();
        let face = cx.face(f).unwrap();
        assert_eq!(face.loops[0].len(), 5);
        assert!(face.loops[0].contains(&v));
    }
}
