package salvo.std.throw_

class ErrorTraceElementKind_Thrown_

object __Codec_ErrorTraceElementKind_Thrown_ : salvo.WireCodec<ErrorTraceElementKind_Thrown_> {
    override fun enc(v: ErrorTraceElementKind_Thrown_, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): ErrorTraceElementKind_Thrown_ = ErrorTraceElementKind_Thrown_()
}

class ErrorTraceElementKind_Called_

object __Codec_ErrorTraceElementKind_Called_ : salvo.WireCodec<ErrorTraceElementKind_Called_> {
    override fun enc(v: ErrorTraceElementKind_Called_, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): ErrorTraceElementKind_Called_ = ErrorTraceElementKind_Called_()
}

class ErrorTraceElementKind_Caught_

object __Codec_ErrorTraceElementKind_Caught_ : salvo.WireCodec<ErrorTraceElementKind_Caught_> {
    override fun enc(v: ErrorTraceElementKind_Caught_, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): ErrorTraceElementKind_Caught_ = ErrorTraceElementKind_Caught_()
}

class ErrorTraceElementKind_Rethrown_

object __Codec_ErrorTraceElementKind_Rethrown_ : salvo.WireCodec<ErrorTraceElementKind_Rethrown_> {
    override fun enc(v: ErrorTraceElementKind_Rethrown_, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): ErrorTraceElementKind_Rethrown_ = ErrorTraceElementKind_Rethrown_()
}

class ErrorTraceElementKind_Returned_

object __Codec_ErrorTraceElementKind_Returned_ : salvo.WireCodec<ErrorTraceElementKind_Returned_> {
    override fun enc(v: ErrorTraceElementKind_Returned_, out: salvo.WireOut) {
    }
    override fun dec(inp: salvo.WireIn): ErrorTraceElementKind_Returned_ = ErrorTraceElementKind_Returned_()
}


sealed interface ErrorTraceElementKind {
    val value: Any?
    data class Thrown(override val value: salvo.std.throw_.ErrorTraceElementKind_Thrown_) : ErrorTraceElementKind
    data class Called(override val value: salvo.std.throw_.ErrorTraceElementKind_Called_) : ErrorTraceElementKind
    data class Caught(override val value: salvo.std.throw_.ErrorTraceElementKind_Caught_) : ErrorTraceElementKind
    data class Rethrown(override val value: salvo.std.throw_.ErrorTraceElementKind_Rethrown_) : ErrorTraceElementKind
    data class Returned(override val value: salvo.std.throw_.ErrorTraceElementKind_Returned_) : ErrorTraceElementKind
}

data class ErrorTraceElement(
    val kind: ErrorTraceElementKind,
    val at: String,
    val function: String,
)

object __Codec_ErrorTraceElement_ : salvo.WireCodec<ErrorTraceElement> {
    override fun enc(v: ErrorTraceElement, out: salvo.WireOut) {
        salvo.unions.salvo_std_throw__ErrorTraceElementKindCodec().enc(v.kind, out)
        salvo.StrCodec.enc(v.at, out)
        salvo.StrCodec.enc(v.function, out)
    }
    override fun dec(inp: salvo.WireIn): ErrorTraceElement = ErrorTraceElement(salvo.unions.salvo_std_throw__ErrorTraceElementKindCodec().dec(inp), salvo.StrCodec.dec(inp), salvo.StrCodec.dec(inp))
}

data class ErrorTrace(
    val elements: List<ErrorTraceElement>,
    val omitted: Int,
    val cause: ErrorTrace?,
    val causesOmitted: Int,
)

object __Codec_ErrorTrace_ : salvo.WireCodec<ErrorTrace> {
    override fun enc(v: ErrorTrace, out: salvo.WireOut) {
        salvo.ListCodec(__Codec_ErrorTraceElement_).enc(v.elements, out)
        salvo.IntCodec.enc(v.omitted, out)
        salvo.OptCodec(__Codec_ErrorTrace_).enc(v.cause, out)
        salvo.IntCodec.enc(v.causesOmitted, out)
    }
    override fun dec(inp: salvo.WireIn): ErrorTrace = ErrorTrace(salvo.ListCodec(__Codec_ErrorTraceElement_).dec(inp), salvo.IntCodec.dec(inp), salvo.OptCodec(__Codec_ErrorTrace_).dec(inp), salvo.IntCodec.dec(inp))
}

fun errorTraceOfParts(parts: List<String>?): ErrorTrace? {
    val all: List<String> = when {
        (parts != null) -> {
            val __kept1_: List<String> = parts!!
            __kept1_
        }
        else -> {
            return null
        }
    }
    var built: ErrorTrace? = null
    var elements: salvo.platform.std.core.list.MutList<ErrorTraceElement> = mutableListOf<ErrorTraceElement>()
    var omitted: Int = 0
    var causesOmitted: Int = 0
    var inSection: Boolean = false
    var next: Int = 0
    var kind: ErrorTraceElementKind = ErrorTraceElementKind.Thrown(ErrorTraceElementKind_Thrown_())
    var at: String = ""
    for (part in salvo.platform.std.core.list.each(all)) {
        if ((next == 1)) {
            causesOmitted = kotlin.run {
                val __pick1_: Int? = salvo.std.core.string.Int_from_str(part)
                when {
                    (__pick1_ != null) -> {
                        val __kept2_: Int = __pick1_!!
                        __kept2_
                    }
                    else -> {
                        0
                    }
                }
            }
            next = 0
        } else if ((next == 2)) {
            omitted = kotlin.run {
                val __pick2_: Int? = salvo.std.core.string.Int_from_str(part)
                when {
                    (__pick2_ != null) -> {
                        val __kept3_: Int = __pick2_!!
                        __kept3_
                    }
                    else -> {
                        0
                    }
                }
            }
            next = 3
        } else if (((next == 3) && ((part) == ("#")))) {
            built = ErrorTrace(elements = elements, omitted = omitted, cause = built, causesOmitted = 0)
            elements = mutableListOf<ErrorTraceElement>()
            next = 2
        } else if ((next == 3)) {
            kind = salvo.std.throw_.elementKind(part)
            next = 4
        } else if ((next == 4)) {
            at = part
            next = 5
        } else if ((next == 5)) {
            salvo.std.core.list.addPlatform_(elements, ErrorTraceElement(kind = kind, at = at, function = part))
            at = ""
            next = 3
        } else if (((part) == ("\$"))) {
            next = 1
        } else {
            inSection = true
            next = 2
        }
    }
    if (!(inSection)) {
        return null
    }
    return ErrorTrace(elements = elements, omitted = omitted, cause = built, causesOmitted = causesOmitted)
}

