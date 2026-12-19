//! Minimal 3D math library: vectors, 4x4 matrices, rays, and intersection helpers.
//! Column-major matrices compatible with OpenGL conventions.

use serde::{Deserialize, Serialize};

pub const EPS: f32 = 1e-6;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 0.0 };
    #[allow(dead_code)]
    pub const ONE: Vec3 = Vec3 { x: 1.0, y: 1.0, z: 1.0 };
    pub const X: Vec3 = Vec3 { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y: Vec3 = Vec3 { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z: Vec3 = Vec3 { x: 0.0, y: 0.0, z: 1.0 };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Vec3 { x, y, z }
    }

    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn scale(self, s: f32) -> Vec3 {
        Vec3::new(self.x * s, self.y * s, self.z * s)
    }
    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn length2(self) -> f32 {
        self.dot(self)
    }
    pub fn normalized(self) -> Vec3 {
        let l = self.length();
        if l < EPS {
            Vec3::ZERO
        } else {
            self.scale(1.0 / l)
        }
    }
    pub fn distance(self, o: Vec3) -> f32 {
        self.sub(o).length()
    }
    pub fn lerp(self, o: Vec3, t: f32) -> Vec3 {
        self.add(o.sub(self).scale(t))
    }
    #[allow(dead_code)]
    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl std::ops::Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::add(self, o)
    }
}
impl std::ops::Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::sub(self, o)
    }
}
impl std::ops::Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, s: f32) -> Vec3 {
        Vec3::scale(self, s)
    }
}
impl std::ops::Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

/// Axis identifiers, matching the classic modeler color scheme (X=red, Y=green, Z=blue).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    X,
    Y,
    Z,
}

#[allow(dead_code)]
impl Axis {
    pub fn dir(self) -> Vec3 {
        match self {
            Axis::X => Vec3::X,
            Axis::Y => Vec3::Y,
            Axis::Z => Vec3::Z,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Axis::X => "red",
            Axis::Y => "green",
            Axis::Z => "blue",
        }
    }
}

/// 4x4 matrix, column-major like OpenGL.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mat4 {
    pub m: [f32; 16],
}

impl Mat4 {
    pub fn identity() -> Mat4 {
        Mat4 {
            m: [
                1.0, 0.0, 0.0, 0.0, //
                0.0, 1.0, 0.0, 0.0, //
                0.0, 0.0, 1.0, 0.0, //
                0.0, 0.0, 0.0, 1.0,
            ],
        }
    }

    pub fn translation(t: Vec3) -> Mat4 {
        let mut r = Mat4::identity();
        r.m[12] = t.x;
        r.m[13] = t.y;
        r.m[14] = t.z;
        r
    }

    pub fn scaling(s: Vec3) -> Mat4 {
        let mut r = Mat4::identity();
        r.m[0] = s.x;
        r.m[5] = s.y;
        r.m[10] = s.z;
        r
    }

    /// Rotation about an arbitrary axis (right-handed).
    pub fn rotation_axis(axis: Vec3, angle_rad: f32) -> Mat4 {
        let a = axis.normalized();
        let (s, c) = angle_rad.sin_cos();
        let t = 1.0 - c;
        let (x, y, z) = (a.x, a.y, a.z);
        Mat4 {
            m: [
                t * x * x + c,
                t * x * y + s * z,
                t * x * z - s * y,
                0.0,
                t * x * y - s * z,
                t * y * y + c,
                t * y * z + s * x,
                0.0,
                t * x * z + s * y,
                t * y * z - s * x,
                t * z * z + c,
                0.0,
                0.0,
                0.0,
                0.0,
                1.0,
            ],
        }
    }

    pub fn mul_mat(&self, o: &Mat4) -> Mat4 {
        let a = &self.m;
        let b = &o.m;
        let mut r = [0.0f32; 16];
        for col in 0..4 {
            for row in 0..4 {
                let mut sum = 0.0;
                for k in 0..4 {
                    sum += a[k * 4 + row] * b[col * 4 + k];
                }
                r[col * 4 + row] = sum;
            }
        }
        Mat4 { m: r }
    }

