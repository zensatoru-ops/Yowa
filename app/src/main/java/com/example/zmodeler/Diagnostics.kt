package com.example.zmodeler

import android.content.ContentUris
import android.content.ContentValues
import android.content.Context
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import java.io.File
import java.text.SimpleDateFormat
import java.util.Collections
import java.util.Date
import java.util.Locale

/**
 * In-app log buffer + crash recorder.
 *
 * Everything the app does ends up in the "Logs" dialog so a force-close can be
 * diagnosed without adb: the uncaught-exception handler stores the stack trace
 * in filesDir/last-crash.txt and the next launch shows it inside the app.
 */
object Diagnostics {
    private const val MAX_LINES = 400
    private const val LOG_FILE = "zmodeler.log"
    private const val CRASH_FILE = "last-crash.txt"

    private val lines: MutableList<String> = Collections.synchronizedList(ArrayList<String>())
    private val stamp = SimpleDateFormat("HH:mm:ss.SSS", Locale.US)
    @Volatile private var logFile: File? = null

    fun init(context: Context) {
        logFile = File(context.filesDir, LOG_FILE)
        if (logFile?.exists() == true && (logFile?.length() ?: 0) > 64 * 1024) {
            runCatching { logFile?.writeText("") }
        }
    }

    fun line(tag: String, message: String) {
        val entry = "${stamp.format(Date())} $tag: $message"
        lines.add(entry)
        while (lines.size > MAX_LINES) lines.removeAt(0)
        runCatching { logFile?.appendText("$entry\n") }
    }

    fun block(title: String, body: String) {
        lines.add("----- $title -----")
        if (body.isNotBlank()) lines.add(body.trim())
    }

    fun dump(): String = synchronized(lines) { lines.joinToString("\n") }

    fun crashFile(context: Context) = File(context.filesDir, CRASH_FILE)

    /** Store the throwable and return its textual form. */
    fun recordCrash(context: Context, error: Throwable): String {
        val text = runCatching { error.stackTraceToString() }
            .getOrElse { "${error.javaClass.name}: ${error.message}" }
        line("CRASH", error.toString())
        runCatching { crashFile(context).writeText(text) }
        runCatching { logFile?.appendText("CRASH\n$text\n") }
        return text
    }

    fun readPreviousCrash(context: Context): String? = runCatching {
        val file = crashFile(context)
        if (file.exists() && file.length() > 0) file.readText() else null
    }.getOrNull()

    fun clearPreviousCrash(context: Context) {
        runCatching { crashFile(context).delete() }
    }

    // ------------------------------------------------------------ export ---

    /**
     * Copy the log text somewhere the user can open with a file manager:
     * Android 10+ -> MediaStore Downloads (`Download/zmodeler-log.txt`),
     * older devices -> app external downloads folder.
     * Returns a human-readable location or an error message.
     */
    fun exportLog(context: Context, text: String): String = runCatching {
        val name = "zmodeler-log.txt"
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            val resolver = context.contentResolver
            val collection = MediaStore.Downloads.EXTERNAL_CONTENT_URI
            var uri: Uri? = null
            resolver.query(
                collection,
                arrayOf(MediaStore.MediaColumns._ID, MediaStore.MediaColumns.DISPLAY_NAME),
                null,
                null,
                null
            )?.use { cursor ->
                val idColumn = cursor.getColumnIndex(MediaStore.MediaColumns._ID)
                val nameColumn = cursor.getColumnIndex(MediaStore.MediaColumns.DISPLAY_NAME)
                while (cursor.moveToNext()) {
                    if (cursor.getString(nameColumn) == name) {
                        uri = ContentUris.withAppendedId(collection, cursor.getLong(idColumn))
                        break
                    }
                }
            }
            if (uri == null) {
                val values = ContentValues().apply {
                    put(MediaStore.MediaColumns.DISPLAY_NAME, name)
                    put(MediaStore.MediaColumns.MIME_TYPE, "text/plain")
                    put(MediaStore.MediaColumns.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS)
                }
                uri = resolver.insert(collection, values)
            }
            val target = uri ?: return@runCatching "gagal: MediaStore tidak mengizinkan"
            resolver.openOutputStream(target, "wt")?.use { it.write(text.toByteArray()) }
            "Download/$name"
        } else {
            val dir = context.getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS) ?: context.filesDir
            val file = File(dir, name)
            file.writeText(text)
            file.absolutePath
        }
    }.getOrElse { "gagal export: $it" }
}
