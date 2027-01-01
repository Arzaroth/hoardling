package dev.marcdown.hoardling

import android.Manifest.permission.BROADCAST_SMS
import android.Manifest.permission.RECEIVE_SMS
import android.app.Activity
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Looper
import android.provider.Telephony.Sms.Intents
import io.flutter.plugin.common.MethodChannel
import java.time.Duration
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

@RunWith(RobolectricTestRunner::class)
@Config(sdk = [28, 35], manifest = Config.NONE)
class AutomaticSmsTest {
    private val activity = Robolectric.buildActivity(Activity::class.java).setup()
        .windowFocusChanged(true).get()
    private val app = shadowOf(activity.application)
    private val main = shadowOf(Looper.getMainLooper())
    private val sms = AutomaticSms(activity)

    private class Reply : MethodChannel.Result {
        val values = mutableListOf<Any?>()
        override fun success(result: Any?) { values.add(result) }
        override fun error(code: String, message: String?, details: Any?) = fail(code)
        override fun notImplemented() = fail()
    }

    private fun enable() {
        app.grantPermissions(RECEIVE_SMS, BROADCAST_SMS)
        assertFalse(sms.enabled())
        sms.setEnabled(true, Reply())
        assertTrue(sms.enabled())
    }

    private fun incoming(vararg bodies: String, namedSender: Boolean = false) {
        val sender = if (namedSender) {
            // GSM 7-bit packed "Fortuneo" originating address.
            byteArrayOf(14, 0xd0.toByte(), -58, -73, -100, 94, 119, -105, -33)
        } else {
            byteArrayOf(5, 0x81.toByte(), 0x83.toByte(), 0, 0xf0.toByte())
        }
        val parts = bodies.map { text ->
            val bytes = text.toByteArray(Charsets.UTF_16BE)
            val header = byteArrayOf(0, 0) + sender + byteArrayOf(0, 8, 0x62, 0x21, 0x03, 0x01, 0, 0, 0, bytes.size.toByte())
            header + bytes
        }
        activity.sendBroadcast(Intent(Intents.SMS_RECEIVED_ACTION)
            .putExtra("format", "3gpp").putExtra("pdus", parts.toTypedArray()))
        main.idle()
    }

    @Test fun denialNeverStartsListening() {
        app.denyPermissions(RECEIVE_SMS)
        val reply = Reply()
        sms.setEnabled(true, reply)
        val request = shadowOf(activity).lastRequestedPermission
        assertArrayEquals(arrayOf(RECEIVE_SMS), request.requestedPermissions)
        sms.onPermission(request.requestCode, arrayOf(RECEIVE_SMS), intArrayOf(PackageManager.PERMISSION_DENIED))
        assertEquals("disabled", reply.values.single())
        assertFalse(sms.enabled())
        sms.start()
        val read = Reply()
        sms.read(read)
        assertNull(read.values.single())
    }

    @Test fun grantIsRememberedAndRevocationIsRespected() {
        app.denyPermissions(RECEIVE_SMS)
        val reply = Reply()
        sms.setEnabled(true, reply)
        val request = shadowOf(activity).lastRequestedPermission
        app.grantPermissions(RECEIVE_SMS)
        sms.onPermission(request.requestCode, arrayOf(RECEIVE_SMS), intArrayOf(PackageManager.PERMISSION_GRANTED))
        assertEquals("enabled", reply.values.single())
        assertTrue(AutomaticSms(activity).enabled())
        app.denyPermissions(RECEIVE_SMS)
        assertFalse(sms.enabled())
    }

    @Test fun receivesOnlyOneMatchingSignInDuringTheWindow() {
        enable()
        sms.start()
        val read = Reply()
        sms.read(read)
        incoming("Connexion 123456")
        assertEquals("unmatched", read.values.single())
        val next = Reply()
        sms.read(next)
        incoming("Fortuneo paiement 123456")
        assertTrue(next.values.isEmpty())
        incoming("Fortuneo : connexion ", "012 345")
        incoming("Fortuneo : connexion 654321")
        assertEquals("012345", next.values.single())
    }

    @Test fun namedSenderAndIdentityCheckCanArriveBeforeTheForm() {
        enable()
        sms.start()
        incoming("Other message")
        incoming("012345 : code Fortuneo pour vérifier ", "votre identité (25/12, 07:45).", namedSender = true)
        val read = Reply()
        sms.read(read)
        assertEquals("012345", read.values.single())
    }

    @Test fun earlyCodeIsConsumedOnceOrDiscardedOnStop() {
        enable()
        for (cancel in listOf(false, true)) {
            sms.start()
            incoming("Fortuneo : connexion 012345")
            if (cancel) sms.stop()
            val read = Reply()
            sms.read(read)
            assertEquals(if (cancel) null else "012345", read.values.single())
            val repeated = Reply()
            sms.read(repeated)
            assertNull(repeated.values.single())
        }
    }

    @Test fun broadcastFromAnUnprivilegedAppIsIgnored() {
        enable()
        sms.start()
        val read = Reply()
        sms.read(read)
        app.denyPermissions(BROADCAST_SMS)
        incoming("Fortuneo : connexion 123456")
        assertTrue(read.values.isEmpty())
        sms.stop()
        assertNull(read.values.single())
    }

    @Test fun timeoutAndOptOutResolveWaitingReads() {
        enable()
        sms.start()
        val timeout = Reply()
        sms.read(timeout)
        main.idleFor(Duration.ofMinutes(2))
        assertNull(timeout.values.single())
        sms.start()
        val disabled = Reply()
        sms.read(disabled)
        sms.setEnabled(false, Reply())
        assertFalse(AutomaticSms(activity).enabled())
        assertNull(disabled.values.single())
    }
}
