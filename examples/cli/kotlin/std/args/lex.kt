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


sealed interface Token {
    val value: Any?
    data class LongToken(override val value: salvo.std.args.lex.LongToken) : Token
    data class ShortToken(override val value: salvo.std.args.lex.ShortToken) : Token
    data class WordToken(override val value: salvo.std.args.lex.WordToken) : Token
    data class EndToken(override val value: salvo.std.args.lex.EndToken) : Token
}

fun lex(args: List<String>): List<Token> {
    val out: salvo.platform.std.core.list.MutList<Token> = mutableListOf<Token>()
    var ended: Boolean = false
    for (arg in salvo.platform.std.core.list.each(args)) {
        val a: String = arg
        if (ended) {
            salvo.std.core.list.addPlatform_(out, Token.WordToken(WordToken(value = a)))
        } else if (((a) == ("--"))) {
            ended = true
            salvo.std.core.list.addPlatform_(out, Token.EndToken(EndToken()))
        } else if (salvo.std.core.string.startsWithPlatform_(a, "--")) {
            val body: String = salvo.std.core.string.trimPrefixPlatform_(a, "--")
            val parts: kotlin.Pair<String, String>? = salvo.std.core.string.splitOnce(body, "=")
            if ((parts == null)) {
                salvo.std.core.list.addPlatform_(out, Token.LongToken(LongToken(name = body, value = null)))
            } else if ((parts != null)) {
                val partsSome: kotlin.Pair<String, String> = parts!!
                val __destructured__1_: kotlin.Pair<String, String> = partsSome
                val name: String = __destructured__1_.first
                val value: String = __destructured__1_.second
                salvo.std.core.list.addPlatform_(out, Token.LongToken(LongToken(name = name, value = value)))
            }
        } else if (((salvo.std.core.string.startsWithPlatform_(a, "-") && !(((a) == ("-")))) && !(salvo.std.args.lex.isNumber(a)))) {
            salvo.std.core.list.addPlatform_(out, Token.ShortToken(ShortToken(letters = salvo.std.core.string.trimPrefixPlatform_(a, "-"))))
        } else {
            salvo.std.core.list.addPlatform_(out, Token.WordToken(WordToken(value = a)))
        }
    }
    return out
}

fun isNumber(a: String): Boolean {
    val first: Char? = salvo.std.core.string.Str_char_at_platform_(a, 1)
    if ((first == null)) {
        return false
    }
    val firstSome: Char = first!!
    if (salvo.std.args.lex.isDigit(firstSome)) {
        return true
    }
    val second: Char? = salvo.std.core.string.Str_char_at_platform_(a, 2)
    if (((firstSome == '.') && (second != null))) {
        val secondSome: Char = second!!
        return salvo.std.args.lex.isDigit(secondSome)
    }
    return false
}

fun isDigit(c: Char): Boolean {
    return ((c >= '0') && (c <= '9'))
}

