package dev.marcdown.hoardling

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import com.google.android.gms.auth.api.phone.SmsRetriever
import com.google.android.gms.common.api.CommonStatusCodes
import com.google.android.gms.common.api.Status
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel

internal fun MainActivity.installSms(engine: FlutterEngine, automatic: AutomaticSms): SmsHandler {
    val sms = SmsConsent(this)
    MethodChannel(engine.dartExecutor.binaryMessenger, "hoardling/sms")
        .setMethodCallHandler { call, result ->
            when (call.method) {
                "automaticEnabled" -> result.success(if (automatic.enabled()) "enabled" else "disabled")
                "enableAutomatic" -> automatic.setEnabled(true, result)
                "disableAutomatic" -> automatic.setEnabled(false, result)
                "startAutomatic" -> {
                    sms.stop()
                    automatic.start()
                    result.success(null)
                }
                "readAutomatic" -> automatic.read(result)
                "start" -> {
                    automatic.stop()
                    sms.start(result)
                }
                "read" -> sms.read(result)
                "stop" -> {
                    automatic.stop()
                    sms.stop()
                    result.success(null)
                }
                else -> result.notImplemented()
            }
        }
    return sms
}

private class SmsConsent(private val activity: Activity) : SmsHandler {
    private var receiver: BroadcastReceiver? = null
    private var consent: Intent? = null
    private var pending: MethodChannel.Result? = null
    private var request: Int? = null

    fun start(result: MethodChannel.Result) {
        stop()
        val listener = object : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
                if (receiver !== this || intent.action != SmsRetriever.SMS_RETRIEVED_ACTION) return
                unregister()
                val status = intent.getParcelableExtra<Status>(SmsRetriever.EXTRA_STATUS)
                if (status?.statusCode != CommonStatusCodes.SUCCESS) {
                    stop()
                    return
                }
                consent = intent.getParcelableExtra(SmsRetriever.EXTRA_CONSENT_INTENT)
                if (consent == null) stop() else offer()
            }
        }
        try {
            val filter = IntentFilter(SmsRetriever.SMS_RETRIEVED_ACTION)
            if (Build.VERSION.SDK_INT >= 33) {
                activity.registerReceiver(listener, filter, SmsRetriever.SEND_PERMISSION, null,
                    Context.RECEIVER_EXPORTED)
            } else {
                activity.registerReceiver(listener, filter, SmsRetriever.SEND_PERMISSION, null)
            }
            receiver = listener
            SmsRetriever.getClient(activity).startSmsUserConsent(null).addOnCompleteListener {
                if (!it.isSuccessful && receiver === listener) stop()
                result.success(null)
            }
        } catch (_: Exception) {
            stop()
            result.success(null)
        }
    }

    fun read(result: MethodChannel.Result) {
        if (pending != null || (receiver == null && consent == null)) {
            result.success(null)
            return
        }
        pending = result
        offer()
    }

    private fun offer() {
        val intent = consent ?: return
        if (pending == null) return
        if (!activity.hasWindowFocus() || activity.isFinishing || activity.isDestroyed) {
            stop()
            return
        }
        consent = null
        val code = nextRequest
        nextRequest = if (code == 0x7fff) 0x5000 else code + 1
        request = code
        try {
            activity.startActivityForResult(intent, code)
        } catch (_: Exception) {
            stop()
        }
    }

    override fun onResult(request: Int, result: Int, data: Intent?): Boolean {
        if (this.request != request) return false
        val code = if (result == Activity.RESULT_OK) {
            data?.getStringExtra(SmsRetriever.EXTRA_SMS_MESSAGE)?.let(::fortuneoCode) ?: "unrecognized"
        } else null
        pending?.success(code)
        pending = null
        stop()
        return true
    }

    private fun unregister() {
        receiver?.let { activity.unregisterReceiver(it) }
        receiver = null
    }

    override fun stop() {
        unregister()
        consent = null
        request = null
        pending?.success(null)
        pending = null
    }

    companion object {
        private var nextRequest = 0x5000
    }
}
