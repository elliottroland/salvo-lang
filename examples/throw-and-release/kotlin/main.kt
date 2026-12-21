package salvo.main

data class FileHandle(
    val name: String,
)

object __Codec_FileHandle_ : salvo.WireCodec<FileHandle> {
    override fun enc(v: FileHandle, out: salvo.WireOut) {
        salvo.StrCodec.enc(v.name, out)
    }
    override fun dec(inp: salvo.WireIn): FileHandle = FileHandle(salvo.StrCodec.dec(inp))
}

fun openFile(console_: salvo.std.core.console.Console, name: String): FileHandle {
    salvo.std.core.console.Str_println(console_, "1. open ${name}")
    return FileHandle(name = name)
}

fun close(console_: salvo.std.core.console.Console, handle: FileHandle) {
    salvo.std.core.console.Str_println(console_, "1. close ${handle.name}")
}

fun readSize(console_: salvo.std.core.console.Console, name: String, want: Int): Int {
    val thereIs: Int = salvo.std.core.string.sizePlatform_(name)
    val handle: FileHandle = salvo.main.openFile(console_, name)
    if ((want > thereIs)) {
        salvo.std.core.console.Str_println(console_, "1. asked for more than there is")
        salvo.main.close(console_, handle)
        return thereIs
    }
    salvo.main.close(console_, handle)
    return want
}

fun parsePort(text: String): salvo.Try<Int, String> {
    val n: Int? = salvo.std.core.string.parseIntPlatform_(text)
    if ((n == null)) {
        return salvo.Try(salvo.Thrown("not a number: ${text}", salvo.traceStart("thrown\u001Fmain:64:9\u001Fmain/parse_port")))
    }
    val nSome: Int = n!!
    if ((nSome < 1)) {
        return salvo.Try(salvo.Thrown("port must be positive", salvo.traceStart("thrown\u001Fmain:68:9\u001Fmain/parse_port")))
    }
    return salvo.Try(nSome)
}

fun portOf(config: String): salvo.Try<Int, String> {
    val port: Int = salvo.orReturn(salvo.main.parsePort(config)) { __m_ -> return salvo.Try(salvo.thrownPassed(__m_, "called\u001Fmain:77:16\u001Fmain/port_of")) }
    return salvo.Try((port * 1))
}

fun portFromFile(console_: salvo.std.core.console.Console, name: String, text: String): salvo.Try<Int, String> {
    val handle: FileHandle = salvo.main.openFile(console_, name)
    val from: String = handle.name
    salvo.main.close(console_, handle)
    salvo.std.core.console.Str_println(console_, "2. reading a port out of ${from}")
    return salvo.passTry(salvo.main.parsePort(text), "called\u001Fmain:91:12\u001Fmain/port_from_file")
}

