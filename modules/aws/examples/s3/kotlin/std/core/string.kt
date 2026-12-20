package salvo.std.core.string

fun Str_Mut_new(parts: MutableList<String>): salvo.platform.std.core.string.MutStr {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.emptyStrPlatform_()
    for (part in parts) {
        salvo.std.core.string.Str_append_platform_(out, part)
    }
    return out
}

fun emptyStrPlatform_(): salvo.platform.std.core.string.MutStr = salvo.platform.std.core.string.emptyStr()

fun sizePlatform_(str: String): Int = salvo.platform.std.core.string.size(str)

fun byteSizePlatform_(str: String): Long = salvo.platform.std.core.string.byteSize(str)

fun Str_char_at_platform_(str: String, index: Int): Char? = salvo.platform.std.core.string.Str_char_at(str, index)

fun Idx_char_at(str: String, index: Int): Char {
    val char: Char? = salvo.std.core.string.Str_char_at_platform_(str, index)
    (if (!((char != null))) throw AssertionError("salvo: assertion failed at std/core/string:170:5") else Unit)
    val charSome: Char = char!!
    return charSome
}

fun iter(str: String): StrIter {
    return StrIter(text = str, at = 0)
}

data class StrIter(
    var text: String,
    var at: Int,
)

fun next(p: StrIter): Char? {
    val chr: Char? = salvo.std.core.string.Str_char_at_platform_(p.text, p.at)
    if ((chr == null)) {
        return null
    }
    p.at = (p.at + 1)
    val chr__1_: Char = chr!!
    return chr__1_
}

fun splitPlatform_(str: String, sep: String): salvo.platform.std.core.list.MutList<String> = salvo.platform.std.core.string.split(str, sep)

fun Str_index_of_platform_(str: String, needle: String): Int? = salvo.platform.std.core.string.Str_index_of(str, needle)

fun Str_index_of_from_platform_(str: String, needle: String, from: Int): Int? = salvo.platform.std.core.string.Str_index_of_from(str, needle, from)

fun lastIndexOfPlatform_(str: String, needle: String): Int? = salvo.platform.std.core.string.lastIndexOf(str, needle)

fun replacePlatform_(str: String, from: String, to: String): String = salvo.platform.std.core.string.replace(str, from, to)

fun trimStartPlatform_(str: String): String = salvo.platform.std.core.string.trimStart(str)

fun trimEndPlatform_(str: String): String = salvo.platform.std.core.string.trimEnd(str)

fun containsPlatform_(str: String, needle: String): Boolean = salvo.platform.std.core.string.contains(str, needle)

fun startsWithPlatform_(str: String, prefix: String): Boolean = salvo.platform.std.core.string.startsWith(str, prefix)

fun endsWithPlatform_(str: String, suffix: String): Boolean = salvo.platform.std.core.string.endsWith(str, suffix)

fun trimPlatform_(str: String): String = salvo.platform.std.core.string.trim(str)

fun trimPrefixPlatform_(str: String, prefix: String): String = salvo.platform.std.core.string.trimPrefix(str, prefix)

fun trimSuffixPlatform_(str: String, suffix: String): String = salvo.platform.std.core.string.trimSuffix(str, suffix)

fun Str_substr_platform_(str: String, start: Int, end: Int): String? = salvo.platform.std.core.string.Str_substr(str, start, end)

data class Span(
    val start: Int,
    val end: Int,
)

object __Codec_Span_ : salvo.WireCodec<Span> {
    override fun enc(v: Span, out: salvo.WireOut) {
        salvo.IntCodec.enc(v.start, out)
        salvo.IntCodec.enc(v.end, out)
    }
    override fun dec(inp: salvo.WireIn): Span = Span(salvo.IntCodec.dec(inp), salvo.IntCodec.dec(inp))
}

fun SpanOf_qualifies_(span: Span, str: String): Boolean {
    return (((span.start >= 0) && (span.start <= span.end)) && (span.end <= salvo.std.core.string.sizePlatform_(str)))
}

fun SpanOf_substr(str: String, at: Span): String {
    return kotlin.run {
        val __pick1_: String? = salvo.std.core.string.Str_substr_platform_(str, at.start, at.end)
        when {
            (__pick1_ != null) -> {
                val __kept1_: String = __pick1_!!
                __kept1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std/core/string:362:45")
            }
        }
    }
}

fun toUpperPlatform_(str: String): String = salvo.platform.std.core.string.toUpper(str)

fun toLowerPlatform_(str: String): String = salvo.platform.std.core.string.toLower(str)

fun joinPlatform_(parts: List<String>, sep: String): String = salvo.platform.std.core.string.join(parts, sep)

fun parseIntPlatform_(str: String): Int? = salvo.platform.std.core.string.parseInt(str)

