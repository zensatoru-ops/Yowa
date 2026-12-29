//! Non-Android stand-in for [`crate::gl`].
//!
//! The real OpenGL ES 3 renderer lives in `gl.rs` and is compiled on Android
//! only. This stub keeps the crate (and therefore the JNI symbol table)
//! buildable and testable on desktop hosts: state is tracked, nothing is drawn.

use crate::core::{self, Scene};
use crate::render::Camera;
use std::sync::Mutex;

struct Engine {
    scene: Scene,
    camera: Camera,
    width: i32,
    height: i32,
    wireframe: bool,
    show_grid: bool,
}

impl Default for Engine {
    fn default() -> Self {
        Engine {
            scene: core::demo_scene(),
            camera: Camera::default(),
            width: 1,
            height: 1,
            wireframe: false,
            show_grid: true,
        }
    }
}

static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);
static LOG_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log(message: &str) {
    if let Ok(mut lines) = LOG_LINES.lock() {
        lines.push(message.to_string());
    }
}

/// Return and clear the buffered log lines (host stub parity with `gl.rs`).
pub fn drain_log() -> String {
    match LOG_LINES.lock() {
        Ok(mut lines) => {
            let text = lines.join("\n");
            lines.clear();
            text
        }
        Err(_) => String::new(),
    }
}

fn with_engine<T>(f: impl FnOnce(&mut Engine) -> T) -> T {
    let mut guard = ENGINE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let engine = guard.get_or_insert_with(Engine::default);
    f(engine)
}

pub fn surface_created() {
    with_engine(|engine| {
        if engine.scene.meshes.is_empty() {
            engine.scene = core::demo_scene();
        }
    });
}

pub fn surface_changed(width: i32, height: i32) {
    with_engine(|engine| {
        engine.width = width.max(1);
        engine.height = height.max(1);
        log(&format!(
            "surface changed: {}x{}",
            engine.width, engine.height
        ));
    });
}

pub fn draw_frame() {
    with_engine(|_engine| {});
}

pub fn orbit(dx: f32, dy: f32) {
    with_engine(|engine| engine.camera.orbit(dx, dy));
}

pub fn pan(dx: f32, dy: f32) {
    with_engine(|engine| engine.camera.pan(dx, dy));
}

pub fn zoom(amount: f32) {
    with_engine(|engine| engine.camera.zoom(amount));
}

pub fn reset_camera() {
    with_engine(|engine| engine.camera.reset());
}

pub fn toggle_grid() {
    with_engine(|engine| engine.show_grid = !engine.show_grid);
}

pub fn toggle_wireframe() {
    with_engine(|engine| engine.wireframe = !engine.wireframe);
}

pub fn load_obj(path: &str) -> bool {
    match core::import_obj(path) {
        Ok(scene) => {
            with_engine(|engine| engine.scene = scene);
            log(&format!("OBJ loaded: {path}"));
            true
        }
        Err(error) => {
            log(&format!("OBJ load failed: {path}: {error}"));
            false
        }
    }
}

pub fn save_obj(path: &str) -> bool {
    with_engine(|engine| core::export_obj(path, &engine.scene).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_stub_tracks_camera_and_files() {
        reset_camera();
        orbit(100.0, 0.0);
        zoom(-100000.0);
        let distance = with_engine(|engine| engine.camera.distance);
        assert_eq!(distance, Camera::MIN_DISTANCE);
        reset_camera();
        assert_eq!(with_engine(|engine| engine.camera), Camera::default());

        let dir = std::env::temp_dir();
        let path = dir.join("zmodeler_rs_host_stub.obj");
        let path_str = path.to_str().unwrap();
        assert!(save_obj(path_str));
        assert!(load_obj(path_str));
        assert!(!load_obj("/nonexistent/zmodeler-stub.obj"));
        let _ = std::fs::remove_file(&path);
    }
}