fun strictPort(text: String): salvo.Try<Int, StrOrInt> {
    if ((salvo.std.core.string.sizePlatform_(text) == 0)) {
        return salvo.Try(salvo.Thrown(StrOrInt.Str("empty"), salvo.traceStart("thrown\u001Fmain:98:9\u001Fmain/strict_port")))
    }
    val n: Int? = salvo.std.core.string.parseIntPlatform_(text)
    if ((n == null)) {
        return salvo.Try(salvo.Thrown(StrOrInt.Int(salvo.std.core.string.sizePlatform_(text)), salvo.traceStart("thrown\u001Fmain:102:9\u001Fmain/strict_port")))
    }
    val nSome2: Int = n!!
    return salvo.Try(nSome2)
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun report(console_: salvo.std.core.console.Console, label: String, config: String) {
    val outcome: salvo.std.core.result.Result<Int, String> = kotlin.run<salvo.std.core.result.Result<Int, String>> __try1_@{
        salvo.std.core.result.Result.Ok<Int, String>(salvo.orReturn(salvo.main.portOf(config)) { __m_ -> return@__try1_ salvo.withTrace(salvo.std.core.result.Result.Err<Int, String>(__m_.message), salvo.tracePush(salvo.tracePush(__m_.trace, "called\u001Fmain:115:9\u001Fmain/report"), "caught\u001Fmain:114:19\u001Fmain/report")) })
    }
    when {
        (outcome is salvo.std.core.result.Result.Ok<*, *>) -> {
            val outcomeOk: Int = ((outcome as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.Str_println(console_, "3. ${label}: port ${outcomeOk}")
        }
        (outcome is salvo.std.core.result.Result.Err<*, *>) -> {
            val outcomeErr: String = ((outcome as salvo.std.core.result.Result.Err<*, *>).value as String)
            salvo.std.core.console.Str_println(console_, "3. ${label}: rejected — ${outcomeErr}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:117:5"))
        }
    }
}

@Suppress("UNCHECKED_CAST", "USELESS_CAST", "UNNECESSARY_SAFE_CALL")
fun main() {
    val __use__1_: salvo.std.core.console.__Platform_StdConsole_ = salvo.std.core.console.__Platform_StdConsole_()
    val __handle__2_: salvo.std.core.console.Console = __use__1_
    val small: Int = salvo.main.readSize(__handle__2_, "notes.txt", 3)
    salvo.std.core.console.Str_println(__handle__2_, "1. read ${small}")
    val clamped: Int = salvo.main.readSize(__handle__2_, "notes.txt", 99)
    salvo.std.core.console.Str_println(__handle__2_, "1. read ${clamped}")
    salvo.main.report(__handle__2_, "good", "8080")
    salvo.main.report(__handle__2_, "bad", "http")
    val guarded: salvo.std.core.result.Result<Int, String> = kotlin.run<salvo.std.core.result.Result<Int, String>> __try2_@{
        salvo.std.core.result.Result.Ok<Int, String>(salvo.orReturn(salvo.main.portFromFile(__handle__2_, "ports.txt", "-1")) { __m_ -> return@__try2_ salvo.withTrace(salvo.std.core.result.Result.Err<Int, String>(__m_.message), salvo.tracePush(salvo.tracePush(__m_.trace, "called\u001Fmain:142:9\u001Fmain/main"), "caught\u001Fmain:141:19\u001Fmain/main")) })
    }
    when {
        (guarded is salvo.std.core.result.Result.Ok<*, *>) -> {
            val guardedOk: Int = ((guarded as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.Str_println(__handle__2_, "3. guarded: ${guardedOk}")
        }
        (guarded is salvo.std.core.result.Result.Err<*, *>) -> {
            val guardedErr: String = ((guarded as salvo.std.core.result.Result.Err<*, *>).value as String)
            salvo.std.core.console.Str_println(__handle__2_, "3. guarded: rejected — ${guardedErr}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:144:5"))
        }
    }
    val mixed: salvo.std.core.result.Result<Int, StrOrInt> = kotlin.run<salvo.std.core.result.Result<Int, StrOrInt>> __try3_@{
        salvo.std.core.result.Result.Ok<Int, StrOrInt>(salvo.orReturn(salvo.main.strictPort("")) { __m_ -> return@__try3_ salvo.withTrace(salvo.std.core.result.Result.Err<Int, StrOrInt>(__m_.message), salvo.tracePush(salvo.tracePush(__m_.trace, "called\u001Fmain:156:9\u001Fmain/main"), "caught\u001Fmain:155:17\u001Fmain/main")) })
    }
    when {
        (mixed is salvo.std.core.result.Result.Ok<*, *>) -> {
            val mixedOk: Int = ((mixed as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.Str_println(__handle__2_, "3. mixed: ${mixedOk}")
        }
        (mixed is salvo.std.core.result.Result.Err<*, *>) -> {
            val mixedErr: StrOrInt = ((mixed as salvo.std.core.result.Result.Err<*, *>).value as StrOrInt)
            val why: StrOrInt = mixedErr
            when {
                (why is StrOrInt.Str) -> {
                    val whyStr: String = ((why as StrOrInt.Str).value as String)
                    salvo.std.core.console.Str_println(__handle__2_, "3. mixed: message ${whyStr}")
                }
                (why is StrOrInt.Int) -> {
                    val whyInt: Int = ((why as StrOrInt.Int).value as Int)
                    salvo.std.core.console.Str_println(__handle__2_, "3. mixed: length ${whyInt}")
                }
                else -> {
                    throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:164:13"))
                }
            }
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:158:5"))
        }
    }
    val outer: salvo.std.core.result.Result<Int, String> = kotlin.run<salvo.std.core.result.Result<Int, String>> __try4_@{
        val inner: salvo.std.core.result.Result<Int, String> = kotlin.run<salvo.std.core.result.Result<Int, String>> __try5_@{
            salvo.std.core.result.Result.Ok<Int, String>(salvo.orReturn(salvo.main.parsePort("nope")) { __m_ -> return@__try5_ salvo.withTrace(salvo.std.core.result.Result.Err<Int, String>(__m_.message), salvo.tracePush(salvo.tracePush(__m_.trace, "called\u001Fmain:179:13\u001Fmain/main"), "caught\u001Fmain:178:21\u001Fmain/main")) })
        }
        salvo.std.core.result.Result.Ok<Int, String>(when {
            (inner is salvo.std.core.result.Result.Ok<*, *>) -> {
                val innerOk: Int = ((inner as salvo.std.core.result.Result.Ok<*, *>).value as Int)
                val got: Int = innerOk
                got
            }
            (inner is salvo.std.core.result.Result.Err<*, *>) -> {
                val innerErr: String = ((inner as salvo.std.core.result.Result.Err<*, *>).value as String)
                salvo.std.core.console.Str_println(__handle__2_, "3. inner caught: ${innerErr}")
                salvo.orReturn(salvo.main.parsePort("also nope")) { __m_ -> return@__try4_ salvo.withTrace(salvo.std.core.result.Result.Err<Int, String>(__m_.message), salvo.tracePush(salvo.tracePush(__m_.trace, "called\u001Fmain:188:17\u001Fmain/main"), "caught\u001Fmain:177:17\u001Fmain/main")) }
            }
            else -> {
                throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:181:9"))
            }
        })
    }
    when {
        (outer is salvo.std.core.result.Result.Ok<*, *>) -> {
            val outerOk: Int = ((outer as salvo.std.core.result.Result.Ok<*, *>).value as Int)
            salvo.std.core.console.Str_println(__handle__2_, "3. outer: ${outerOk}")
        }
        (outer is salvo.std.core.result.Result.Err<*, *>) -> {
            val outerErr: String = ((outer as salvo.std.core.result.Result.Err<*, *>).value as String)
            salvo.std.core.console.Str_println(__handle__2_, "3. outer caught: ${outerErr}")
        }
        else -> {
            throw AssertionError(("salvo: " + ("unhandled union arm") + " at main:192:5"))
        }
    }
}


sealed interface StrOrInt {
    val value: Any?
    data class Str(override val value: kotlin.String) : StrOrInt
    data class Int(override val value: kotlin.Int) : StrOrInt
}

