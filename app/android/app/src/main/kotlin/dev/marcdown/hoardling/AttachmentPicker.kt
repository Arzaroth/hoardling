package dev.marcdown.hoardling

import android.app.Activity
import android.content.Intent
import android.provider.OpenableColumns
import io.flutter.plugin.common.MethodChannel
import java.io.InputStream
import kotlin.concurrent.thread

internal val attachmentTypes = mapOf(
    "pdf" to "application/pdf",
    "jpg" to "image/jpeg",
    "png" to "image/png",
    "tiff" to "image/tiff",
    "bmp" to "image/bmp",
)

private const val MAX_SIZE = 10 * 1024 * 1024
private const val PICK = 29048

internal fun readAttachment(stream: InputStream, limit: Int): ByteArray {
    require(limit in 1..MAX_SIZE)
    val buffer = ByteArray(limit + 1)
    try {
        var offset = 0
        while (offset <= limit) {
            val n = stream.read(buffer, offset, buffer.size - offset)
            if (n < 0) break
            require(n > 0)
            offset += n
        }
        require(offset in 1..limit)
        return buffer.copyOf(offset)
    } finally {
        buffer.fill(0)
    }
}

internal class AttachmentPicker(private val activity: Activity) {
    private var pending: MethodChannel.Result? = null
    private var limit = 0

    fun pick(remaining: Int, result: MethodChannel.Result) {
        if (pending != null || remaining !in 1..MAX_SIZE || !activity.hasWindowFocus()) {
            result.error("unavailable", null, null)
            return
        }
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT)
            .addCategory(Intent.CATEGORY_OPENABLE)
            .setType("*/*")
            .putExtra(Intent.EXTRA_MIME_TYPES, attachmentTypes.values.toTypedArray())
        pending = result
        limit = remaining
        try {
            activity.startActivityForResult(intent, PICK)
        } catch (_: Exception) {
            pending = null
            result.error("unavailable", null, null)
        }
    }

    fun onResult(request: Int, code: Int, data: Intent?): Boolean {
        if (request != PICK) return false
        val result = pending ?: return true
        val uri = data?.data
        if (code != Activity.RESULT_OK || uri == null || uri.scheme != "content") {
            pending = null
            result.success(null)
            return true
        }
        val resolver = activity.applicationContext.contentResolver
        val remaining = limit
        thread {
            val file = try {
                val name = resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                    ?.use { cursor -> if (cursor.moveToFirst()) cursor.getString(0) else null }
                require(!name.isNullOrBlank() && name.length <= 255)
                val bytes = checkNotNull(resolver.openInputStream(uri)).use { readAttachment(it, remaining) }
                name to bytes
            } catch (_: Exception) {
                null
            }
            activity.runOnUiThread {
                try {
                    if (result === pending) {
                        pending = null
                        if (file == null) result.error("unavailable", null, null)
                        else result.success(mapOf("name" to file.first, "bytes" to file.second))
                    }
                } finally {
                    file?.second?.fill(0)
                }
            }
        }
        return true
    }

    fun close() {
        pending?.success(null)
        pending = null
    }
}
