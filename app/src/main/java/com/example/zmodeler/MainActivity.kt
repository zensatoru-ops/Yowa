package com.example.zmodeler

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.opengl.GLSurfaceView
import android.opengl.GLES20
import android.os.Bundle
import android.widget.Toast
import android.view.MotionEvent
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView
import java.io.File

class MainActivity : Activity() {
    private lateinit var status: TextView
    private lateinit var viewport: ZmSurfaceView
    private var lastX = 0f
    private var lastY = 0f
    private var twoFinger = false

    override fun onCreate(state: Bundle?) {
        super.onCreate(state)
        try { System.loadLibrary("zmodeler_native") } catch (error: UnsatisfiedLinkError) {
            Toast.makeText(this, "Native engine unavailable: ${error.message}", Toast.LENGTH_LONG).show()
        }
        buildUi()
    }

    private fun buildUi() {
        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(10, 10, 10, 10) }
        status = TextView(this).apply { text = "Native editor starting..."; setPadding(0, 4, 0, 4) }
        viewport = ZmSurfaceView()
        viewport.setEGLConfigChooser(8, 8, 8, 8, 16, 0)
        viewport.setOnTouchListener { _, event ->
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN -> { lastX = event.x; lastY = event.y; twoFinger = false; true }
                MotionEvent.ACTION_POINTER_DOWN -> { twoFinger = true; true }
                MotionEvent.ACTION_MOVE -> {
                    if (twoFinger || event.pointerCount > 1) nativePan(event.x - lastX, event.y - lastY)
                    else nativeOrbit(event.x - lastX, event.y - lastY)
                    lastX = event.x; lastY = event.y; true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> { twoFinger = false; true }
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
        root.addView(status)
        root.addView(viewport, LinearLayout.LayoutParams(-1, 0, 1f))
        root.addView(row1)
        root.addView(row2)
        setContentView(root)
    }

    private fun button(label: String, action: () -> Unit) = Button(this).apply {
        text = label
        setOnClickListener { action() }
    }

    private fun openObj() {
        startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            type = "*/*"
            addCategory(Intent.CATEGORY_OPENABLE)
        }, REQUEST_OPEN)
    }

    private fun saveObj() {
        val file = File(cacheDir, "zmodeler-scene.obj")
        status.text = if (nativeSaveObj(file.absolutePath)) "Saved OBJ: ${file.absolutePath}" else "OBJ save failed"
    }

    @Deprecated("Activity result API")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != REQUEST_OPEN || resultCode != RESULT_OK) return
        val uri: Uri = data?.data ?: return
        val file = File(cacheDir, "opened.obj")
        val input = contentResolver.openInputStream(uri)
        if (input == null) { status.text = "Cannot read selected document"; return }
        input.use { source -> file.outputStream().use { destination -> source.copyTo(destination) } }
        status.text = if (nativeLoadObj(file.absolutePath)) "Loaded OBJ: $uri" else "OBJ load failed"
    }

    private external fun nativeStatus(): String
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
            setEGLContextClientVersion(3)
            setRenderer(object : Renderer {
                override fun onSurfaceCreated(gl: javax.microedition.khronos.opengles.GL10?, config: javax.microedition.khronos.egl.EGLConfig?) = nativeSurfaceCreated()
                override fun onSurfaceChanged(gl: javax.microedition.khronos.opengles.GL10?, width: Int, height: Int) = nativeSurfaceChanged(width, height)
                override fun onDrawFrame(gl: javax.microedition.khronos.opengles.GL10?) = nativeDrawFrame()
            })
            renderMode = RENDERMODE_CONTINUOUSLY
        }
        private external fun nativeSurfaceCreated()
        private external fun nativeSurfaceChanged(width: Int, height: Int)
        private external fun nativeDrawFrame()
    }

    companion object { private const val REQUEST_OPEN = 43 }
}
