package dev.marcdown.hoardling

import android.Manifest
import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.provider.Telephony.Sms.Intents
import io.flutter.plugin.common.MethodChannel

internal class AutomaticSms(private val activity: Activity) {
    private val preferences = activity.getSharedPreferences("sign_in", Context.MODE_PRIVATE)
    private val handler = Handler(Looper.getMainLooper())
    private var permission: MethodChannel.Result? = null
    private var receiver: BroadcastReceiver? = null
    private var pending: MethodChannel.Result? = null
    private enum class Mismatch { NONE, PENDING, SHOWN }
    private var mismatch = Mismatch.NONE
    private var code: String? = null
    private var deadline = 0L
    private val expire = Runnable { stop() }

    private fun granted() =
        activity.checkSelfPermission(Manifest.permission.RECEIVE_SMS) == PackageManager.PERMISSION_GRANTED

    fun enabled() = preferences.getBoolean("automatic_sms", false) && granted()

    fun setEnabled(enable: Boolean, result: MethodChannel.Result) {
        if (permission != null) {
            result.success(null)
            return
        }
        if (!enable || granted()) {
            if (!enable) stop()
            save(enable, result)
            return
        }
        permission = result
        try {
            activity.requestPermissions(arrayOf(Manifest.permission.RECEIVE_SMS), REQUEST)
        } catch (_: RuntimeException) {
            permission = null
            result.success(null)
        }
    }

    private fun save(enable: Boolean, result: MethodChannel.Result) {
        preferences.edit().putBoolean("automatic_sms", enable).apply()
        result.success(if (enable) "enabled" else "disabled")
    }

    fun onPermission(request: Int, permissions: Array<out String>, results: IntArray): Boolean {
        if (request != REQUEST) return false
        val reply = permission ?: return true
        permission = null
        save(permissions.singleOrNull() == Manifest.permission.RECEIVE_SMS &&
            results.singleOrNull() == PackageManager.PERMISSION_GRANTED && granted(), reply)
        return true
    }

    private fun visible() = activity.hasWindowFocus() && !activity.isFinishing && !activity.isDestroyed

    fun start() {
        stop()
        if (!enabled() || !visible()) return
        val listener = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (receiver !== this || intent.action != Intents.SMS_RECEIVED_ACTION) return
                if (!visible() || !enabled() || SystemClock.elapsedRealtime() >= deadline) {
                    stop()
                    return
                }
                val match = try {
                    val parts = Intents.getMessagesFromIntent(intent)
                    val sender = parts.firstOrNull()?.originatingAddress ?: return
                    if (parts.any { it.originatingAddress != sender || it.messageBody == null }) return
                    automaticSignInCode(sender, parts.joinToString("") { it.messageBody })
                } catch (_: RuntimeException) {
                    null
                }
                if (match == null) {
                    if (mismatch == Mismatch.NONE) mismatch = Mismatch.PENDING
                } else {
                    unregister()
                    code = match
                }
                deliver()
            }
        }
        try {
            val filter = IntentFilter(Intents.SMS_RECEIVED_ACTION)
            if (Build.VERSION.SDK_INT >= 33) {
                activity.registerReceiver(listener, filter, Manifest.permission.BROADCAST_SMS, null,
                    Context.RECEIVER_EXPORTED)
            } else {
                activity.registerReceiver(listener, filter, Manifest.permission.BROADCAST_SMS, null)
            }
            receiver = listener
            deadline = SystemClock.elapsedRealtime() + WINDOW
            handler.postDelayed(expire, WINDOW)
        } catch (_: RuntimeException) {
            stop()
        }
    }

    fun read(result: MethodChannel.Result) {
        if (pending != null || (receiver == null && code == null)) {
            result.success(null)
            return
        }
        pending = result
        deliver()
    }

    private fun deliver() {
        val reply = pending ?: return
        if (!visible() || !enabled() || SystemClock.elapsedRealtime() >= deadline) {
            stop()
            return
        }
        val value = code
        if (value == null) {
            if (mismatch != Mismatch.PENDING) return
            mismatch = Mismatch.SHOWN
            pending = null
            reply.success("unmatched")
            return
        }
        pending = null
        stop()
        reply.success(value)
    }

    private fun unregister() {
        receiver?.let { activity.unregisterReceiver(it) }
        receiver = null
    }

    fun stop() {
        handler.removeCallbacks(expire)
        unregister()
        code = null
        mismatch = Mismatch.NONE
        pending?.success(null)
        pending = null
    }

    fun close() {
        stop()
        permission?.success(null)
        permission = null
    }

    private companion object {
        const val REQUEST = 0x4801
        const val WINDOW = 120_000L
    }
}
