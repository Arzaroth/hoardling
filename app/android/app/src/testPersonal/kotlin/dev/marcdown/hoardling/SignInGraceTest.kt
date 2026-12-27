package dev.marcdown.hoardling

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class SignInGraceTest {
    private val grace = SignInGrace()

    @Test fun onlyOneQuickReturn() {
        assertFalse(grace.resume(0))
        grace.pause(100)
        assertTrue(grace.resume(30_099))
        assertFalse(grace.resume(30_099))
    }

    @Test fun duplicateStopsNeverRenewTheDeadline() {
        grace.pause(100)
        grace.pause(29_000)
        assertFalse(grace.resume(30_100))
        grace.pause(40_000)
        assertFalse(grace.resume(200_000))
    }

    @Test fun clearingTheGracePeriodPreventsReturn() {
        grace.pause(100)
        grace.clear()
        assertFalse(grace.resume(101))
    }
}
