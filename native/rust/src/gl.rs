//! OpenGL ES 3 viewport: raw GLESv3 bindings, shader program, mesh/grid drawing.
//!
//! Android-only module (the crate's host build uses only `core` and `render`).

use crate::core::{self, Scene};
use crate::render::{self, Camera, GRID_VERTICES};
use std::ffi::{c_char, c_int, c_void, CString};
use std::ptr;
use std::sync::Mutex;

type GlEnum = u32;
type GlUint = u32;
type GlInt = i32;
type GlSizei = i32;
type GlBoolean = u8;

const GL_VERTEX_SHADER: GlEnum = 0x8B31;
const GL_FRAGMENT_SHADER: GlEnum = 0x8B30;
const GL_COMPILE_STATUS: GlEnum = 0x8B81;
const GL_LINK_STATUS: GlEnum = 0x8B82;
const GL_ARRAY_BUFFER: GlEnum = 0x8892;
const GL_STREAM_DRAW: GlEnum = 0x88E0;
const GL_FLOAT: GlEnum = 0x1406;
const GL_FALSE: GlBoolean = 0;
const GL_LINES: GlEnum = 0x0001;
const GL_TRIANGLES: GlEnum = 0x0004;
const GL_DEPTH_TEST: GlEnum = 0x0B71;
const GL_COLOR_BUFFER_BIT: GlEnum = 0x4000;
const GL_DEPTH_BUFFER_BIT: GlEnum = 0x0100;

const VERTEX_SRC: &str = "#version 300 es\nlayout(location=0) in vec3 p; uniform mat4 mvp; void main(){gl_Position=mvp*vec4(p,1.0);}";
const FRAGMENT_SRC: &str = "#version 300 es\nprecision mediump float; uniform vec4 u_color; out vec4 c; void main(){c=u_color;}";

#[link(name = "GLESv3")]
extern "C" {
    fn glCreateShader(shader_type: GlEnum) -> GlUint;
    fn glShaderSource(
        shader: GlUint,
        count: GlSizei,
        strings: *const *const c_char,
        lengths: *const GlInt,
    );
    fn glCompileShader(shader: GlUint);
    fn glGetShaderiv(shader: GlUint, pname: GlEnum, params: *mut GlInt);
    fn glGetShaderInfoLog(shader: GlUint, max_len: GlSizei, length: *mut GlSizei, log: *mut c_char);
    fn glDeleteShader(shader: GlUint);
    fn glCreateProgram() -> GlUint;
    fn glAttachShader(program: GlUint, shader: GlUint);
    fn glLinkProgram(program: GlUint);
    fn glGetProgramiv(program: GlUint, pname: GlEnum, params: *mut GlInt);
    fn glGetProgramInfoLog(
        program: GlUint,
        max_len: GlSizei,
        length: *mut GlSizei,
        log: *mut c_char,
    );
    fn glDeleteProgram(program: GlUint);
    fn glGenBuffers(count: GlSizei, buffers: *mut GlUint);
    fn glDeleteBuffers(count: GlSizei, buffers: *const GlUint);
    fn glBindBuffer(target: GlEnum, buffer: GlUint);
    fn glBufferData(target: GlEnum, size: isize, data: *const c_void, usage: GlEnum);
    fn glEnableVertexAttribArray(index: GlUint);
    fn glVertexAttribPointer(
        index: GlUint,
        size: GlInt,
        kind: GlEnum,
        normalized: GlBoolean,
        stride: GlSizei,
        pointer: *const c_void,
    );
    fn glDrawArrays(mode: GlEnum, first: GlInt, count: GlSizei);
    fn glUseProgram(program: GlUint);
    fn glGetUniformLocation(program: GlUint, name: *const c_char) -> GlInt;
    fn glUniformMatrix4fv(location: GlInt, count: GlSizei, transpose: GlBoolean, value: *const f32);
    fn glUniform4f(location: GlInt, x: f32, y: f32, z: f32, w: f32);
    fn glEnable(cap: GlEnum);
    fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    fn glClear(mask: GlEnum);
    fn glViewport(x: GlInt, y: GlInt, width: GlSizei, height: GlSizei);
}

