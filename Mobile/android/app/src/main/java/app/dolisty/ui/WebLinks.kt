package app.dolisty.ui

/**
 * Web addresses in notes: `https://…`, `www.…` and bare ones such as
 * `ollama.com/download`, found the way the desktop app finds them
 * (Native/src/core/weblinks.rs).
 */
internal data class WebLink(val start: Int, val end: Int, val url: String)

/** Endings that make a bare `name.ending` an address; file types such as `.rs` or `.md` are left out. */
private val ENDINGS = setOf(
    "com", "org", "net", "app", "io", "dev", "ai", "co", "me", "info", "edu", "gov", "eu", "uk",
    "de", "sk", "cz", "fr", "nl", "at", "ch", "ca", "us", "tv", "fm", "gg", "xyz", "page",
    "site", "cloud", "tech", "blog", "news",
)

private val WORD = Regex("\\S+")

internal fun findWebLinks(text: String): List<WebLink> =
    WORD.findAll(text).mapNotNull { wordLink(text, it.range.first, it.range.last + 1) }.toList()

private fun wordLink(text: String, from: Int, to: Int): WebLink? {
    var s = from
    var e = to
    while (s < e && text[s] in "([\"'«“‘„‚<") s++
    val scheme = Regex("https?://", RegexOption.IGNORE_CASE).find(text.substring(s, e))
    if (scheme != null && scheme.range.first > 0 && !text[s + scheme.range.first - 1].isLetterOrDigit()) {
        s += scheme.range.first
    }
    while (e > s) {
        val w = text.substring(s, e)
        val c = w.last()
        val strip = when (c) {
            '.', ',', ';', ':', '!', '?', '"', '\'', '»', '”', '’', '“', '‘', ']', '>' -> true
            ')' -> w.count { it == '(' } < w.count { it == ')' }
            else -> false
        }
        if (!strip) break
        e--
    }
    if (e <= s) return null
    val w = text.substring(s, e)
    // Placeholders such as `https://…/<id>` are not addresses to open.
    if (w.any { it in "<>…`*{}" }) return null
    val lower = w.lowercase()
    val withScheme = lower.startsWith("https://") || lower.startsWith("http://")
    val rest = if (withScheme) w.substring(w.indexOf("://") + 3) else w
    if (!withScheme && w.contains('@')) return null
    val hostPart = rest.substringBefore('/').substringBefore('?').substringBefore('#')
    val host = hostPart.substringAfterLast('@').substringBefore(':').lowercase()
    if (host.isEmpty() || host.contains("example.") || host.endsWith(".local")) return null
    if (withScheme) {
        if (host.none { it.isLetterOrDigit() }) return null
        return WebLink(s, e, w)
    }
    val labels = host.split('.')
    val ok = labels.size >= 2 &&
        labels.all { l -> l.isNotEmpty() && l.all { it in 'a'..'z' || it in '0'..'9' || it == '-' } } &&
        labels.last() in ENDINGS
    if (!ok) return null
    if (hostPart.contains(':') && !hostPart.substringAfterLast(':').let { p -> p.isNotEmpty() && p.all { it.isDigit() } }) {
        return null
    }
    return WebLink(s, e, "https://$w")
}
