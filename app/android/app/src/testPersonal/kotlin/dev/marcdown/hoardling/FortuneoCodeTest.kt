package dev.marcdown.hoardling

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class FortuneoCodeTest {
    @Test fun onlyOneUnambiguousLoginCode() {
        assertEquals("012345", fortuneoCode("FORTUNEO : code de connexion 012345."))
        for (text in listOf(
            "Autre banque connexion 012345", "Fortuneo 012345", "Fortuneo connexion 12345",
            "Fortuneo connexion 1234567", "Fortuneo connexion 123456 ou 012345",
            "Fortuneo connexion et paiement 012345", "Fortuneo virement connexion 123456"
        )) assertNull(fortuneoCode(text))
    }
}
