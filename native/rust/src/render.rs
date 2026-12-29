//! Camera maths and CPU-side vertex building (pure Rust, host-testable).
//!
//! 2026-12-30: replaced the inherited C++ "pseudo" projection/view (which made
//! the viewport look skewed) with a standard OpenGL perspective matrix and a
//! proper look-at orbit camera. Grid now lies flat on the XZ plane (y = 0).

use crate::core::Scene;

/// 21 lines per axis * 2 axes * 2 vertices per line.
pub const GRID_VERTICES: i32 = 84;

/// Vertical field of view in radians (45 degrees).
pub const FIELD_OF_VIEW: f32 = std::f32::consts::FRAC_PI_4;
pub const NEAR: f32 = 0.1;
pub const FAR: f32 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub pan_x: f32,
    pub pan_y: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            yaw: 0.7,
            pitch: 0.45,
            distance: 5.0,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

impl Camera {
    pub const MIN_PITCH: f32 = -1.45;
    pub const MAX_PITCH: f32 = 1.45;
    pub const MIN_DISTANCE: f32 = 1.5;
    pub const MAX_DISTANCE: f32 = 30.0;

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * 0.01;
        self.pitch = (self.pitch + dy * 0.01).clamp(Self::MIN_PITCH, Self::MAX_PITCH);
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.pan_x += dx * 0.003;
        self.pan_y -= dy * 0.003;
    }

    pub fn zoom(&mut self, amount: f32) {
        self.distance =
            (self.distance + amount * 0.01).clamp(Self::MIN_DISTANCE, Self::MAX_DISTANCE);
    }

    pub fn reset(&mut self) {
        *self = Camera::default();
    }

    /// Eye position orbiting the origin at `distance`.
    pub fn eye(&self) -> [f32; 3] {
        let cp = self.pitch.cos();
        [
            self.distance * cp * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * cp * self.yaw.cos(),
        ]
    }
}

pub fn identity() -> [f32; 16] {
    let mut m = [0.0f32; 16];
    m[0] = 1.0;
    m[5] = 1.0;
    m[10] = 1.0;
    m[15] = 1.0;
    m
}

/// Column-major 4x4 multiply: returns `a * b`.
pub fn mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0f32; 16];
    for c in 0..4 {
        for row in 0..4 {
            let mut sum = 0.0f32;
            for k in 0..4 {
                sum += a[k * 4 + row] * b[c * 4 + k];
            }
            out[c * 4 + row] = sum;
        }
    }
    out
}

/// Standard OpenGL perspective projection (column-major).
pub fn projection(aspect: f32) -> [f32; 16] {
    let aspect = if aspect.is_finite() && aspect > 0.0 {
        aspect
    } else {
        1.0
    };
    let f = 1.0 / (FIELD_OF_VIEW * 0.5).tan();
    let mut m = [0.0f32; 16];
    m[0] = f / aspect;
    m[5] = f;
    m[10] = (FAR + NEAR) / (NEAR - FAR);
    m[11] = -1.0;
    m[14] = (2.0 * FAR * NEAR) / (NEAR - FAR);
    m
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-6 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 0.0, -1.0]
    }
}

/// Look-at orbit view matrix: eye orbits the origin, target is the origin,
/// screen-space pan is added as a view translation.
pub fn view(camera: &Camera) -> [f32; 16] {
    let eye = camera.eye();
    let forward = normalize([-eye[0], -eye[1], -eye[2]]);
    let up = [0.0f32, 1.0, 0.0];
    let right = normalize(cross(forward, up));
    let true_up = cross(right, forward);

    let mut m = [0.0f32; 16];
    m[0] = right[0];
    m[4] = right[1];
    m[8] = right[2];
    m[12] = -dot(right, eye) + camera.pan_x;

    m[1] = true_up[0];
    m[5] = true_up[1];
    m[9] = true_up[2];
    m[13] = -dot(true_up, eye) + camera.pan_y;

    m[2] = -forward[0];
    m[6] = -forward[1];
    m[10] = -forward[2];
    m[14] = dot(forward, eye);

    m[15] = 1.0;
    m
}

pub fn mvp(camera: &Camera, width: i32, height: i32) -> [f32; 16] {
    let aspect = width.max(1) as f32 / height.max(1) as f32;
    mul(&projection(aspect), &view(camera))
}

/// Transform an xyz point by a column-major matrix, returning clip-space xyzw.
pub fn transform_point(m: &[f32; 16], point: [f32; 3]) -> [f32; 4] {
    let [x, y, z] = point;
    [
        m[0] * x + m[4] * y + m[8] * z + m[12],
        m[1] * x + m[5] * y + m[9] * z + m[13],
        m[2] * x + m[6] * y + m[10] * z + m[14],
        m[3] * x + m[7] * y + m[11] * z + m[15],
    ]
}

fn push_line(vertices: &mut Vec<f32>, a: [f32; 3], b: [f32; 3]) {
    vertices.extend_from_slice(&[a[0], a[1], a[2], b[0], b[1], b[2]]);
}