    /// Transform a point (w=1). Assumes the matrix has no projective distortion.
    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let m = &self.m;
        Vec3::new(
            m[0] * p.x + m[4] * p.y + m[8] * p.z + m[12],
            m[1] * p.x + m[5] * p.y + m[9] * p.z + m[13],
            m[2] * p.x + m[6] * p.y + m[10] * p.z + m[14],
        )
    }

    /// Transform a direction (w=0).
    pub fn transform_dir(&self, d: Vec3) -> Vec3 {
        let m = &self.m;
        Vec3::new(
            m[0] * d.x + m[4] * d.y + m[8] * d.z,
            m[1] * d.x + m[5] * d.y + m[9] * d.z,
            m[2] * d.x + m[6] * d.y + m[10] * d.z,
        )
    }

    /// General 4x4 inverse (cofactor expansion). Returns None if singular.
    pub fn inverse(&self) -> Option<Mat4> {
        let m = &self.m;
        let mut inv = [0.0f32; 16];

        inv[0] = m[5] * m[10] * m[15] - m[5] * m[11] * m[14] - m[9] * m[6] * m[15]
            + m[9] * m[7] * m[14]
            + m[13] * m[6] * m[11]
            - m[13] * m[7] * m[10];
        inv[4] = -m[4] * m[10] * m[15] + m[4] * m[11] * m[14] + m[8] * m[6] * m[15]
            - m[8] * m[7] * m[14]
            - m[12] * m[6] * m[11]
            + m[12] * m[7] * m[10];
        inv[8] = m[4] * m[9] * m[15] - m[4] * m[11] * m[13] - m[8] * m[5] * m[15]
            + m[8] * m[7] * m[13]
            + m[12] * m[5] * m[11]
            - m[12] * m[7] * m[9];
        inv[12] = -m[4] * m[9] * m[14] + m[4] * m[10] * m[13] + m[8] * m[5] * m[14]
            - m[8] * m[6] * m[13]
            - m[12] * m[5] * m[10]
            + m[12] * m[6] * m[9];
        inv[1] = -m[1] * m[10] * m[15] + m[1] * m[11] * m[14] + m[9] * m[2] * m[15]
            - m[9] * m[3] * m[14]
            - m[13] * m[2] * m[11]
            + m[13] * m[3] * m[10];
        inv[5] = m[0] * m[10] * m[15] - m[0] * m[11] * m[14] - m[8] * m[2] * m[15]
            + m[8] * m[3] * m[14]
            + m[12] * m[2] * m[11]
            - m[12] * m[3] * m[10];
        inv[9] = -m[0] * m[9] * m[15] + m[0] * m[11] * m[13] + m[8] * m[1] * m[15]
            - m[8] * m[3] * m[13]
            - m[12] * m[1] * m[11]
            + m[12] * m[3] * m[9];
        inv[13] = m[0] * m[9] * m[14] - m[0] * m[10] * m[13] - m[8] * m[1] * m[14]
            + m[8] * m[2] * m[13]
            + m[12] * m[1] * m[10]
            - m[12] * m[2] * m[9];
        inv[2] = m[1] * m[6] * m[15] - m[1] * m[7] * m[14] - m[5] * m[2] * m[15]
            + m[5] * m[3] * m[14]
            + m[13] * m[2] * m[7]
            - m[13] * m[3] * m[6];
        inv[6] = -m[0] * m[6] * m[15] + m[0] * m[7] * m[14] + m[4] * m[2] * m[15]
            - m[4] * m[3] * m[14]
            - m[12] * m[2] * m[7]
            + m[12] * m[3] * m[6];
        inv[10] = m[0] * m[5] * m[15] - m[0] * m[7] * m[13] - m[4] * m[1] * m[15]
            + m[4] * m[3] * m[13]
            + m[12] * m[1] * m[7]
            - m[12] * m[3] * m[5];
        inv[14] = -m[0] * m[5] * m[14] + m[0] * m[6] * m[13] + m[4] * m[1] * m[14]
            - m[4] * m[2] * m[13]
            - m[12] * m[1] * m[6]
            + m[12] * m[2] * m[5];
        inv[3] = -m[1] * m[6] * m[11] + m[1] * m[7] * m[10] + m[5] * m[2] * m[11]
            - m[5] * m[3] * m[10]
            - m[9] * m[2] * m[7]
            + m[9] * m[3] * m[6];
        inv[7] = m[0] * m[6] * m[11] - m[0] * m[7] * m[10] - m[4] * m[2] * m[11]
            + m[4] * m[3] * m[10]
            + m[8] * m[2] * m[7]
            - m[8] * m[3] * m[6];
        inv[11] = -m[0] * m[5] * m[11] + m[0] * m[7] * m[9] + m[4] * m[1] * m[11]
            - m[4] * m[3] * m[9]
            - m[8] * m[1] * m[7]
            + m[8] * m[3] * m[5];
        inv[15] = m[0] * m[5] * m[10] - m[0] * m[6] * m[9] - m[4] * m[1] * m[10]
            + m[4] * m[2] * m[9]
            + m[8] * m[1] * m[6]
            - m[8] * m[2] * m[5];

        let det = m[0] * inv[0] + m[1] * inv[4] + m[2] * inv[8] + m[3] * inv[12];
        if det.abs() < 1e-12 {
            return None;
        }
        let inv_det = 1.0 / det;
        for v in inv.iter_mut() {
            *v *= inv_det;
        }
        Some(Mat4 { m: inv })
    }

    #[allow(dead_code)]
    pub fn transpose(&self) -> Mat4 {
        let m = &self.m;
        let t = |i: usize, j: usize| m[j * 4 + i];
        Mat4 {
            m: [
                t(0, 0), t(1, 0), t(2, 0), t(3, 0), //
                t(0, 1), t(1, 1), t(2, 1), t(3, 1), //
                t(0, 2), t(1, 2), t(2, 2), t(3, 2), //
                t(0, 3), t(1, 3), t(2, 3), t(3, 3),
            ],
        }
    }

    /// Right-handed look-at with +Z up world convention (camera looks along -Z in view space).
    pub fn look_at(eye: Vec3, target: Vec3, up: Vec3) -> Mat4 {
        let f = target.sub(eye).normalized(); // forward
        let mut u = up;
        if f.cross(u).length() < EPS {
            // forward parallel to up: pick any perpendicular
            u = if up.dot(Vec3::Z).abs() > 0.9 {
                Vec3::X
            } else {
                Vec3::Z
            };
        }
        let s = f.cross(u).normalized(); // side (right)
        u = s.cross(f);

        let mut r = Mat4::identity();
        r.m[0] = s.x;
        r.m[4] = s.y;
        r.m[8] = s.z;
        r.m[1] = u.x;
        r.m[5] = u.y;
        r.m[9] = u.z;
        r.m[2] = -f.x;
        r.m[6] = -f.y;
        r.m[10] = -f.z;
        r.m[12] = -s.dot(eye);
        r.m[13] = -u.dot(eye);
        r.m[14] = f.dot(eye);
        r
    }

    pub fn perspective(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let nf = 1.0 / (near - far);
        let mut r = Mat4::identity();
        r.m[0] = f / aspect;
        r.m[5] = f;
        r.m[10] = (far + near) * nf;
        r.m[11] = -1.0;
        r.m[14] = 2.0 * far * near * nf;
        // w-row: w_clip = -z_view — the identity's m[15] = 1 must be cleared,
        // otherwise every w gets +w_view and the projection skews.
        r.m[15] = 0.0;
        r
    }

    pub fn ortho(width: f32, height: f32, near: f32, far: f32) -> Mat4 {
        let nf = 1.0 / (near - far);
        let mut r = Mat4::identity();
        r.m[0] = 2.0 / width;
        r.m[5] = 2.0 / height;
        r.m[10] = 2.0 * nf;
        r.m[14] = (far + near) * nf;
        r
    }
}

