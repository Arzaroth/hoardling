package io.github.arzaroth.hoardling

import android.view.WindowManager
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

class MainActivity : FlutterActivity() {
    private val snapshots by lazy { SnapshotStore(this) }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, "hoardling/snapshots")
            .setMethodCallHandler(snapshots)
    }

    override fun onStart() {
        super.onStart()
        snapshots.visible = true
    }

    override fun onStop() {
        snapshots.visible = false
        snapshots.lock()
        super.onStop()
    }
}
