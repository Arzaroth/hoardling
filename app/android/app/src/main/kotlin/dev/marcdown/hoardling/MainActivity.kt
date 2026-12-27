package dev.marcdown.hoardling

import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.Uri
import android.view.WindowManager
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

internal interface SmsHandler {
    fun onResult(request: Int, result: Int, data: Intent?): Boolean
    fun stop()
}

class MainActivity : FlutterActivity() {
    private var sms: SmsHandler? = null
    private val snapshots by lazy { SnapshotStore(this) }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        sms = installSms(flutterEngine)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "hoardling/snapshots")
            .setMethodCallHandler(snapshots)
        if (BuildConfig.FLAVOR == "personal") {
            MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "hoardling/fortuneo")
                .setMethodCallHandler { call, result ->
                    if (call.method != "openCustomerSite") {
                        result.notImplemented()
                    } else {
                        val site = Uri.parse("https://mabanque.fortuneo.fr/mon-espace")
                        try {
                            startActivity(Intent(Intent.ACTION_VIEW, site))
                            result.success(null)
                        } catch (_: ActivityNotFoundException) {
                            result.error("unavailable", "No browser available", null)
                        } catch (_: SecurityException) {
                            result.error("unavailable", "Browser unavailable", null)
                        }
                    }
                }
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        if (sms?.onResult(requestCode, resultCode, data) != true) {
            super.onActivityResult(requestCode, resultCode, data)
        }
    }

    override fun onDestroy() {
        sms?.stop()
        snapshots.lock()
        super.onDestroy()
    }

    override fun onStart() {
        super.onStart()
        snapshots.visible = true
    }

    override fun onStop() {
        snapshots.background()
        super.onStop()
    }
}