#[link(name = "log")]
extern "C" {
    fn __android_log_print(prio: c_int, tag: *const c_char, fmt: *const c_char, ...) -> c_int;
}

const LOG_TAG: &str = "ZModelerNative";
const LOG_PRIO_ERROR: c_int = 6;
const MAX_LOG_LINES: usize = 200;

/// Ring buffer mirrored to logcat and drained by `MainActivity.nativeDrainLog()`.
static LOG_LINES: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log_error(message: &str) {
    if let Ok(mut lines) = LOG_LINES.lock() {
        lines.push(message.to_string());
        while lines.len() > MAX_LOG_LINES {
            lines.remove(0);
        }
    }
    if let (Ok(tag), Ok(fmt), Ok(msg)) = (
        CString::new(LOG_TAG),
        CString::new("%s"),
        CString::new(message.replace('\0', " ")),
    ) {
        let _ = unsafe {
            __android_log_print(LOG_PRIO_ERROR, tag.as_ptr(), fmt.as_ptr(), msg.as_ptr())
        };
    }
}

/// Return and clear the buffered native log lines (one per line).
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

fn compile_shader(kind: GlEnum, source: &str) -> GlUint {
    let source = CString::new(source).expect("shader source has no NUL");
    let ptr = source.as_ptr();
    unsafe {
        let shader = glCreateShader(kind);
        glShaderSource(shader, 1, &ptr, ptr::null());
        glCompileShader(shader);
        let mut ok: GlInt = 0;
        glGetShaderiv(shader, GL_COMPILE_STATUS, &mut ok);
        if ok == 0 {
            let mut log = vec![0u8; 512];
            glGetShaderInfoLog(
                shader,
                log.len() as GlSizei,
                ptr::null_mut(),
                log.as_mut_ptr() as *mut c_char,
            );
            let text = String::from_utf8_lossy(&log[..log.len().min(511)]);
            log_error(&format!(
                "shader compile failed: {}",
                text.trim_end_matches('\0')
            ));
            glDeleteShader(shader);
            return 0;
        }
        shader
    }
}

struct Engine {
    scene: Scene,
    camera: Camera,
    program: GlUint,
    vbo: GlUint,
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
            program: 0,
            vbo: 0,
            width: 1,
            height: 1,
            wireframe: false,
            show_grid: true,
        }
    }
}

static ENGINE: Mutex<Option<Engine>> = Mutex::new(None);

fn with_engine<T>(f: impl FnOnce(&mut Engine) -> T) -> T {
    let mut guard = ENGINE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let engine = guard.get_or_insert_with(Engine::default);
    f(engine)
}

impl Engine {
    fn ensure_scene(&mut self) {
        if self.scene.meshes.is_empty() {
            self.scene = core::demo_scene();
        }
    }

    fn create_program(&mut self) {
        unsafe {
            if self.program != 0 {
                glDeleteProgram(self.program);
                self.program = 0;
            }
            if self.vbo != 0 {
                let old = self.vbo;
                glDeleteBuffers(1, &old);
                self.vbo = 0;
            }
            let vs = compile_shader(GL_VERTEX_SHADER, VERTEX_SRC);
            let fs = compile_shader(GL_FRAGMENT_SHADER, FRAGMENT_SRC);
            if vs == 0 || fs == 0 {
                if vs != 0 {
                    glDeleteShader(vs);
                }
                if fs != 0 {
                    glDeleteShader(fs);
                }
                return;
            }
            let program = glCreateProgram();
            glAttachShader(program, vs);
            glAttachShader(program, fs);
            glLinkProgram(program);
            let mut linked: GlInt = 0;
            glGetProgramiv(program, GL_LINK_STATUS, &mut linked);
            if linked == 0 {
                let mut log = vec![0u8; 512];
                glGetProgramInfoLog(
                    program,
                    log.len() as GlSizei,
                    ptr::null_mut(),
                    log.as_mut_ptr() as *mut c_char,
                );
                let text = String::from_utf8_lossy(&log[..log.len().min(511)]);
                log_error(&format!(
                    "program link failed: {}",
                    text.trim_end_matches('\0')
                ));
                glDeleteProgram(program);
            } else {
                self.program = program;
            }
            glDeleteShader(vs);
            glDeleteShader(fs);
            let mut vbo: GlUint = 0;
            glGenBuffers(1, &mut vbo);
            self.vbo = vbo;
            glEnable(GL_DEPTH_TEST);
            glClearColor(0.07, 0.08, 0.1, 1.0);
            log_error(&format!(
                "surface created: program={} vbo={}",
                self.program, self.vbo
            ));
        }
    }

