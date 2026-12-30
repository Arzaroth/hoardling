package dev.marcdown.hoardling

import android.app.Activity
import android.app.KeyguardManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import io.flutter.plugin.common.MethodCall
import io.flutter.plugin.common.MethodChannel
import java.io.File
import java.io.FileNotFoundException
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

private const val ALIAS = "hoardling.demo.v1"
private const val AES_GCM = "AES/GCM/NoPadding"
private const val IV = 12
private const val KEY = 32
private const val TAG = 16
private const val HEADER = IV + KEY + TAG

internal class SnapshotStore(private val activity: Activity) : MethodChannel.MethodCallHandler {
    private val file = AtomicFile(File(activity.noBackupFilesDir, ALIAS))
    private val lockMarker = File(activity.noBackupFilesDir, "$ALIAS.enabled")
    private val store get() = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
    private var secret: ByteArray? = null
    private var header: ByteArray? = null
    private var pending: CancellationSignal? = null
    private var reply: MethodChannel.Result? = null
    var visible = false
    private var input = false
    private val grace = SignInGrace()
    private val handler = Handler(Looper.getMainLooper())
    private val expire = Runnable { lock() }
    private var watching = false
    private val screenOff = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (watching && intent.action == Intent.ACTION_SCREEN_OFF) lock()
        }
    }

    private fun interactive() =
        activity.getSystemService(PowerManager::class.java).isInteractive &&
            !activity.getSystemService(KeyguardManager::class.java).isDeviceLocked

    fun background() {
        visible = false
        if (!input || secret == null || !interactive()) {
            lock()
            return
        }
        if (watching) return
        grace.pause(SystemClock.elapsedRealtime())
        handler.postDelayed(expire, SignInGrace.DURATION_MS)
        try {
            activity.registerReceiver(screenOff, IntentFilter(Intent.ACTION_SCREEN_OFF))
            watching = true
            if (!interactive()) lock()
        } catch (_: Exception) {
            lock()
        }
    }

    private fun endGrace() {
        grace.clear()
        handler.removeCallbacks(expire)
        if (watching) {
            watching = false
            activity.unregisterReceiver(screenOff)
        }
    }

    private fun resumeInput(): Boolean {
        if (!visible || !input || secret == null || !interactive() ||
            !grace.resume(SystemClock.elapsedRealtime())
        ) {
            lock()
            return false
        }
        endGrace()
        return true
    }

    override fun onMethodCall(call: MethodCall, result: MethodChannel.Result) {
        try {
            when (call.method) {
                "requiresUnlock" -> result.success(requiresUnlock())
                "input" -> {
                    input = call.arguments == true && visible && secret != null
                    if (!input && watching) lock()
                    result.success(null)
                }
                "resumeInput" -> result.success(resumeInput())
                "lock" -> {
                    lock()
                    result.success(null)
                }
                "erase" -> {
                    lock()
                    store.deleteEntry(ALIAS)
                    file.delete()
                    activity.getSharedPreferences("sign_in", Context.MODE_PRIVATE).edit().clear().apply()
                    check(!exists())
                    check(!lockMarker.exists() || lockMarker.delete())
                    result.success(null)
                }
                "save" -> {
                    check(visible)
                    write(call.arguments as ByteArray)
                    result.success(null)
                }
                "enable", "unlock" -> {
                    check(visible && pending == null && secret == null)
                    val initial = call.arguments as ByteArray?
                    check((call.method == "enable") == (initial != null))
                    check(requiresUnlock() == (initial == null))
                    if (initial != null && Build.VERSION.SDK_INT >= 30 &&
                        activity.getSystemService(BiometricManager::class.java)
                            .canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG) ==
                        BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED
                    ) {
                        result.error("not_enrolled", null, null)
                    } else {
                        authenticate(initial, result)
                    }
                }
                else -> result.notImplemented()
            }
        } catch (_: Exception) {
            if (reply === result) finish()
            result.error("unavailable", null, null)
        }
    }

    private fun requiresUnlock(): Boolean {
        if (lockMarker.exists()) return true
        if (!exists()) return false
        lockMarker.createNewFile()
        return true
    }

    private fun exists() = try {
        file.openRead().use { true }
    } catch (error: FileNotFoundException) {
        if (file.baseFile.exists()) throw error
        false
    }

    private fun createKey(): SecretKey {
        val spec = KeyGenParameterSpec.Builder(
            ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        ).setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(256)
            .setUserAuthenticationRequired(true)
            .setInvalidatedByBiometricEnrollment(true)
        if (Build.VERSION.SDK_INT >= 30) {
            spec.setUserAuthenticationParameters(0, KeyProperties.AUTH_BIOMETRIC_STRONG)
        }
        return KeyGenerator.getInstance("AES", "AndroidKeyStore").run {
            init(spec.build())
            generateKey()
        }
    }

    private fun authenticate(initial: ByteArray?, result: MethodChannel.Result) {
        val saved = if (initial == null) file.readFully() else null
        val cipher = Cipher.getInstance(AES_GCM)
        if (saved == null) {
            cipher.init(Cipher.ENCRYPT_MODE, createKey())
        } else {
            check(saved.size >= HEADER + IV + TAG)
            cipher.init(Cipher.DECRYPT_MODE, store.getKey(ALIAS, null), nonce(saved, 0))
        }
        val signal = CancellationSignal()
        pending = signal
        reply = result
        val prompt = BiometricPrompt.Builder(activity)
            .setTitle(if (saved == null) "Protect saved accounts" else "Unlock saved accounts")
            .setNegativeButton("Cancel", activity.mainExecutor) { _, _ ->
                if (pending === signal) lock()
            }.build()
        prompt.authenticate(BiometricPrompt.CryptoObject(cipher), signal, activity.mainExecutor,
            object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationError(code: Int, message: CharSequence) {
                    if (pending !== signal) return
                    finish()
                    val cancelled = code == BiometricPrompt.BIOMETRIC_ERROR_USER_CANCELED ||
                        code == BiometricPrompt.BIOMETRIC_ERROR_CANCELED
                    result.error(if (cancelled) "cancelled" else "unavailable", null, null)
                }

                override fun onAuthenticationSucceeded(auth: BiometricPrompt.AuthenticationResult) {
                    if (pending !== signal) return
                    finish()
                    try {
                        check(visible)
                        val approved = checkNotNull(auth.cryptoObject?.cipher)
                        if (saved == null) {
                            val key = ByteArray(KEY).also(SecureRandom()::nextBytes)
                            secret = key
                            header = approved.iv + approved.doFinal(key)
                            write(checkNotNull(initial))
                            lockMarker.createNewFile()
                            result.success(null)
                        } else {
                            header = saved.copyOf(HEADER)
                            secret = approved.doFinal(saved, IV, KEY + TAG)
                            val data = Cipher.getInstance(AES_GCM)
                            data.init(Cipher.DECRYPT_MODE, dataKey(), nonce(saved, HEADER))
                            val offset = HEADER + IV
                            result.success(data.doFinal(saved, offset, saved.size - offset))
                        }
                    } catch (_: Exception) {
                        lock()
                        result.error("unavailable", null, null)
                    }
                }
            })
    }

    private fun nonce(bytes: ByteArray, offset: Int) = GCMParameterSpec(TAG * 8, bytes, offset, IV)

    private fun dataKey() = SecretKeySpec(checkNotNull(secret), "AES")

    private fun write(bytes: ByteArray) {
        val cipher = Cipher.getInstance(AES_GCM)
        cipher.init(Cipher.ENCRYPT_MODE, dataKey())
        val prefix = checkNotNull(header)
        check(prefix.size == HEADER && cipher.iv.size == IV)
        val encrypted = cipher.doFinal(bytes)
        val stream = file.startWrite()
        try {
            stream.write(prefix)
            stream.write(cipher.iv)
            stream.write(encrypted)
            file.finishWrite(stream)
        } catch (error: Exception) {
            file.failWrite(stream)
            throw error
        }
    }

    private fun finish() {
        pending = null
        reply = null
    }

    fun lock() {
        endGrace()
        input = false
        val signal = pending
        val result = reply
        finish()
        signal?.cancel()
        result?.error("cancelled", null, null)
        secret?.fill(0)
        secret = null
        header = null
    }
}