/// Build the interleaved xyz vertex buffer: optional ground grid (XZ plane)
/// followed by the scene geometry (triangles, or line segments when wireframe).
pub fn build_vertices(scene: &Scene, wireframe: bool, show_grid: bool) -> Vec<f32> {
    let mut vertices: Vec<f32> = Vec::new();
    if show_grid {
        for i in -10..=10 {
            let t = i as f32 / 2.0;
            // Line along Z at x = t, and line along X at z = t; both on y = 0.
            push_line(&mut vertices, [t, 0.0, -5.0], [t, 0.0, 5.0]);
            push_line(&mut vertices, [-5.0, 0.0, t], [5.0, 0.0, t]);
        }
    }
    for mesh in &scene.meshes {
        for face in &mesh.faces {
            let a = mesh.positions[face.a as usize];
            let b = mesh.positions[face.b as usize];
            let c = mesh.positions[face.c as usize];
            if wireframe {
                push_line(&mut vertices, [a.x, a.y, a.z], [b.x, b.y, b.z]);
                push_line(&mut vertices, [b.x, b.y, b.z], [c.x, c.y, c.z]);
                push_line(&mut vertices, [c.x, c.y, c.z], [a.x, a.y, a.z]);
            } else {
                vertices.extend_from_slice(&[a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z]);
            }
        }
    }
    vertices
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::demo_scene;

    fn approx(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-4, "{a} != {b}");
    }

    #[test]
    fn identity_is_identity() {
        let m = identity();
        assert_eq!(m[0], 1.0);
        assert_eq!(m[5], 1.0);
        assert_eq!(m[10], 1.0);
        assert_eq!(m[15], 1.0);
        assert_eq!(m.iter().filter(|v| **v != 0.0).count(), 4);
    }

    #[test]
    fn multiplying_by_identity_is_a_no_op() {
        let cam = Camera::default();
        let v = view(&cam);
        let out = mul(&identity(), &v);
        for (a, b) in out.iter().zip(v.iter()) {
            approx(*a, *b);
        }
    }

    #[test]
    fn camera_controls_match_limits() {
        let mut cam = Camera::default();
        cam.orbit(100.0, 1000.0);
        approx(cam.yaw, 0.7 + 1.0);
        approx(cam.pitch, Camera::MAX_PITCH);
        cam.orbit(0.0, -100000.0);
        approx(cam.pitch, Camera::MIN_PITCH);
        cam.zoom(-100000.0);
        approx(cam.distance, Camera::MIN_DISTANCE);
        cam.zoom(100000.0);
        approx(cam.distance, Camera::MAX_DISTANCE);
        cam.pan(10.0, 20.0);
        approx(cam.pan_x, 0.03);
        approx(cam.pan_y, -0.06);
        cam.reset();
        assert_eq!(cam, Camera::default());
    }

    #[test]
    fn projection_is_the_standard_frustum() {
        let m = projection(1.0);
        let f = 1.0 / (FIELD_OF_VIEW * 0.5).tan();
        approx(m[0], f);
        approx(m[5], f);
        approx(m[10], (FAR + NEAR) / (NEAR - FAR));
        approx(m[11], -1.0);
        approx(m[14], (2.0 * FAR * NEAR) / (NEAR - FAR));
        assert!(m[10] < -1.0, "far plane maps to +1");
        // Wider aspect squashes x only.
        approx(projection(2.0)[0], f / 2.0);
        // Degenerate aspect stays sane.
        approx(projection(0.0)[0], f);
    }

    #[test]
    fn view_puts_the_origin_in_front_of_the_camera() {
        let cam = Camera::default();
        let v = view(&cam);
        let origin = transform_point(&v, [0.0, 0.0, 0.0]);
        approx(origin[0], 0.0);
        approx(origin[1], 0.0);
        approx(origin[2], -cam.distance);
        approx(origin[3], 1.0);
    }

    #[test]
    fn mvp_maps_the_origin_to_clip_space_center() {
        let cam = Camera::default();
        let m = mvp(&cam, 1080, 1920);
        assert!(m.iter().all(|v| v.is_finite()), "{m:?}");
        let clip = transform_point(&m, [0.0, 0.0, 0.0]);
        approx(clip[0], 0.0);
        approx(clip[1], 0.0);
        assert!(clip[3] > 0.0, "w must be positive (in front of camera)");
        let ndc_z = clip[2] / clip[3];
        assert!(
            (-1.0..=1.0).contains(&ndc_z),
            "origin must be inside frustum, z={ndc_z}"
        );
    }

    #[test]
    fn cube_vertex_is_visible_from_the_default_camera() {
        let cam = Camera::default();
        let m = mvp(&cam, 1080, 1920);
        let clip = transform_point(&m, [1.0, 1.0, 1.0]);
        assert!(clip[3] > 0.0);
        let ndc = [clip[0] / clip[3], clip[1] / clip[3]];
        assert!(
            ndc[0].abs() <= 1.0 && ndc[1].abs() <= 1.0,
            "corner off-screen: {ndc:?}"
        );
    }

    #[test]
    fn grid_is_flat_on_xz_and_has_eighty_four_vertices() {
        let scene = demo_scene();
        let vertices = build_vertices(&scene, false, true);
        let grid_floats = GRID_VERTICES as usize * 3;
        assert_eq!(vertices.len(), grid_floats + 12 * 9);
        for vertex in 0..GRID_VERTICES as usize {
            let y = vertices[vertex * 3 + 1];
            approx(y, 0.0);
        }
        let no_grid = build_vertices(&scene, false, false);
        assert_eq!(no_grid.len(), 12 * 9);
    }

    #[test]
    fn wireframe_emits_three_lines_per_face() {
        let scene = demo_scene();
        let vertices = build_vertices(&scene, true, false);
        // 12 faces * 3 edges * 2 vertices * 3 floats
        assert_eq!(vertices.len(), 12 * 3 * 2 * 3);
    }
}