    fn draw(&mut self) {
        self.ensure_scene();
        unsafe {
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
            if self.program == 0 || self.vbo == 0 {
                return;
            }
            let mvp = render::mvp(&self.camera, self.width, self.height);
            glUseProgram(self.program);
            let mvp_location =
                glGetUniformLocation(self.program, b"mvp\0".as_ptr() as *const c_char);
            glUniformMatrix4fv(mvp_location, 1, GL_FALSE, mvp.as_ptr());
            let color_location =
                glGetUniformLocation(self.program, b"u_color\0".as_ptr() as *const c_char);

            let vertices = render::build_vertices(&self.scene, self.wireframe, self.show_grid);
            glBindBuffer(GL_ARRAY_BUFFER, self.vbo);
            glBufferData(
                GL_ARRAY_BUFFER,
                (vertices.len() * std::mem::size_of::<f32>()) as isize,
                vertices.as_ptr() as *const c_void,
                GL_STREAM_DRAW,
            );
            glEnableVertexAttribArray(0);
            glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, 0, ptr::null());

            let total_vertices = (vertices.len() / 3) as GlSizei;
            let grid_vertices = if self.show_grid { GRID_VERTICES } else { 0 };
            if self.show_grid {
                // Grid: light grey, distinct from the mesh colour.
                glUniform4f(color_location, 0.42, 0.44, 0.50, 1.0);
                glDrawArrays(GL_LINES, 0, grid_vertices);
            }
            let mesh_vertices = total_vertices - grid_vertices;
            if mesh_vertices > 0 {
                glUniform4f(color_location, 0.25, 0.65, 0.95, 1.0);
                glDrawArrays(
                    if self.wireframe {
                        GL_LINES
                    } else {
                        GL_TRIANGLES
                    },
                    grid_vertices,
                    mesh_vertices,
                );
            }
            glBindBuffer(GL_ARRAY_BUFFER, 0);
        }
    }
}

pub fn surface_created() {
    with_engine(|engine| {
        engine.ensure_scene();
        engine.create_program();
    });
}

pub fn surface_changed(width: i32, height: i32) {
    with_engine(|engine| {
        engine.width = width.max(1);
        engine.height = height.max(1);
        log_error(&format!(
            "surface changed: {}x{}",
            engine.width, engine.height
        ));
        unsafe { glViewport(0, 0, engine.width, engine.height) }
    });
}

pub fn draw_frame() {
    with_engine(|engine| engine.draw());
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
            let meshes = scene.meshes.len();
            let faces: usize = scene.meshes.iter().map(|m| m.faces.len()).sum();
            with_engine(|engine| engine.scene = scene);
            log_error(&format!("OBJ loaded: {path} ({meshes} mesh, {faces} face)"));
            true
        }
        Err(error) => {
            log_error(&format!("OBJ load failed: {path}: {error}"));
            false
        }
    }
}

pub fn save_obj(path: &str) -> bool {
    with_engine(|engine| match core::export_obj(path, &engine.scene) {
        Ok(()) => {
            log_error(&format!("OBJ saved: {path}"));
            true
        }
        Err(error) => {
            log_error(&format!("OBJ save failed: {path}: {error}"));
            false
        }
    })
}
