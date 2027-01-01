package dev.marcdown.hoardling

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class FortuneoCodeTest {
    @Test fun recognizesFortuneoIdentityChecksWithoutWeakeningActionGuards() {
        val identity = "012345 : code Fortuneo pour vérifier votre identité (25/12, 07:45)."
        assertEquals("012345", automaticSignInCode("Fortuneo", identity))
        assertEquals("012345", automaticSignInCode("FORTUNEO", "Verifier votre identite : 012 345"))
        assertNull(automaticSignInCode("Other", identity))
        assertNull(automaticSignInCode("Fortuneo", "$identity Autre code 123456"))
        for (purpose in listOf("paiement", "virement", "bénéficiaire", "carte", "opération", "IBAN")) {
            assertNull(automaticSignInCode("Fortuneo", "$identity Validation $purpose"))
        }
    }

    @Test fun automaticFillRequiresBankAndSignInContext() {
        assertEquals("012345", automaticSignInCode("FORTUNEO", "Votre code de connexion : 012 345"))
        assertEquals("012345", automaticSignInCode("38000", "Fortuneo : pour vous connecter 01-23-45"))
        assertEquals("012345", automaticSignInCode("Fortuneo", "Accès à votre espace client : 012345"))
        assertNull(automaticSignInCode("Other", "Fortuneo connexion 012345"))
        assertNull(automaticSignInCode("38000", "Connexion 012345"))
        assertNull(automaticSignInCode("38000", "FakeFortuneo connexion 012345"))
        assertNull(automaticSignInCode("+33600000000", "Fortuneo connexion 012345"))
        for (text in listOf(
            "Code de sécurité 012345", "012345", "Déconnexion 012345",
            "Connexion 012345 et 654321", "Connexion 0123456", "Connexion carte 012345",
            "Connexion opération 012345", "Connexion et virement 012345",
            "Paiement connexion 012345", "Connexion bénéficiaire 012345",
            "Connexion et modification 012345", "Connexion document 012345",
            "Connexion mot de passe 012345", "Connexion 3D Secure 012345"
        )) assertNull(text, automaticSignInCode("Fortuneo", text))
    }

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
