// [platform-value-type] std's string, for `std.core.string`'s
// `platform type Str canbe Mut` (ROADMAP 0.7): a `Str` is a `String` and a
// `Mut Str` a `StringBuilder`.
package salvo.platform.std.core.string

typealias Str = String
typealias MutStr = StringBuilder

// [platform-iterable] The host's loop over a string, or a `Mut Str`: its characters.
fun each(str: CharSequence): Iterable<Char> = str.asIterable()

// [platform-value-type] The copy generated code makes of a `Mut Str`.
fun copy(str: MutStr): MutStr = StringBuilder(str)

fun emptyStr(): MutStr = StringBuilder()

fun size(str: String): Int = str.length

// The UTF-8 byte count [fs-token].
fun byteSize(str: String): Long = str.toByteArray(Charsets.UTF_8).size.toLong()

fun Str_char_at(str: String, index: Int): Char? = str.getOrNull(index)

fun split(str: String, sep: String): MutableList<String> = str.split(sep).toMutableList()

fun Str_index_of(str: String, needle: String): Int? = str.indexOf(needle).takeIf { it >= 0 }

fun Str_index_of_from(str: String, needle: String, from: Int): Int? =
    str.indexOf(needle, from.coerceAtLeast(0)).takeIf { it >= 0 }

fun lastIndexOf(str: String, needle: String): Int? = str.lastIndexOf(needle).takeIf { it >= 0 }

fun replace(str: String, from: String, to: String): String = str.replace(from, to)

fun trimStart(str: String): String = str.trimStart()

fun trimEnd(str: String): String = str.trimEnd()

fun contains(str: String, needle: String): Boolean = str.contains(needle)

fun startsWith(str: String, prefix: String): Boolean = str.startsWith(prefix)

fun endsWith(str: String, suffix: String): Boolean = str.endsWith(suffix)

fun trim(str: String): String = str.trim()

fun trimPrefix(str: String, prefix: String): String = str.removePrefix(prefix)

fun trimSuffix(str: String, suffix: String): String = str.removeSuffix(suffix)

fun Str_substr(str: String, start: Int, end: Int): String? =
    if (start >= 0 && end >= start && end <= str.length) str.substring(start, end) else null

fun toUpper(str: String): String = str.uppercase()

fun toLower(str: String): String = str.lowercase()

fun join(parts: List<String>, sep: String): String = parts.joinToString(sep)

fun parseInt(str: String): Int? = str.toIntOrNull()

// [str-parse] An optional sign and decimal digits, as `parseInt`.
fun parseLong(str: String): Long? = str.toLongOrNull()

// [str-parse] The decimal grammar every backend checks before converting:
// sign? (digits (`.` digits?)? | `.` digits) ([eE] sign? digits)?. The JVM's
// own parser also takes surrounding whitespace, `NaN`, `Infinity`, hex and a
// `d`/`f` suffix; this refuses them, as the Rust host does.
private val decimal = Regex("[+-]?([0-9]+(\\.[0-9]*)?|\\.[0-9]+)([eE][+-]?[0-9]+)?")

fun parseDouble(str: String): Double? = if (decimal.matches(str)) str.toDoubleOrNull() else null

fun Str_append(str: MutStr, text: String) {
    str.append(text)
}

// [str-char] One character, without making a string of it first.
fun Str_append_char(str: MutStr, char: Char) {
    str.append(char)
}

// [col-bounds] Out of range writes nothing and answers `false`.
fun set(str: MutStr, index: Int, chr: Char): Boolean =
    if (index >= 0 && index < str.length) {
        str.setCharAt(index, chr)
        true
    } else {
        false
    }

fun clear(str: MutStr) {
    str.clear()
}
