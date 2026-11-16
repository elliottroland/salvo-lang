package salvo.std.core.string

fun Mut_Str(parts: MutableList<String>): salvo.platform.std.core.string.MutStr {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.emptyStrPlatform_()
    for (part in parts) {
        salvo.std.core.string.appendPlatform_(out, part)
    }
    return out
}

fun emptyStrPlatform_(): salvo.platform.std.core.string.MutStr = salvo.platform.std.core.string.emptyStr()

fun sizePlatform_(str: String): Int = salvo.platform.std.core.string.size(str)

fun byteSizePlatform_(str: String): Long = salvo.platform.std.core.string.byteSize(str)

fun charAtPlatform_(str: String, index: Int): Char? = salvo.platform.std.core.string.charAt(str, index)

fun charAt(str: String, index: Int): Char {
    val char: Char? = salvo.std.core.string.charAtPlatform_(str, index)
    (if (!((char != null))) throw AssertionError("salvo: assertion failed at std.core.string:166:5") else Unit)
    val char__1_: Char = char!!
    return char__1_
}

fun iter(str: String): StrIter {
    return StrIter(text = str, at = 0)
}

data class StrIter(
    var text: String,
    var at: Int,
)

fun next(p: StrIter): salvo.Union2<Char, salvo.std.core.iterator.Finished> {
    val chr: Char? = salvo.std.core.string.charAtPlatform_(p.text, p.at)
    if ((chr == null)) {
        return salvo.Union2.U2<Char, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.finished())
    }
    p.at = (p.at + 1)
    val chr__1_: Char = chr!!
    return salvo.Union2.U1<Char, salvo.std.core.iterator.Finished>(salvo.std.core.iterator.emitted(chr__1_))
}

fun splitPlatform_(str: String, sep: String): salvo.platform.std.core.list.MutList<String> = salvo.platform.std.core.string.split(str, sep)

fun indexOfPlatform_(str: String, needle: String): Int? = salvo.platform.std.core.string.indexOf(str, needle)

fun indexOf(str: String, needle: String, from: Int): Int? {
    return salvo.std.core.string.indexOfFromPlatform_(str, needle, from)
}

fun indexOfFromPlatform_(str: String, needle: String, from: Int): Int? = salvo.platform.std.core.string.indexOfFrom(str, needle, from)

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

fun substrPlatform_(str: String, start: Int, end: Int): String? = salvo.platform.std.core.string.substr(str, start, end)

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

fun substr(str: String, at: Span): String {
    return kotlin.run {
        val __pick1_: String? = salvo.std.core.string.substrPlatform_(str, at.start, at.end)
        when {
            (__pick1_ != null) -> {
                val __pick1__1_: String = __pick1_!!
                __pick1__1_
            }
            else -> {
                throw AssertionError("salvo: unreachable at std.core.string:351:45")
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

fun fromStr__Str_StrOpt_(s: String): String? {
    return s
}

fun fromStr__Str_IntOpt_(s: String): Int? {
    return salvo.std.core.string.parseIntPlatform_(s)
}

fun fromStr__Str_LongOpt_(s: String): Long? {
    return salvo.std.core.string.parseLongPlatform_(s)
}

fun fromStr__Str_DoubleOpt_(s: String): Double? {
    return salvo.std.core.string.parseDoublePlatform_(s)
}

fun fromStr__Str_BoolOpt_(s: String): Boolean? {
    return salvo.std.core.string.parseBool(s)
}

fun appendPlatform_(str: salvo.platform.std.core.string.MutStr, text: String) = salvo.platform.std.core.string.append(str, text)

fun append(str: salvo.platform.std.core.string.MutStr, char: Char) {
    salvo.std.core.string.appendCharPlatform_(str, char)
}

fun appendCharPlatform_(str: salvo.platform.std.core.string.MutStr, char: Char) = salvo.platform.std.core.string.appendChar(str, char)

fun setPlatform_(str: salvo.platform.std.core.string.MutStr, index: Int, chr: Char): Boolean = salvo.platform.std.core.string.set(str, index, chr)

fun clearPlatform_(str: salvo.platform.std.core.string.MutStr) = salvo.platform.std.core.string.clear(str)

fun isEmpty(str: String): Boolean {
    return (salvo.std.core.string.sizePlatform_(str) == 0)
}

fun repeat(str: String, n: Int): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Mut_Str(mutableListOf<String>())
    var i: Int = 0
    while (true) {
        if (!((i < n))) {
            break
        }
        salvo.std.core.string.appendPlatform_(out, str)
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
    val at: Int? = salvo.std.core.string.indexOfPlatform_(str, sep)
    if ((at != null)) {
        val i: Int = at!!
        val before: String = kotlin.run {
            val __pick2_: String? = salvo.std.core.string.substrPlatform_(str, 0, i)
            when {
                (__pick2_ != null) -> {
                    val __pick2__1_: String = __pick2_!!
                    __pick2__1_
                }
                else -> {
                    ""
                }
            }
        }
        val after: String = kotlin.run {
            val __pick3_: String? = salvo.std.core.string.substrPlatform_(str, (i + salvo.std.core.string.sizePlatform_(sep)), salvo.std.core.string.sizePlatform_(str))
            when {
                (__pick3_ != null) -> {
                    val __pick3__2_: String = __pick3_!!
                    __pick3__2_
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
            val __pick4_: String? = salvo.std.core.string.substrPlatform_(str, 0, i)
            when {
                (__pick4_ != null) -> {
                    val __pick4__1_: String = __pick4_!!
                    __pick4__1_
                }
                else -> {
                    ""
                }
            }
        }
        val after: String = kotlin.run {
            val __pick5_: String? = salvo.std.core.string.substrPlatform_(str, (i + salvo.std.core.string.sizePlatform_(sep)), salvo.std.core.string.sizePlatform_(str))
            when {
                (__pick5_ != null) -> {
                    val __pick5__2_: String = __pick5_!!
                    __pick5__2_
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

