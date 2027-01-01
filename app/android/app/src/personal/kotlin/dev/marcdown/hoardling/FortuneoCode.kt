package dev.marcdown.hoardling

private val otherAction = Regex(
    """paiement|virement|b[ée]n[ée]ficiaire|achat|payment|recipient|transfer|transaction|3d[ -]?secure""",
    RegexOption.IGNORE_CASE
)
private val bank = Regex("""(?<![\p{L}\p{M}\p{N}_])fortuneo(?![\p{L}\p{M}\p{N}_])""", RegexOption.IGNORE_CASE)
private val shortNumber = Regex("""[0-9]{3,8}""")
private val login = Regex(
    """(?<![\p{L}\p{M}\p{N}_])(?:connexion|connecter|connectez|login|sign[ -]?in|v[ée]rifier[\p{Zs}\s]+votre[\p{Zs}\s]+identit[ée]|acc[èe]s [aà] (?:votre |l['’])?espace client)(?![\p{L}\p{M}\p{N}_])""",
    RegexOption.IGNORE_CASE
)
private val otherPurpose = Regex(
    """op[ée]ration|carte|card|mandat|pr[ée]l[èe]vement|iban|relev[ée]|document|ajout|modifi|activation|enr[oô]lement|mot de passe|password|signature|souscription""",
    RegexOption.IGNORE_CASE
)

internal fun automaticSignInCode(sender: String, message: String): String? {
    if (!sender.equals("fortuneo", ignoreCase = true) &&
        !(shortNumber.matches(sender) && bank.containsMatchIn(message))
    ) return null
    if (!login.containsMatchIn(message) || otherPurpose.containsMatchIn(message)) return null
    return fortuneoCode(message)
}

private val separator = Regex("""(?<=[0-9])[\p{Zs}\t\p{Pd}]+(?=[0-9])""")
private val code = Regex("""\b[0-9]{6}\b""")

internal fun fortuneoCode(message: String): String? {
    if (otherAction.containsMatchIn(message)) return null
    return code.findAll(separator.replace(message, "")).singleOrNull()?.value
}
