//! JNI entry points consumed by `MainActivity.kt` (Android-only).
//!
//! Symbols cover both the activity-level declarations and the renderer
//! declarations inside the `ZmSurfaceView` inner class (JNI mangles `$` as
//! `_00024`).

use crate::gl;
use jni::objects::{JObject, JString};
use jni::sys::{jboolean, jfloat, jint, jstring, JNI_FALSE, JNI_TRUE};
use jni::JNIEnv;

fn java_bool(value: bool) -> jboolean {
    if value {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}

fn java_string(env: &mut JNIEnv, text: &str) -> jstring {
    env.new_string(text)
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

fn read_path(env: &mut JNIEnv, path: &JString) -> Option<String> {
    env.get_string(path).ok().map(|value| value.into())
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeStatus<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
) -> jstring {
    java_string(&mut env, "Native ARM64 engine ready — OpenGL ES 3 (Rust)")
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeDrainLog<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
) -> jstring {
    let text = gl::drain_log();
    java_string(&mut env, &text)
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeOrbit(
    _env: JNIEnv,
    _this: JObject,
    dx: jfloat,
    dy: jfloat,
) {
    gl::orbit(dx, dy);
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativePan(
    _env: JNIEnv,
    _this: JObject,
    dx: jfloat,
    dy: jfloat,
) {
    gl::pan(dx, dy);
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeZoom(
    _env: JNIEnv,
    _this: JObject,
    amount: jfloat,
) {
    gl::zoom(amount);
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeResetCamera(
    _env: JNIEnv,
    _this: JObject,
) {
    gl::reset_camera();
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeToggleGrid(
    _env: JNIEnv,
    _this: JObject,
) {
    gl::toggle_grid();
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeToggleWireframe(
    _env: JNIEnv,
    _this: JObject,
) {
    gl::toggle_wireframe();
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeLoadObj<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    path: JString<'local>,
) -> jboolean {
    let Some(path) = read_path(&mut env, &path) else {
        return JNI_FALSE;
    };
    java_bool(gl::load_obj(&path))
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeSaveObj<'local>(
    mut env: JNIEnv<'local>,
    _this: JObject<'local>,
    path: JString<'local>,
) -> jboolean {
    let Some(path) = read_path(&mut env, &path) else {
        return JNI_FALSE;
    };
    java_bool(gl::save_obj(&path))
}

// Renderer callbacks are declared inside the `ZmSurfaceView` inner class.
// Export both the inner-class names (the ones Kotlin actually binds) and the
// activity-level names used by the earlier C++ build.

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_00024ZmSurfaceView_nativeSurfaceCreated(
    _env: JNIEnv,
    _this: JObject,
) {
    gl::surface_created();
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_00024ZmSurfaceView_nativeSurfaceChanged(
    _env: JNIEnv,
    _this: JObject,
    width: jint,
    height: jint,
) {
    gl::surface_changed(width, height);
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_00024ZmSurfaceView_nativeDrawFrame(
    _env: JNIEnv,
    _this: JObject,
) {
    gl::draw_frame();
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeSurfaceCreated(
    _env: JNIEnv,
    _this: JObject,
) {
    gl::surface_created();
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeSurfaceChanged(
    _env: JNIEnv,
    _this: JObject,
    width: jint,
    height: jint,
) {
    gl::surface_changed(width, height);
}

#[no_mangle]
pub extern "system" fn Java_com_example_zmodeler_MainActivity_nativeDrawFrame(
    _env: JNIEnv,
    _this: JObject,
) {
    gl::draw_frame();
}
