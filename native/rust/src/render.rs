//! Camera maths and CPU-side vertex building (pure Rust, host-testable).
//!
//! Mirrors the OpenGL ES 3 viewport maths from the original C++ implementation
//! (`native/zmodeler_native.cpp`) so the visual result does not change.

use crate::core::Scene;

pub const GRID_VERTICES: i32 = 84;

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

pub fn projection(aspect: f32) -> [f32; 16] {
    let mut m = [0.0f32; 16];
    let f = 1.0 / (0.5f32).tan();
    m[0] = f / aspect;
    m[5] = f;
    m[10] = -1.001;
    m[11] = -1.0;
    m[14] = -0.2001;
    m
}

pub fn view(camera: &Camera) -> [f32; 16] {
    let cp = camera.pitch.cos();
    let ex = camera.distance * cp * camera.yaw.sin();
    let ey = camera.distance * camera.pitch.sin();
    let ez = camera.distance * cp * camera.yaw.cos();
    let l = (ex * ex + ey * ey + ez * ez).sqrt();
    let (fx, fy, fz) = (-ex / l, -ey / l, -ez / l);
    let (sx, sz) = (fz, -fx);
    let sl = (sx * sx + sz * sz).sqrt();
    let (rx, rz) = (sx / sl, sz / sl);
    let ux = -rz * fy;
    let uy = rz * fx - rx * fz;
    let uz = rx * fy;

    let mut m = identity();
    m[0] = rx;
    m[8] = rz;
    m[1] = ux;
    m[5] = uy;
    m[9] = uz;
    m[2] = -fx;
    m[6] = -fy;
    m[10] = -fz;
    m[12] = camera.pan_x;
    m[13] = camera.pan_y;
    m
}

pub fn mvp(camera: &Camera, width: i32, height: i32) -> [f32; 16] {
    let aspect = width.max(1) as f32 / height.max(1) as f32;
    mul(&projection(aspect), &view(camera))
}

fn push_line(vertices: &mut Vec<f32>, a: [f32; 3], b: [f32; 3]) {
    vertices.extend_from_slice(&[a[0], a[1], a[2], b[0], b[1], b[2]]);
}

/// Build the interleaved xyz vertex buffer: optional ground grid followed by
/// the scene geometry (triangles, or line segments when wireframe is on).
pub fn build_vertices(scene: &Scene, wireframe: bool, show_grid: bool) -> Vec<f32> {
    let mut vertices: Vec<f32> = Vec::new();
    if show_grid {
        for i in -10..=10 {
            let t = i as f32 / 2.0;
            push_line(&mut vertices, [t, -1.0, 0.0], [t, 1.0, 0.0]);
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
    fn camera_controls_match_cpp_limits() {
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
    fn grid_emits_eighty_four_vertices() {
        let scene = demo_scene();
        let vertices = build_vertices(&scene, false, true);
        let grid_floats = GRID_VERTICES as usize * 3;
        assert_eq!(vertices.len(), grid_floats + 12 * 9);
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

    #[test]
    fn mvp_is_finite_for_default_camera() {
        let m = mvp(&Camera::default(), 1080, 1920);
        assert!(m.iter().all(|v| v.is_finite()), "{m:?}");
    }
}