/// A ray with origin and normalized direction.
#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, dir: Vec3) -> Ray {
        Ray {
            origin,
            dir: dir.normalized(),
        }
    }
    pub fn point_at(&self, t: f32) -> Vec3 {
        self.origin.add(self.dir.scale(t))
    }
}

/// Ray-triangle intersection (Möller–Trumbore). Returns (t, u, v).
pub fn ray_triangle(ray: &Ray, a: Vec3, b: Vec3, c: Vec3) -> Option<(f32, f32, f32)> {
    let e1 = b.sub(a);
    let e2 = c.sub(a);
    let p = ray.dir.cross(e2);
    let det = e1.dot(p);
    if det.abs() < 1e-9 {
        return None;
    }
    let inv_det = 1.0 / det;
    let t_vec = ray.origin.sub(a);
    let u = t_vec.dot(p) * inv_det;
    if u < -1e-6 || u > 1.0 + 1e-6 {
        return None;
    }
    let q = t_vec.cross(e1);
    let v = ray.dir.dot(q) * inv_det;
    if v < -1e-6 || u + v > 1.0 + 1e-6 {
        return None;
    }
    let t = e2.dot(q) * inv_det;
    if t > 1e-4 {
        Some((t, u, v))
    } else {
        None
    }
}

/// Ray-plane intersection. Plane: point p0, unit normal n.
pub fn ray_plane(ray: &Ray, p0: Vec3, n: Vec3) -> Option<f32> {
    let denom = ray.dir.dot(n);
    if denom.abs() < 1e-9 {
        return None;
    }
    let t = p0.sub(ray.origin).dot(n) / denom;
    if t > 1e-4 {
        Some(t)
    } else {
        None
    }
}

