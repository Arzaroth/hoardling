package dev.marcdown.hoardling

internal class SignInGrace {
    private var started: Long? = null

    fun pause(now: Long) {
        if (started == null) started = now
    }

    fun resume(now: Long): Boolean {
        val since = started ?: return false
        clear()
        return now - since in 0L until DURATION_MS
    }

    fun clear() {
        started = null
    }

    companion object {
        const val DURATION_MS = 30_000L
    }
}
