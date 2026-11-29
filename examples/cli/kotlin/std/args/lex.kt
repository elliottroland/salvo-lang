package salvo.std.args.lex

data class LongToken(
    val name: String,
    val value: String?,
)

object __Codec_LongToken_ : salvo.WireCodec<LongToken> {
    override fun enc(v: LongToken, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
        salvo.OptCodec(salvo.StrCodec).enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): LongToken = LongToken(salvo.StrCodec.dec(inp), salvo.OptCodec(salvo.StrCodec).dec(inp))
}

data class ShortToken(
    val letters: String,
)

object __Codec_ShortToken_ : salvo.WireCodec<ShortToken> {
    override fun enc(v: ShortToken, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.letters, out)
    }
    override fun dec(inp: salvo.WireIn): ShortToken = ShortToken(salvo.StrCodec.dec(inp))
}

data class WordToken(
    val value: String,
)

object __Codec_WordToken_ : salvo.WireCodec<WordToken> {
    override fun enc(v: WordToken, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.value, out)
    }
    override fun dec(inp: salvo.WireIn): WordToken = WordToken(salvo.StrCodec.dec(inp))
}

class EndToken

object __Codec_EndToken_ : salvo.WireCodec<EndToken> {
    override fun enc(v: EndToken, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): EndToken = EndToken()
}

fun lex(args: List<String>): List<salvo.Union4<LongToken, ShortToken, WordToken, EndToken>> {
    val out: salvo.platform.std.core.list.MutList<salvo.Union4<LongToken, ShortToken, WordToken, EndToken>> = mutableListOf<salvo.Union4<LongToken, ShortToken, WordToken, EndToken>>()
    var ended: Boolean = false
    for (arg in salvo.platform.std.core.list.each(args)) {
        val a: String = arg
        if (ended) {
            salvo.std.core.list.addPlatform_(out, salvo.Union4.U3<LongToken, ShortToken, WordToken, EndToken>(WordToken(value = a)))
        } else if (((a) == ("--"))) {
            ended = true
            salvo.std.core.list.addPlatform_(out, salvo.Union4.U4<LongToken, ShortToken, WordToken, EndToken>(EndToken()))
        } else if (salvo.std.core.string.startsWithPlatform_(a, "--")) {
            val body: String = salvo.std.core.string.trimPrefixPlatform_(a, "--")
            val parts: kotlin.Pair<String, String>? = salvo.std.core.string.splitOnce(body, "=")
            if ((parts == null)) {
                salvo.std.core.list.addPlatform_(out, salvo.Union4.U1<LongToken, ShortToken, WordToken, EndToken>(LongToken(name = body, value = null)))
            } else {
                val parts__1_: kotlin.Pair<String, String> = parts!!
                val __destructured__2_: kotlin.Pair<String, String> = parts__1_
                val name: String = __destructured__2_.first
                val value: String = __destructured__2_.second
                salvo.std.core.list.addPlatform_(out, salvo.Union4.U1<LongToken, ShortToken, WordToken, EndToken>(LongToken(name = name, value = value)))
            }
        } else if (((salvo.std.core.string.startsWithPlatform_(a, "-") && !(((a) == ("-")))) && !(salvo.std.args.lex.isNumber(a)))) {
            salvo.std.core.list.addPlatform_(out, salvo.Union4.U2<LongToken, ShortToken, WordToken, EndToken>(ShortToken(letters = salvo.std.core.string.trimPrefixPlatform_(a, "-"))))
        } else {
            salvo.std.core.list.addPlatform_(out, salvo.Union4.U3<LongToken, ShortToken, WordToken, EndToken>(WordToken(value = a)))
        }
    }
    return out
}

fun isNumber(a: String): Boolean {
    val first: Char? = salvo.std.core.string.charAtPlatform_(a, 1)
    if ((first == null)) {
        return false
    }
    val first__1_: Char = first!!
    if (salvo.std.args.lex.isDigit(first__1_)) {
        return true
    }
    val second: Char? = salvo.std.core.string.charAtPlatform_(a, 2)
    val first__2_: Char = first!!
    if (((first__2_ == '.') && !((second == null)))) {
        val second__3_: Char = second!!
        return salvo.std.args.lex.isDigit(second__3_)
    }
    return false
}

fun isDigit(c: Char): Boolean {
    return ((c >= '0') && (c <= '9'))
}

