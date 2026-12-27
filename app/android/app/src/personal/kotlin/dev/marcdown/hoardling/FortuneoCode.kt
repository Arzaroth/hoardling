package dev.marcdown.hoardling

private val otherAction = Regex(
    """paiement|virement|b[ée]n[ée]ficiaire|achat|payment|recipient|transfer|transaction|3d[ -]?secure""",
    RegexOption.IGNORE_CASE
)
private val separator = Regex("""(?<=[0-9])[\p{Zs}\t\p{Pd}]+(?=[0-9])""")
private val code = Regex("""\b[0-9]{6}\b""")

internal fun fortuneoCode(message: String): String? {
    if (otherAction.containsMatchIn(message)) return null
    return code.findAll(separator.replace(message, "")).singleOrNull()?.value
}
