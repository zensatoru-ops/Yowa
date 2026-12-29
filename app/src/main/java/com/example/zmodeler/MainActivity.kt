package com.example.zmodeler

import android.app.Activity
import android.app.AlertDialog
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.opengl.GLSurfaceView
import android.os.Build
import android.os.Bundle
import android.text.InputType
import android.view.MotionEvent
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.widget.Toast
import java.io.File

class MainActivity : Activity() {
    private lateinit var status: TextView
    private lateinit var viewport: ZmSurfaceView
    private var lastX = 0f
    private var lastY = 0f
    private var twoFinger = false
    private var lastSpan = 0f
    private var nativeLoaded = false

    /** Distance between the first two pointers, or 0 when only one is down. */
    private fun spanOf(event: MotionEvent): Float {
        if (event.pointerCount < 2) return 0f
        val dx = event.getX(0) - event.getX(1)
        val dy = event.getY(0) - event.getY(1)
        return kotlin.math.sqrt(dx * dx + dy * dy)
    }

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        Diagnostics.init(this)
        installCrashHandler()
        logDevice()
        Diagnostics.line("app", "onCreate")
        // Early flush: if loadLibrary (or anything below) hard-crashes, the file exists.
        Diagnostics.exportLog(this, Diagnostics.dump())

        status = TextView(this)
        try {
            System.loadLibrary("zmodeler_native")
            nativeLoaded = true
            Diagnostics.line("native", "loadLibrary ok: ${nativeStatus()}")
        } catch (error: Throwable) {
            nativeLoaded = false
            Diagnostics.line("native", "loadLibrary FAILED: $error")
            Toast.makeText(this, "Native engine unavailable: ${error.message}", Toast.LENGTH_LONG).show()
        }
        buildUi()
        showPreviousCrashIfAny()
        val logLocation = Diagnostics.exportLog(this, collectLogs())
        Diagnostics.line("app", "log exported: $logLocation")
    }

    private fun installCrashHandler() {
        val previous = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler { thread, error ->
            Diagnostics.recordCrash(applicationContext, error)
            // Also drop the log somewhere the user can open with a file manager.
            Diagnostics.exportLog(applicationContext, Diagnostics.dump())
            previous?.uncaughtException(thread, error)
        }
    }

    private fun logDevice() {
        Diagnostics.line(
            "device",
            "${Build.MANUFACTURER} ${Build.MODEL}, Android ${Build.VERSION.RELEASE} (SDK ${Build.VERSION.SDK_INT}), " +
                "abis=${Build.SUPPORTED_ABIS.joinToString(",")}"
        )
    }

    private fun showPreviousCrashIfAny() {
        val previousCrash = Diagnostics.readPreviousCrash(this)
        if (previousCrash == null) {
            Diagnostics.line("app", "tidak ada crash sebelumnya")
            return
        }
        Diagnostics.block("CRASH SEBELUMNYA", previousCrash)
        status.text = "Crash sebelumnya terdeteksi — tekan Logs untuk lihat detail"
    }

    private fun buildUi() {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(10, 10, 10, 10)
        }
        status.text = statusText()
        status.setPadding(0, 4, 0, 8)
        viewport = ZmSurfaceView()
        viewport.setOnTouchListener { _, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> {
                    lastX = event.x; lastY = event.y; lastSpan = 0f; twoFinger = false; true
                }
                MotionEvent.ACTION_POINTER_DOWN -> {
                    twoFinger = event.pointerCount > 1
                    lastX = event.getX(0); lastY = event.getY(0)
                    lastSpan = spanOf(event)
                    Diagnostics.line("touch", "pointer down, count=${event.pointerCount}")
                    true
                }
                MotionEvent.ACTION_MOVE -> {
                    val x = event.getX(0)
                    val y = event.getY(0)
                    if (event.pointerCount > 1) {
                        // Two fingers: drag pans, spread/pinch zooms.
                        nativePan(x - lastX, y - lastY)
                        val span = spanOf(event)
                        if (lastSpan > 0f && span > 0f) nativeZoom((lastSpan - span) * 0.8f)
                        lastSpan = span
                    } else {
                        nativeOrbit(x - lastX, y - lastY)
                    }
                    lastX = x; lastY = y; true
                }
                MotionEvent.ACTION_POINTER_UP -> {
                    twoFinger = false
                    lastSpan = 0f
                    // Continue from the remaining finger so the view does not jump.
                    val remaining = if (event.actionIndex == 0) 1 else 0
                    if (event.pointerCount > 1) {
                        lastX = event.getX(remaining); lastY = event.getY(remaining)
                    }
                    true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> { twoFinger = false; lastSpan = 0f; true }
                else -> true
            }
        }
        val row1 = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        row1.addView(button("Open OBJ") { openObj() })
        row1.addView(button("Save OBJ") { saveObj() })
        row1.addView(button("Reset") { nativeResetCamera() })
        val row2 = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        row2.addView(button("Grid") { nativeToggleGrid() })
        row2.addView(button("Wireframe") { nativeToggleWireframe() })
        row2.addView(button("Zoom +") { nativeZoom(-35f) })
        row2.addView(button("Zoom -") { nativeZoom(35f) })
        val row3 = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
        row3.addView(button("Logs") { showLogs() })
        row3.addView(button("Share logs") { shareLogs() })
        root.addView(status)
        root.addView(viewport, LinearLayout.LayoutParams(-1, 0, 1f))
        root.addView(row1)
        root.addView(row2)
        root.addView(row3)
        setContentView(root)
    }

    private fun statusText(): String =
        if (nativeLoaded) "Native ARM64 engine siap — tekan Logs untuk log" else "Native engine TIDAK termuat — tekan Logs"

    private fun button(label: String, action: () -> Unit) = Button(this).apply {
        text = label
        setOnClickListener { action() }
    }

    // ---------------------------------------------------------------- logs ---

    private fun collectLogs(): String {
        val nativeLog = if (!nativeLoaded) {
            "native library not loaded"
        } else runCatching { nativeDrainLog() }.getOrElse { "nativeDrainLog error: $it" }
        val extra = StringBuilder()
        if (nativeLog.isNotBlank()) extra.append("----- NATIVE (Rust) -----\n").append(nativeLog.trim()).append("\n")
        return Diagnostics.dump() + "\n" + extra
    }

    private fun showLogs() {
        val wholeLog = collectLogs()
        val where = Diagnostics.exportLog(this, wholeLog)
        Toast.makeText(this, "Log juga tersimpan di: $where", Toast.LENGTH_LONG).show()
        val text = TextView(this).apply {
            typeface = android.graphics.Typeface.MONOSPACE
            setTextIsSelectable(true)
            setInputType(InputType.TYPE_NULL)
            textSize = 10f
            setText(wholeLog)
            setPadding(24, 24, 24, 24)
        }
        val scroll = ScrollView(this).apply {
            addView(text)
            layoutParams = LinearLayout.LayoutParams(-1, 0, 1f)
        }
        AlertDialog.Builder(this)
            .setTitle("Logs")
            .setView(scroll)
            .setPositiveButton("Copy") { _, _ ->
                copyToClipboard(collectLogs())
                Toast.makeText(this, "Logs disalin", Toast.LENGTH_SHORT).show()
            }
            .setNeutralButton("Share") { _, _ -> shareLogs() }
            .setNegativeButton("Close", null)
            .show()
    }

    private fun copyToClipboard(content: String) {
        val manager = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        manager.setPrimaryClip(ClipData.newPlainText("ZModeler logs", content))
    }

    private fun shareLogs() {
        val intent = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_SUBJECT, "ZModeler2 Android logs")
            putExtra(Intent.EXTRA_TEXT, collectLogs())
        }
        startActivity(Intent.createChooser(intent, "Share logs"))
    }

    // ------------------------------------------------------------ file IO ---

    private fun openObj() {
        startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            type = "*/*"
            addCategory(Intent.CATEGORY_OPENABLE)
        }, REQUEST_OPEN)
    }

    private fun saveObj() {
        val file = File(cacheDir, "zmodeler-scene.obj")
        val ok = runCatching { nativeSaveObj(file.absolutePath) }.getOrElse {
            Diagnostics.line("io", "saveObj exception: $it"); false
        }
        Diagnostics.line("io", "saveObj ok=$ok path=${file.absolutePath}")
        status.text = if (ok) "Saved OBJ: ${file.absolutePath}" else "OBJ save failed"
    }

    @Deprecated("Activity result API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != REQUEST_OPEN || resultCode != RESULT_OK) return
        val uri: Uri = data?.data ?: return
        val file = File(cacheDir, "opened.obj")
        val input = contentResolver.openInputStream(uri)
        if (input == null) {
            Diagnostics.line("io", "openInputStream null for $uri")
            status.text = "Cannot read selected document"
            return
        }
        input.use { source -> file.outputStream().use { destination -> source.copyTo(destination) } }
        val ok = runCatching { nativeLoadObj(file.absolutePath) }.getOrElse {
            Diagnostics.line("io", "loadObj exception: $it"); false
        }
        Diagnostics.line("io", "loadObj ok=$ok uri=$uri")
        status.text = if (ok) "Loaded OBJ: $uri" else "OBJ load failed"
    }

    // --------------------------------------------------------------- JNI ----

    private external fun nativeStatus(): String
    private external fun nativeDrainLog(): String
    private external fun nativeOrbit(dx: Float, dy: Float)
    private external fun nativePan(dx: Float, dy: Float)
    private external fun nativeZoom(amount: Float)
    private external fun nativeResetCamera()
    private external fun nativeToggleGrid()
    private external fun nativeToggleWireframe()
    private external fun nativeLoadObj(path: String): Boolean
    private external fun nativeSaveObj(path: String): Boolean

    private inner class ZmSurfaceView : GLSurfaceView(this@MainActivity) {
        init {
            // Order matters: GLSurfaceView throws "setRenderer has already been called"
            // if any EGL chooser is configured after setRenderer().
            setEGLContextClientVersion(3)
            setEGLConfigChooser(8, 8, 8, 8, 16, 0)
            Diagnostics.line("gl", "EGL config chooser set (r8g8b8a8 depth16 stencil0), context ES3")
            setRenderer(object : Renderer {
                override fun onSurfaceCreated(gl: javax.microedition.khronos.opengles.GL10?, config: javax.microedition.khronos.egl.EGLConfig?) {
                    try {
                        nativeSurfaceCreated()
                        Diagnostics.line("gl", "onSurfaceCreated ok")
                    } catch (error: Throwable) {
                        Diagnostics.line("gl", "onSurfaceCreated FAILED: $error")
                        throw error
                    }
                }

                override fun onSurfaceChanged(gl: javax.microedition.khronos.opengles.GL10?, width: Int, height: Int) {
                    try {
                        nativeSurfaceChanged(width, height)
                        Diagnostics.line("gl", "onSurfaceChanged ${width}x$height")
                    } catch (error: Throwable) {
                        Diagnostics.line("gl", "onSurfaceChanged FAILED: $error")
                        throw error
                    }
                }

                override fun onDrawFrame(gl: javax.microedition.khronos.opengles.GL10?) {
                    try {
                        nativeDrawFrame()
                    } catch (error: Throwable) {
                        Diagnostics.line("gl", "onDrawFrame FAILED: $error")
                        throw error
                    }
                }
            })
            renderMode = RENDERMODE_CONTINUOUSLY
        }

        private external fun nativeSurfaceCreated()
        private external fun nativeSurfaceChanged(width: Int, height: Int)
        private external fun nativeDrawFrame()
    }

    companion object { private const val REQUEST_OPEN = 43 }
}