/// Closest point on segment [a, b] to point p, and its parameter in [0,1].
pub fn closest_point_on_segment(p: Vec3, a: Vec3, b: Vec3) -> (Vec3, f32) {
    let ab = b.sub(a);
    let len2 = ab.length2();
    if len2 < EPS {
        return (a, 0.0);
    }
    let t = ((p.sub(a)).dot(ab) / len2).clamp(0.0, 1.0);
    (a.add(ab.scale(t)), t)
}

/// Distance from point p to ray (returns (distance, t_along_ray)).
pub fn point_ray_distance(p: Vec3, ray: &Ray) -> (f32, f32) {
    let w = p.sub(ray.origin);
    let t = w.dot(ray.dir);
    let closest = ray.origin.add(ray.dir.scale(t.max(0.0)));
    (p.distance(closest), t.max(0.0))
}

/// Build an orthonormal basis on a plane with the first axis as aligned to world axes as possible.
pub fn plane_basis(normal: Vec3) -> (Vec3, Vec3) {
    let n = normal.normalized();
    let ref_axis = if n.dot(Vec3::Z).abs() < 0.9 {
        Vec3::Z
    } else {
        Vec3::X
    };
    let u = ref_axis.sub(n.scale(ref_axis.dot(n))).normalized();
    let v = n.cross(u).normalized();
    (u, v)
}

/// Distance from point to triangle (3D).
#[allow(dead_code)]
pub fn point_triangle_distance(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f32 {
    // Try closest point on each edge and inside via barycentric projection.
    let ab = b.sub(a);
    let ac = c.sub(a);
    let ap = p.sub(a);
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return p.distance(a);
    }
    let bp = p.sub(b);
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return p.distance(b);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return p.distance(a.add(ab.scale(t)));
    }
    let cp = p.sub(c);
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return p.distance(c);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return p.distance(a.add(ac.scale(t)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return p.distance(b.add(c.sub(b).scale(t)));
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    let inside = a.add(ab.scale(v)).add(ac.scale(w));
    p.distance(inside)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mat_inverse() {
        let m = Mat4::translation(Vec3::new(1.0, 2.0, 3.0))
            .mul_mat(&Mat4::rotation_axis(Vec3::new(0.3, 0.8, 0.5), 1.2));
        let inv = m.inverse().unwrap();
        let id = m.mul_mat(&inv);
        for i in 0..16 {
            assert!((id.m[i] - Mat4::identity().m[i]).abs() < 1e-4);
        }
    }

    #[test]
    fn test_ray_triangle() {
        let ray = Ray::new(Vec3::new(0.1, 0.1, 5.0), Vec3::new(0.0, 0.0, -1.0));
        let hit = ray_triangle(
            &ray,
            Vec3::ZERO,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        );
        assert!(hit.is_some());
        assert!((hit.unwrap().0 - 5.0).abs() < 1e-4);
    }

    #[test]
    fn test_look_at() {
        let v = Mat4::look_at(Vec3::new(0.0, -5.0, 3.0), Vec3::ZERO, Vec3::Z);
        let p = v.transform_point(Vec3::ZERO);
        assert!(p.z < -4.0); // in front of camera (looking down -Z)
    }
}
