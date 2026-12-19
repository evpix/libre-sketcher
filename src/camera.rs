//! Orbit camera: target, distance, azimuth/elevation, perspective and parallel
//! projection, standard views, pixel-accurate project/unproject.

use crate::math::{Mat4, Vec3};
use crate::model::CameraState;
use serde::{Deserialize, Serialize};

pub const MIN_EL: f32 = -89.9;
pub const MAX_EL: f32 = 89.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StandardView {
    Top,
    Bottom,
    Front,
    Back,
    Left,
    Right,
    Iso,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Camera {
    pub target: Vec3,
    pub distance: f32,
    /// azimuth: rotation around +Z, 0 = looking from -Y toward +Y
    pub azimuth: f32,
    /// elevation in degrees
    pub elevation: f32,
    pub ortho: bool,
    pub fov_deg: f32,
    pub min_dist: f32,
    pub max_dist: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            target: Vec3::ZERO,
            distance: 20.0,
            azimuth: 45.0,
            elevation: 25.0,
            ortho: false,
            fov_deg: 45.0,
            min_dist: 0.05,
            max_dist: 100_000.0,
        }
    }
}

impl Camera {
    pub fn eye(&self) -> Vec3 {
        let el = self.elevation.to_radians();
        let az = self.azimuth.to_radians();
        let d = self.distance;
        let y = -d * el.cos() * az.cos();
        let x = d * el.cos() * az.sin();
        let z = d * el.sin();
        self.target.add(Vec3::new(x, y, z))
    }

    pub fn view(&self) -> Mat4 {
        Mat4::look_at(self.eye(), self.target, Vec3::Z)
    }

    pub fn proj(&self, aspect: f32) -> Mat4 {
        if self.ortho {
            let h = 2.0 * self.distance * (self.fov_deg.to_radians() * 0.5).tan();
            let w = h * aspect.max(0.1);
            let near = -self.distance * 10.0 - 100.0;
            let far = self.distance * 10.0 + 100.0;
            Mat4::ortho(w, h, near, far)
        } else {
            let near = (self.distance * 0.005).max(0.01);
            let far = (self.distance * 20.0).max(near * 100.0);
            Mat4::perspective(self.fov_deg.to_radians(), aspect.max(0.1), near, far)
        }
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        self.proj(aspect).mul_mat(&self.view())
    }