fun parseLongPlatform_(str: String): Long? = salvo.platform.std.core.string.parseLong(str)

fun parseDoublePlatform_(str: String): Double? = salvo.platform.std.core.string.parseDouble(str)

fun parseBool(str: String): Boolean? {
    if (((str) == ("true"))) {
        return true
    }
    if (((str) == ("false"))) {
        return false
    }
    return null
}

fun Str_from_str(s: String): String? {
    return s
}

fun Int_from_str(s: String): Int? {
    return salvo.std.core.string.parseIntPlatform_(s)
}

fun Long_from_str(s: String): Long? {
    return salvo.std.core.string.parseLongPlatform_(s)
}

fun Double_from_str(s: String): Double? {
    return salvo.std.core.string.parseDoublePlatform_(s)
}

fun Bool_from_str(s: String): Boolean? {
    return salvo.std.core.string.parseBool(s)
}

fun Str_append_platform_(str: salvo.platform.std.core.string.MutStr, text: String) = salvo.platform.std.core.string.Str_append(str, text)

fun Str_append_char_platform_(str: salvo.platform.std.core.string.MutStr, char: Char) = salvo.platform.std.core.string.Str_append_char(str, char)

fun setPlatform_(str: salvo.platform.std.core.string.MutStr, index: Int, chr: Char): Boolean = salvo.platform.std.core.string.set(str, index, chr)

fun clearPlatform_(str: salvo.platform.std.core.string.MutStr) = salvo.platform.std.core.string.clear(str)

fun isEmpty(str: String): Boolean {
    return (salvo.std.core.string.sizePlatform_(str) == 0)
}

fun repeat(str: String, n: Int): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Str_Mut_new(mutableListOf<String>())
    var i: Int = 0
    while (true) {
        if (!((i < n))) {
            break
        }
        salvo.std.core.string.Str_append_platform_(out, str)
        i = (i + 1)
    }
    return out.toString()
}

fun lines(str: String): salvo.platform.std.core.list.MutList<String> {
    val parts: salvo.platform.std.core.list.MutList<String> = salvo.std.core.string.splitPlatform_(str, "\n")
    if (((salvo.std.core.list.sizePlatform_(parts) > 1) && salvo.std.core.string.endsWithPlatform_(str, "\n"))) {
        val _end: salvo.platform.std.core.list.MutList<String> = salvo.std.core.list.removeBack(parts, 1)
    }
    val out: salvo.platform.std.core.list.MutList<String> = mutableListOf<String>()
    for (p in salvo.platform.std.core.list.each(parts)) {
        salvo.std.core.list.addPlatform_(out, salvo.std.core.string.trimSuffixPlatform_(p, "\r"))
    }
    return out
}

fun splitOnce(str: String, sep: String): kotlin.Pair<String, String>? {
    val at: Int? = salvo.std.core.string.Str_index_of_platform_(str, sep)
    if ((at != null)) {
        val i: Int = at!!
        val before: String = kotlin.run {
            val __pick2_: String? = salvo.std.core.string.Str_substr_platform_(str, 0, i)
            when {
                (__pick2_ != null) -> {
                    val __kept2_: String = __pick2_!!
                    __kept2_
                }
                else -> {
                    ""
                }
            }
        }
        val after: String = kotlin.run {
            val __pick3_: String? = salvo.std.core.string.Str_substr_platform_(str, (i + salvo.std.core.string.sizePlatform_(sep)), salvo.std.core.string.sizePlatform_(str))
            when {
                (__pick3_ != null) -> {
                    val __kept3_: String = __pick3_!!
                    __kept3_
                }
                else -> {
                    ""
                }
            }
        }
        return kotlin.Pair(before, after)
    }
    return null
}

fun splitLast(str: String, sep: String): kotlin.Pair<String, String>? {
    val at: Int? = salvo.std.core.string.lastIndexOfPlatform_(str, sep)
    if ((at != null)) {
        val i: Int = at!!
        val before: String = kotlin.run {
            val __pick4_: String? = salvo.std.core.string.Str_substr_platform_(str, 0, i)
            when {
                (__pick4_ != null) -> {
                    val __kept4_: String = __pick4_!!
                    __kept4_
                }
                else -> {
                    ""
                }
            }
        }
        val after: String = kotlin.run {
            val __pick5_: String? = salvo.std.core.string.Str_substr_platform_(str, (i + salvo.std.core.string.sizePlatform_(sep)), salvo.std.core.string.sizePlatform_(str))
            when {
                (__pick5_ != null) -> {
                    val __kept5_: String = __pick5_!!
                    __kept5_
                }
                else -> {
                    ""
                }
            }
        }
        return kotlin.Pair(before, after)
    }
    return null
}