fun elementKind(word: String): ErrorTraceElementKind {
    if (((word) == ("called"))) {
        return ErrorTraceElementKind.Called(ErrorTraceElementKind_Called_())
    }
    if (((word) == ("caught"))) {
        return ErrorTraceElementKind.Caught(ErrorTraceElementKind_Caught_())
    }
    if (((word) == ("rethrown"))) {
        return ErrorTraceElementKind.Rethrown(ErrorTraceElementKind_Rethrown_())
    }
    if (((word) == ("returned"))) {
        return ErrorTraceElementKind.Returned(ErrorTraceElementKind_Returned_())
    }
    return ErrorTraceElementKind.Thrown(ErrorTraceElementKind_Thrown_())
}

fun ErrorTrace_to_str(trace: ErrorTrace): String {
    val out: salvo.platform.std.core.string.MutStr = salvo.std.core.string.Str_Mut_new(mutableListOf<String>())
    salvo.std.throw_.writeSection(out, trace)
    if ((trace.causesOmitted > 0)) {
        salvo.std.throw_.addLine(out, "... ${trace.causesOmitted} ${salvo.std.throw_.plural(trace.causesOmitted, "cause", "causes")} ...")
    }
    return out.toString()
}

fun plural(n: Int, one: String, many: String): String {
    if ((n == 1)) {
        return one
    }
    return many
}

fun addLine(out: salvo.platform.std.core.string.MutStr, text: String) {
    if ((salvo.std.core.string.sizePlatform_(out.toString()) > 0)) {
        salvo.std.core.string.Str_append_platform_(out, "\n")
    }
    salvo.std.core.string.Str_append_platform_(out, text)
}

fun padded(text: String, width: Int): String {
    return "${text}${salvo.std.core.string.repeat(" ", (width - salvo.std.core.string.sizePlatform_(text)))}"
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun kindWord(kind: ErrorTraceElementKind): String {
    return when {
        (kind is ErrorTraceElementKind.Thrown) -> {
            val kind__1_: ErrorTraceElementKind_Thrown_ = ((kind as ErrorTraceElementKind.Thrown).value as ErrorTraceElementKind_Thrown_)
            "thrown"
        }
        (kind is ErrorTraceElementKind.Called) -> {
            val kind__2_: ErrorTraceElementKind_Called_ = ((kind as ErrorTraceElementKind.Called).value as ErrorTraceElementKind_Called_)
            "called"
        }
        (kind is ErrorTraceElementKind.Caught) -> {
            val kind__3_: ErrorTraceElementKind_Caught_ = ((kind as ErrorTraceElementKind.Caught).value as ErrorTraceElementKind_Caught_)
            "caught"
        }
        (kind is ErrorTraceElementKind.Rethrown) -> {
            val kind__4_: ErrorTraceElementKind_Rethrown_ = ((kind as ErrorTraceElementKind.Rethrown).value as ErrorTraceElementKind_Rethrown_)
            "rethrown"
        }
        (kind is ErrorTraceElementKind.Returned) -> {
            val kind__5_: ErrorTraceElementKind_Returned_ = ((kind as ErrorTraceElementKind.Returned).value as ErrorTraceElementKind_Returned_)
            "returned"
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at std/throw:371:12"))
        }
    }
}

fun writeSection(out: salvo.platform.std.core.string.MutStr, trace: ErrorTrace) {
    var width: Int = 0
    for (element in salvo.platform.std.core.list.each(trace.elements)) {
        if ((salvo.std.core.string.sizePlatform_(element.at) > width)) {
            width = salvo.std.core.string.sizePlatform_(element.at)
        }
    }
    width = (width + 2)
    var i: Int = 0
    for (element in salvo.platform.std.core.list.each(trace.elements)) {
        if (((i == 16) && (trace.omitted > 0))) {
            salvo.std.throw_.addLine(out, "... ${trace.omitted} ${salvo.std.throw_.plural(trace.omitted, "element", "elements")} ...")
        }
        salvo.std.throw_.addLine(out, "${salvo.std.throw_.padded(salvo.std.throw_.kindWord(element.kind), 10)}${salvo.std.throw_.padded(element.at, width)}in ${element.function}")
        i = (i + 1)
    }
    if (((i <= 16) && (trace.omitted > 0))) {
        salvo.std.throw_.addLine(out, "... ${trace.omitted} ${salvo.std.throw_.plural(trace.omitted, "element", "elements")} ...")
    }
    if ((trace.cause != null)) {
        val cause: ErrorTrace = trace.cause!!
        salvo.std.throw_.addLine(out, "caused by:")
        salvo.std.throw_.writeSection(out, cause)
    }
}

