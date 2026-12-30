package dev.marcdown.hoardling

import android.content.Intent
import android.view.WindowManager
import android.widget.Toast
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

internal interface SmsHandler {
    fun onResult(request: Int, result: Int, data: Intent?): Boolean
    fun stop()
}

class MainActivity : FlutterActivity() {
    private var archive: ByteArray? = null
    private val attachments = AttachmentPicker(this)
    private var sms: SmsHandler? = null
    private val automaticSms by lazy { AutomaticSms(this) }
    private val snapshots by lazy { SnapshotStore(this) }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        sms = installSms(flutterEngine, automaticSms)
        val journal = getSharedPreferences("operation", MODE_PRIVATE)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "hoardling/operation")
            .setMethodCallHandler { call, result ->
                val pending = journal.getBoolean("pending", false)
                when (call.method) {
                    "pending" -> result.success(pending)
                    "reserve" -> result.success(hasWindowFocus() && !pending &&
                        journal.edit().putBoolean("pending", true).commit())
                    "resolve" -> result.success(hasWindowFocus() && pending &&
                        journal.edit().remove("pending").commit())
                    else -> result.notImplemented()
                }
            }
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "hoardling/export")
            .setMethodCallHandler { call, result ->
                if (call.method == "pick") {
                    attachments.pick(call.arguments as? Int ?: 0, result)
                    return@setMethodCallHandler
                }
                val data = call.arguments as? ByteArray
                val pdf = call.method == "pdf" || call.method == "receipt"
                val extension = call.method.substringAfter("attachment_", "")
                val mime = if (call.method.startsWith("attachment_")) attachmentTypes[extension] else null
                if ((!pdf && call.method != "save" && mime == null) || data == null || archive != null || !hasWindowFocus()) {
                    result.error("unavailable", null, null)
                } else {
                    val intent = Intent(Intent.ACTION_CREATE_DOCUMENT)
                        .addCategory(Intent.CATEGORY_OPENABLE)
                        .setType(mime ?: if (pdf) "application/pdf" else "application/zip")
                        .putExtra(Intent.EXTRA_TITLE, when {
                            mime != null -> "Hoardling-attachment.$extension"
                            call.method == "receipt" -> "Hoardling-transfer-receipt.pdf"
                            pdf -> "Hoardling-statement.pdf"
                            else -> "Hoardling-history.zip"
                        })
                    archive = data
                    try {
                        startActivityForResult(intent, 29047)
                        result.success(null)
                    } catch (_: Exception) {
                        archive = null
                        data.fill(0)
                        result.error("unavailable", null, null)
                    }
                }
            }
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "hoardling/snapshots")
            .setMethodCallHandler(snapshots)
    }

    override fun onRequestPermissionsResult(
        requestCode: Int, permissions: Array<out String>, grantResults: IntArray
    ) {
        if (!automaticSms.onPermission(requestCode, permissions, grantResults)) {
            super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (attachments.onResult(requestCode, resultCode, data)) return
        if (requestCode == 29047) {
            val bytes = archive ?: return
            archive = null
            val uri = data?.data
            if (resultCode != RESULT_OK || uri?.scheme != "content") {
                bytes.fill(0)
                return
            }
            val app = applicationContext
            kotlin.concurrent.thread {
                val message = try {
                    checkNotNull(app.contentResolver.openOutputStream(uri)).use { it.write(bytes) }
                    "File saved"
                } catch (_: Exception) {
                    "Could not save file"
                } finally {
                    bytes.fill(0)
                }
                runOnUiThread { Toast.makeText(app, message, Toast.LENGTH_LONG).show() }
            }
            return
        }
        if (sms?.onResult(requestCode, resultCode, data) != true) {
            super.onActivityResult(requestCode, resultCode, data)
        }
    }

    override fun onDestroy() {
        archive?.fill(0)
        archive = null
        attachments.close()
        automaticSms.close()
        sms?.stop()
        snapshots.lock()
        super.onDestroy()
    }

    override fun onStart() {
        super.onStart()
        snapshots.visible = true
    }

    override fun onStop() {
        automaticSms.stop()
        snapshots.background()
        super.onStop()
    }
}
