package dev.marcdown.hoardling

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class FortuneoCodeTest {
    @Test fun onlyOneUnambiguousLoginCode() {
        for (text in listOf(
            "FORTUNEO : code de connexion 012345.", "Fortuneo 012345",
            "Votre code de sécurité : 012345. Ne le communiquez à personne.",
            "Code : 012 345", "Code : 01-23-45", "012\u202f345", "01\u00a023\u00a045"
        )) assertEquals("012345", fortuneoCode(text))
        for (text in listOf(
            "Code : 01 23 45 67 89", "Code : 123 456 ou 012345", "Fortuneo connexion 12345",
            "Référence AX012345", "3D Secure : 012345", "Transaction 012345",
            "Fortuneo connexion 1234567", "Fortuneo connexion 123456 ou 012345",
            "Fortuneo connexion et paiement 012345", "Fortuneo virement connexion 123456"
        )) assertNull(fortuneoCode(text))
    }
}
