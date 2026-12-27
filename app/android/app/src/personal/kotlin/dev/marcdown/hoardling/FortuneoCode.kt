package dev.marcdown.hoardling

private val bank = Regex("""\bfortuneo\b""", RegexOption.IGNORE_CASE)
private val login = Regex("""\b(connexion|connecter|login|sign[ -]?in)\b""", RegexOption.IGNORE_CASE)
private val otherAction = Regex("""paiement|virement|bénéficiaire|beneficiaire|achat|payment|recipient|transfer""", RegexOption.IGNORE_CASE)
private val code = Regex("""\b[0-9]{6}\b""")

internal fun fortuneoCode(message: String): String? {
    if (!bank.containsMatchIn(message) || !login.containsMatchIn(message) ||
        otherAction.containsMatchIn(message)
    ) return null
    return code.findAll(message).singleOrNull()?.value
}
