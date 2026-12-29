//! ZModeler2 Android native engine (Rust).
//!
//! Modules:
//! - [`core`]   scene types and Wavefront OBJ import/export (host-testable)
//! - [`render`] camera maths and vertex building (host-testable)
//! - `gl`       OpenGL ES 3 renderer (real on Android, stub elsewhere)
//! - `jni_bridge` JNI entry points for `MainActivity`

pub mod core;
pub mod render;

#[cfg(target_os = "android")]
pub mod gl;

#[cfg(not(target_os = "android"))]
#[path = "gl_stub.rs"]
pub mod gl;

mod jni_bridge;

/// Version banner exposed to Rust callers and tests.
pub const ENGINE_BANNER: &str = "zmodeler_native (Rust) 0.3.0 — ARM64 / OpenGL ES 3";