    /// World -> screen pixels. Returns None if behind camera.
    pub fn project(&self, p: Vec3, size_px: (f32, f32)) -> Option<(f32, f32)> {
        let aspect = size_px.0 / size_px.1.max(1.0);
        let vp = self.view_proj(aspect);
        let m = &vp.m;
        let cx = m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12];
        let cy = m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13];
        let cw = m[3] * p.x + m[7] * p.y + m[11] * p.z + m[15];
        if cw <= 0.0 {
            return None;
        }
        let ndc_x = cx / cw;
        let ndc_y = cy / cw;
        let sx = (ndc_x * 0.5 + 0.5) * size_px.0;
        let sy = (1.0 - (ndc_y * 0.5 + 0.5)) * size_px.1;
        Some((sx, sy))
    }

    /// Screen pixels -> ray into the world.
    /// Built analytically from the camera basis — no matrix inversion, no
    /// dependence on the clip planes: exact for perspective and ortho.
    pub fn unproject_ray(&self, px: (f32, f32), size_px: (f32, f32)) -> crate::math::Ray {
        let aspect = size_px.0 / size_px.1.max(1.0);
        let eye = self.eye();
        let view = self.view();
        let m = &view.m;
        // basis in ROWS of the column-major view matrix
        let right = Vec3::new(m[0], m[4], m[8]).normalized();
        let up = Vec3::new(m[1], m[5], m[9]).normalized();
        let fwd = Vec3::new(-m[2], -m[6], -m[10]).normalized();
        let half_h = (self.fov_deg.to_radians() * 0.5).tan();
        let ndc_x = (px.0 / size_px.0) * 2.0 - 1.0;
        let ndc_y = 1.0 - (px.1 / size_px.1) * 2.0;
        if self.ortho {
            // orthographic: parallel ray through the shifted cursor point
            let h = 2.0 * self.distance * half_h;
            let w = h * aspect;
            let origin = eye
                .add(right.scale(ndc_x * w * 0.5))
                .add(up.scale(ndc_y * h * 0.5));
            crate::math::Ray::new(origin, fwd)
        } else {
            // perspective: direction through the image plane point
            let dir = fwd
                .add(right.scale(ndc_x * aspect * half_h))
                .add(up.scale(ndc_y * half_h))
                .normalized();
            crate::math::Ray::new(eye, dir)
        }
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.azimuth += dx * 0.5;
        self.elevation = (self.elevation + dy * 0.5).clamp(MIN_EL, MAX_EL);
    }

    pub fn pan(&mut self, dx: f32, dy: f32, viewport_h: f32) {
        let view = self.view();
        let m = &view.m;
        // the view matrix stores the basis in ROWS (column-major layout):
        // row0 = right, row1 = up, row2 = -forward
        let right = Vec3::new(m[0], m[4], m[8]);
        let up = Vec3::new(m[1], m[5], m[9]);
        // world units per screen point at the target distance
        let h = 2.0 * self.distance * (self.fov_deg.to_radians() * 0.5).tan();
        let scale = h / viewport_h.max(1.0);
        self.target = self
            .target
            .add(right.scale(-dx * scale))
            .add(up.scale(dy * scale));
    }

    pub fn zoom(&mut self, factor: f32) {
        let d = (self.distance * factor).clamp(self.min_dist, self.max_dist);
        self.distance = d;
    }

    /// Zoom keeping the world point under `screen_pos` (viewport-local points)
    /// fixed on screen — exactly like SketchUp.
    ///
    /// The orbit direction (azimuth/elevation) never changes while zooming,
    /// so only the distance and the target move. Perspective: the new eye
    /// lies on the same cursor ray, at distance/f from the anchor plane:
    /// E' = P − (P − E)/f, T' = P − (P − T)/f (all three points stay
    /// collinear with the cursor ray, so P stays exactly under the cursor).
    /// Ortho: the eye and direction stay; the target offset scales by 1/f,
    /// which scales the whole image about the cursor point.
    pub fn zoom_towards(&mut self, factor: f32, screen_pos: (f32, f32), size_px: (f32, f32)) {
        let f = factor.max(1e-3);
        let ray = self.unproject_ray(screen_pos, size_px);
        let eye = self.eye();
        let fwd = self.target.sub(eye).normalized();
        let denom = ray.dir.dot(fwd);
        if denom.abs() < 1e-6 {
            self.zoom(f);
            return;
        }
        // anchor: cursor ray ∩ plane through the target ⟂ view direction
        let t = self.target.sub(ray.origin).dot(fwd) / denom;
        if t <= 1e-6 {
            self.zoom(f);
            return;
        }
        let anchor = ray.point_at(t);
        if self.ortho {
            // Ortho: the image scales about the screen position of the anchor.
            // Keep the anchor's NDC offset from the target constant:
            // target' = anchor - (anchor - target)/f, mirroring the
            // perspective formula but about the parallel projection.
            let new_target = anchor.sub(anchor.sub(self.target).scale(1.0 / f));
            let dist = (self.distance / f).clamp(self.min_dist, self.max_dist);
            self.target = new_target;
            self.distance = dist;
        } else {
            let new_eye = anchor.sub(anchor.sub(eye).scale(1.0 / f));
            let new_target = anchor.sub(anchor.sub(self.target).scale(1.0 / f));
            let dist = new_eye.distance(new_target).clamp(self.min_dist, self.max_dist);
            // orbit angles are unchanged by construction; keep them and only
            // move the target (eye is derived from target+angles+distance)
            self.target = new_target;
            self.distance = dist;
        }
    }

    pub fn fit_bbox(&mut self, bb: Option<(Vec3, Vec3)>) {
        let (mn, mx) = match bb {
            Some(v) => v,
            None => {
                self.target = Vec3::ZERO;
                self.distance = 20.0;
                return;
            }
        };
        let center = mn.lerp(mx, 0.5);
        let radius = mn.distance(mx) * 0.5;
        let r = if radius < 1e-3 { 1.0 } else { radius };
        self.target = center;
        let fov = self.fov_deg.to_radians() * 0.5;
        self.distance = (r / fov.sin()).clamp(self.min_dist, self.max_dist);
    }

    pub fn standard_view(&mut self, v: StandardView) {
        let (az, el) = match v {
            StandardView::Top => (0.0, 89.9),
            StandardView::Bottom => (0.0, -89.9),
            StandardView::Front => (0.0, 0.0),
            StandardView::Back => (180.0, 0.0),
            StandardView::Left => (-90.0, 0.0),
            StandardView::Right => (90.0, 0.0),
            StandardView::Iso => (45.0, 35.264),
        };
        self.azimuth = az;
        self.elevation = el;
    }

    pub fn to_state(&self) -> CameraState {
        CameraState {
            target: self.target,
            distance: self.distance,
            azimuth: self.azimuth,
            elevation: self.elevation,
            ortho: self.ortho,
        }
    }

    pub fn from_state(&mut self, s: &CameraState) {
        self.target = s.target;
        self.distance = s.distance;
        self.azimuth = s.azimuth;
        self.elevation = s.elevation;
        self.ortho = s.ortho;
    }
}
